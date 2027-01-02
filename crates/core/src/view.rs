//! What one player is allowed to know. Everything that leaves the authority goes through [`view_for`].

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::ambush;
use crate::board::{Board, LastEnemy};
use crate::facedown::{FaceDown, NOBODY, face_down};
use crate::game::{Count, DUCK_ACTION, GameState, MoveEvent, Outcome, STOP_ACTION};
use crate::movegen::{self, EnPassant, How};
use crate::types::{Color, Move, Square};
use crate::variant::{PointsCount, Portal, Variant};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ViewCell {
    /// The player cannot see this square.
    Fog,
    Empty,
    /// `kind` is the piece id. `hidden` marks a piece in ambush: one of your own, or an enemy one
    /// that your pieces have detected.
    Piece {
        color: Color,
        kind: String,
        hidden: bool,
    },
}

/// Your last move ran into an enemy piece in ambush.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Collision {
    /// Where your piece ended up; its starting square when it could not move at all.
    pub landed: Square,
    /// The square of the piece that stopped it. That piece is no longer in ambush.
    pub blocker: Square,
}

/// Your turn is not over: the piece on `square` may move again, or, when `may_stop`, you stop
/// with `square square *stop` (the last of `legal_moves`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Continuation {
    pub square: Square,
    /// Moves left in this turn.
    pub moves_left: u8,
    /// The turn may end here (the stop action is legal). False for the extra move a piece that
    /// `moves_again` must play after a capture, and in a chain of captures.
    pub may_stop: bool,
    /// A chain of captures (`chain_captures`): the piece must jump over and take another piece.
    pub chain: bool,
    /// A turn of several moves (`moves_per_turn`, roadmap 20): any piece may make the next one,
    /// and `square` is only where the last one ended.
    pub any_piece: bool,
    /// Under `max_capture`: the squares where this chain has taken pieces so far. They look empty,
    /// but no jump may cross them before the chain is over.
    pub struck: Vec<Square>,
    /// The pieces that shared `square` leave it one by one (roadmap 23).
    pub deploy: bool,
    /// Under `deploy`: the pieces still on `square` that have moved this turn (piece ids).
    pub spent: Vec<String>,
    /// Set when the piece may take its second step (a lion, roadmap 24): where the first one
    /// started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub again: Option<Square>,
    /// The moves are made: the side puts the duck somewhere (`VariantInfo.duck`, roadmap 45).
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub duck: bool,
    /// An item made the turn longer (roadmap 63): no royal piece you see is taken in it.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub spares_royals: bool,
}

/// The pieces on board of a carrier in `cells` (roadmap 23). Whoever sees the carrier sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Carried {
    pub square: Square,
    /// Piece ids.
    pub pieces: Vec<String>,
}

/// Pieces of one kind in a hand, under `[drops]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct HandPiece {
    /// Piece id.
    pub kind: String,
    pub count: u8,
}

/// What one player may drop, in a game of teams (bughouse).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlayerHand {
    pub color: Color,
    pub pieces: Vec<HandPiece>,
}

/// A piece on the board that promoted, under `[drops]`: once taken it goes to the hand of the
/// other side as `from`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Promoted {
    pub square: Square,
    /// Piece id.
    pub from: String,
}

/// What your copying pieces may borrow right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Copying {
    /// The enemy piece you saw make the last move, which a piece that `copies = "last_enemy_mover"`
    /// moves like. Absent when you did not see it (or there was none yet): it then moves with its
    /// own rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub last_enemy: Option<String>,
    /// The enemy kinds in sight, which a piece that `copies = "enemy_kinds"` moves like.
    pub enemy_kinds: Vec<String>,
}

