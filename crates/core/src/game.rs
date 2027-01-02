use std::borrow::Cow;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::ambush::{self, AMBUSH_ACTION, Blocked, Reality};
use crate::board::{Board, Cargo, KindId, LastEnemy, MAX_CARGO, Piece};
use crate::corps;
use crate::error::CoreError;
use crate::facedown::Buried;
use crate::movegen::{self, Candidate, EnPassant, How, Promotion, Unseen};
use crate::piece::Again;
use crate::quick;
use crate::repetition::{self, Passed, Ruling, Turn};
use crate::terrain::{self, Push};
use crate::types::{COLORS, Color, Move, Square};
use crate::variant::{Goal, Lineup, PointsCount, Variant, WinCondition};
use crate::view;

/// Half-moves without a capture or a pawn move after which a `checkmate` game is drawn.
pub(crate) const FIFTY_MOVE_LIMIT: u32 = 100;

/// The action that ends a turn in which a piece could still move again, like `d4d4*stop`.
pub const STOP_ACTION: &str = "stop";
/// The action that puts a piece from the hand on an empty square instead of moving one
/// (`[drops]`, roadmap 22), like `e4e4=knight*drop`: the promotion names the piece.
pub const DROP_ACTION: &str = "drop";
/// The action that captures without moving (roadmap 23), like `b4e4*fire`: `to` is the square of the
/// piece it takes.
pub const FIRE_ACTION: &str = "fire";
/// The action that gives up the turn where the variant lets a side pass (janggi, roadmap 24). It
/// names the square of the royal piece twice, like `e2e2*pass`.
pub const PASS_ACTION: &str = "pass";
/// The action that ends a turn under `duck` (roadmap 45): the duck goes to the square it names twice,
/// like `e5e5*duck`.
pub const DUCK_ACTION: &str = "duck";
/// The action that chooses how the pieces of a side stand before the first move (`[[lineups]]`,
/// roadmap 26), like `e2e2=inner*arrange`: the square of the royal piece twice, and the lineup.
pub const ARRANGE_ACTION: &str = "arrange";
/// The action that takes two pawns of the other side that block each other off the board, before the
/// move (`blocked_pair`, Byzantine chess, roadmap 43). It names the square of the first one twice,
/// like `i1i1*lift`; the same side then moves.
pub const LIFT_ACTION: &str = "lift";
/// The action that turns up a covered piece (`covered`, banqi, roadmap 46), whoever it belongs to. It
/// names its square twice, like `c3c3*flip`, and is the whole turn.
pub const FLIP_ACTION: &str = "flip";

/// The pieces every player may drop, by colour ([`Color::index`]) and kind index.
pub type Hands = [Vec<u8>; COLORS.len()];

/// The hands of a game of two.
pub fn hands_of([white, black]: [Vec<u8>; 2]) -> Hands {
    let mut hands = Hands::default();
    hands[0] = white;
    hands[1] = black;
    hands
}

/// A turn that is not over yet: the piece on `square` moves again, or stops when `may_stop`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pending {
    pub square: Square,
    /// Moves it has left in this turn.
    pub moves_left: u8,
    /// The turn may end here (`steps` pieces). The extra move after a capture (`moves_again`)
    /// and the next jump of a chain of captures must be played.
    pub may_stop: bool,
    /// A chain of captures (`chain_captures`): the piece just took a piece by jumping, and only
    /// its jumps that take another piece may follow.
    pub chain: bool,
    /// A turn of several moves (`moves_per_turn`): any piece of the side may make the next one,
    /// and `square` only says where the last move ended.
    pub any_piece: bool,
    /// Pieces that shared `square` leave it one by one (roadmap 23): those of `spent` have moved
    /// already (an aircraft back from its raid) and wait for the next turn.
    pub deploy: bool,
    pub spent: [Option<KindId>; MAX_CARGO + 1],
    /// Where the piece stood before the first of its two steps (a move rule with `again`, roadmap
    /// 24): the second one is a step of that rule, straight on or straight back for `line`.
    pub again: Option<Square>,
    /// The moves of the turn are made: the side puts the duck somewhere else (`duck`, roadmap 45).
    pub duck: bool,
    /// Some moves of the turn are those an item gave (roadmap 63): no royal piece the side sees is
    /// taken in it.
    pub spares_royals: bool,
}

impl Default for Pending {
    /// One more move, which must be played, of the piece on a1: for callers to fill in.
    fn default() -> Pending {
        Pending {
            square: Square::new(0, 0),
            moves_left: 1,
            may_stop: false,
            chain: false,
            any_piece: false,
            deploy: false,
            spent: [None; MAX_CARGO + 1],
            again: None,
            duck: false,
            spares_royals: false,
        }
    }
}

/// How many times the deaths of one move may bring more deaths or comebacks before the core gives
/// up settling them; far more than any real position needs.
const MAX_CHAIN: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum WinReason {
    RoyalCaptured,
    Checkmate,
    Resignation,
    /// The loser's clock ran out. The authority keeps the clock; the core only records the result.
    Timeout,
    /// The winner brought a piece into its goal (`[goal]` of the variant).
    Goal,
    /// A game of more than two that no person was left to play out: the player with the most
    /// material won ([`GameState::adjudicate`]).
    Adjudicated,
    /// The loser had no move, in a variant where that loses (`stalemate_loses`).
    Stalemate,
    /// The loser lost every piece of a kind it started with (`extinction`).
    Extinction,
    /// The winner checked the loser as many times as the variant asks (`checks_to_win`).
    Checks,
    /// The loser has no piece left, in a variant without royal pieces (`capture_all`).
    AllCaptured,
    /// The winner has no piece left, or no move, in losing chess (`lose_all`, roadmap 29).
    GaveAway,
    /// The loser has lost every piece of a group it must not lose (`[[losses]]`, roadmap 23).
    GroupLost,
    /// The game would have been drawn (often at `max_plies`), and the winner has more points
    /// (`[points]`, roadmap 25).
    Points,
    /// The loser gave check with every move of a run of moves that kept coming back to the same
    /// position (`[perpetual]`, roadmap 24).
    PerpetualCheck,
    /// The loser threatened the same piece with every move of such a run (`[perpetual]`).
    PerpetualChase,
    /// The loser has nothing left but its king, and could not leave the winner as bare with its next
    /// move (`bare_king`, Byzantine chess, roadmap 43).
    BareKing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum DrawReason {
    /// The side to move has no move (stalemate under `checkmate`).
    NoMoves,
    MoveLimit,
    FiftyMoves,
    Repetition,
    /// The players agreed to a draw (one offered, the other accepted). The authority keeps the
    /// offers; the core only records the result.
    Agreement,
    /// The weaker side went past the limit of the counting rule (`[counting]`, makruk).
    Counting,
    /// The royal pieces faced each other on an open file, and the side to move passed instead of
    /// parting them (`bikjang`, janggi).
    Bikjang,
    /// Both sides passed, one after the other (`pass`, janggi).
    Passes,
    /// Nobody has enough pieces left to mate, or the time of a side ran out while the other had
    /// nothing but its king (roadmap 35).
    Material,
    /// Both sides have nothing left but their kings (`bare_king`, roadmap 43).
    BareKings,
    /// Both sides reached the goal in the same round (`[goal]` with `reply`, roadmap 45).
    BothGoals,
}

/// The running count of the counting rule (`[counting]`, roadmap 22).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Count {
    /// The side that counts its own moves: the weaker one.
    pub color: Color,
    pub count: u32,
    /// The game is drawn when the count goes past this.
    pub limit: u32,
    /// The counting side has nothing but its royal piece: the limit follows from the pieces of
    /// the other side, and the count started from the number of pieces on the board.
    pub bare: bool,
}

/// A position to start a game from (see [`GameState::from_setup`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    pub board: Board,
    pub to_move: Color,
    pub en_passant: Option<EnPassant>,
    pub halfmove_clock: u32,
    pub ply: u32,
    /// Continues a turn in progress.
    pub pending: Option<Pending>,
    /// Squares of the pieces taken so far in the chain of `pending`, under `max_capture`.
    pub struck: Vec<Square>,
    /// Under `[drops]`, for White and Black: how many pieces of each kind are in hand. Empty
    /// means none.
    pub hands: Hands,
    /// Checks given so far by White and Black, under `checks_to_win`.
    pub checks: [u8; 2],
    /// The count in progress, under `[counting]`.
    pub count: Option<Count>,
    /// What White and Black have scored so far, under `[points]`.
    pub points: [u32; 2],
    /// Under `pass`: the player before the side to move gave its turn away.
    pub passed: bool,
}

impl Setup {
    /// A position with empty hands and no turn, en passant or count in progress, at ply 0.
    pub fn new(board: Board, to_move: Color) -> Setup {
        Setup {
            board,
            to_move,
            en_passant: None,
            halfmove_clock: 0,
            ply: 0,
            pending: None,
            struck: Vec::new(),
            hands: Hands::default(),
            checks: [0, 0],
            count: None,
            points: [0, 0],
            passed: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Outcome {
    Win { winner: Color, reason: WinReason },
    Draw { reason: DrawReason },
}

/// What a move did. Stays inside the authority: it reveals captures and is never part of a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveEvent {
    pub mv: Move,
    pub color: Color,
    /// Kind of the piece before the move (before promotion).
    pub piece: KindId,
    pub captured: Option<Piece>,
    /// Where `captured` stood: the landing square, or the square of the pawn taken en passant.
    pub captured_on: Option<Square>,
    pub promoted_to: Option<KindId>,
    /// Where the piece actually ended up. Differs from `mv.to` when it went through a portal or
    /// ran into a concealed piece.
    pub landed: Square,
    /// The concealed piece the move ran into; it is no longer in ambush.
    pub revealed: Option<Square>,
    /// True when the opponent must not be shown this move: the piece was concealed from them
    /// before or after it, or the move was the ambush action itself.
    pub secret: bool,
    /// Pieces of either side pushed off their square by a switch this move pressed or by a terrain
    /// event right after it, and the pieces a current carried at the end of the turn.
    pub pushed: Vec<Push>,
    /// What the moving piece turned into after the move (`becomes`, `promotes_on_capture`, the
    /// infection of the piece it took, or a treasure). An ordinary promotion is in `promoted_to`.
    pub transformed: Option<KindId>,
    /// Pieces that died this move apart from the one it took (bombs, explosions, captors that die
    /// with their victim, pieces crushed by a comeback), with the squares they stood on.
    pub destroyed: Vec<(Square, Piece)>,
    /// Under `benedict`: the enemy pieces that joined the side of the mover, as they were, with
    /// their squares.
    pub turned: Vec<(Square, Piece)>,
    /// What the piece that moved had on board (roadmap 23).
    pub cargo: Cargo,
    /// It went on board with a piece of its side, or took that piece on board.
    pub boarded: bool,
    /// Where anti-air fire hit the aircraft that moved, which is in `destroyed` then.
    pub shot_down: Option<Square>,
    /// The pieces of either side that became heroes at the end of the turn, with their new kinds.
    pub heroes: Vec<(Square, KindId)>,
    /// The piece that moved lay face down (`facedown`, roadmap 44): what it turned out to be. `piece`
    /// is its cover.
    pub turned_up: Option<KindId>,
}

impl MoveEvent {
    /// The event of a move that does nothing but bring the piece to `mv.to`.
    pub(crate) fn new(mv: Move, color: Color, piece: KindId) -> MoveEvent {
        MoveEvent {
            landed: mv.to,
            mv,
            color,
            piece,
            captured: None,
            captured_on: None,
            promoted_to: None,
            revealed: None,
            secret: false,
            pushed: Vec::new(),
            transformed: None,
            destroyed: Vec::new(),
            turned: Vec::new(),
            cargo: Cargo::EMPTY,
            boarded: false,
            shot_down: None,
            heroes: Vec::new(),
            turned_up: None,
        }
    }
}

/// The full truth about a game. Only the authority holds it; players get a [`crate::PlayerView`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    pub board: Board,
    pub to_move: Color,
    pub ply: u32,
    pub outcome: Option<Outcome>,
    pub history: Vec<MoveEvent>,
    /// Set for exactly one ply after a two-rank pawn advance.
    pub en_passant: Option<EnPassant>,
    /// Where there are two tables: the same for the one the side to move does not sit at. The turns of
    /// the other table do not end that ply (bughouse, roadmap 46).
    pub(crate) far_en_passant: Option<EnPassant>,
    /// Half-moves since the last capture or pawn move.
    pub halfmove_clock: u32,
    /// Set while the side to move is in the middle of a turn: one of its pieces may move again.
    pub pending: Option<Pending>,
    /// How many times White and Black have checked the opponent, under `checks_to_win`
    /// (roadmap 21). Public: such a variant has no fog.
    pub checks: [u8; 2],
    /// Under `[drops]` (roadmap 22), for each player: how many pieces of each kind, by kind
    /// index, that side may drop. Empty in other variants.
    pub hands: Hands,
    /// Under `max_capture`: the squares of the pieces taken so far in the chain in progress.
    /// They leave the board at once here, but until the chain is over no jump may cross their
    /// squares, as if they still stood there.
    pub struck: Vec<Square>,
    /// The count of the counting rule, while one runs.
    pub count: Option<Count>,
    /// What White and Black have scored, under `[points]` (roadmap 25): the points of the pieces the
    /// other side lost, and the bonus of a win on the board. Under fog a side does not know all of
    /// its own: nobody tells it that a gun of its shot an aircraft down.
    pub points: [u32; 2],
    /// The positions since the last irreversible move; only kept where a repeated position ends the
    /// game (`Variant::repetition`).
    positions: Vec<Passed>,
    /// The boards since the last capture, where something may be hidden and `[perpetual]` judges the
    /// players by what they saw.
    trail: Vec<Turn>,
    /// Under `[[lineups]]`: the side to move has yet to choose how its pieces stand. Black chooses
    /// first, then White, who knows what Black chose; then White moves.
    arranging: bool,
    /// Under `[[lineups]]`: the indices in `Variant::lineups` of what Black, then White, chose.
    /// Known to both sides, under fog as well (roadmap 33).
    lined: [Option<u8>; 2],
    /// Under `bikjang`: the royal pieces face each other.
    faced: bool,
    /// Under `pass`: the player before the side to move gave its turn away.
    passed: bool,
    /// Under `facedown`: the pieces that left the board face down, with who saw what they were.
    pub(crate) buried: Vec<Buried>,
    /// The items White and Black carry (roadmap 51): indices in `Variant::items`, in the order
    /// they got them. A side knows its own only.
    pub(crate) satchels: [Vec<u8>; 2],
    /// How many players the variant has. With more than two, a player whose last royal piece
    /// is taken, who cannot move, resigns or runs out of time is out: their pieces leave the
    /// board and the turn skips them; the last one left wins (roadmap 15).
    players: u8,
}

impl GameState {
    /// The starting position of `variant`, White to move. Under `[[lineups]]` both sides first
    /// choose how their pieces stand, Black before White. Where pieces lie face down every such game
    /// has the same deal: a real one starts from [`GameState::dealt`].
    pub fn new(variant: &Variant) -> GameState {
        GameState::dealt(variant, 0)
    }

    /// Under `[[lineups]]`: both sides are yet to choose how their pieces stand.
    pub(crate) fn begin_arranging(&mut self, variant: &Variant) {
        if !variant.lineups().is_empty() && self.outcome.is_none() {
            self.arranging = true;
            self.to_move = Color::Black;
        }
    }

    /// The starting position of `variant` as its file draws it, White to move, with nothing left
    /// to choose.
    pub fn lined_up(variant: &Variant) -> GameState {
        GameState::dealt_out(variant, 0)
    }

    /// Under `[[lineups]]`: the side to move has yet to choose how its pieces stand.
    pub fn is_arranging(&self) -> bool {
        self.arranging && self.outcome.is_none()
    }