/// The game as seen by `perspective`. `cells` is indexed like the board: `rank * width + file`, a1 first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlayerView {
    /// Variant id.
    pub variant: String,
    pub width: u8,
    pub height: u8,
    pub perspective: Color,
    pub to_move: Color,
    pub ply: u32,
    pub cells: Vec<ViewCell>,
    /// True when the side to move is in check. Only `checkmate` variants have check, and those
    /// have neither fog nor ambush, so this is public information.
    pub in_check: bool,
    /// Empty unless it is this player's turn.
    pub legal_moves: Vec<Move>,
    /// The map tile under each square, indexed like `cells`; values index `VariantInfo::tiles`.
    /// The map is public: fog never covers it.
    pub tiles: Vec<u8>,
    /// Where the portals are now, when they move (`VariantInfo::portal_cycle`); otherwise they are
    /// where `VariantInfo::portals` says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub portals: Option<Vec<Portal>>,
    /// Under `bikjang`: the royal pieces face each other, so the side to move parts them or passes
    /// and draws. Public: such a variant has neither fog nor ambush.
    pub facing: bool,
    /// The ply at which the map changes next: a terrain event, or the portals moving on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub next_terrain_change: Option<u32>,
    /// The move this player asked for, even when it was cut short (see `collision`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub my_last_move: Option<Move>,
    /// Where the piece of `my_last_move` ended up: its target, the other end of a portal, or the
    /// square where it was stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub my_last_landing: Option<Square>,
    /// Set when `my_last_move` ran into a concealed piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub collision: Option<Collision>,
    /// Hidden while the game is running under fog, and whenever the piece that moved is
    /// concealed from this player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub opponent_last_move: Option<Move>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub outcome: Option<Outcome>,
    /// Squares of the pieces in `cells` that have never moved (castling, first-move rules). Always
    /// lists your own; enemy pieces only when the variant has neither fog nor ambush, because
    /// otherwise this would tell when a piece you could not see had moved.
    pub unmoved: Vec<Square>,
    /// The en passant capture the side to move may make. Only without fog and ambush.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub en_passant: Option<EnPassant>,
    /// Half-moves since the last capture or pawn move (fifty-move rule). Only without fog and
    /// ambush: under fog it would reveal unseen captures and pawn moves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub halfmove_clock: Option<u32>,
    /// Set when it is your turn and one of your pieces may move again in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub continuation: Option<Continuation>,
    /// Squares where pieces of yours were taken (or blown up) since your last turn, in the order
    /// it happened. You see your own pieces anyway: this only says where the enemy struck.
    pub lost: Vec<Square>,
    /// Only in variants with copying pieces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub copying: Option<Copying>,
    /// Games of more than two players: the players who are out (no royal piece left, no move,
    /// resigned or out of time), in turn order. Public: the turn skips them for everyone to see.
    pub out: Vec<Color>,
    /// Under `checks_to_win` (roadmap 21): how many times White and Black have checked the
    /// opponent. Public: such a variant has neither fog nor ambush. Empty otherwise.
    pub checks: Vec<u8>,
    /// Under `[drops]` (roadmap 22): the pieces you may drop, in the order of the variant's piece
    /// list. Empty otherwise.
    pub hand: Vec<HandPiece>,
    /// The ids of the items you carry (roadmap 51), in the order you got them; `Variant::items` says
    /// what each does. Nobody is told what the opponent carries, not even once the game is over.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
    pub items: Vec<String>,
    /// Under `[drops]`: the pieces the opponent may drop. Absent while something may be hidden
    /// from you (fog, ambush, cover): what they dropped out of your sight would show in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub opponent_hand: Option<Vec<HandPiece>>,
    /// Under `[drops]`: the pieces in `cells` that promoted. Yours always; enemy ones only when
    /// nothing may be hidden from you.
    pub promoted: Vec<Promoted>,
    /// The count of the counting rule (`[counting]`, makruk) while one runs. Public: such a
    /// variant has neither fog nor ambush.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub count: Option<Count>,
    /// The pieces on board of the carriers in `cells` (roadmap 23).
    pub carried: Vec<Carried>,
    /// Set when anti-air fire hit the aircraft of `my_last_move`: over this square. Nothing says
    /// where the gun stands, and the opponent is not told under fog.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub shot_down: Option<Square>,
    /// Under `[points]` (roadmap 25): what White and Black have scored, as far as you know. Under
    /// fog the aircraft your guns shot down are missing from your own points until the game is
    /// over, because nothing tells you of them. Where the points are for the pieces a side still has
    /// (`PointsInfo.counts`), those. Empty in other variants.
    pub points: Vec<u32>,
    /// Under `[[lineups]]` (roadmap 26): the side to move has yet to choose how its pieces stand,
    /// with one of the `arrange` actions of its `legal_moves`. The game has not begun.
    pub arranging: bool,
    /// Under `[[lineups]]`: the ids of the ways the sides chose to set their pieces out so far,
    /// Black's before White's. Known to both sides, under fog and ambush as well (roadmap 33).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
    pub lineups: Vec<String>,
    /// Under `pass` (janggi): the player before the side to move gave its turn away, so that another
    /// pass ends the game. Always false where something may be hidden from you: that nothing moved
    /// out of your sight is not for you to know.
    pub passed: bool,
    /// In the last game of a match for points (roadmap 27): what White and Black of this game
    /// brought from the earlier ones, known to both, so that this game only counts toward the total
    /// (roadmap 30). Empty otherwise; the host fills it in, [`view_for`] leaves it empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<u32>>", optional))]
    pub earlier_points: Vec<u32>,
    /// Under `facedown` (roadmap 44): which pieces in `cells` lie face down, and what you know of
    /// what lies under them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub facedown: Option<FaceDown>,
    /// In a game of teams with drops (`VariantInfo::partners`, roadmap 46): what every player holds,
    /// in turn order. Nothing is hidden there.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<PlayerHand>>", optional))]
    pub hands: Vec<PlayerHand>,
}