    /// Under `[[lineups]]`: what the sides chose so far, Black's before White's. Both sides know it.
    pub fn lineups<'a>(&self, variant: &'a Variant) -> Vec<&'a Lineup> {
        self.lined
            .iter()
            .flatten()
            .filter_map(|&index| variant.lineups().get(usize::from(index)))
            .collect()
    }

    /// A game that starts from `board`, for a player (or a bot) who wants to think ahead from
    /// what they know. The board must have the variant's size and map, and a royal piece on each
    /// side; `ply` decides where the terrain schedule and the move limit stand. The game has no
    /// history: the repetition rule only counts positions reached from here. `pending` continues
    /// a turn in progress; what the copying pieces may borrow is read from `board`.
    pub fn from_board(
        variant: &Variant,
        board: Board,
        to_move: Color,
        en_passant: Option<EnPassant>,
        halfmove_clock: u32,
        ply: u32,
        pending: Option<Pending>,
    ) -> Result<GameState, CoreError> {
        GameState::from_setup(
            variant,
            Setup {
                en_passant,
                halfmove_clock,
                ply,
                pending,
                ..Setup::new(board, to_move)
            },
        )
    }

    /// Like [`GameState::from_board`], with everything else a position may carry: the pieces in
    /// hand, the checks given, the count of the counting rule.
    pub fn from_setup(variant: &Variant, setup: Setup) -> Result<GameState, CoreError> {
        let Setup {
            ref board,
            to_move,
            en_passant,
            pending,
            ..
        } = setup;
        let fail = |message: String| Err(CoreError::InvalidData(format!("position: {message}")));
        if (board.width(), board.height()) != (variant.width, variant.height) {
            return fail(format!(
                "the board is {}x{}, the variant {}x{}",
                board.width(),
                board.height(),
                variant.width,
                variant.height
            ));
        }
        let tile_count = variant.tile_kinds().len();
        if board.tiles().iter().any(|&tile| usize::from(tile) >= tile_count) {
            return fail("a tile is not one of the variant's tile kinds".to_string());
        }
        for (_, piece) in board.pieces() {
            if piece
                .members()
                .chain(piece.real_members())
                .any(|kind| usize::from(kind.0) >= variant.kinds().len())
            {
                return fail("a piece is not one of the variant's piece kinds".to_string());
            }
            if piece.is_down() && !variant.facedown {
                return fail("a piece lies face down, which this variant does not have".to_string());
            }
            let kinds: Vec<KindId> = piece.members().collect();
            if !piece.cargo.is_empty()
                && variant
                    .stack(piece.color, &kinds)
                    .is_none_or(|stack| stack.kind != piece.kind)
            {
                return fail(format!(
                    "a {} has pieces on board that it cannot carry",
                    variant.kind(piece.kind).id
                ));
            }
        }
        // With more than two players a player without a royal piece is out of the game.
        let players = variant.players();
        let required: &[Color] = if players.len() > 2 { &players[..0] } else { players };
        for &color in required {
            if !board
                .pieces()
                .any(|(_, piece)| piece.color == color && variant.holds_vital(piece))
            {
                return fail(format!("{color} has no royal piece"));
            }
        }
        if !variant.plays(to_move)
            || !board
                .pieces()
                .any(|(_, piece)| piece.color == to_move && variant.holds_vital(piece))
        {
            return fail(format!("{to_move} is not in the game"));
        }
        if board.pieces().any(|(_, piece)| !variant.plays(piece.color)) {
            return fail("a piece belongs to a colour that does not play".to_string());
        }
        if let Some(ep) = en_passant
            && (!board.contains(ep.target) || !board.contains(ep.victim))
        {
            return fail("the en passant squares are off the board".to_string());
        }
        if let Some(pending) = pending
            && !pending.any_piece
            && !board.get(pending.square).is_some_and(|piece| piece.color == to_move)
        {
            return fail(format!(
                "the turn in progress names {}, where {to_move} has no piece",
                pending.square
            ));
        }
        for hand in &setup.hands {
            if hand.iter().all(|&count| count == 0) {
                continue;
            }
            if variant.drops.is_none() {
                return fail("this variant has no drops, so nobody has pieces in hand".to_string());
            }
            if hand.len() > variant.kinds().len() {
                return fail("a hand names more piece kinds than the variant has".to_string());
            }
            if hand
                .iter()
                .zip(variant.kinds())
                .any(|(&count, kind)| count > 0 && kind.royal)
            {
                return fail("a royal piece cannot be in hand".to_string());
            }
        }
        Ok(GameState::start(variant, setup))
    }

    /// A game that starts from an arbitrary position. The caller is responsible for the position
    /// being sane (both sides have a royal piece, hands only under `[drops]`).
    pub(crate) fn start(variant: &Variant, setup: Setup) -> GameState {
        let mut hands = setup.hands;
        for hand in &mut hands {
            hand.resize(
                if variant.drops.is_some() {
                    variant.kinds().len()
                } else {
                    0
                },
                0,
            );
        }
        let mut board = setup.board;
        // Where the portals are follows from the ply alone.
        board.set_portal_stop(variant.portal_stop(setup.ply));
        let mut state = GameState {
            board,
            to_move: setup.to_move,
            ply: setup.ply,
            outcome: None,
            history: Vec::new(),
            en_passant: setup.en_passant,
            far_en_passant: None,
            halfmove_clock: setup.halfmove_clock,
            pending: None,
            checks: setup.checks,
            hands,
            struck: setup.struck,
            count: setup.count,
            points: setup.points,
            positions: Vec::new(),
            trail: Vec::new(),
            arranging: false,
            lined: [None, None],
            faced: false,
            passed: setup.passed && variant.pass,
            buried: Vec::new(),
            satchels: [Vec::new(), Vec::new()],
            players: u8::try_from(variant.players().len()).unwrap_or(2),
        };
        if variant.has_copiers() {
            state.update_borrowed(variant, None);
        }
        if state.count.is_none() {
            state.update_count(variant, state.to_move.opposite());
        }
        state.record_position(variant, None);
        state.faced = state.royals_face(variant, &state.board);
        state.outcome = state.outcome_without_moves(variant);
        if setup.pending.is_some() && state.outcome.is_none() {
            state.pending = setup.pending;
        }
        state
    }

    /// Moves the side to move may play. Empty once the game is over.
    ///
    /// They are generated on the board that side believes in (see [`crate::ambush`]), so the list
    /// never depends on enemy pieces concealed from it. Ambush actions come last.
    ///
    /// In the middle of a turn only the piece that may go on moves, and the stop action comes last.
    pub fn legal_moves(&self, variant: &Variant) -> Vec<Move> {
        self.moves_with(variant, true)
    }

    /// [`GameState::legal_moves`], and among them moves that leave the royal piece of the side to
    /// move attacked where that is not allowed: [`GameState::apply`] refuses those. Looking at
    /// every move for that is most of the cost of the list, so who tries the moves one by one and
    /// seldom needs them all (a search) asks for this one. Where the list depends on which moves
    /// are legal (`forced_capture`, `max_capture`) it is the list of legal moves.
    pub fn moves_to_try(&self, variant: &Variant) -> Vec<Move> {
        self.moves_with(variant, variant.forced_capture || variant.max_capture)
    }

    /// The moves of the side to move; `checked`: only those [`GameState::is_legal`].
    fn moves_with(&self, variant: &Variant, checked: bool) -> Vec<Move> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        if self.arranging {
            return self.arrangements(variant);
        }
        if self.moves_duck() {
            return self
                .duck_squares(variant)
                .map(|square| Move::action(square, DUCK_ACTION))
                .collect();
        }
        let believed = ambush::believed_board(variant, &self.board, self.to_move);
        let unseen = self.unseen(variant, &believed);
        let mut candidates = self.turn_candidates(variant, &believed, unseen.as_ref(), self.pending);
        // The side to move seems to be mated, by an attack something hidden stands in the way of.
        let mut freed = false;
        if checked {
            let legal = |candidate: &Candidate| self.is_legal(variant, candidate);
            freed = variant.ambush.is_some()
                && !candidates.iter().any(legal)
                && self.only_seems_lost(variant, &believed, &candidates);
            if !freed {
                candidates.retain(legal);
            }
        }
        let forced = self.keep_captures(variant, &believed, &mut candidates);
        if variant.max_capture && forced {
            self.keep_longest_chains(variant, &mut candidates);
        }
        let mut moves = Vec::with_capacity(candidates.len().max(movegen::USUAL_MOVES));
        // Under rifle a capture never promotes, and under `[promotions]` with on_entry a capture in
        // the zone does: only the captures the mover can see count.
        let fog = ((variant.rifle || variant.promotes_on_entry) && variant.fog)
            .then(|| Unseen::new(variant, &believed, self.en_passant, self.to_move));
        for candidate in &candidates {
            let captures =
                (variant.rifle || variant.promotes_on_entry) && takes_in_sight(&believed, fog.as_ref(), candidate);
            if self.jumps_on(variant, candidate) {
                moves.push(Move::new(candidate.from, candidate.to));
            } else {
                movegen::expand(variant, candidate, captures, &mut moves);
            }
        }
        if !forced && self.pending.is_none_or(|pending| pending.any_piece) {
            self.visit_drops(variant, &believed, freed, &mut |kind, square| {
                moves.push(Move::drop(square, &variant.kind(kind).id));
                false
            });
            self.item_uses(variant, &believed, &mut moves);
        }
        match self.pending {
            Some(pending) if pending.may_stop => moves.push(Move::action(pending.square, STOP_ACTION)),
            Some(_) => {}
            None if forced => {}
            None if freed || !checked || self.may_wait(variant, &believed) => {
                moves.extend(self.ambush_actions(variant))
            }
            None => {}
        }
        moves.extend(
            self.covered_squares(variant)
                .map(|square| Move::action(square, FLIP_ACTION)),
        );
        moves.extend(self.pass_action(variant));
        moves.extend(self.lift_actions(variant));
        moves
    }

    /// Calls `visit` with every piece in the hand of the side to move and every square it may
    /// drop it on, until `visit` returns true; returns whether it did. `believed` is the board
    /// that side believes in: under fog a piece is only dropped in sight, so the list says nothing
    /// about the rest. `freed`: no rule of check holds it back (see [`GameState::only_seems_lost`]).
    fn visit_drops(
        &self,
        variant: &Variant,
        believed: &Board,
        freed: bool,
        visit: &mut dyn FnMut(KindId, Square) -> bool,
    ) -> bool {
        let Some(hand) = self.hands.get(self.to_move.index()) else {
            return false;
        };
        if variant.drops.is_none() || hand.iter().all(|&count| count == 0) {
            return false;
        }
        let visible = variant
            .fog
            .then(|| crate::view::visible_with(variant, believed, self.en_passant, self.to_move));
        // Whatever is dropped on a square shuts the same lines: one answer per square will do,
        // unless pieces protect or stop each other from a distance.
        let mut safe: Vec<Option<bool>> = vec![None; self.board.area()];
        let always_safe = freed || self.drops_are_safe(variant, believed);
        for (index, &count) in (0u16..).zip(hand) {
            if count == 0 {
                continue;
            }
            let kind = KindId(index);
            for square in believed.squares() {
                if self
                    .drop_barred(variant, believed, visible.as_deref(), kind, square)
                    .is_some()
                {
                    continue;
                }
                let at = believed.index(square);
                let fine = always_safe
                    || match safe[at] {
                        Some(known) if !variant.has_auras() => known,
                        _ => *safe[at].insert(self.drop_is_safe(variant, believed, kind, square)),
                    };
                if fine && !self.drop_mates_unfairly(variant, kind, square) && visit(kind, square) {
                    return true;
                }
            }
        }
        false
    }

    /// Why the side to move may not drop a piece of `kind` on `square` as far as it knows, the
    /// rules of check aside; `None` when it may. `visible` is what it sees under fog.
    fn drop_barred(
        &self,
        variant: &Variant,
        believed: &Board,
        visible: Option<&[bool]>,
        kind: KindId,
        square: Square,
    ) -> Option<&'static str> {
        let rules = variant.drops.as_ref()?;
        let color = self.to_move;
        let index = usize::from(kind.0);
        let has = |flags: &[bool]| flags.get(index).copied().unwrap_or(false);
        if variant.is_hole(square) {
            return Some("there is no such square");
        }
        if variant.table_at(square) != variant.table(color) {
            return Some("that is the other board: you drop pieces on your own");
        }
        if visible.is_some_and(|visible| !visible[believed.index(square)]) {
            return Some("you cannot see that square: pieces are dropped in sight");
        }
        if believed.get(square).is_some() {
            return Some("that square is taken: pieces are dropped on empty squares");
        }
        let tile = variant.tile_kind(believed.tile(square));
        if !movegen::tile_allows(&variant.kind(kind).enter, believed, square) {
            return Some("that piece cannot stand on that square");
        }
        if variant.is_portal_end(square)
            || tile.is_deadly()
            || tile.switch
            || tile.transforms_to.is_some()
            || tile.trodden_to.is_some()
        {
            return Some("pieces are not dropped on portals and on squares that do something");
        }
        if variant
            .goal()
            .is_some_and(|goal| goal.kinds[index] && variant.in_zone(goal.zone, color, square))
        {
            return Some("a piece is not dropped into its goal");
        }
        if has(&rules.not_first_rank) && variant.own(color, square).1 == 0 {
            return Some("that piece is not dropped on the first rank");
        }
        if variant.dead_drop(color, kind, square) {
            return Some("that piece could never move again from there");
        }
        if has(&rules.one_per_file)
            && believed
                .pieces()
                .any(|(at, piece)| piece.color == color && piece.kind == kind && at.file == square.file)
        {
            return Some("you already have such a piece on that file");
        }
        None
    }

    /// True when no drop of the side to move can leave its royal piece attacked on `board`: it is not
    /// now, and a piece put on the board opens no line.
    fn drops_are_safe(&self, variant: &Variant, board: &Board) -> bool {
        variant.win != WinCondition::Checkmate
            || !(variant.has_screens()
                || variant.has_copiers()
                || variant.map_may_change()
                || royal_attacked(variant, board, self.to_move))
    }

    /// Under `checkmate`: dropping `kind` on `square` of `board` leaves no royal piece of the side to
    /// move attacked, after the map has changed.
    fn drop_is_safe(&self, variant: &Variant, board: &Board, kind: KindId, square: Square) -> bool {
        if variant.win != WinCondition::Checkmate {
            return true;
        }
        let mut next = board.clone();
        next.set(square, Some(self.dropped(variant, kind, square)));
        terrain::advance(variant, &mut next, self.ply.saturating_add(1), self.to_move);
        !royal_attacked(variant, &next, self.to_move)
    }

    /// True when `kind` may not give checkmate by being dropped and would on `square`.
    fn drop_mates_unfairly(&self, variant: &Variant, kind: KindId, square: Square) -> bool {
        let barred = variant
            .drops
            .as_ref()
            .and_then(|rules| rules.no_mate.get(usize::from(kind.0)))
            .copied()
            .unwrap_or(false);
        if !barred {
            return false;
        }
        let mut board = self.board.clone();
        board.set(square, Some(self.dropped(variant, kind, square)));
        let enemy = self.to_move.opposite();
        if !royal_attacked(variant, &board, enemy) {
            return false;
        }
        let mut next = self.clone();
        next.board = board;
        if let Some(count) = next.hands[self.to_move.index()].get_mut(usize::from(kind.0)) {
            *count = count.saturating_sub(1);
        }
        next.pending = None;
        next.en_passant = None;
        next.ply = self.ply.saturating_add(1);
        terrain::advance(variant, &mut next.board, next.ply, self.to_move);
        next.to_move = enemy;
        next.in_check(variant) && !next.has_legal_move(variant)
    }

    /// The piece that stands on `square` once the side to move has dropped `kind` there. It counts
    /// as moved, unless its side starts with such a piece there and the kind has a first-move
    /// rule: a pawn dropped on the second rank may advance two squares, a rook dropped in its
    /// corner does not castle.
    fn dropped(&self, variant: &Variant, kind: KindId, square: Square) -> Piece {
        let mut piece = Piece::new(self.to_move, kind);
        piece.moved = !(variant.kind(kind).has_first_move_rule && variant.starts_on(self.to_move, kind, square));
        piece
    }

    /// True when the side to move may drop a piece somewhere.
    fn has_drop(&self, variant: &Variant) -> bool {
        if variant.drops.is_none() {
            return false;
        }
        let believed = ambush::believed_board(variant, &self.board, self.to_move);
        self.visit_drops(variant, &believed, false, &mut |_, _| true)
    }

    /// `victim`, taken by `taker`, goes to its hand (to that of its partner, in teams): as what it was
    /// before it promoted, unless it is royal or comes back by itself.
    fn put_in_hand(&mut self, variant: &Variant, taker: Color, victim: Piece) {
        let kind = victim.origin.unwrap_or(victim.kind);
        let info = variant.kind(kind);
        if info.royal || info.comes_back() || variant.kind(victim.kind).royal {
            return;
        }
        if let Some(count) = self
            .hands
            .get_mut(variant.partner(taker).unwrap_or(taker).index())
            .and_then(|hand| hand.get_mut(usize::from(kind.0)))
        {
            *count = count.saturating_add(1);
        }
    }

    /// What the side to move may move on `believed`, before the check rules: the piece of the
    /// turn in progress `pending` (only its jumps in a chain of captures), or all its pieces.
    fn turn_candidates(
        &self,
        variant: &Variant,
        believed: &Board,
        unseen: Option<&Unseen>,
        pending: Option<Pending>,
    ) -> Vec<Candidate> {
        let mut candidates = match pending {
            Some(pending) if !pending.any_piece => {
                let mut candidates =
                    movegen::candidates_from(variant, believed, self.en_passant, unseen, pending.square);
                if pending.chain {
                    candidates.retain(|candidate| self.chains(variant, candidate));
                }
                if let Some(start) = pending.again {
                    candidates.retain(|candidate| is_second_step(variant, start, candidate));
                }
                candidates
            }
            _ => movegen::candidates_for(variant, believed, self.en_passant, unseen, self.to_move),
        };
        if let Some(pending) = pending.filter(|pending| pending.deploy) {
            candidates.retain(|candidate| corps::may_deploy(believed, &pending, candidate));
        }
        if variant.benedict {
            let fog = self.fog_of_mover(variant, believed);
            candidates.retain(|candidate| !takes_in_sight(believed, fog.as_ref(), candidate));
        }
        if pending.is_some_and(|pending| pending.spares_royals) {
            let fog = self.fog_of_mover(variant, believed);
            candidates.retain(|candidate| !takes_royal_in_sight(variant, believed, fog.as_ref(), candidate));
        }
        candidates
    }

    /// True when an item made the turn longer and `candidate` takes a royal piece the mover sees:
    /// such a turn takes none.
    pub(crate) fn turn_spares(&self, variant: &Variant, believed: &Board, candidate: &Candidate) -> bool {
        self.pending.is_some_and(|pending| pending.spares_royals)
            && takes_royal_in_sight(
                variant,
                believed,
                self.fog_of_mover(variant, believed).as_ref(),
                candidate,
            )
    }

    /// Under fog, what the side to move cannot see on `believed`, to tell the captures it knows of
    /// from the others (see [`takes_in_sight`]).
    fn fog_of_mover<'a>(&self, variant: &'a Variant, believed: &'a Board) -> Option<Unseen<'a>> {
        variant
            .fog
            .then(|| Unseen::new(variant, believed, self.en_passant, self.to_move))
    }

    /// True when `candidate` may go on with the chain of captures in progress: a jump, and under
    /// `max_capture` one that does not cross a square where the chain took a piece.
    fn chains(&self, variant: &Variant, candidate: &Candidate) -> bool {
        matches!(candidate.how, How::Jump { .. }) && !crosses_any(variant, candidate, &self.struck)
    }

    /// Under `max_capture`: keeps the jumps that start a chain taking the most pieces.
    fn keep_longest_chains(&self, variant: &Variant, candidates: &mut Vec<Candidate>) {
        let lengths: Vec<usize> = candidates
            .iter()
            .map(|candidate| chain_length(variant, &self.board, candidate, &self.struck))
            .collect();
        let longest = lengths.iter().copied().max().unwrap_or(0);
        let mut lengths = lengths.into_iter();
        candidates.retain(|_| lengths.next() == Some(longest));
    }

    /// Under `max_capture`: the piece of `candidate` jumps and has another jump where it lands. It
    /// goes on, so it does not promote on the way.
    fn jumps_on(&self, variant: &Variant, candidate: &Candidate) -> bool {
        // A piece turned up by its jump does not go on.
        variant.max_capture
            && !candidate.piece.is_down()
            && matches!(candidate.how, How::Jump { .. })
            && chain_length(variant, &self.board, candidate, &self.struck)
                > pieces_jumped(variant, &self.board, candidate)
    }

    /// Under `forced_capture`, keeps only the `candidates` that take a piece when one of them
    /// does, and returns true then. Only pieces the side to move knows of count: an enemy piece
    /// on `believed` in a square it cannot see (where a teleport may land) does not, so the list
    /// says nothing about the fog.
    fn keep_captures(&self, variant: &Variant, believed: &Board, candidates: &mut Vec<Candidate>) -> bool {
        if !variant.forced_capture {
            return false;
        }
        let fog = variant
            .fog
            .then(|| Unseen::new(variant, believed, self.en_passant, self.to_move));
        let takes: Vec<bool> = candidates
            .iter()
            .map(|candidate| takes_in_sight(believed, fog.as_ref(), candidate))
            .collect();
        if !takes.contains(&true) {
            return false;
        }
        let mut keep = takes.into_iter();
        candidates.retain(|_| keep.next().unwrap_or(false));
        true
    }

    /// Under `forced_capture`, true when the side to move has a legal move that takes a piece it
    /// knows of (see [`GameState::keep_captures`]).
    pub(crate) fn capture_forced(&self, variant: &Variant, believed: &Board, unseen: Option<&Unseen>) -> bool {
        if !variant.forced_capture {
            return false;
        }
        let fog = variant
            .fog
            .then(|| Unseen::new(variant, believed, self.en_passant, self.to_move));
        self.turn_candidates(variant, believed, unseen, self.pending)
            .iter()
            .any(|candidate| takes_in_sight(believed, fog.as_ref(), candidate) && self.is_legal(variant, candidate))
    }

    /// Under fog, the squares the side to move cannot see on `believed`: its teleports may go
    /// there whatever stands there, castling as in Chess960 does not cross them, and enemy pieces there freeze or shield nothing as far as its
    /// move list goes. `None` when nothing needs it. Worked out only if a move asks.
    pub(crate) fn unseen<'a>(&self, variant: &'a Variant, believed: &'a Board) -> Option<Unseen<'a>> {
        self.unseen_by(variant, believed, self.to_move)
    }

    /// Like [`GameState::unseen`], for `color`.
    pub(crate) fn unseen_by<'a>(&self, variant: &'a Variant, believed: &'a Board, color: Color) -> Option<Unseen<'a>> {
        let asks = variant.has_teleporters() || variant.has_auras() || variant.has_flak() || variant.fischer_castling;
        if !variant.fog || !asks {
            return None;
        }
        Some(Unseen::new(
            variant,
            believed,
            self.en_passant.filter(|_| color == self.to_move),
            color,
        ))
    }

    /// Under `[[lineups]]`: the ways the side to move may set its pieces out.
    fn arrangements(&self, variant: &Variant) -> Vec<Move> {
        let royal = self
            .board
            .pieces()
            .find(|(_, piece)| piece.color == self.to_move && variant.holds_royal(*piece));
        let Some((square, _)) = royal else {
            return Vec::new();
        };
        variant
            .lineups()
            .iter()
            .map(|lineup| Move {
                promotion: Some(lineup.id.clone()),
                ..Move::action(square, ARRANGE_ACTION)
            })
            .collect()
    }

    /// Sets the pieces of the side to move out as `mv` says. That is no move of the game: it is not
    /// in the history and no ply passes. After White, the game starts from the position reached.
    fn arrange(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        let mover = self.to_move;
        let lineup = self
            .arrangements(variant)
            .iter()
            .position(|choice| choice == mv)
            .and_then(|index| variant.lineups().get(index))
            .ok_or_else(|| {
                let choices: Vec<String> = self.arrangements(variant).iter().map(Move::to_string).collect();
                CoreError::IllegalMove(format!(
                    "{mv}: {mover} first chooses how its pieces stand: {}",
                    choices.join(", ")
                ))
            })?;
        let index = variant
            .lineups()
            .iter()
            .position(|choice| choice.id == lineup.id)
            .and_then(|index| u8::try_from(index).ok());
        let mut board = self.board.clone();
        for &(square, kind) in lineup.places(mover) {
            board.set(square, Some(Piece::new(mover, kind)));
        }
        let royal = board.get(mv.from).map_or(KindId(0), |piece| piece.kind);
        let mut lined = self.lined;
        lined[usize::from(mover != Color::Black)] = index;
        if mover == Color::Black {
            self.board = board;
            self.to_move = Color::White;
        } else {
            *self = GameState::start(variant, Setup::new(board, Color::White));
        }
        self.lined = lined;
        Ok(MoveEvent::new(mv.clone(), mover, royal))
    }

    /// The pass of the side to move, where the variant has one and the side is not in check.
    fn pass_action(&self, variant: &Variant) -> Option<Move> {
        if !self.may_pass(variant) {
            return None;
        }
        let (square, _) = self
            .board
            .pieces()
            .find(|(_, piece)| piece.color == self.to_move && variant.holds_royal(*piece))?;
        Some(Move::action(square, PASS_ACTION))
    }

    /// Whether the side to move may pass its turn: never in the middle of one, nor while the map
    /// or an attack leaves its royal piece in check.
    fn may_pass(&self, variant: &Variant) -> bool {
        if !variant.pass || self.pending.is_some() {
            return false;
        }
        // With the royal pieces facing each other, passing accepts the draw, in check or not.
        if variant.win != WinCondition::Checkmate || self.faced {
            return true;
        }
        let believed = ambush::believed_board(variant, &self.board, self.to_move);
        self.may_wait(variant, &believed) && !royal_attacked(variant, &believed, self.to_move)
    }

    /// Under `pass`: the player before the side to move gave its turn away, so that passing now ends
    /// the game.
    pub fn after_pass(&self) -> bool {
        self.passed
    }

    /// Under `bikjang`: the royal pieces faced each other when the turn began.
    pub fn faces(&self) -> bool {
        self.faced
    }

    /// Under `bikjang`: whether the two royal pieces stand on one file with nothing in between.
    fn royals_face(&self, variant: &Variant, board: &Board) -> bool {
        if !variant.bikjang {
            return false;
        }
        let royal = |color: Color| {
            board
                .pieces()
                .find(|(_, piece)| piece.color == color && variant.holds_royal(*piece))
                .map(|(square, _)| square)
        };
        let (Some(white), Some(black)) = (royal(Color::White), royal(Color::Black)) else {
            return false;
        };
        let (low, high) = (white.rank.min(black.rank), white.rank.max(black.rank));
        white.file == black.file && (low + 1..high).all(|rank| board.get(Square::new(white.file, rank)).is_none())
    }

    /// One ambush action per piece of the side to move that may hide now.
    fn ambush_actions(&self, variant: &Variant) -> Vec<Move> {
        let Some(rules) = variant.ambush else {
            return Vec::new();
        };
        let mine = || self.board.pieces().filter(|(_, piece)| piece.color == self.to_move);
        if mine().filter(|(_, piece)| piece.hidden).count() >= usize::from(rules.max_hidden) {
            return Vec::new();
        }
        mine()
            .filter(|(_, piece)| !piece.hidden && !variant.holds_royal(*piece))
            .map(|(square, _)| Move::action(square, AMBUSH_ACTION))
            .collect()
    }

    /// True when the side to move has a royal piece under attack, as far as it can see: a piece in
    /// ambush attacks without a warning, and one that stands in the way of an attack does not show.
    /// Always false under `capture_royal`, which has no notion of check.
    pub fn in_check(&self, variant: &Variant) -> bool {
        self.check_seen_by(variant, self.to_move)
    }

    /// [`GameState::in_check`] on the board `viewer` believes in.
    pub fn check_seen_by(&self, variant: &Variant, viewer: Color) -> bool {
        variant.win == WinCondition::Checkmate
            && royal_attacked(
                variant,
                &ambush::believed_board(variant, &self.board, viewer),
                self.to_move,
            )
    }

    /// Whether the side to move may leave its pieces where they are, as when it hides one: under
    /// `checkmate` not while its royal piece is attacked on `believed`, the board it believes in.
    fn may_wait(&self, variant: &Variant, believed: &Board) -> bool {
        if variant.win != WinCondition::Checkmate {
            return true;
        }
        let mut next = believed.clone();
        terrain::advance(variant, &mut next, self.ply.saturating_add(1), self.to_move);
        !royal_attacked(variant, &next, self.to_move)
    }

    /// Under `checkmate` with `[ambush]`: whether the side to move, which none of its moves
    /// (`candidates`) and nothing else saves on the board it believes in, is safe after one of them in
    /// truth. A piece in ambush then stands in the way of what seems to attack its king. The game is
    /// not over, and the rules of check hold none of its moves back this once: which one is safe is
    /// for the player to guess.
    fn only_seems_lost(&self, variant: &Variant, believed: &Board, candidates: &[Candidate]) -> bool {
        if variant.win != WinCondition::Checkmate || variant.ambush.is_none() || self.pending.is_some() {
            return false;
        }
        let me = self.to_move;
        // Nothing is hidden from this player, or something else than a move of a piece saves it.
        if *believed == self.board
            || (self.may_wait(variant, believed) && !self.ambush_actions(variant).is_empty())
            || self.has_drop(variant)
        {
            return false;
        }
        let safe = |mut next: Board| {
            terrain::advance(variant, &mut next, self.ply.saturating_add(1), me);
            !royal_attacked(variant, &next, me)
        };
        let moved = |candidate: &Candidate| {
            let mut next = self.board.clone();
            match ambush::collision(variant, &self.board, believed, candidate) {
                Reality::AsPlanned => {
                    movegen::execute(variant, &mut next, candidate, None);
                }
                Reality::Diverted(actual) => {
                    movegen::execute(variant, &mut next, &actual, None);
                }
                Reality::Blocked(Blocked { landed, .. }) => {
                    if landed != candidate.from {
                        next.set(candidate.from, None);
                        next.set(landed, Some(candidate.piece));
                    }
                }
            }
            next
        };
        if candidates.iter().any(|candidate| safe(moved(candidate))) {
            return true;
        }
        // Hiding a piece changes nothing on the board; a piece dropped may close a line.
        (!self.ambush_actions(variant).is_empty() && safe(self.board.clone()))
            || self.visit_drops(variant, believed, true, &mut |kind, square| {
                self.board.get(square).is_none() && self.drop_is_safe(variant, &self.board, kind, square)
            })
    }

    /// [`GameState::only_seems_lost`], worked out from the position alone.
    fn is_freed(&self, variant: &Variant) -> bool {
        if variant.win != WinCondition::Checkmate || variant.ambush.is_none() {
            return false;
        }
        let believed = ambush::believed_board(variant, &self.board, self.to_move);
        let unseen = self.unseen(variant, &believed);
        let candidates = self.turn_candidates(variant, &believed, unseen.as_ref(), self.pending);
        !candidates.iter().any(|candidate| self.is_legal(variant, candidate))
            && self.only_seems_lost(variant, &believed, &candidates)
    }

    /// Plays `mv` for the side to move. The state is unchanged when an error is returned.
    pub fn apply(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        if self.outcome.is_some() {
            return Err(CoreError::GameOver);
        }
        if self.arranging {
            return self.arrange(variant, mv);
        }
        if self.moves_duck() || mv.action.as_deref() == Some(DUCK_ACTION) {
            return self.apply_duck(variant, mv);
        }
        if mv.is_drop() {
            return self.apply_drop(variant, mv);
        }
        if mv.is_use() {
            return self.apply_use(variant, mv);
        }
        // The only action on pieces of the other side.
        if mv.action.as_deref() == Some(LIFT_ACTION) {
            return self.apply_lift(variant, mv);
        }
        // Nobody knows whose the piece is.
        if mv.action.as_deref() == Some(FLIP_ACTION) {
            return self.apply_flip(variant, mv);
        }
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        let piece = match self.board.get(mv.from) {
            Some(piece) if piece.color == self.to_move => piece,
            Some(_) => return Err(illegal(&format!("the piece on {} is not yours", mv.from))),
            None => return Err(illegal(&format!("there is no piece on {}", mv.from))),
        };
        if let Some(pending) = self.pending
            && !pending.any_piece
            && mv.from != pending.square
        {
            return Err(illegal(&format!(
                "the turn is not over: only the piece on {0} may go on, or stop with {0}{0}*{STOP_ACTION}",
                pending.square
            )));
        }
        if let Some(action) = &mv.action
            && !(mv.is_fire() && variant.has_combined_arms())
        {
            return self.apply_action(variant, mv, piece, action);
        }
        // A piece of another game goes its own way beside the units (roadmap 40), but shoots as they do.
        if variant.has_combined_arms() && (mv.is_fire() || variant.moves_as_a_unit(piece.kind)) {
            return self.apply_unit_move(variant, mv);
        }
        if mv.unit.is_some() {
            return Err(illegal("no piece carries others in this variant"));
        }
        // The move is chosen on the board the mover believes in and checked against the truth.
        let (candidate, reality, plain, expects) = {
            let believed = ambush::believed_board(variant, &self.board, self.to_move);
            let unseen = self.unseen(variant, &believed);
            let candidate = movegen::candidates_from(variant, &believed, self.en_passant, unseen.as_ref(), mv.from)
                .into_iter()
                .find(|candidate| candidate.to == mv.to && !candidate.fires())
                .ok_or_else(|| illegal("the piece cannot move there"))?;
            if self.pending.is_some_and(|pending| pending.chain) && !self.chains(variant, &candidate) {
                return Err(illegal(
                    "the piece is in a chain of captures: it must jump over another piece and take it",
                ));
            }
            if let Some(start) = self.pending.and_then(|pending| pending.again)
                && !is_second_step(variant, start, &candidate)
            {
                return Err(illegal("the piece has one more step to take, or stops"));
            }
            if variant.benedict && takes_in_sight(&believed, self.fog_of_mover(variant, &believed).as_ref(), &candidate)
            {
                return Err(illegal("nothing is captured in this variant"));
            }
            if self.turn_spares(variant, &believed, &candidate) {
                return Err(illegal("no royal piece is taken in a turn an item made longer"));
            }
            if variant.forced_capture
                && !takes_in_sight(
                    &believed,
                    variant
                        .fog
                        .then(|| Unseen::new(variant, &believed, self.en_passant, self.to_move))
                        .as_ref(),
                    &candidate,
                )
                && self.capture_forced(variant, &believed, unseen.as_ref())
            {
                return Err(illegal(
                    "capturing is forced in this variant, and a capture is available",
                ));
            }
            if variant.max_capture && matches!(candidate.how, How::Jump { .. }) {
                let mut best = self.turn_candidates(variant, &believed, unseen.as_ref(), self.pending);
                best.retain(|candidate| self.is_legal(variant, candidate));
                self.keep_captures(variant, &believed, &mut best);
                self.keep_longest_chains(variant, &mut best);
                if !best.contains(&candidate) {
                    return Err(illegal(
                        "another capture takes more pieces, and the longest one must be played",
                    ));
                }
            }
            let mut reality = match &believed {
                Cow::Borrowed(_) => Reality::AsPlanned,
                Cow::Owned(believed) => ambush::collision(variant, &self.board, believed, &candidate),
            };
            // A teleport into the fog that finds a piece it may not take there (a royal piece, one
            // only royal pieces may take, or one warded against teleports) does not happen, and
            // shows that piece.
            if matches!(candidate.how, How::Teleport)
                && reality == Reality::AsPlanned
                && let Some(found) = self.board.get(candidate.landing)
                && found.color != piece.color
                && (variant.holds_royal(found)
                    || variant.kind(found.kind).warded
                    || variant.shelters(&self.board, candidate.landing, found)
                    || (variant.kind(found.kind).only_royal_captures && !variant.kind(piece.kind).royal))
            {
                reality = Reality::Blocked(Blocked {
                    landed: mv.from,
                    blocker: candidate.landing,
                });
            }
            // Nothing is captured under benedict: a move that would take a piece the mover did not
            // know of does not happen, and shows that piece.
            if variant.benedict {
                let actual = match reality {
                    Reality::Diverted(actual) => actual,
                    _ => candidate,
                };
                if !matches!(reality, Reality::Blocked(_)) && actual.takes(&self.board) {
                    reality = Reality::Blocked(Blocked {
                        landed: mv.from,
                        blocker: actual.taken_on(),
                    });
                }
            }
            // An enemy piece the mover could not see may freeze the piece, or shield the royal
            // piece it meant to take: the move does not happen, and shows that piece.
            if reality == Reality::AsPlanned
                && let Some(blocker) = self.aura_blocker(variant, &candidate)
            {
                reality = Reality::Blocked(Blocked {
                    landed: mv.from,
                    blocker,
                });
            }
            // Whether the mover expects to take something, where a promotion depends on it.
            let expects = (variant.rifle || variant.promotes_on_entry)
                && takes_in_sight(
                    &believed,
                    variant
                        .fog
                        .then(|| Unseen::new(variant, &believed, self.en_passant, self.to_move))
                        .as_ref(),
                    &candidate,
                );
            // Under rifle a capture does not promote (the piece stays home), and neither does a
            // piece that has to jump on (max_capture).
            let plain = (variant.rifle && expects) || self.jumps_on(variant, &candidate);
            (candidate, reality, plain, expects)
        };
        let kind = variant.kind(piece.kind);
        // The promotion is the one the mover was offered, for the square they expect to reach.
        let offered = if plain {
            Promotion::None
        } else {
            movegen::promotion(variant, piece, mv.from, candidate.landing, expects)
        };
        let wanted = match (&mv.promotion, offered) {
            (None, Promotion::Mandatory) => {
                return Err(illegal("a promotion piece is required (for example e7e8=queen)"));
            }
            (Some(_), Promotion::None) => return Err(illegal("that promotion is not available")),
            (None, _) => None,
            (Some(id), _) => Some(
                variant
                    .kind_by_id(id)
                    .filter(|target| kind.promotes_to.contains(target))
                    .ok_or_else(|| illegal("that promotion is not available"))?,
            ),
        };
        if !self.is_legal(variant, &candidate) && !self.is_freed(variant) {
            return Err(illegal(match candidate.how {
                _ if !self.trade_allows(variant, &candidate) => {
                    "that would trade the lions, which the rules of this variant do not allow"
                }
                How::Castle { .. } => "castling out of, through or into check is not allowed",
                _ if self.faced => "the two generals face each other: part them, or pass to accept the draw",
                _ => "your king would be left in check",
            }));
        }

        // With more than two players a move is secret when any other player could not see it.
        let concealed = |board: &Board, square: Square, piece: Piece| {
            variant
                .players()
                .iter()
                .filter(|&&viewer| viewer != piece.color)
                .any(|&viewer| ambush::is_concealed(variant, board, square, piece, viewer))
        };
        let secret_before = concealed(&self.board, mv.from, piece);
        let mut side_captures: Vec<(Square, Piece)> = Vec::new();
        let mut converted = false;
        // The piece taken but pushed away alive (`pushes`), with where it went.
        let mut spared: Option<Push> = None;
        let (captured, captured_on, mut promoted_to, landed, revealed, acted, jumped) = match reality {
            Reality::AsPlanned | Reality::Diverted(_) => {
                let actual = match reality {
                    Reality::Diverted(actual) => actual,
                    _ => candidate,
                };
                // A move that ends elsewhere than expected only promotes if it still may there.
                let promoted_to = wanted.filter(|_| {
                    actual.landing == candidate.landing
                        || movegen::promotion(variant, piece, mv.from, actual.landing, actual.takes(&self.board))
                            != Promotion::None
                });
                let captured = movegen::execute(variant, &mut self.board, &actual, promoted_to);
                let landed = movegen::final_square(variant, &actual, captured.is_some());
                // A piece that stays home after its capture does not promote.
                let promoted_to = promoted_to.filter(|_| captured.is_none() || landed != mv.from);
                let captured_on = captured.map(|_| actual.taken_on());
                // Withdrawing from a piece, closing it in, approaching it, coordinating against it or
                // leaping over it takes it too.
                side_captures = self.side_captures(variant, piece, mv.from, &actual, landed, captured);
                if captured.is_some() || !side_captures.is_empty() {
                    // Capturing gives the piece away.
                    self.set_hidden(landed, false);
                }
                // A piece that converts what it takes sets it down where it came from; one that
                // pushes it moves it one square on.
                if let (Some(victim), Some(on)) = (captured, captured_on) {
                    converted = self.convert(variant, piece, mv.from, landed, victim, on);
                    if !converted && let Some(push) = self.push_back(variant, piece, &actual, victim, on) {
                        spared = Some(push);
                    }
                }
                let in_passing = kind.en_passant
                    && kind
                        .en_passant_from
                        .is_none_or(|zone| variant.in_zone(zone, piece.color, mv.from));
                self.en_passant = double_step(in_passing, &actual, variant.orient(piece.color, 0, 1));
                // The rook of a castling and the piece one changes places with have moved as well.
                match actual.how {
                    How::Castle { partner_to, .. } => self.turn_up(variant, partner_to),
                    How::Swap => self.turn_up(variant, mv.from),
                    _ => None,
                };
                let jumped = captured.is_some() && matches!(actual.how, How::Jump { .. });
                // What is taken face down dies as what it really is; pushed away it stays as it lies.
                let captured = if spared.is_some() {
                    captured
                } else {
                    captured.map(Piece::fallen)
                };
                (captured, captured_on, promoted_to, landed, None, true, jumped)
            }
            Reality::Blocked(Blocked { landed, blocker }) => {
                if landed != mv.from {
                    let mut placed = piece;
                    placed.moved = true;
                    self.board.set(mv.from, None);
                    self.board.set(landed, Some(placed));
                }
                self.set_hidden(blocker, false);
                self.en_passant = None;
                (None, None, None, landed, Some(blocker), landed != mv.from, false)
            }
        };
        // The move was that of the cover; from here on the piece is what it really is.
        let mut turned_up = None;
        if acted
            && piece.is_down()
            && let Some((real, promoted)) = self.turn_up(variant, landed)
        {
            turned_up = Some(real);
            promoted_to = promoted;
            // Only a pawn is taken in passing.
            if !variant.kind(real).en_passant {
                self.en_passant = None;
            }
        }
        let mut transformed = if acted {
            self.transform(variant, piece, landed, captured, promoted_to)
        } else {
            None
        };
        // Treasures and switches act on the piece that ends its move on them.
        let mut pushed: Vec<Push> = spared.into_iter().collect();
        let mut trapped = false;
        if landed != mv.from {
            // The ground a piece leaves behind may give way, unless something else stands there now.
            if self.board.get(mv.from).is_none()
                && let Some(rest) = variant.tile_kind(self.board.tile(mv.from)).crumbles_to
            {
                self.board.set_tile(mv.from, rest);
            }
            trapped = self.springs_trap(variant, landed, piece.color);
            let (treasure, mut pushes) = self.tile_effects(variant, landed, piece.color);
            transformed = treasure.or(transformed);
            pushed.append(&mut pushes);
        }
        // Under andernach a piece that took a piece goes over to the side of its victim.
        if variant.andernach
            && let Some(victim) = captured
        {
            self.defect(variant, piece.color, landed, victim.color);
        }
        // A bomb goes off under the piece that lands on it, and under `atomic` every capture
        // blows up where the piece was taken.
        let bomb = variant.tile_kind(self.board.tile(landed)).explodes;
        let mut blasts: Vec<(Square, u8, bool)> = Vec::new();
        if landed != mv.from && bomb > 0 {
            blasts.push((landed, bomb, true));
        }
        if variant.atomic > 0
            && let Some(square) = captured_on
        {
            blasts.push((square, variant.atomic, false));
        }
        // A converted piece lives on, and so does a pushed one: they are no victims.
        let mut victims: Vec<(Square, Piece)> = captured
            .zip(captured_on)
            .filter(|_| !converted && spared.is_none())
            .map(|(victim, square)| (square, victim))
            .into_iter()
            .collect();
        victims.extend(side_captures.iter().copied());
        if variant.drops.is_some() {
            // In a hand everybody sees what it is.
            for (_, victim) in &victims {
                self.put_in_hand(variant, piece.color, *victim);
            }
        } else {
            for (_, victim) in &victims {
                self.bury(*victim, Some(piece.color));
            }
        }
        if variant.max_capture && jumped {
            self.struck.extend(victims.iter().map(|(square, _)| *square));
        }
        let perish = trapped || (kind.perishes && (captured.is_some() || !side_captures.is_empty()));
        let mut destroyed = if !victims.is_empty() || !blasts.is_empty() || perish {
            self.settle(variant, &victims, landed, &blasts, perish)
        } else {
            Vec::new()
        };
        // The pieces taken by withdrawing or pinching died at the hand of the mover.
        let mut taken_aside = side_captures;
        taken_aside.append(&mut destroyed);
        let destroyed = taken_aside;
        if variant.has_combined_arms() {
            let taken = captured.filter(|_| !converted && spared.is_none());
            for piece in taken.iter().chain(destroyed.iter().map(|(_, piece)| piece)) {
                self.score(variant, *piece);
            }
        }
        if self
            .en_passant
            .is_some_and(|ep| destroyed.iter().any(|(square, _)| *square == ep.victim))
        {
            self.en_passant = None;
        }
        // Under benedict the piece turns what it attacks from where it now stands.
        let turned = if variant.benedict && acted {
            self.turn_attacked(variant, piece.color, landed)
        } else {
            Vec::new()
        };
        if captured.is_some()
            || converted
            || !destroyed.is_empty()
            || !turned.is_empty()
            || !kind.promotes_to.is_empty()
        {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }
        let secret = secret_before
            || self
                .board
                .get(landed)
                .is_some_and(|placed| concealed(&self.board, landed, placed));
        // Running into a concealed piece ends the turn; otherwise the piece may have moves left.
        let next = if revealed.is_none() {
            let started_on = (landed == mv.to).then_some(mv.from);
            self.next_step(variant, piece, started_on, landed, captured.is_some(), jumped)
        } else {
            None
        };

        Ok(self.end_step(
            variant,
            MoveEvent {
                captured,
                captured_on,
                promoted_to,
                landed,
                revealed,
                secret,
                pushed,
                transformed,
                destroyed,
                turned,
                turned_up,
                ..MoveEvent::new(mv.clone(), piece.color, piece.kind)
            },
            next,
        ))
    }

    /// Drops a piece from the hand of the side to move on `mv.to` (roadmap 22). A piece concealed
    /// from that side may stand there: the drop then does not happen, the piece stays in hand,
    /// what stands there is shown and the turn is used up.
    fn apply_drop(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        if variant.drops.is_none() {
            return Err(illegal("this variant has no drops"));
        }
        if let Some(pending) = self.pending
            && !pending.any_piece
        {
            return Err(illegal(&format!(
                "the turn is not over: only the piece on {} may go on",
                pending.square
            )));
        }
        let Some(name) = mv.promotion.as_deref().filter(|_| mv.from == mv.to) else {
            return Err(illegal(
                "a drop names its square twice and the piece, like e4e4=knight*drop",
            ));
        };
        let square = mv.to;
        if !self.board.contains(square) {
            return Err(illegal("there is no such square"));
        }
        let color = self.to_move;
        let held = variant.kind_by_id(name).filter(|kind| {
            self.hands[color.index()]
                .get(usize::from(kind.0))
                .is_some_and(|&count| count > 0)
        });
        let Some(kind) = held else {
            return Err(illegal(&format!("you have no {name} in hand")));
        };
        let safe = {
            let believed = ambush::believed_board(variant, &self.board, color);
            let unseen = self.unseen(variant, &believed);
            if self.capture_forced(variant, &believed, unseen.as_ref()) {
                return Err(illegal(
                    "capturing is forced in this variant, and a capture is available",
                ));
            }
            let visible = variant
                .fog
                .then(|| crate::view::visible_with(variant, &believed, self.en_passant, color));
            if let Some(why) = self.drop_barred(variant, &believed, visible.as_deref(), kind, square) {
                return Err(illegal(why));
            }
            self.drop_is_safe(variant, &believed, kind, square)
        };
        if !safe && !self.is_freed(variant) {
            return Err(illegal("your king would be left in check"));
        }
        if self.drop_mates_unfairly(variant, kind, square) {
            return Err(illegal("that piece may not give checkmate by being dropped"));
        }
        let revealed = self.board.get(square).map(|_| square);
        let mut secret = false;
        if revealed.is_some() {
            self.set_hidden(square, false);
        } else {
            let piece = self.dropped(variant, kind, square);
            self.board.set(square, Some(piece));
            if let Some(count) = self.hands[color.index()].get_mut(usize::from(kind.0)) {
                *count -= 1;
            }
            secret = ambush::is_concealed(variant, &self.board, square, piece, color.opposite());
        }
        self.en_passant = None;
        self.halfmove_clock = 0;
        Ok(self.end_step(
            variant,
            MoveEvent {
                revealed,
                secret,
                ..MoveEvent::new(mv.clone(), color, kind)
            },
            None,
        ))
    }

    /// Under benedict: the enemy pieces that the piece of `mover` on `landed` attacks join its
    /// side. Returns them as they were, with their squares.
    fn turn_attacked(&mut self, variant: &Variant, mover: Color, landed: Square) -> Vec<(Square, Piece)> {
        if self.board.get(landed).is_none_or(|piece| piece.color != mover) {
            return Vec::new();
        }
        let mut turned: Vec<(Square, Piece)> = Vec::new();
        for candidate in movegen::candidates_from(variant, &self.board, None, None, landed) {
            let square = candidate.taken_on();
            if let Some(piece) = self.board.get(square)
                && piece.color != mover
                && candidate.how.captures()
                && !turned.iter().any(|(at, _)| *at == square)
            {
                turned.push((square, piece));
            }
        }
        for &(square, piece) in &turned {
            // Changing sides turns a piece up.
            let mut piece = piece.turned_up();
            piece.color = mover;
            piece.moved = true;
            piece.hidden = false;
            self.board.set(square, Some(piece));
        }
        turned
    }

    /// The enemy pieces `piece` takes besides the one it lands on, now that it has moved from `from`
    /// as `candidate` says and stands on `landed` (roadmap 20, 21): the piece right behind `from`
    /// when it `withdraws` straight away from it, the pieces it closes in along a file or rank
    /// against a piece of its side when it `pinches`, the piece right in front of `landed` when it
    /// `approaches` straight on, the pieces on the corners of its rectangle with a royal piece of
    /// its side when it `coordinates`, and the other pieces a long leap went over (`first` is the
    /// piece the move took where it jumped first). A chameleon (`copies = "victims"`) takes that way
    /// only the pieces that capture that way themselves, and on a long leap only pieces of the
    /// kind it jumped first. They are taken off the board and returned with their squares; pieces
    /// the mover may not take stay.
    fn side_captures(
        &mut self,
        variant: &Variant,
        piece: Piece,
        from: Square,
        candidate: &Candidate,
        landed: Square,
        first: Option<Piece>,
    ) -> Vec<(Square, Piece)> {
        let kind = variant.kind(piece.kind);
        let chameleon = kind.copies == Some(crate::piece::Copies::Victims);
        let leaps_over = matches!(candidate.how, How::Jump { .. });
        if landed == from
            || variant.benedict
            || !(kind.withdraws || kind.pinches || kind.approaches || kind.coordinates || chameleon || leaps_over)
        {
            return Vec::new();
        }
        // Each target, with the way it is taken: a chameleon only takes a piece that takes that way.
        type Way = fn(&crate::variant::PieceKind) -> bool;
        let mut targets: Vec<(Square, Option<Way>)> = Vec::new();
        let way = |own: bool, like: Way| -> Option<Option<Way>> {
            if own {
                Some(None)
            } else if chameleon {
                Some(Some(like))
            } else {
                None
            }
        };
        let on_board = |square: &Square| !variant.is_hole(*square);
        let line = movegen::line_of(variant, &self.board, candidate);
        if let Some(like) = way(kind.withdraws, |other| other.withdraws)
            && let Some(behind) = line.and_then(|line| line.behind(variant, from)).filter(on_board)
        {
            targets.push((behind, like));
        }
        if let Some(like) = way(kind.approaches, |other| other.approaches)
            && landed == candidate.to
            && let Some(ahead) = line.and_then(|line| line.beyond(variant, landed)).filter(on_board)
        {
            targets.push((ahead, like));
        }
        if let Some(like) = way(kind.pinches, |other| other.pinches) {
            // Along the files and ranks, or the three lines of a hexagonal rook.
            let lines: &[(i8, i8)] = if variant.geometry() == crate::players::Geometry::Hex {
                &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)]
            } else {
                &[(1, 0), (-1, 0), (0, 1), (0, -1)]
            };
            for &step in lines {
                let next = variant.stride(landed, step, false);
                let beyond = next.and_then(|(next, turned)| variant.stride(next, step, turned));
                if let (Some((next, _)), Some((beyond, _))) = (next, beyond)
                    && on_board(&next)
                    && beyond != landed
                    && self.board.get(beyond).is_some_and(|other| other.color == piece.color)
                {
                    targets.push((next, like));
                }
            }
        }
        if let Some(like) = way(kind.coordinates, |other| other.coordinates) {
            let royals: Vec<Square> = self
                .board
                .pieces()
                .filter(|(at, other)| other.color == piece.color && *at != landed && variant.holds_royal(*other))
                .map(|(at, _)| at)
                .collect();
            for royal in royals {
                for corner in [
                    Square {
                        file: landed.file,
                        rank: royal.rank,
                    },
                    Square {
                        file: royal.file,
                        rank: landed.rank,
                    },
                ] {
                    if corner != landed && corner != royal && !variant.is_hole(corner) {
                        targets.push((corner, like));
                    }
                }
            }
        }
        // A long leap takes every piece between the one it jumped first and where it landed.
        if let How::Jump { victim, .. } = candidate.how {
            let way = jump_path(variant, candidate);
            for next in way.into_iter().skip_while(|&square| square != victim).skip(1) {
                // A chameleon only leaps over the kind it took first.
                let same = chameleon
                    && first.is_some_and(|first| self.board.get(next).is_some_and(|other| other.kind == first.kind));
                if !chameleon || same {
                    targets.push((next, None));
                }
            }
        }
        let mut taken = Vec::new();
        for (square, like) in targets {
            let Some(victim) = self.board.get(square) else {
                continue;
            };
            if victim.color == piece.color
                || like.is_some_and(|like| !like(variant.kind(victim.kind)))
                || taken.iter().any(|(at, _)| *at == square)
                || self.protected(variant, piece, square)
            {
                continue;
            }
            self.board.set(square, None);
            taken.push((square, victim.fallen()));
        }
        taken
    }

    /// The enemy pieces the move `mv` of the side to move takes besides the one it lands on or
    /// jumps over: by withdrawing, approaching, pinching or coordinating. Meant for a search that
    /// looks for captures; the position does not change. Empty when the piece has no such move.
    pub fn side_victims(&self, variant: &Variant, mv: &Move) -> Vec<Piece> {
        let Some(piece) = self.board.get(mv.from).filter(|_| mv.action.is_none()) else {
            return Vec::new();
        };
        if !variant.kind(piece.kind).takes_aside() {
            return Vec::new();
        }
        let Some(candidate) = movegen::candidates_from(variant, &self.board, self.en_passant, None, mv.from)
            .into_iter()
            .find(|candidate| candidate.to == mv.to)
        else {
            return Vec::new();
        };
        let mut after = GameState::start_bare(self.board.clone(), self.to_move);
        let captured = movegen::execute(variant, &mut after.board, &candidate, None);
        let landed = movegen::final_square(variant, &candidate, captured.is_some());
        after
            .side_captures(variant, piece, mv.from, &candidate, landed, captured)
            .into_iter()
            .map(|(_, victim)| victim)
            .collect()
    }

    /// A state with nothing but a board: enough for the helpers that only look at the pieces.
    fn start_bare(board: Board, to_move: Color) -> GameState {
        GameState {
            board,
            to_move,
            ply: 0,
            outcome: None,
            history: Vec::new(),
            en_passant: None,
            far_en_passant: None,
            halfmove_clock: 0,
            pending: None,
            checks: [0, 0],
            hands: Hands::default(),
            struck: Vec::new(),
            count: None,
            points: [0, 0],
            positions: Vec::new(),
            trail: Vec::new(),
            arranging: false,
            lined: [None, None],
            faced: false,
            passed: false,
            buried: Vec::new(),
            satchels: [Vec::new(), Vec::new()],
            players: 2,
        }
    }

    /// The piece `mover` that `pushes` took `victim` on `on` with the straight move `candidate`: when the victim is not royal and the square one step further that way is free,
    /// on the board, fit for it, and neither a portal end nor a bomb, the victim stands there
    /// instead of dying (roadmap 21). Returns where it went.
    fn push_back(
        &mut self,
        variant: &Variant,
        mover: Piece,
        candidate: &Candidate,
        victim: Piece,
        on: Square,
    ) -> Option<Push> {
        let victim_kind = variant.kind(victim.kind);
        if !variant.kind(mover.kind).pushes || victim_kind.royal {
            return None;
        }
        let line = movegen::line_of(variant, &self.board, candidate)?;
        // Past a portal it goes on from the square the victim stood on.
        let beyond = line.beyond(variant, on).filter(|&square| !variant.is_hole(square))?;
        let fits = self.board.get(beyond).is_none()
            && movegen::tile_allows(&victim_kind.enter, &self.board, beyond)
            && !variant.is_portal_end(beyond)
            && !variant.tile_kind(self.board.tile(beyond)).is_deadly();
        if !fits {
            return None;
        }
        let mut moved = victim;
        moved.moved = true;
        // The capture showed it.
        moved.hidden = false;
        self.board.set(beyond, Some(moved));
        Some(Push {
            piece: victim,
            from: on,
            to: Some(beyond),
        })
    }

    /// Under andernach: the non-royal piece of `mover` on `landed`, which just took a piece of
    /// `side`, goes over to that side.
    fn defect(&mut self, variant: &Variant, mover: Color, landed: Square, side: Color) {
        if let Some(mut placed) = self.board.get(landed)
            && placed.color == mover
            && !variant.kind(placed.kind).royal
        {
            placed.color = side;
            placed.hidden = false;
            self.board.set(landed, Some(placed));
        }
    }

    /// True when the rules protect the enemy piece on `square` from `attacker` on the true board:
    /// a royal piece it spares or that is shielded, a piece only royal pieces may take, one on a
    /// sanctuary, or a non-royal one a piece of its side guards.
    fn protected(&self, variant: &Variant, attacker: Piece, square: Square) -> bool {
        let Some(target) = self.board.get(square) else {
            return false;
        };
        let (attacker_kind, target_kind) = (variant.kind(attacker.kind), variant.kind(target.kind));
        // A shield covers the royal pieces around it; a guard the others, itself aside.
        let covers = |range_of: fn(&crate::variant::PieceKind) -> u8, itself: bool| {
            self.board.pieces().any(|(at, other)| {
                let range = range_of(variant.kind(other.kind));
                other.color == target.color
                    && range > 0
                    && (itself || at != square)
                    && variant.apart(at, square) <= range
            })
        };
        if variant.holds_royal(target) {
            attacker_kind.spares_royal || covers(|kind| kind.shields, true)
        } else {
            (target_kind.only_royal_captures && !attacker_kind.royal)
                || variant.shelters(&self.board, square, target)
                || covers(|kind| kind.guards, false)
        }
    }

    /// A piece of `mover` that `converts` took `victim` on `on` and now stands on `landed`: the
    /// victim joins its side on `from`, the square it left, when it may (not royal, no death that
    /// does something, and `from` empty and fit for it). Returns whether it did.
    fn convert(
        &mut self,
        variant: &Variant,
        mover: Piece,
        from: Square,
        landed: Square,
        victim: Piece,
        on: Square,
    ) -> bool {
        // Changing sides turns a piece up.
        let victim = victim.turned_up();
        let victim_kind = variant.kind(victim.kind);
        let converts = variant.kind(mover.kind).converts
            && landed != from
            && on != from
            && !victim_kind.royal
            && !victim_kind.comes_back()
            && !victim_kind.kills_captor
            && victim_kind.explodes == 0
            && self.board.get(from).is_none()
            && movegen::tile_allows(&victim_kind.enter, &self.board, from)
            && variant.portal_exit(self.board.portal_stop(), from).is_none();
        if converts {
            let mut joined = Piece::new(mover.color, victim.kind);
            joined.moved = true;
            self.board.set(from, Some(joined));
        }
        converts
    }

    /// A piece of `mover` that is not royal and ended its move on a trap on `landed` sets it off: the
    /// trap is gone, and the piece is lost (`true`) unless it is `bomb_proof`.
    pub(crate) fn springs_trap(&mut self, variant: &Variant, landed: Square, mover: Color) -> bool {
        if !variant.tile_kind(self.board.tile(landed)).fatal {
            return false;
        }
        // A stack goes down as one, unless it carries a royal piece (roadmap 30).
        let Some(piece) = self
            .board
            .get(landed)
            .filter(|piece| piece.color == mover && !variant.holds_royal(*piece))
        else {
            return false;
        };
        self.board.set_tile(landed, variant.bare(self.board.tile(landed)));
        !variant.kind(piece.kind).bomb_proof
    }

    /// What the tile under `landed` does to the piece of `mover` that just ended its move there: a
    /// treasure turns a non-royal piece into its kind and vanishes (the new kind is returned when
    /// it differs), a switch flips the gates of the map, and soft ground gives way (the pieces
    /// pushed off their square are returned).
    pub(crate) fn tile_effects(
        &mut self,
        variant: &Variant,
        landed: Square,
        mover: Color,
    ) -> (Option<KindId>, Vec<Push>) {
        let Some(mut placed) = self.board.get(landed).filter(|placed| placed.color == mover) else {
            return (None, Vec::new());
        };
        let tile = variant.tile_kind(self.board.tile(landed));
        let mut treasure = None;
        if let Some(target) = tile.transforms_to
            && !variant.kind(placed.kind).royal
        {
            self.board.set_tile(landed, variant.bare(self.board.tile(landed)));
            if placed.kind != target {
                placed.kind = target;
                self.board.set(landed, Some(placed));
                treasure = Some(target);
            }
        }
        let pushes = if tile.switch {
            terrain::flip(variant, &mut self.board)
        } else if let Some(trodden) = tile.trodden_to {
            self.board.set_tile(landed, trodden);
            terrain::push_stranded(variant, &mut self.board)
        } else {
            Vec::new()
        };
        (treasure, pushes)
    }

    /// The enemy piece that, unknown to the mover, stops `candidate`: one that freezes the moving
    /// piece, or one that shields the royal piece it means to take. Generated on the board the
    /// mover believes in, the move list leaves out what it cannot see; this checks the truth.
    pub(crate) fn aura_blocker(&self, variant: &Variant, candidate: &Candidate) -> Option<Square> {
        if !variant.has_auras() {
            return None;
        }
        let board = &self.board;
        let mover = candidate.piece;
        let mover_freezes = variant.kind(mover.kind).freezes;
        if let Some(square) = variant.neighbours(candidate.from).find(|&square| {
            board.get(square).is_some_and(|other| {
                let other_kind = variant.kind(other.kind);
                let chameleon = other_kind.copies == Some(crate::piece::Copies::Victims);
                (other_kind.freezes && !mover_freezes)
                    || (other.color != mover.color
                        && (other_kind.paralyzes || (chameleon && variant.kind(mover.kind).paralyzes)))
            })
        }) {
            return Some(square);
        }
        let taken = candidate.taken_on();
        let target = board
            .get(taken)
            .filter(|target| candidate.how.captures() && target.color != mover.color)?;
        // A royal piece is shielded, any other guarded.
        let royal = variant.holds_royal(target);
        board
            .pieces()
            .find(|(at, other)| {
                let other_kind = variant.kind(other.kind);
                let range = if royal { other_kind.shields } else { other_kind.guards };
                other.color == target.color
                    && range > 0
                    && (royal || *at != taken)
                    && variant.apart(*at, taken) <= range
            })
            .map(|(at, _)| at)
    }

    /// The piece that moved from as `piece` and now stands on `landed` changes kind: into the
    /// piece it took when that one infects (unless it is royal), into the piece it took when it
    /// `mirrors` (unless that one is royal), into its `promotes_on_capture` kind after a capture,
    /// or into its `becomes` kind. Returns the new kind.
    fn transform(
        &mut self,
        variant: &Variant,
        piece: Piece,
        landed: Square,
        captured: Option<Piece>,
        promoted_to: Option<KindId>,
    ) -> Option<KindId> {
        let kind = variant.kind(piece.kind);
        let infected = captured
            .filter(|victim| variant.kind(victim.kind).infects && !kind.royal)
            .map(|victim| victim.kind);
        let mirrored = captured
            .filter(|victim| kind.mirrors && !variant.kind(victim.kind).royal)
            .map(|victim| victim.kind);
        let new_kind = match (infected, captured, promoted_to) {
            (Some(plague), _, _) => Some(plague),
            // Its cover was to change; what came up is a new piece.
            _ if piece.is_down() => None,
            (None, _, Some(_)) => None,
            (None, Some(_), None) => mirrored.or(kind.promotes_on_capture).or(kind.becomes),
            (None, None, None) => kind.becomes,
        }?;
        let mut placed = self.board.get(landed).filter(|placed| placed.color == piece.color)?;
        if placed.kind == new_kind {
            return None;
        }
        placed.kind = new_kind;
        self.board.set(landed, Some(placed));
        Some(new_kind)
    }

    /// Settles the deaths a move brings: the piece it took (`victim`, with the square it stood
    /// on), and the blasts it set off (`blasts`: centre, radius, and whether the blast is a bomb of
    /// the map, which becomes a plain square). A piece that kills its captor or blows up takes the
    /// piece now on `mover_at` with it; a piece that blows up kills everything within its radius
    /// (and so on); blasts spare `bomb_proof` pieces; pieces that respawn come back in their corner
    /// afterwards. Returns every piece that died apart from `victim`, with its square, in the order
    /// it happened.
    pub(crate) fn settle(
        &mut self,
        variant: &Variant,
        victims: &[(Square, Piece)],
        mover_at: Square,
        blasts: &[(Square, u8, bool)],
        perish: bool,
    ) -> Vec<(Square, Piece)> {
        let mut destroyed: Vec<(Square, Piece)> = Vec::new();
        // Pieces whose death has not been followed up yet.
        let mut fallen: std::collections::VecDeque<(Square, Piece)> = std::collections::VecDeque::new();
        // Pieces that come back, with where they died.
        let mut comebacks: std::collections::VecDeque<(Square, Piece)> = std::collections::VecDeque::new();
        let mut came_back: Vec<Piece> = Vec::new();
        let mover = self.board.get(mover_at);
        // The mover dies with a victim that kills its captor or blows up, or by itself when it
        // perishes after capturing.
        let captor_dies = perish
            || victims.iter().any(|(_, piece)| {
                let victim_kind = variant.kind(piece.kind);
                victim_kind.kills_captor || victim_kind.explodes > 0
            });
        if captor_dies && let Some(mover) = mover {
            let mover = mover.fallen();
            self.board.set(mover_at, None);
            destroyed.push((mover_at, mover));
            fallen.push_back((mover_at, mover));
        }
        // The victims' own deaths go first.
        for &(square, piece) in victims.iter().rev() {
            fallen.push_front((square, piece));
        }
        for &(center, radius, bomb) in blasts {
            if bomb {
                self.board.set_tile(center, variant.bare(self.board.tile(center)));
            }
            let hit: Vec<(Square, Piece)> = self
                .board
                .pieces()
                .filter(|(square, piece)| {
                    variant.reach_apart(*square, center) <= radius && !variant.kind(piece.kind).bomb_proof
                })
                .map(|(square, piece)| (square, piece.fallen()))
                .collect();
            for (square, piece) in hit {
                self.board.set(square, None);
                destroyed.push((square, piece));
                fallen.push_back((square, piece));
            }
        }
        let mut rounds = 0;
        while rounds < MAX_CHAIN {
            rounds += 1;
            if let Some((square, piece)) = fallen.pop_front() {
                let kind = variant.kind(piece.kind);
                if kind.explodes > 0 {
                    let hit: Vec<(Square, Piece)> = self
                        .board
                        .pieces()
                        .filter(|(at, _)| variant.reach_apart(*at, square) <= kind.explodes)
                        .map(|(at, other)| (at, other.fallen()))
                        .collect();
                    for (at, other) in hit {
                        self.board.set(at, None);
                        destroyed.push((at, other));
                        fallen.push_back((at, other));
                    }
                }
                if kind.comes_back() || (variant.circe && !kind.royal) {
                    comebacks.push_back((square, piece));
                }
                continue;
            }
            let Some((died_on, piece)) = comebacks.pop_front() else {
                break;
            };
            let back = if variant.kind(piece.kind).comes_back() {
                self.respawn(variant, piece)
            } else {
                self.rebirth(variant, piece, died_on, mover_at)
            };
            if back.is_some() {
                came_back.push(piece);
            }
            if let Some((_, Some((square, crushed)))) = back {
                let crushed = (square, crushed.fallen());
                fallen.push_back(crushed);
                destroyed.push(crushed);
            }
        }
        // What a blast takes face down the mover sees only where nothing is ever out of its sight.
        let witness = (!variant.hides() && !variant.has_cover()).then_some(self.to_move);
        for (_, piece) in &destroyed {
            self.bury(*piece, witness);
        }
        for piece in came_back {
            self.unbury(piece);
        }
        destroyed
    }

    /// Brings `piece` back on the first square of its side's corner that its side does not know
    /// to be taken: White scans from a1 along the first rank and up, Black from the far corner
    /// along the last rank and down. Squares it cannot stand on, bombs and portal ends are
    /// skipped. Under fog or ambush an enemy piece the side cannot see does not keep it away:
    /// that piece is crushed. A kind with `revives_as` comes back as that kind. Returns the square,
    /// with the crushed piece; `None` when no square is left.
    fn respawn(&mut self, variant: &Variant, piece: Piece) -> Option<(Square, Option<(Square, Piece)>)> {
        let color = piece.color;
        let kind_id = variant.kind(piece.kind).revives_as.unwrap_or(piece.kind);
        let kind = variant.kind(kind_id);
        let believed = ambush::believed_board(variant, &self.board, color);
        let visible = crate::view::visible_with(variant, &believed, None, color);
        let (width, height) = (self.board.width(), self.board.height());
        let order: Vec<Square> = match color {
            Color::White => self.board.squares().collect(),
            Color::Black => (0..height)
                .rev()
                .flat_map(|rank| (0..width).rev().map(move |file| Square { file, rank }))
                .collect(),
            // From the player's own first rank up, in their own coordinates.
            _ => {
                let mut squares: Vec<Square> = self.board.squares().collect();
                squares.sort_by_key(|&square| {
                    let (file, rank) = variant.own(color, square);
                    (rank, file)
                });
                squares
            }
        };
        let spot = order.into_iter().find(|&square| {
            variant.portal_exit(self.board.portal_stop(), square).is_none()
                && movegen::tile_allows(&kind.enter, &self.board, square)
                && !variant.tile_kind(self.board.tile(square)).is_deadly()
                && !believed
                    .get(square)
                    .is_some_and(|other| other.color == color || visible[believed.index(square)])
        })?;
        let crushed = self.board.get(spot).map(|other| (spot, other));
        let mut back = Piece::new(color, kind_id);
        back.moved = true;
        self.board.set(spot, Some(back));
        Some((spot, crushed))
    }

    /// Under circe: brings `piece`, which died on `died_on`, back on a starting square of its kind
    /// and side, the one nearest to `died_on` by file, then by rank (roadmap 21). It only comes
    /// back when that square is one it may stand on, not a bomb nor a portal end, not where the
    /// piece that moved (`mover_at`) now stands, and its side does not know of a piece there: an
    /// enemy piece it cannot see there is crushed, as for [`GameState::respawn`]. Returns the
    /// square, with the crushed piece; `None` when it stays dead.
    fn rebirth(
        &mut self,
        variant: &Variant,
        piece: Piece,
        died_on: Square,
        mover_at: Square,
    ) -> Option<(Square, Option<(Square, Piece)>)> {
        let color = piece.color;
        let kind = variant.kind(piece.kind);
        let home = variant
            .initial_board()
            .pieces()
            .filter(|(_, other)| other.color == color && other.kind == piece.kind)
            .map(|(square, _)| square)
            .min_by_key(|square| {
                let files = square.file.abs_diff(died_on.file);
                // The sectors of a round board go round.
                let around = variant.geometry() == crate::players::Geometry::Round;
                (
                    if around {
                        files.min(variant.width - files)
                    } else {
                        files
                    },
                    square.rank.abs_diff(died_on.rank),
                    self.board.index(*square),
                )
            })?;
        if home == mover_at
            || variant.portal_exit(self.board.portal_stop(), home).is_some()
            || !movegen::tile_allows(&kind.enter, &self.board, home)
            || variant.tile_kind(self.board.tile(home)).is_deadly()
        {
            return None;
        }
        if let Some(other) = self.board.get(home) {
            if other.color == color {
                return None;
            }
            // An enemy piece keeps it away when its side knows of it: not concealed, and in sight.
            let believed = ambush::believed_board(variant, &self.board, color);
            if believed.get(home).is_some()
                && (!variant.fog || crate::view::visible_with(variant, &believed, None, color)[believed.index(home)])
            {
                return None;
            }
        }
        let crushed = self.board.get(home).map(|other| (home, other));
        // Reborn as it was at the start: a rook may castle again, a pawn advance two squares.
        self.board.set(home, Some(Piece::new(color, piece.kind)));
        Some((home, crushed))
    }

    /// The rest of the turn once `piece` has moved and the piece now on `landed` is what became of
    /// it: `Some` when it may (or must) move again. `jumped`: it took a piece with a `jump` rule.
    /// `started_on`: where it came from, when it simply went from there to `landed`.
    fn next_step(
        &self,
        variant: &Variant,
        piece: Piece,
        started_on: Option<Square>,
        landed: Square,
        captured: bool,
        jumped: bool,
    ) -> Option<Pending> {
        // A piece turned up by its move has made it: only a turn of several moves goes on.
        if piece.is_down() {
            return None;
        }
        let now = self.board.get(landed).filter(|now| now.color == self.to_move)?;
        if variant.chain_captures && jumped && now.kind == piece.kind {
            // A piece that promoted or changed kind ends the chain.
            let chain = Pending {
                square: landed,
                moves_left: 1,
                may_stop: false,
                chain: true,
                ..Pending::default()
            };
            if self.has_move_from(variant, chain) {
                return Some(chain);
            }
        }
        let kind = variant.kind(now.kind);
        if now.kind == piece.kind
            && self.pending.is_none()
            && let Some(start) = started_on
            && step_again(variant, now, start, landed).is_some()
        {
            return Some(Pending {
                square: landed,
                moves_left: 1,
                may_stop: true,
                again: Some(start),
                ..Pending::default()
            });
        }
        let left = match self.pending {
            Some(pending) => pending.moves_left.saturating_sub(1),
            None => kind.steps.saturating_sub(1),
        };
        if kind.steps > 1 && left > 0 {
            Some(Pending {
                square: landed,
                moves_left: left,
                may_stop: true,
                ..Pending::default()
            })
        } else if variant.kind(piece.kind).moves_again && captured && self.pending.is_none() {
            // Once a turn, and it must be played.
            Some(Pending {
                square: landed,
                moves_left: 1,
                may_stop: false,
                ..Pending::default()
            })
        } else {
            None
        }
    }

    /// Under `moves_per_turn`, `moves_by_side` or `progressive`, or in a turn an item made longer,
    /// the next move of the turn once a move of it ended on `landed`: any piece may make it. How
    /// many moves a turn has by the rules is [`Variant::moves_in_turn`].
    pub(crate) fn next_turn_move(&self, variant: &Variant, landed: Square) -> Option<Pending> {
        let left = match self.pending {
            // Also the moves an item gave, in a game whose turns are one move long.
            Some(pending) if pending.any_piece => pending.moves_left.saturating_sub(1),
            Some(_) => return None,
            None if variant.has_long_turns() => variant.moves_in_turn(self.to_move, self.ply).saturating_sub(1),
            None => return None,
        };
        (left > 0).then_some(Pending {
            square: landed,
            moves_left: left,
            any_piece: true,
            spares_royals: self.pending.is_some_and(|pending| pending.spares_royals),
            ..Pending::default()
        })
    }

    /// After one move of a turn: the same side goes on with the piece in `next` when it has a
    /// move and both royal pieces are still there; otherwise the turn ends.
    pub(crate) fn end_step(&mut self, variant: &Variant, event: MoveEvent, next: Option<Pending>) -> MoveEvent {
        self.bury_pushed(&event.pushed);
        let next = next.or_else(|| self.next_turn_move(variant, event.landed));
        if !next.is_some_and(|pending| pending.chain) {
            self.struck.clear();
        }
        // A royal piece lost ends the turn (with more than two: that player is out).
        let royal_lost = event.captured.is_some_and(|piece| variant.holds_royal(piece))
            || event.destroyed.iter().any(|(_, piece)| variant.holds_royal(*piece));
        let goes_on = next.filter(|pending| {
            if self.players > 2 {
                !royal_lost && self.has_move_from(variant, *pending)
            } else {
                self.has_royal(variant, Color::White)
                    && self.has_royal(variant, Color::Black)
                    && self.extinct(variant, event.color).is_none()
                    && self.lost_group(variant, event.color).is_none()
                    && self.has_move_from(variant, *pending)
            }
        });
        if let Some(pending) = goes_on {
            self.pending = Some(pending);
            self.history.push(event.clone());
            // What each side sees has changed: keep the enemy kinds in sight up to date.
            if variant.has_copiers() {
                self.update_borrowed(variant, None);
            }
            return event;
        }
        self.finish(variant, event)
    }

    /// True when the piece of the turn in progress `pending` (of the side to move) has a move, or
    /// when any piece may go on and one can be dropped (or a pair of pawns lifted first).
    pub(crate) fn has_move_from(&self, variant: &Variant, pending: Pending) -> bool {
        if pending.duck {
            return self.duck_squares(variant).next().is_some();
        }
        let believed = ambush::believed_board(variant, &self.board, self.to_move);
        let unseen = self.unseen(variant, &believed);
        self.turn_candidates(variant, &believed, unseen.as_ref(), Some(pending))
            .iter()
            .any(|candidate| self.is_legal(variant, candidate))
            || (pending.any_piece && (self.has_drop(variant) || self.has_lift(variant)))
    }

    /// Plays an action of the piece on `mv.from`. The only action so far is the ambush.
    fn apply_action(
        &mut self,
        variant: &Variant,
        mv: &Move,
        piece: Piece,
        action: &str,
    ) -> Result<MoveEvent, CoreError> {
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        if action == STOP_ACTION {
            match self.pending {
                None => {
                    return Err(illegal(
                        "there is nothing to stop: stop ends a turn in which a piece may move again",
                    ));
                }
                Some(pending) if pending.any_piece => {
                    return Err(illegal(
                        "this turn has another move to play: every move of a turn must be played",
                    ));
                }
                Some(pending) if !pending.may_stop => {
                    return Err(illegal("the extra move after a capture must be played"));
                }
                Some(_) => {}
            }
            if mv.to != mv.from || mv.promotion.is_some() {
                return Err(illegal("a stop names the same square twice, like d4d4*stop"));
            }
            return Ok(self.finish(variant, MoveEvent::new(mv.clone(), piece.color, piece.kind)));
        }
        if action == PASS_ACTION {
            if !variant.pass {
                return Err(illegal("nobody passes in this variant"));
            }
            if self.pass_action(variant).as_ref() != Some(mv) {
                return Err(illegal(
                    "a pass names the square of your royal piece twice, like e2e2*pass, and is not for a side in check",
                ));
            }
            self.en_passant = None;
            self.halfmove_clock += 1;
            return Ok(self.finish(variant, MoveEvent::new(mv.clone(), piece.color, piece.kind)));
        }
        if action != AMBUSH_ACTION {
            return Err(illegal(&format!("unknown action \x27{action}\x27")));
        }
        if self.pending.is_some_and(|pending| !pending.any_piece) {
            return Err(illegal("the turn is not over: move the same piece again or stop"));
        }
        let Some(rules) = variant.ambush else {
            return Err(illegal("this variant has no ambush"));
        };
        if variant.forced_capture {
            let believed = ambush::believed_board(variant, &self.board, self.to_move);
            let unseen = self.unseen(variant, &believed);
            if self.capture_forced(variant, &believed, unseen.as_ref()) {
                return Err(illegal(
                    "capturing is forced in this variant, and a capture is available",
                ));
            }
        }
        if mv.to != mv.from || mv.promotion.is_some() {
            return Err(illegal("an ambush names the same square twice, like d1d1*ambush"));
        }
        if variant.holds_royal(piece) {
            return Err(illegal("a royal piece cannot go into ambush"));
        }
        if piece.hidden {
            return Err(illegal("that piece is already in ambush"));
        }
        let hidden = self
            .board
            .pieces()
            .filter(|(_, other)| other.color == piece.color && other.hidden)
            .count();
        if hidden >= usize::from(rules.max_hidden) {
            return Err(illegal(&format!(
                "you already have {hidden} piece(s) in ambush, the most this variant allows"
            )));
        }
        let waits = self.may_wait(variant, &ambush::believed_board(variant, &self.board, self.to_move));
        if !waits && !self.is_freed(variant) {
            return Err(illegal("your king would be left in check"));
        }

        self.set_hidden(mv.from, true);
        self.en_passant = None;
        self.halfmove_clock += 1;
        // Under `moves_per_turn` hiding a piece is one of the moves of the turn.
        Ok(self.end_step(
            variant,
            MoveEvent {
                secret: true,
                ..MoveEvent::new(mv.clone(), piece.color, piece.kind)
            },
            None,
        ))
    }

    pub(crate) fn set_hidden(&mut self, square: Square, hidden: bool) {
        if let Some(mut piece) = self.board.get(square) {
            piece.hidden = hidden;
            self.board.set(square, Some(piece));
        }
    }

    /// Whether the side to move has made its moves and now puts the duck somewhere (`duck`).
    pub fn moves_duck(&self) -> bool {
        self.pending.is_some_and(|pending| pending.duck)
    }

    /// Where the duck may go (`duck`, roadmap 45): any empty plain square but the one it is on.
    fn duck_squares<'a>(&'a self, variant: &'a Variant) -> impl Iterator<Item = Square> + 'a {
        self.board.squares().filter(|&square| {
            self.board.get(square).is_none() && self.board.tile(square) == 0 && !variant.is_portal_end(square)
        })
    }

    /// Puts the duck on the square `mv` names, which ends the turn.
    fn apply_duck(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        let Some(duck) = variant.duck else {
            return Err(illegal("there is no duck in this variant"));
        };
        if !self.moves_duck() {
            return Err(illegal("the duck goes after the move of the turn"));
        }
        if mv.action.as_deref() != Some(DUCK_ACTION) || mv.to != mv.from || mv.promotion.is_some() || mv.unit.is_some()
        {
            return Err(illegal(
                "the turn ends with the duck: name its square twice, like e5e5*duck",
            ));
        }
        if !self.duck_squares(variant).any(|square| square == mv.to) {
            return Err(illegal(
                "the duck goes to another empty square without a tile or a portal",
            ));
        }
        let stood: Vec<Square> = self
            .board
            .squares()
            .filter(|&square| self.board.tile(square) == duck)
            .collect();
        for square in stood {
            self.board.set_tile(square, 0);
        }
        self.board.set_tile(mv.to, duck);
        // Nobody passes over a duck.
        if self.en_passant.is_some_and(|ep| ep.target == mv.to) {
            self.en_passant = None;
        }
        let piece = self.history.last().map_or(KindId(0), |event| event.piece);
        Ok(self.finish(variant, MoveEvent::new(mv.clone(), self.to_move, piece)))
    }

    /// Turns up the covered piece on the square `mv` names, which is the whole turn (banqi).
    fn apply_flip(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        let Some(cover) = variant.covered else {
            return Err(illegal("no piece is covered in this variant"));
        };
        if mv.to != mv.from || mv.promotion.is_some() || mv.unit.is_some() {
            return Err(illegal("turning up a piece names its square twice, like c3c3*flip"));
        }
        let mover = self.to_move;
        let shown = self
            .uncover(mv.from)
            .ok_or_else(|| illegal("there is no covered piece on that square"))?;
        self.halfmove_clock = 0;
        let event = MoveEvent {
            turned_up: Some(shown),
            ..MoveEvent::new(mv.clone(), mover, cover)
        };
        Ok(self.finish(variant, event))
    }

    /// Bookkeeping shared by every kind of turn.
    fn finish(&mut self, variant: &Variant, mut event: MoveEvent) -> MoveEvent {
        let mover = event.color;
        // The duck comes last, unless the game was over before it.
        if variant.duck.is_some()
            && !self.moves_duck()
            && COLORS[..2].iter().all(|&color| self.has_royal(variant, color))
            && self.extinct(variant, mover).is_none()
            && self.goal_reached(variant, mover).is_none()
            && self.duck_squares(variant).next().is_some()
        {
            self.pending = Some(Pending {
                square: event.landed,
                duck: true,
                ..Pending::default()
            });
            self.history.push(event.clone());
            if variant.has_copiers() {
                self.update_borrowed(variant, None);
            }
            return event;
        }
        self.pending = None;
        self.ply += 1;
        self.turn_to(variant, self.next_active(variant, self.to_move));
        // The map changes between the turns; pieces left on a closed square are pushed away, and
        // the currents carry the pieces of the side that just moved.
        let mut pushes = terrain::advance(variant, &mut self.board, self.ply, mover);
        self.bury_pushed(&pushes);
        event.pushed.append(&mut pushes);
        if self
            .en_passant
            .is_some_and(|ep| event.pushed.iter().any(|push| push.from == ep.victim))
        {
            self.en_passant = None;
        }
        event.heroes = self.award_heroes(variant, mover);
        self.history.push(event.clone());
        if variant.has_copiers() {
            self.update_borrowed(variant, Some(mover));
        }
        // A turn that leaves a royal piece of the next side attacked is a check (checks_to_win).
        if variant.checks_to_win > 0
            && self.players <= 2
            && mover.index() < 2
            && royal_attacked(variant, &self.board, self.to_move)
        {
            self.checks[mover.index()] = self.checks[mover.index()].saturating_add(1);
        }
        self.update_count(variant, mover);
        self.record_position(variant, Some(&event));
        self.outcome = if self.players > 2 {
            self.settle_players(variant, mover)
        } else {
            self.outcome_after_move(variant, mover)
        };
        if let Some(rules) = &variant.points
            && let Some(Outcome::Win {
                winner,
                reason: WinReason::RoyalCaptured | WinReason::GroupLost,
            }) = self.outcome
        {
            let points = &mut self.points[winner.index()];
            *points = points.saturating_add(rules.bonus);
        }
        self.faced = self.royals_face(variant, &self.board);
        self.passed = is_pass(&event.mv);
        event
    }

    /// Keeps the count of the counting rule after a turn of `mover` (`[counting]`): it runs once
    /// no piece that can promote is left, for the side with only its royal piece or else the one
    /// with less material, and goes up with each move of that side. It starts again when the side
    /// that counts changes, or is left with its royal piece alone.
    fn update_count(&mut self, variant: &Variant, mover: Color) {
        let Some(rules) = &variant.counting else {
            return;
        };
        let board = &self.board;
        let pieces = || board.pieces().map(|(_, piece)| (piece, variant.kind(piece.kind)));
        // Nor does it start while nobody knows what is left.
        if pieces().any(|(piece, kind)| piece.is_down() || !kind.promotes_to.is_empty()) {
            self.count = None;
            return;
        }
        let bare = |color: Color| pieces().all(|(piece, kind)| piece.color != color || kind.royal);
        let material = |color: Color| -> u64 {
            pieces()
                .filter(|(piece, _)| piece.color == color)
                .map(|(_, kind)| u64::from(kind.value))
                .sum()
        };
        let counting = match (bare(Color::White), bare(Color::Black)) {
            (true, true) => None,
            (true, false) => Some((Color::White, true)),
            (false, true) => Some((Color::Black, true)),
            (false, false) => match material(Color::White).cmp(&material(Color::Black)) {
                std::cmp::Ordering::Less => Some((Color::White, false)),
                std::cmp::Ordering::Greater => Some((Color::Black, false)),
                std::cmp::Ordering::Equal => None,
            },
        };
        // The lowest limit the pieces of the stronger side allow against a bare royal piece.
        let limit_against = |color: Color| {
            rules
                .limits
                .iter()
                .zip(0u16..)
                .filter_map(|(limits, index)| {
                    let [one, more] = (*limits)?;
                    let held = pieces()
                        .filter(|(piece, _)| piece.color != color && piece.kind == KindId(index))
                        .count();
                    match held {
                        0 => None,
                        1 => Some(one),
                        _ => Some(more),
                    }
                })
                .min()
                .unwrap_or(rules.board)
        };
        self.count = counting.map(|(color, bare)| match self.count {
            Some(running) if (running.color, running.bare) == (color, bare) => Count {
                count: running.count + u32::from(mover == color),
                ..running
            },
            _ => Count {
                color,
                count: if bare {
                    u32::try_from(pieces().count()).unwrap_or(u32::MAX)
                } else {
                    0
                },
                limit: if bare { limit_against(color) } else { rules.board }.into(),
                bare,
            },
        });
    }

    /// The player after `color` who is still in the game (with two players: the other one).
    fn next_active(&self, variant: &Variant, color: Color) -> Color {
        if self.players <= 2 {
            return color.opposite();
        }
        let mut next = variant.next_player(color);
        while next != color && !self.in_game(variant, next) {
            next = variant.next_player(next);
        }
        next
    }

    /// It is the turn of `next`, maybe at the other table.
    fn turn_to(&mut self, variant: &Variant, next: Color) {
        if variant.table(next) != variant.table(self.to_move) {
            std::mem::swap(&mut self.en_passant, &mut self.far_en_passant);
        }
        self.to_move = next;
    }

    /// Where there are two tables: the en passant square of the one the side to move does not sit at.
    pub fn far_en_passant(&self) -> Option<EnPassant> {
        self.far_en_passant
    }

    /// Where two teams play: whether the opponent of the side to move takes its king next, whatever it
    /// plays. Only its own table matters, and nobody has to say how the turn comes to that opponent.
    pub fn royal_falls(&self, variant: &Variant) -> bool {
        let us = self.to_move;
        let Some(them) = variant.rival(us) else {
            return false;
        };
        let royal = |board: &Board, color: Color| {
            board
                .pieces()
                .find(|(_, piece)| piece.color == color && variant.holds_royal(*piece))
                .map(|(square, _)| square)
        };
        let falls =
            |board: &Board| royal(board, us).is_some_and(|square| movegen::is_attacked(variant, board, square, them));
        let candidates = movegen::candidates_for(variant, &self.board, self.en_passant, None, us);
        for candidate in &candidates {
            let mut after = self.board.clone();
            movegen::execute(variant, &mut after, candidate, None);
            if royal(&after, them).is_none() || !falls(&after) {
                return false;
            }
        }
        // Whatever is dropped on a square stands in the same way.
        let mut tried = vec![false; self.board.area()];
        let mut after = self.board.clone();
        let saved = self.visit_drops(variant, &self.board, false, &mut |kind, square| {
            if std::mem::replace(&mut tried[self.board.index(square)], true) {
                return false;
            }
            after.set(square, Some(Piece::new(us, kind)));
            let saved = !falls(&after);
            after.set(square, None);
            saved
        });
        // One that cannot move at all passes the turn on.
        !saved && (!candidates.is_empty() || falls(&self.board))
    }

    /// After a move in a game of two teams: the first royal piece taken ends it for everybody.
    /// Nobody is out before that. A player who cannot move waits for what their partner takes.
    fn settle_teams(&mut self, variant: &Variant) -> Option<Outcome> {
        for &color in variant.players() {
            // A bot thinks about its own table with nobody at the other one.
            if let Some(winner) = variant.rival(color)
                && !self.has_royal(variant, color)
                && self.has_royal(variant, winner)
            {
                return Some(Outcome::Win {
                    winner,
                    reason: WinReason::RoyalCaptured,
                });
            }
        }
        if let Some(outcome) = self.repetition_among_many(variant) {
            return Some(outcome);
        }
        if variant.max_plies != 0 && self.ply >= variant.max_plies {
            return Some(Outcome::Draw {
                reason: DrawReason::MoveLimit,
            });
        }
        let first = self.to_move;
        while !self.has_legal_move(variant) {
            self.turn_to(variant, self.next_active(variant, self.to_move));
            if self.to_move == first {
                return Some(Outcome::Draw {
                    reason: DrawReason::NoMoves,
                });
            }
        }
        None
    }

    /// Whether `color` is still in the game: it has a royal piece. Only meaningful with more
    /// than two players; with two, a side without one has lost and the game is over.
    pub fn in_game(&self, variant: &Variant, color: Color) -> bool {
        variant.plays(color) && self.has_royal(variant, color)
    }

    /// The game as the side to move plays it: where two teams play, its own table alone, with nobody at
    /// the other one. What a bot thinks about; the same game otherwise.
    pub fn at_its_table(&self, variant: &Variant) -> GameState {
        self.at_table(variant, variant.table(self.to_move))
    }

    /// The game at `table` alone, where two teams play, with whoever moves next there to move.
    pub fn at_table(&self, variant: &Variant, table: u8) -> GameState {
        let mut state = self.clone();
        if variant.teams {
            let mut next = self.to_move;
            while variant.table(next) != table && variant.next_player(next) != self.to_move {
                next = variant.next_player(next);
            }
            state.turn_to(variant, next);
            let away: Vec<Square> = self
                .board
                .pieces()
                .map(|(square, _)| square)
                .filter(|&square| variant.table_at(square) != table)
                .collect();
            for square in away {
                state.board.set(square, None);
            }
            state.far_en_passant = None;
        }
        state
    }

    /// The players still in the game, in turn order.
    pub fn active_players(&self, variant: &Variant) -> Vec<Color> {
        variant
            .players()
            .iter()
            .copied()
            .filter(|&color| self.in_game(variant, color))
            .collect()
    }

    /// Takes `color` out of a game of more than two: its pieces leave the board.
    fn remove_player(&mut self, color: Color) {
        let squares: Vec<Square> = self
            .board
            .pieces()
            .filter(|(_, piece)| piece.color == color)
            .map(|(square, _)| square)
            .collect();
        for square in squares {
            self.board.set(square, None);
        }
        if self.en_passant.is_some_and(|ep| self.board.get(ep.victim).is_none()) {
            self.en_passant = None;
        }
    }

    /// `winner` took the last royal piece of `loser`: the pieces `loser` has left join `winner`
    /// (`annex`, Cờ Tam Quốc).
    fn annex(&mut self, loser: Color, winner: Color) {
        let pieces: Vec<(Square, Piece)> = self.board.pieces().filter(|(_, piece)| piece.color == loser).collect();
        for (square, piece) in pieces {
            let mut piece = piece.turned_up();
            piece.color = winner;
            piece.moved = true;
            self.board.set(square, Some(piece));
        }
    }

    /// After a move in a game of more than two: players left without a royal piece are out (or,
    /// with `annex`, their pieces join the player who took the royal piece);
    /// the last one left wins; then the goal and the move limit; then a player to move who
    /// cannot is out too, and the turn passes on.
    fn settle_players(&mut self, variant: &Variant, mover: Color) -> Option<Outcome> {
        if variant.teams {
            return self.settle_teams(variant);
        }
        for &color in variant.players() {
            if !self.has_royal(variant, color) {
                // One blast may take both royal pieces: then nobody is left to join.
                if variant.annex && color != mover && self.has_royal(variant, mover) {
                    self.annex(color, mover);
                } else {
                    self.remove_player(color);
                }
            }
        }
        if !self.in_game(variant, self.to_move) {
            self.to_move = self.next_active(variant, self.to_move);
        }
        if let Some(outcome) = self.last_one_standing(variant, WinReason::RoyalCaptured) {
            return Some(outcome);
        }
        if let Some(outcome) = self.goal_reached(variant, mover) {
            return Some(outcome);
        }
        if let Some(outcome) = self.repetition_among_many(variant) {
            return Some(outcome);
        }
        if variant.max_plies != 0 && self.ply >= variant.max_plies {
            return Some(Outcome::Draw {
                reason: DrawReason::MoveLimit,
            });
        }
        self.pass_stuck_players(variant, WinReason::RoyalCaptured)
    }

    /// What the repetition rule says after the last turn (see [`crate::repetition`]).
    fn repetition(&self, variant: &Variant) -> Option<Ruling> {
        repetition::by_position(variant, self, &self.positions).or_else(|| repetition::by_sight(variant, &self.trail))
    }

    /// With two players: the outcome of a repetition.
    fn repetition_outcome(&self, variant: &Variant) -> Option<Outcome> {
        Some(match self.repetition(variant)? {
            Ruling::Lose(losers, reason) if losers.len() == 1 => Outcome::Win {
                winner: losers[0].opposite(),
                reason,
            },
            Ruling::Lose(..) | Ruling::Draw => Outcome::Draw {
                reason: DrawReason::Repetition,
            },
        })
    }

    /// With more than two: the players who forced a repetition are out, and the others go on.
    fn repetition_among_many(&mut self, variant: &Variant) -> Option<Outcome> {
        match self.repetition(variant)? {
            Ruling::Draw => Some(Outcome::Draw {
                reason: DrawReason::Repetition,
            }),
            Ruling::Lose(losers, reason) => {
                for color in losers {
                    self.remove_player(color);
                }
                if !self.in_game(variant, self.to_move) {
                    self.to_move = self.next_active(variant, self.to_move);
                }
                self.last_one_standing(variant, reason)
            }
        }
    }

    /// While the player to move cannot move, they are out and the turn passes on.
    fn pass_stuck_players(&mut self, variant: &Variant, reason: WinReason) -> Option<Outcome> {
        while self.pending.is_none() && !self.has_legal_move(variant) {
            let stuck = self.to_move;
            self.remove_player(stuck);
            self.to_move = self.next_active(variant, stuck);
            if let Some(outcome) = self.last_one_standing(variant, reason) {
                return Some(outcome);
            }
        }
        None
    }

    /// The win of the only player left, if one is.
    fn last_one_standing(&self, variant: &Variant, reason: WinReason) -> Option<Outcome> {
        match self.active_players(variant).as_slice() {
            [winner] => Some(Outcome::Win {
                winner: *winner,
                reason,
            }),
            [] => Some(Outcome::Draw {
                reason: DrawReason::NoMoves,
            }),
            _ => None,
        }
    }

    /// `color` leaves a game of more than two (resignation or time): out, and the game goes on
    /// without them unless one player is left.
    fn leave(&mut self, variant: &Variant, color: Color, reason: WinReason) -> Result<(), CoreError> {
        if !self.in_game(variant, color) {
            return Err(CoreError::IllegalMove(format!("{color} is no longer in the game")));
        }
        // A team loses together.
        if let Some(winner) = variant.rival(color) {
            self.outcome = Some(Outcome::Win { winner, reason });
            return Ok(());
        }
        self.remove_player(color);
        if self.to_move == color {
            self.pending = None;
            self.to_move = self.next_active(variant, color);
        }
        self.outcome = self
            .last_one_standing(variant, reason)
            .or_else(|| self.pass_stuck_players(variant, reason));
        Ok(())
    }

    /// Ends a game of more than two that nobody is left to play out: the player still in the
    /// game with the most material wins (the earliest in turn order on a tie).
    pub fn adjudicate(&mut self, variant: &Variant, reason: WinReason) -> Result<(), CoreError> {
        if self.outcome.is_some() {
            return Err(CoreError::GameOver);
        }
        let material = |color: Color| -> u64 {
            self.board
                .pieces()
                .filter(|(_, piece)| piece.color == color)
                .map(|(_, piece)| u64::from(variant.kind(piece.real()).value))
                .sum()
        };
        let mut best: Option<(Color, u64)> = None;
        for color in self.active_players(variant) {
            let value = material(color);
            if best.is_none_or(|(_, top)| value > top) {
                best = Some((color, value));
            }
        }
        self.outcome = Some(match best {
            Some((winner, _)) => Outcome::Win { winner, reason },
            None => Outcome::Draw {
                reason: DrawReason::NoMoves,
            },
        });
        Ok(())
    }

    /// Brings up to date what the copying pieces may borrow: for every side the enemy kinds in
    /// sight, and, once `mover` has ended a turn, the piece the others saw it move last.
    fn update_borrowed(&mut self, variant: &Variant, mover: Option<Color>) {
        let last = mover.and_then(|mover| {
            self.history
                .iter()
                .rev()
                .take_while(|event| event.color == mover)
                .find(|event| event.mv.action.as_deref() != Some(STOP_ACTION))
                .cloned()
        });
        // What a watcher saw of that move, with its own sight.
        let last_enemy = |visible: &[bool]| match (&last, mover) {
            (Some(event), Some(mover)) if event.mv.action.is_none() && !event.secret => {
                match self.board.get(event.landed) {
                    Some(piece) if piece.color == mover && visible[self.board.index(event.landed)] => {
                        LastEnemy::Kind(piece.kind)
                    }
                    _ => LastEnemy::Unseen,
                }
            }
            _ => LastEnemy::Unseen,
        };
        let mut updates = Vec::with_capacity(variant.players().len());
        for &color in variant.players() {
            let believed = ambush::believed_board(variant, &self.board, color);
            let visible = crate::view::visible_to_copy(variant, &believed, color);
            let mut enemy_kinds: Vec<KindId> = believed
                .pieces()
                .filter(|(square, piece)| piece.color != color && visible[believed.index(*square)])
                .map(|(_, piece)| piece.kind)
                .collect();
            enemy_kinds.sort_by_key(|kind| kind.0);
            enemy_kinds.dedup();
            let mut borrowed = self.board.borrowed(color).clone();
            borrowed.enemy_kinds = enemy_kinds;
            if mover.is_some_and(|mover| mover != color) {
                borrowed.last_enemy = last_enemy(&visible);
            }
            updates.push((color, borrowed));
        }
        for (color, borrowed) in updates {
            self.board.set_borrowed(color, borrowed);
        }
    }

    /// `color` gives up; the other side wins. With more than two players `color` is out and
    /// the others play on.
    pub fn resign(&mut self, variant: &Variant, color: Color) -> Result<(), CoreError> {
        if self.outcome.is_some() {
            return Err(CoreError::GameOver);
        }
        if self.players > 2 {
            return self.leave(variant, color, WinReason::Resignation);
        }
        self.outcome = Some(Outcome::Win {
            winner: color.opposite(),
            reason: WinReason::Resignation,
        });
        Ok(())
    }

    /// The players agree to a draw. With more than two, the authority first asks everybody still
    /// in the game (roadmap 17); the core only records the result.
    pub fn agree_draw(&mut self, _variant: &Variant) -> Result<(), CoreError> {
        if self.outcome.is_some() {
            return Err(CoreError::GameOver);
        }
        self.outcome = Some(Outcome::Draw {
            reason: DrawReason::Agreement,
        });
        Ok(())
    }

    /// The clock of `color` ran out; the other side wins (with more than two players: `color`
    /// is out), unless it has only its king left where that is a draw ([`DrawReason::Material`]). The core keeps no time: the authority measures it and calls this.
    pub fn time_out(&mut self, variant: &Variant, color: Color) -> Result<(), CoreError> {
        if self.outcome.is_some() {
            return Err(CoreError::GameOver);
        }
        if self.players > 2 {
            return self.leave(variant, color, WinReason::Timeout);
        }
        self.outcome = Some(if variant.is_bare(&self.board, color.opposite()) {
            Outcome::Draw {
                reason: DrawReason::Material,
            }
        } else {
            Outcome::Win {
                winner: color.opposite(),
                reason: WinReason::Timeout,
            }
        });
        Ok(())
    }

    /// Under `checkmate` a move may not leave a royal piece of the mover attacked, and castling
    /// may not start from or cross an attacked square. Under `capture_royal` everything goes.
    ///
    /// With `[ambush]` that goes by the board the mover believes in, or the list of its moves would
    /// tell where something is hidden. So a king may be attacked and its owner not know; it is then
    /// there to be taken, and taking it wins, whatever else is attacked.
    pub(crate) fn is_legal(&self, variant: &Variant, candidate: &Candidate) -> bool {
        if !self.trade_allows(variant, candidate) {
            return false;
        }
        if variant.win != WinCondition::Checkmate {
            return true;
        }
        if let Some(safe) = quick::leaves_royals_safe(variant, &self.board, candidate) {
            return safe;
        }
        let mover = candidate.piece.color;
        let believed = ambush::believed_board(variant, &self.board, mover);
        if variant.ambush.is_some()
            && candidate.takes(&believed)
            && believed
                .get(candidate.taken_on())
                .is_some_and(|taken| taken.color != mover && variant.holds_royal(taken))
        {
            return true;
        }
        if matches!(candidate.how, How::Castle { .. }) {
            // The square the king leaves and those it crosses; where it lands is judged below.
            let (from, to) = (candidate.from, candidate.landing);
            let enemy = mover.opposite();
            let crossed = (from.file.min(to.file)..=from.file.max(to.file))
                .map(|file| Square::new(file, from.rank))
                .filter(|&square| square == from || square != to);
            for square in crossed {
                if movegen::is_attacked(variant, &believed, square, enemy) {
                    return false;
                }
            }
        }
        let mut next = believed.into_owned();
        let captured = movegen::execute(variant, &mut next, candidate, None);
        // Under andernach the piece that took one has gone over to the other side.
        if variant.andernach
            && let Some(victim) = captured
        {
            let at = movegen::final_square(variant, candidate, true);
            if let Some(mut placed) = next.get(at)
                && !variant.kind(placed.kind).royal
            {
                placed.color = victim.color;
                next.set(at, Some(placed));
            }
        }
        // What counts is the position the opponent gets, after the map has changed.
        terrain::advance(variant, &mut next, self.ply.saturating_add(1), mover);
        // Royal pieces that face each other have to be parted; or the side passes (`bikjang`).
        if self.faced && self.royals_face(variant, &next) {
            return false;
        }
        // Racing kings (roadmap 45): nobody gives check either.
        if variant.no_checks && royal_attacked(variant, &next, mover.opposite()) {
            return false;
        }
        !royal_attacked(variant, &next, mover)
    }

    /// Under `[trade]` (the lions of chu shogi, roadmap 24): whether `candidate` is no forbidden
    /// trade. A lion takes an enemy lion that stood next to it freely; one further away only when
    /// nothing can take back, or when it took something that is not `small` on the way. Another
    /// piece may not take a lion right after a piece that is no lion took one, somewhere else.
    ///
    /// All of it goes by what the mover sees: under fog or ambush a lion looks free to take when
    /// what protects it is out of sight, and one taken out of sight forbids nothing (roadmap 26).
    fn trade_allows(&self, variant: &Variant, candidate: &Candidate) -> bool {
        let Some(rules) = &variant.trade else {
            return true;
        };
        let mover = candidate.piece.color;
        let on = candidate.taken_on();
        let has_lion = |board: &Board| {
            board
                .get(on)
                .is_some_and(|victim| victim.color != mover && victim.kind == rules.kind && !victim.is_down())
        };
        if !has_lion(&self.board) {
            return true;
        }
        let seen = if variant.hides() {
            Cow::Owned(view::seen_board(variant, &self.board, mover))
        } else {
            Cow::Borrowed(&self.board)
        };
        if !has_lion(&seen) {
            return true;
        }
        if candidate.piece.kind != rules.kind {
            let answered = self
                .history
                .iter()
                .rev()
                .skip_while(|event| event.color == mover)
                .take_while(|event| event.color != mover)
                .any(|event| {
                    event.piece != rules.kind
                        && seen.get(event.landed).is_some_and(|taker| taker.color == event.color)
                        && event
                            .captured
                            .is_some_and(|taken| taken.kind == rules.kind && !taken.fell_face_down())
                        && event.captured_on != Some(on)
                });
            return !answered;
        }
        let first_step = self.pending.and_then(|pending| pending.again);
        let start = first_step.unwrap_or(candidate.from);
        if variant.nearness(start, on) <= 1 {
            return true;
        }
        let on_the_way = first_step
            .and(self.history.last())
            .filter(|event| event.color == mover)
            .and_then(|event| event.captured);
        if on_the_way.is_some_and(|taken| !rules.small[usize::from(taken.kind.0)]) {
            return true;
        }
        let mut next = seen.into_owned();
        movegen::execute(variant, &mut next, candidate, None);
        !variant
            .players()
            .iter()
            .any(|&enemy| enemy != mover && movegen::is_attacked(variant, &next, candidate.landing, enemy))
    }

    fn has_legal_move(&self, variant: &Variant) -> bool {
        if let Some(pending) = self.pending {
            // Stopping is possible unless the move must be played; a turn only goes on when the
            // piece has a move.
            return pending.may_stop || self.has_move_from(variant, pending);
        }
        if self.may_pass(variant) {
            return true;
        }
        let moves = match variant.win {
            WinCondition::CaptureRoyal | WinCondition::CaptureAll | WinCondition::LoseAll => {
                let believed = ambush::believed_board(variant, &self.board, self.to_move);
                let unseen = self.unseen(variant, &believed);
                let moves = if variant.trade.is_some() {
                    self.turn_candidates(variant, &believed, unseen.as_ref(), None)
                        .iter()
                        .any(|candidate| self.is_legal(variant, candidate))
                } else if variant.benedict {
                    !self
                        .turn_candidates(variant, &believed, unseen.as_ref(), None)
                        .is_empty()
                } else {
                    movegen::has_any_candidate(variant, &believed, self.en_passant, unseen.as_ref(), self.to_move)
                };
                moves
                    || self.has_drop(variant)
                    || self.covered_squares(variant).next().is_some()
                    || !self.ambush_actions(variant).is_empty()
            }
            WinCondition::Checkmate if variant.ambush.is_some() => {
                let believed = ambush::believed_board(variant, &self.board, self.to_move);
                let unseen = self.unseen(variant, &believed);
                let candidates = self.turn_candidates(variant, &believed, unseen.as_ref(), None);
                candidates.iter().any(|candidate| self.is_legal(variant, candidate))
                    || (self.may_wait(variant, &believed) && !self.ambush_actions(variant).is_empty())
                    || self.has_drop(variant)
                    || self.only_seems_lost(variant, &believed, &candidates)
            }
            WinCondition::Checkmate => {
                movegen::any_candidate_for(
                    variant,
                    &self.board,
                    self.en_passant,
                    None,
                    self.to_move,
                    &mut |candidate| self.is_legal(variant, candidate),
                ) || self.has_drop(variant)
            }
        };
        // Lifting the pawns that check, or shut it in, may give it a move.
        moves || self.has_lift(variant)
    }

    /// The result when the side to move cannot move, `None` when it can.
    fn outcome_without_moves(&self, variant: &Variant) -> Option<Outcome> {
        if self.has_legal_move(variant) {
            return None;
        }
        Some(if variant.win == WinCondition::LoseAll || variant.stalemate_wins {
            Outcome::Win {
                winner: self.to_move,
                reason: WinReason::GaveAway,
            }
        } else if variant.win == WinCondition::Checkmate && royal_attacked(variant, &self.board, self.to_move) {
            // In truth, whoever sees what attacks.
            Outcome::Win {
                winner: self.to_move.opposite(),
                reason: WinReason::Checkmate,
            }
        } else if variant.stalemate_loses {
            Outcome::Win {
                winner: self.to_move.opposite(),
                reason: WinReason::Stalemate,
            }
        } else {
            Outcome::Draw {
                reason: DrawReason::NoMoves,
            }
        })
    }

    /// Under `extinction` (two players): the side that has lost every piece of a kind it started
    /// with, the opponent of `mover` first.
    fn extinct(&self, variant: &Variant, mover: Color) -> Option<Color> {
        if !variant.extinction {
            return None;
        }
        [mover.opposite(), mover].into_iter().find(|&color| {
            variant.start_kinds(color).iter().any(|&kind| {
                !self
                    .board
                    .pieces()
                    .any(|(_, piece)| piece.color == color && piece.real_members().any(|member| member == kind))
            })
        })
    }

    /// The win the extinction of a kind or the loss of a group of pieces gives, if any.
    fn extinction_outcome(&self, variant: &Variant, mover: Color) -> Option<Outcome> {
        self.extinct(variant, mover)
            .map(|loser| (loser, WinReason::Extinction))
            .or_else(|| self.lost_group(variant, mover))
            .map(|(loser, reason)| Outcome::Win {
                winner: loser.opposite(),
                reason,
            })
    }

    /// Under `checks_to_win`: the win of `mover` once it has checked often enough.
    fn checks_outcome(&self, variant: &Variant, mover: Color) -> Option<Outcome> {
        (variant.checks_to_win > 0
            && self
                .checks
                .get(mover.index())
                .is_some_and(|&given| given >= variant.checks_to_win))
        .then_some(Outcome::Win {
            winner: mover,
            reason: WinReason::Checks,
        })
    }

    /// The outcome after a turn of `mover` in a game of two. Under `[points]` a game that would be
    /// drawn goes to the side with more points.
    fn outcome_after_move(&self, variant: &Variant, mover: Color) -> Option<Outcome> {
        self.board_outcome(variant, mover)
            .map(|outcome| self.on_points(variant, outcome))
    }

    /// Two passes in a row draw (`pass`). `capture_royal` checks, in order: royal pieces lost, checks,
    /// extinction, goal, repetition, move limit, no moves. `checkmate`, `capture_all` and `lose_all` check: pieces all lost
    /// (`capture_all`, `lose_all`), checks,
    /// extinction, goal, mate or stalemate, bare kings, too few pieces to mate, facing royal pieces, the count, fifty moves, repetition,
    /// move limit.
    fn board_outcome(&self, variant: &Variant, mover: Color) -> Option<Outcome> {
        // `passed` still speaks of the turn before this one.
        if self.passed && self.history.last().is_some_and(|last| is_pass(&last.mv)) {
            let reason = if self.faced {
                DrawReason::Bikjang
            } else {
                DrawReason::Passes
            };
            return Some(Outcome::Draw { reason });
        }
        let move_limit = (variant.max_plies != 0 && self.ply >= variant.max_plies).then_some(Outcome::Draw {
            reason: DrawReason::MoveLimit,
        });
        match variant.win {
            WinCondition::CaptureRoyal => {
                // The opponent is checked first: capturing the last royal wins even in odd positions.
                for loser in [mover.opposite(), mover] {
                    if !self.has_royal(variant, loser) {
                        return Some(Outcome::Win {
                            winner: loser.opposite(),
                            reason: if variant.kingless == Some(loser) {
                                WinReason::AllCaptured
                            } else {
                                WinReason::RoyalCaptured
                            },
                        });
                    }
                }
                self.checks_outcome(variant, mover)
                    .or_else(|| self.extinction_outcome(variant, mover))
                    .or_else(|| self.goal_reached(variant, mover))
                    .or_else(|| self.repetition_outcome(variant))
                    .or(move_limit)
                    .or_else(|| self.outcome_without_moves(variant))
            }
            WinCondition::Checkmate | WinCondition::CaptureAll | WinCondition::LoseAll => {
                // The opponent of the mover first: a capture can leave both sides bare (atomic).
                if variant.win == WinCondition::LoseAll
                    && let Some(winner) = [mover.opposite(), mover]
                        .into_iter()
                        .find(|&color| !self.board.pieces().any(|(_, piece)| piece.color == color))
                {
                    return Some(Outcome::Win {
                        winner,
                        reason: WinReason::GaveAway,
                    });
                }
                if (variant.win == WinCondition::CaptureAll || variant.kingless.is_some())
                    && let Some(loser) = [mover.opposite(), mover]
                        .into_iter()
                        .find(|&color| !self.has_royal(variant, color))
                {
                    return Some(Outcome::Win {
                        winner: loser.opposite(),
                        reason: WinReason::AllCaptured,
                    });
                }
                // A piece turned up may open a line to the royal piece of its own side (a cannon that
                // was no screen as long as it lay face down): then that one is there to be taken. So is one
                // attacked out of an ambush.
                if (variant.facedown || variant.ambush.is_some())
                    && variant.win == WinCondition::Checkmate
                    && let Some(loser) = [mover.opposite(), mover]
                        .into_iter()
                        .find(|&color| !self.has_royal(variant, color))
                {
                    return Some(Outcome::Win {
                        winner: loser.opposite(),
                        reason: WinReason::RoyalCaptured,
                    });
                }
                if let Some(outcome) = self.checks_outcome(variant, mover) {
                    return Some(outcome);
                }
                if let Some(outcome) = self.extinction_outcome(variant, mover) {
                    return Some(outcome);
                }
                if let Some(outcome) = self.goal_reached(variant, mover) {
                    return Some(outcome);
                }
                // A bare king that is mated is mated; one without a move has lost as well.
                let stuck = self.outcome_without_moves(variant);
                if let Some(outcome) = stuck
                    .filter(|outcome| matches!(outcome, Outcome::Win { .. }))
                    .or_else(|| self.bare_outcome(variant, mover))
                    .or(stuck)
                {
                    return Some(outcome);
                }
                if variant.is_dead(&self.board) {
                    return Some(Outcome::Draw {
                        reason: DrawReason::Material,
                    });
                }
                if self.faced && self.royals_face(variant, &self.board) {
                    return Some(Outcome::Draw {
                        reason: DrawReason::Bikjang,
                    });
                }
                if self.count.is_some_and(|count| count.count > count.limit) {
                    return Some(Outcome::Draw {
                        reason: DrawReason::Counting,
                    });
                }
                // A running count takes the place of the fifty-move rule.
                if self.halfmove_clock >= variant.quiet_limit && self.count.is_none() {
                    return Some(Outcome::Draw {
                        reason: DrawReason::FiftyMoves,
                    });
                }
                self.repetition_outcome(variant).or(move_limit)
            }
        }
    }

    /// Under `[points]` a game that would be drawn is won by the side with more points; it stays a
    /// draw when both have as many.
    fn on_points(&self, variant: &Variant, outcome: Outcome) -> Outcome {
        let Some(lead) = self.points_lead(variant).filter(|&lead| lead != 0) else {
            return outcome;
        };
        if !matches!(outcome, Outcome::Draw { .. }) {
            return outcome;
        }
        Outcome::Win {
            winner: if lead > 0 { Color::White } else { Color::Black },
            reason: WinReason::Points,
        }
    }

    /// Under `[points]`: how far White is ahead, in tenths of a point (negative: Black is).
    pub fn points_lead(&self, variant: &Variant) -> Option<i64> {
        let rules = variant.points.as_ref()?;
        let [white, black] = self.tally(variant);
        Some((i64::from(white) - i64::from(black)) * 10 - i64::from(rules.second_tenths))
    }

    /// Under `[points]`: the points of White and Black, without the head start of the second player.
    pub(crate) fn tally(&self, variant: &Variant) -> [u32; 2] {
        match &variant.points {
            Some(rules) if rules.counts == PointsCount::Kept => [Color::White, Color::Black].map(|color| {
                self.board
                    .pieces()
                    .filter(|(_, piece)| piece.color == color)
                    .fold(0, |sum: u32, (_, piece)| sum.saturating_add(rules.worth(piece)))
            }),
            _ => self.points,
        }
    }

    /// What this game brings White and Black in a match of several games (`[points]`, roadmap 27):
    /// the points they scored. A win because the other side gave up or ran out of time also brings what
    /// taking its royal pieces would have, so that leaving never costs less than losing on the board.
    pub fn match_points(&self, variant: &Variant) -> [u32; 2] {
        let mut points = self.points;
        if let Some(rules) = &variant.points
            && let Some(Outcome::Win {
                winner,
                reason: WinReason::Resignation | WinReason::Timeout,
            }) = self.outcome
        {
            let royals = self
                .board
                .pieces()
                .filter(|(_, piece)| piece.color != winner)
                .flat_map(|(_, piece)| piece.members())
                .filter(|&kind| variant.kind(kind).royal)
                .filter_map(|kind| rules.values.get(usize::from(kind.0)))
                .fold(rules.bonus, |sum, &value| sum.saturating_add(value));
            let scored = &mut points[winner.index()];
            *scored = scored.saturating_add(royals);
        }
        points
    }

    /// The win of a side that has a goal piece in its goal zone, the side that just moved
    /// (`mover`) first.
    fn goal_reached(&self, variant: &Variant, mover: Color) -> Option<Outcome> {
        let goal = variant.goal()?;
        let players = variant.players();
        let start = mover.index();
        let there = |board: &Board, color: Color| {
            board.pieces().any(|(square, piece)| {
                piece.color == color
                    && !piece.is_down()
                    && goal.kinds[usize::from(piece.kind.0)]
                    && variant.in_zone(goal.zone, color, square)
            })
        };
        if goal.reply && there(&self.board, Color::White) {
            // White had one turn more: Black may still get there with the next one.
            if there(&self.board, Color::Black) {
                return Some(Outcome::Draw {
                    reason: DrawReason::BothGoals,
                });
            }
            if self.to_move == Color::Black && self.may_reach_goal(variant, goal) {
                return None;
            }
        }
        (0..players.len())
            .map(|offset| players[(start + offset) % players.len()])
            .find(|&color| there(&self.board, color))
            .map(|winner| Outcome::Win {
                winner,
                reason: WinReason::Goal,
            })
    }

    /// Whether the side to move has a move that brings one of its pieces into its goal.
    fn may_reach_goal(&self, variant: &Variant, goal: &Goal) -> bool {
        let color = self.to_move;
        self.legal_moves(variant).iter().any(|mv| {
            !mv.is_in_place()
                && variant.in_zone(goal.zone, color, mv.to)
                && self
                    .board
                    .get(mv.from)
                    .is_some_and(|piece| goal.kinds[usize::from(piece.kind.0)])
        })
    }

    /// Whether `color` still has what it must not lose: a royal piece, or any piece under
    /// `capture_all`.
    fn has_royal(&self, variant: &Variant, color: Color) -> bool {
        self.board
            .standing_of(color)
            .any(|(_, piece)| variant.holds_vital(*piece))
    }

    /// Remembers the current position for the repetition rule, and the turn `event` that led to it.
    /// Positions before a capture can never come back unless pieces can be dropped again, so the
    /// list restarts there.
    fn record_position(&mut self, variant: &Variant, event: Option<&MoveEvent>) {
        let taken = event.is_some_and(|event| event.captured.is_some() || !event.destroyed.is_empty())
            && variant.drops.is_none();
        let by = event.map(|event| event.color);
        if variant.repetition > 0 {
            if taken {
                self.positions.clear();
            }
            self.positions.push(Passed {
                hash: self.position_hash(variant),
                by,
                checks: match by {
                    Some(by) if variant.perpetual.is_some() => repetition::checks_by(variant, &self.board, by),
                    _ => 0,
                },
            });
        }
        if variant.perpetual.as_ref().is_some_and(|rules| rules.by_sight) {
            // With more than two players somebody may not know of the capture: nothing is forgotten.
            if taken && self.players <= 2 {
                self.trail.clear();
            }
            self.trail.push(Turn {
                by,
                own: by.map_or(0, |by| repetition::own_key(&self.board, by)),
                quiet: event.is_some_and(repetition::is_quiet),
                board: Arc::new(self.board.clone()),
            });
        }
    }

    /// Zobrist-style hash of everything that decides the future of the game: the pieces, their
    /// first-move rights where those matter, the side to move, a usable en passant square, and
    /// the map when it can change.
    /// Keys come from a fixed mixing function, so the hash is the same on every run.
    fn position_hash(&self, variant: &Variant) -> u64 {
        let mut hash = match self.to_move {
            Color::White => 0,
            Color::Black => 0x9E37_79B9_7F4A_7C15,
            other => mix(0x9E37_79B9_7F4A_7C15_u64.wrapping_add(other.index() as u64)),
        };
        for (square, piece) in self.board.pieces() {
            let unmoved =
                !piece.moved && (variant.quick(piece.kind).first_move || self.may_still_castle(variant, square, piece));
            let key = u64::from(piece.is_down()) << 41
                | u64::from(piece.origin.is_some()) << 40
                | (self.board.index(square) as u64) << 24
                | u64::from(piece.kind.0) << 8
                | (piece.color.index() as u64) << 1
                | u64::from(unmoved);
            hash ^= mix(key.wrapping_add(0xA24B_AED4_963E_E407));
            for (slot, rider) in (1u64..).zip(piece.cargo.iter()) {
                hash ^= mix((slot << 48 | key).wrapping_add(u64::from(rider.0) << 8 ^ 0x510E_527F_ADE6_82D1));
            }
        }
        for (side, hand) in (0u64..).zip(&self.hands) {
            for (kind, &count) in (0u64..).zip(hand) {
                if count > 0 {
                    hash ^= mix((side << 32 | kind << 8 | u64::from(count)).wrapping_add(0xBB67_AE85_84CA_A73B));
                }
            }
        }
        if variant.checks_to_win > 0 {
            hash ^=
                mix((u64::from(self.checks[0]) << 8 | u64::from(self.checks[1])).wrapping_add(0x6A09_E667_F3BC_C909));
        }
        if variant.map_may_change() {
            for (index, &tile) in self.board.tiles().iter().enumerate() {
                if tile != 0 {
                    hash ^= mix(((index as u64) << 8 | u64::from(tile)).wrapping_add(0x1F83_D9AB_FB41_BD6B));
                }
            }
            if variant.portals_move() {
                hash ^= mix(u64::from(self.board.portal_stop()).wrapping_add(0x9B05_688C_2B3E_6C1F));
            }
        }
        if let Some(far) = self.far_en_passant {
            hash ^= mix((self.board.index(far.target) as u64).wrapping_add(0x5BE0_CD19_137E_2179));
        }
        if let Some(en_passant) = self.en_passant {
            // The square only matters when a capture onto it actually exists.
            let usable = movegen::candidates_for(variant, &self.board, self.en_passant, None, self.to_move)
                .iter()
                .any(|candidate| matches!(candidate.how, How::EnPassant { .. }));
            if usable {
                hash ^= mix((self.board.index(en_passant.target) as u64).wrapping_add(0x3C79_AC49_2BA7_B653));
            }
        }
        hash
    }
}