/// Which squares `color` sees, indexed like the board. Without fog everything is visible. With fog
/// a side sees the squares of its own pieces, every square one of its pieces can move to (teleports
/// aside), whether or not it is that side's turn, the enemy pieces it could take but for their
/// immunity, and the squares within the `sight` of its pieces (or of the tile they stand on, when
/// that is larger).
///
/// This works on the board as given: pass the board `color` believes in when pieces may be in
/// ambush ([`view_for`] does).
pub fn visible_squares(variant: &Variant, board: &Board, color: Color) -> Vec<bool> {
    visible_with(variant, board, None, color)
}

/// Like [`visible_squares`], with the en passant capture available to `color`: both its target
/// square and the pawn it would remove are seen.
pub(crate) fn visible_with(variant: &Variant, board: &Board, en_passant: Option<EnPassant>, color: Color) -> Vec<bool> {
    vision(variant, board, en_passant, color, false)
}

/// `board` as `color` sees it: its own pieces, and the enemy pieces in its sight. The map is public.
pub(crate) fn seen_board(variant: &Variant, board: &Board, color: Color) -> Board {
    let mut seen = ambush::believed_board(variant, board, color).into_owned();
    if variant.fog {
        let visible = visible_with(variant, &seen, None, color);
        let hidden: Vec<Square> = seen
            .pieces()
            .filter(|(square, piece)| piece.color != color && !visible[seen.index(*square)])
            .map(|(square, _)| square)
            .collect();
        for square in hidden {
            seen.set(square, None);
        }
    }
    seen
}

/// What decides what the copying pieces of `color` may borrow: like [`visible_squares`], but the
/// copying pieces see with their own rules only. It is never more than what the view shows.
pub(crate) fn visible_to_copy(variant: &Variant, board: &Board, color: Color) -> Vec<bool> {
    vision(variant, board, None, color, true)
}