impl GameState {
    /// True when the unmoved `piece` on `square` still has an unmoved castling counterpart of
    /// its colour on the same rank. Pieces in between do not matter: the right is what counts.
    fn may_still_castle(&self, variant: &Variant, square: Square, piece: Piece) -> bool {
        if !variant.quick(piece.kind).castles {
            return false;
        }
        let kind = variant.kind(piece.kind);
        self.board.standing_of(piece.color).any(|(other_square, other)| {
            if other_square.rank != square.rank
                || other_square == square
                || other.moved
                || !variant.quick(other.kind).castles
            {
                return false;
            }
            let other_kind = variant.kind(other.kind);
            (kind.castling && other_kind.castle_partner) || (kind.castle_partner && other_kind.castling)
        })
    }
}

/// True when `candidate` takes an enemy piece on `believed` outside the squares `fog` hides.
pub(crate) fn takes_in_sight(believed: &Board, fog: Option<&Unseen>, candidate: &Candidate) -> bool {
    candidate.takes(believed) && !fog.is_some_and(|fog| fog.contains(candidate.taken_on()))
}

/// True when `candidate` takes a royal piece the mover sees (see [`takes_in_sight`]).
fn takes_royal_in_sight(variant: &Variant, believed: &Board, fog: Option<&Unseen>, candidate: &Candidate) -> bool {
    takes_in_sight(believed, fog, candidate)
        && believed
            .get(candidate.taken_on())
            .is_some_and(|piece| variant.holds_royal(piece))
}