fn vision(variant: &Variant, board: &Board, en_passant: Option<EnPassant>, color: Color, own_rules: bool) -> Vec<bool> {
    if !variant.fog {
        return vec![true; board.area()];
    }
    let mut visible = vec![false; board.area()];
    for (from, piece) in board.pieces() {
        if piece.color != color {
            // An enemy piece in ambush (or under cover) that is still on this board has been
            // detected, which shows it even where the fog would cover it.
            if ambush::is_secretive(variant, board, from, piece) {
                visible[board.index(from)] = true;
            }
            continue;
        }
        visible[board.index(from)] = true;
        let sight = variant
            .kind(piece.kind)
            .sight
            .max(variant.tile_kind(board.tile(from)).sight);
        if sight > 0 {
            for square in board.squares() {
                if variant.reach_apart(square, from) <= sight {
                    visible[board.index(square)] = true;
                }
            }
        }
        for candidate in movegen::vision_candidates_from(variant, board, en_passant, from, own_rules) {
            // A portal shows both of its ends.
            visible[board.index(candidate.to)] = true;
            visible[board.index(candidate.landing)] = true;
            if let How::EnPassant { victim } | How::Jump { victim, .. } = candidate.how {
                visible[board.index(victim)] = true;
            }
        }
    }
    visible
}

/// Builds the view of `perspective`. Once the game is over the whole board is revealed.
pub fn view_for(variant: &Variant, state: &GameState, perspective: Color) -> PlayerView {
    build(variant, state, perspective, false)
}

/// The view of `perspective` with nothing hidden, without moves to play: how a position of a
/// game looked, to go over the game **once it is over** (the authority must not send it while the
/// game runs). Fog, ambush and cover are lifted as [`view_for`] lifts them at the end of a game.
pub fn revealed_view(variant: &Variant, state: &GameState, perspective: Color) -> PlayerView {
    let mut view = build(variant, state, perspective, true);
    view.legal_moves.clear();
    view.continuation = None;
    view
}

/// The game as somebody sees it who only watches it (roadmap 39), from the side of `perspective`.
/// Where nothing is hidden, and once the game is over, that is everything. In a game that hides
/// something a watcher could tell a player what the other one sees, so they see what every player
/// can work out alone: the map, whose turn it is, and without fog the pieces that are not in ambush.
/// With `shown`, for a player who lets others look over their shoulder, they see what `perspective`
/// does. A watcher never gets a move to play.
pub fn watched_view(variant: &Variant, state: &GameState, perspective: Color, shown: bool) -> PlayerView {
    let game_over = state.outcome.is_some();
    if shown || game_over || !variant.hides() {
        let mut view = build(variant, state, perspective, false);
        view.legal_moves.clear();
        view.continuation = None;
        // What a player carries is theirs to know: the other player is never told.
        if !shown {
            view.items.clear();
        }
        // What a player took face down is theirs to know.
        if variant.facedown && !shown && !game_over {
            let everywhere = vec![true; state.board.area()];
            view.facedown = face_down(variant, state, &state.board, &everywhere, None, true, false);
        }
        return view;
    }
    let board = &state.board;
    let in_sight: Vec<bool> = board
        .squares()
        .map(|square| {
            let open = |piece| !ambush::is_secretive(variant, board, square, piece);
            !variant.fog && board.get(square).is_none_or(open)
        })
        .collect();
    let cells = board
        .squares()
        .map(|square| match board.get(square) {
            _ if variant.fog => ViewCell::Fog,
            Some(piece) if !ambush::is_secretive(variant, board, square, piece) => ViewCell::Piece {
                color: piece.color,
                kind: variant.kind(piece.kind).id.clone(),
                hidden: false,
            },
            _ => ViewCell::Empty,
        })
        .collect();
    // Every field by name: what is added to a view later has to be thought about here.
    PlayerView {
        variant: variant.id.clone(),
        width: board.width(),
        height: board.height(),
        perspective,
        to_move: state.to_move,
        ply: state.ply,
        cells,
        in_check: false,
        legal_moves: Vec::new(),
        tiles: board.tiles().to_vec(),
        portals: moving_portals(variant, state),
        facing: false,
        next_terrain_change: variant.next_terrain_change(state.ply),
        my_last_move: None,
        my_last_landing: None,
        collision: None,
        opponent_last_move: None,
        outcome: None,
        unmoved: Vec::new(),
        en_passant: None,
        halfmove_clock: None,
        continuation: None,
        lost: Vec::new(),
        copying: None,
        out: players_out(variant, state),
        checks: Vec::new(),
        hand: Vec::new(),
        items: Vec::new(),
        opponent_hand: None,
        promoted: Vec::new(),
        count: None,
        carried: Vec::new(),
        shot_down: None,
        points: Vec::new(),
        arranging: state.is_arranging(),
        lineups: lineups_chosen(variant, state),
        passed: false,
        earlier_points: Vec::new(),
        facedown: face_down(variant, state, board, &in_sight, None, false, false),
        hands: Vec::new(),
    }
}