/// The squares a jump goes over between its start and its landing, in order.
fn jump_path(variant: &Variant, candidate: &Candidate) -> Vec<Square> {
    let How::Jump { step, .. } = candidate.how else {
        return Vec::new();
    };
    variant
        .straight_way(candidate.from, candidate.to, step, candidate.piece.color)
        .unwrap_or_default()
}

/// True when the jump `candidate` goes over or lands on one of `squares`.
fn crosses_any(variant: &Variant, candidate: &Candidate, squares: &[Square]) -> bool {
    !squares.is_empty()
        && (squares.contains(&candidate.to)
            || jump_path(variant, candidate)
                .iter()
                .any(|square| squares.contains(square)))
}

/// How many pieces the jump `candidate` takes by itself: more than one for a long leap.
fn pieces_jumped(variant: &Variant, board: &Board, candidate: &Candidate) -> usize {
    jump_path(variant, candidate)
        .iter()
        .filter(|&&square| {
            board
                .get(square)
                .is_some_and(|piece| piece.color != candidate.piece.color)
        })
        .count()
}

/// Under `max_capture`: the most pieces a chain that starts with the jump `candidate` can take,
/// `struck` being the squares where the chain has taken pieces already.
fn chain_length(variant: &Variant, board: &Board, candidate: &Candidate, struck: &[Square]) -> usize {
    let mut next = board.clone();
    let mut struck = struck.to_vec();
    let mut taken = 0;
    for square in jump_path(variant, candidate) {
        if board
            .get(square)
            .is_some_and(|piece| piece.color != candidate.piece.color)
        {
            next.set(square, None);
            struck.push(square);
            taken += 1;
        }
    }
    // A piece turned up by its jump does not go on.
    if candidate.piece.is_down() {
        return taken;
    }
    let mut piece = candidate.piece;
    piece.moved = true;
    next.set(candidate.from, None);
    next.set(candidate.landing, Some(piece));
    let rest = movegen::candidates_from(variant, &next, None, None, candidate.landing)
        .iter()
        .filter(|then| matches!(then.how, How::Jump { .. }) && !crosses_any(variant, then, &struck))
        .map(|then| chain_length(variant, &next, then, &struck))
        .max()
        .unwrap_or(0);
    taken + rest
}

/// SplitMix64 finalizer.
pub(crate) fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// True when any royal piece of `color` could be captured by the other side.
pub(crate) fn royal_attacked(variant: &Variant, board: &Board, color: Color) -> bool {
    board.standing_of(color).any(|(square, piece)| {
        variant.holds_royal(*piece) && movegen::is_attacked(variant, board, square, color.opposite())
    })
}

/// The rule with `again` whose step brings `piece` from `from` to `to`, with that step and whether it
/// runs turned from there (see [`crate::Geometry::turn`]).
fn step_again(variant: &Variant, piece: Piece, from: Square, to: Square) -> Option<(Again, (i8, i8), bool)> {
    let start = variant.abroad(piece.color, from);
    variant.kind(piece.kind).rules.iter().find_map(|rule| {
        let again = rule.again?;
        rule.vectors.iter().find_map(|&(df, dr)| {
            let step = variant.orient(piece.color, df, dr);
            let (_, turned) = variant.stride(from, step, start).filter(|(at, _)| *at == to)?;
            Some((again, step, turned))
        })
    })
}

/// Whether `candidate` may be the second step of a piece whose first one began on `start`.
fn is_second_step(variant: &Variant, start: Square, candidate: &Candidate) -> bool {
    let (piece, from, to) = (candidate.piece, candidate.from, candidate.to);
    match step_again(variant, piece, start, from) {
        Some((Again::Any, ..)) => step_again(variant, piece, from, to).is_some(),
        // On along the line, or back.
        Some((Again::Line, (df, dr), turned)) => [(df, dr), (-df, -dr)]
            .into_iter()
            .any(|step| variant.stride(from, step, turned).is_some_and(|(at, _)| at == to)),
        None => false,
    }
}