/// Where the portals are now, when they move.
fn moving_portals(variant: &Variant, state: &GameState) -> Option<Vec<Portal>> {
    variant
        .portals_move()
        .then(|| variant.portals_at(state.board.portal_stop()).to_vec())
}

/// The players who are out of a game of more than two, in turn order.
fn players_out(variant: &Variant, state: &GameState) -> Vec<Color> {
    if variant.players().len() == 2 {
        return Vec::new();
    }
    let out = |color: &Color| !state.in_game(variant, *color);
    variant.players().iter().copied().filter(out).collect()
}

fn lineups_chosen(variant: &Variant, state: &GameState) -> Vec<String> {
    state.lineups(variant).iter().map(|lineup| lineup.id.clone()).collect()
}

fn build(variant: &Variant, state: &GameState, perspective: Color, reveal: bool) -> PlayerView {
    let game_over = state.outcome.is_some();
    // Everything is shown once the game is over, or when the authority asks for it after the end.
    let reveal = reveal || game_over;
    // While the game runs, everything is derived from the board this player believes in: the
    // true board without the enemy pieces concealed from them.
    let board = if reveal {
        Cow::Borrowed(&state.board)
    } else {
        ambush::believed_board(variant, &state.board, perspective)
    };
    let visible = if reveal {
        vec![true; board.area()]
    } else {
        // Only the side to move can capture en passant.
        let en_passant = state.en_passant.filter(|_| state.to_move == perspective);
        visible_with(variant, &board, en_passant, perspective)
    };

    let cells: Vec<ViewCell> = board
        .squares()
        .zip(&visible)
        .map(|(square, &seen)| match (seen, board.get(square)) {
            (false, _) => ViewCell::Fog,
            (true, None) => ViewCell::Empty,
            (true, Some(piece)) => ViewCell::Piece {
                // Nobody knows whose a covered piece is (banqi).
                color: if variant.covered.is_some() && piece.is_down() && !reveal {
                    NOBODY
                } else {
                    piece.color
                },
                kind: variant.kind(piece.kind).id.clone(),
                hidden: piece.hidden,
            },
        })
        .collect();

    // A stop only ends a turn; the move before it is the one that counts.
    let last_event_of = |color: Color| {
        state
            .history
            .iter()
            .rev()
            .find(|event| event.color == color && !only_ends(event))
    };
    let mine = last_event_of(perspective);
    let legal_moves = if state.to_move == perspective {
        state.legal_moves(variant)
    } else {
        Vec::new()
    };
    // Without fog and ambush both players have seen every move, so the game's bookkeeping is public.
    let open = !variant.fog && variant.ambush.is_none();
    // A hand is as public as every drop and capture: nothing may be hidden at all.
    let plain = open && !variant.has_cover();
    let hand = |color: Color| -> Vec<HandPiece> {
        state
            .hands
            .get(color.index())
            .into_iter()
            .flatten()
            .zip(variant.kinds())
            .filter(|(count, _)| **count > 0)
            .map(|(&count, kind)| HandPiece {
                kind: kind.id.clone(),
                count,
            })
            .collect()
    };
    let opponent = if perspective == Color::White {
        Color::Black
    } else {
        Color::White
    };
    let promoted = board
        .pieces()
        .filter(|(square, piece)| {
            (plain || reveal || piece.color == perspective)
                && matches!(cells[board.index(*square)], ViewCell::Piece { .. })
        })
        .filter_map(|(square, piece)| {
            piece.origin.map(|origin| Promoted {
                square,
                from: variant.kind(origin).id.clone(),
            })
        })
        .collect();
    let carried = board
        .pieces()
        .filter(|(square, piece)| {
            !piece.cargo.is_empty() && matches!(cells[board.index(*square)], ViewCell::Piece { .. })
        })
        .map(|(square, piece)| Carried {
            square,
            pieces: piece.cargo.iter().map(|kind| variant.kind(kind).id.clone()).collect(),
        })
        .collect();
    let unmoved = board
        .pieces()
        .filter(|(square, piece)| {
            !piece.moved
                && (open || reveal || piece.color == perspective)
                && matches!(cells[board.index(*square)], ViewCell::Piece { .. })
        })
        .map(|(square, _)| square)
        .collect();
    // The last move of anyone else (with two players: the opponent's).
    let opponent_last_move = state
        .history
        .iter()
        .rev()
        .find(|event| event.color != perspective && !only_ends(event))
        .filter(|event| reveal || (!variant.fog && !event.secret))
        .and_then(displacement);

    PlayerView {
        variant: variant.id.clone(),
        width: board.width(),
        height: board.height(),
        perspective,
        to_move: state.to_move,
        ply: state.ply,
        cells,
        in_check: !game_over && state.check_seen_by(variant, perspective),
        legal_moves,
        tiles: state.board.tiles().to_vec(),
        portals: moving_portals(variant, state),
        facing: state.faces(),
        next_terrain_change: if game_over {
            None
        } else {
            variant.next_terrain_change(state.ply)
        },
        my_last_move: mine.map(|event| event.mv.clone()),
        my_last_landing: mine.map(|event| event.landed),
        collision: mine.and_then(|event| {
            event.revealed.map(|blocker| Collision {
                landed: event.landed,
                blocker,
            })
        }),
        opponent_last_move,
        outcome: state.outcome,
        unmoved,
        en_passant: state.en_passant.filter(|_| open && !game_over),
        halfmove_clock: open.then_some(state.halfmove_clock),
        continuation: state
            .pending
            .filter(|_| !game_over && state.to_move == perspective)
            .map(|pending| Continuation {
                square: pending.square,
                moves_left: pending.moves_left,
                may_stop: pending.may_stop,
                chain: pending.chain,
                any_piece: pending.any_piece,
                struck: state.struck.clone(),
                deploy: pending.deploy,
                spent: pending
                    .spent
                    .iter()
                    .flatten()
                    .map(|&kind| variant.kind(kind).id.clone())
                    .collect(),
                again: pending.again,
                duck: pending.duck,
                spares_royals: pending.spares_royals,
            }),
        lost: losses(state, perspective),
        copying: variant.has_copiers().then(|| {
            let borrowed = state.board.borrowed(perspective);
            let name = |kind: crate::board::KindId| variant.kind(kind).id.clone();
            Copying {
                last_enemy: match borrowed.last_enemy {
                    LastEnemy::Kind(kind) => Some(name(kind)),
                    LastEnemy::NotYet | LastEnemy::Unseen => None,
                },
                enemy_kinds: borrowed.enemy_kinds.iter().map(|&kind| name(kind)).collect(),
            }
        }),
        out: players_out(variant, state),
        checks: if variant.checks_to_win > 0 {
            state.checks.to_vec()
        } else {
            Vec::new()
        },
        hand: hand(perspective),
        items: state.satchel(variant, perspective),
        opponent_hand: (variant.drops.is_some() && !variant.teams && (plain || reveal)).then(|| hand(opponent)),
        promoted,
        count: state.count,
        carried,
        shot_down: mine.and_then(|event| event.shot_down),
        points: known_points(variant, state, perspective, reveal, plain),
        arranging: state.is_arranging(),
        lineups: lineups_chosen(variant, state),
        passed: plain && state.after_pass(),
        earlier_points: Vec::new(),
        facedown: face_down(variant, state, &board, &visible, Some(perspective), plain, reveal),
        // Teams play without fog or ambush.
        hands: variant
            .players()
            .iter()
            .filter(|_| variant.teams)
            .map(|&color| PlayerHand {
                color,
                pieces: hand(color),
            })
            .collect(),
    }
}

/// The points of White and Black as `perspective` knows them (`[points]`); empty without that rule.
/// The points of the other side come from the pieces `perspective` lost, which it always notices.
/// Its own come from its captures, and from the aircraft its guns shot down, which it is not told
/// of under fog. The points of the pieces kept are only told where nothing may be hidden (`plain`),
/// or once the game is over: they would tell of pieces lost or changed out of sight (roadmap 33).
/// So would any points of what a piece taken face down was worth (roadmap 44).
fn known_points(variant: &Variant, state: &GameState, perspective: Color, reveal: bool, plain: bool) -> Vec<u32> {
    let Some(rules) = &variant.points else {
        return Vec::new();
    };
    if !reveal && (variant.facedown || (rules.counts == PointsCount::Kept && !plain)) {
        return Vec::new();
    }
    let mut points = state.tally(variant);
    if variant.fog && !reveal {
        let untold = state
            .history
            .iter()
            .filter(|event| event.color != perspective && event.shot_down.is_some())
            .flat_map(|event| &event.destroyed)
            .filter(|(_, piece)| piece.color != perspective)
            .fold(0u32, |sum, (_, piece)| sum.saturating_add(rules.worth(*piece)));
        let mine = &mut points[perspective.index()];
        *mine = mine.saturating_sub(untold);
    }
    points.to_vec()
}