/// The en passant state left behind by `candidate`: a straight two-rank slide of an
/// `en_passant` piece exposes the square it skipped.
/// `forward` is the mover's step forward: with more than two players it may run along a rank.
fn double_step(can_be_taken: bool, candidate: &Candidate, forward: (i8, i8)) -> Option<EnPassant> {
    let (from, to) = (candidate.from, candidate.to);
    let delta = (
        i16::from(to.file) - i16::from(from.file),
        i16::from(to.rank) - i16::from(from.rank),
    );
    let straight_two = (from.file == to.file && from.rank.abs_diff(to.rank) == 2)
        || delta == (2 * i16::from(forward.0), 2 * i16::from(forward.1));
    // A pawn that left through a portal skipped nothing.
    if can_be_taken && straight_two && candidate.landing == to && matches!(candidate.how, How::Slide { .. }) {
        Some(EnPassant {
            target: Square {
                file: from.file.midpoint(to.file),
                rank: from.rank.midpoint(to.rank),
            },
            victim: to,
        })
    } else {
        None
    }
}

/// Counts the leaf positions `depth` plies below `state`. A finished game has no moves.
pub fn perft(variant: &Variant, state: &GameState, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let moves = state.legal_moves(variant);
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut nodes = 0;
    for mv in &moves {
        let mut next = state.clone();
        // Every generated move is legal, so a failure here would be a movegen bug; such a branch counts as 0.
        if next.apply(variant, mv).is_ok() {
            nodes += perft(variant, &next, depth - 1);
        }
    }
    nodes
}

/// Whether `mv` gives the turn away (`pass`).
fn is_pass(mv: &Move) -> bool {
    mv.action.as_deref() == Some(PASS_ACTION)
}