/// Squares where pieces of `color` were taken or destroyed by the other side since the last turn
/// `color` finished: the moves of the current turn of `color`, if any, are skipped, then the
/// moves of the other side are read back to the previous move of `color`.
fn losses(state: &GameState, color: Color) -> Vec<Square> {
    let mut events = state.history.iter().rev().peekable();
    if state.to_move == color && state.pending.is_some() {
        while events.next_if(|event| event.color == color).is_some() {}
    }
    let mut lost: Vec<Square> = Vec::new();
    for event in events.take_while(|event| event.color != color) {
        let mut squares: Vec<Square> = event
            .captured
            .filter(|piece| piece.color == color)
            .and(event.captured_on)
            .into_iter()
            .chain(
                event
                    .destroyed
                    .iter()
                    .chain(&event.turned)
                    .filter(|(_, piece)| piece.color == color)
                    .map(|(square, _)| *square),
            )
            .collect();
        // Read backwards: the squares of an earlier move go first.
        squares.append(&mut lost);
        lost = squares;
    }
    lost
}

/// What an onlooker saw of a move: where the piece really went. `None` when it did not move.
fn displacement(event: &MoveEvent) -> Option<Move> {
    if event.mv.is_drop() && event.revealed.is_some() {
        // The drop did not happen: the piece is still in hand.
        None
    } else if event.mv.is_fire() {
        // It stayed where it was, but everyone saw what it hit.
        event.captured.map(|_| event.mv.clone())
    } else if event.landed == event.mv.to {
        Some(event.mv.clone())
    } else if event.landed != event.mv.from {
        Some(Move::new(event.mv.from, event.landed))
    } else {
        None
    }
}

/// An action that only ends a turn: the move before it is the one that counts.
fn only_ends(event: &MoveEvent) -> bool {
    matches!(event.mv.action.as_deref(), Some(STOP_ACTION | DUCK_ACTION))
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes the field by reference
fn is_false(value: &bool) -> bool {
    !*value
}
