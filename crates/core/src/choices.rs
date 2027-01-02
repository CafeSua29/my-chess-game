//! What the players choose before a game of a mode (roadmap 28): the pieces that are banned, the
//! armies they built within a budget, and a position set up by hand. [`crate::compose`] takes these
//! [`Choices`] and writes the variant of the game from them.

use serde::{Deserialize, Serialize};

use crate::amounts::MapChoices;
use crate::board::Piece;
use crate::compose::ModeDef;
use crate::error::CoreError;
use crate::game::{GameState, Setup};
use crate::movegen;
use crate::piece::{MoveKind, PieceDef};
use crate::rng::Rng;
use crate::types::{Color, Square};
use crate::variant::Variant;

/// A piece of an army on its starting square, written from White's side whoever brings it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ArmySlot {
    pub square: Square,
    /// Piece id.
    pub piece: String,
}

/// A piece of a position set up by hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlacedPiece {
    pub square: Square,
    pub color: Color,
    /// Piece id.
    pub piece: String,
}

/// A tile of a position set up by hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlacedTile {
    pub square: Square,
    /// Tile id.
    pub tile: String,
}

/// A position to play on from: which pieces stand where, and who moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PositionDef {
    pub pieces: Vec<PlacedPiece>,
    pub to_move: Color,
    /// The tiles of the map, plain squares left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<PlacedTile>>", optional))]
    pub tiles: Vec<PlacedTile>,
}

/// What was chosen before a game, on top of its mode and board. The default is nothing. Written
/// into saved games.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Choices {
    /// Pieces nobody brings: they are not drawn, and an army that has one is refused.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bans: Vec<String>,
    /// The armies of the players in turn order; empty: those of the mode.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub armies: Vec<Vec<ArmySlot>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<PositionDef>,
    /// Portals as they were drawn before roadmap 28, each facing its other end across the middle,
    /// for the games saved then.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_portals: bool,
    /// A shuffled back rank castles as before roadmap 32, the king two squares towards the rook,
    /// for the games saved then.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_castling: bool,
    /// The game started from a position of Chess960 (roadmap 32) and castles that way. Only for
    /// a ready-made variant with a FEN.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fischer_castling: bool,
    /// Where fog, ambush or forests hide pieces, the ways to set the pieces out and the points of
    /// the pieces kept of the board's own game were left out before roadmap 33, for the games saved
    /// then.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_lineups: bool,
    /// The map as it was drawn before roadmap 34, the half of each player the image of the
    /// other's, for the games saved then: of a mode, and of a variant with `[scatter]`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_maps: bool,
    /// The rules as they were before roadmap 35, for the games saved then: a hexagon for two is won
    /// by taking the king whatever the mode says, and see [`Variant::with_old_rules`].
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_rules: bool,
    /// Cờ Tư Lệnh with the sea on White's left, as it was before roadmap 38, for the games saved
    /// then: see [`crate::flipped`]. The catalog of `chess-data` keeps those boards.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_sea: bool,
    /// Armies as they were drawn before roadmap 39, when some of them could take a king with the
    /// first move, for the games saved then.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_starts: bool,
    /// Only pieces that leap and slide, without a skill, fight beside those of Cờ Tư Lệnh, as before
    /// roadmap 40, for the games saved then: other pieces were drawn. The catalog of `chess-data`
    /// sees to it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_guests: bool,
    /// Round boards as they were before roadmap 43, for the games saved then: only pieces that leap,
    /// slide and hop were drawn for them, and Byzantine chess was won by checkmate alone. The catalog
    /// of `chess-data` sees to it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_round: bool,
    /// A game with ambush is won by taking the king, whatever its mode says, as before roadmap 50, for
    /// the games saved then.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub legacy_ambush: bool,
    /// How much of its map the game has (roadmap 36).
    #[serde(skip_serializing_if = "MapChoices::is_empty")]
    pub map: MapChoices,
    /// The pieces left out of the start position, by their squares (roadmap 45): see
    /// [`Variant::with_handicap`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub handicap: Vec<Square>,
}

impl Choices {
    /// Nothing was chosen: the game is what its mode, board and seed say.
    pub fn is_empty(&self) -> bool {
        *self == Choices::default()
    }

    /// Whether the players brought or banned nothing, however old the game is.
    pub fn brings_nothing(&self) -> bool {
        self.bans.is_empty() && self.armies.is_empty() && self.position.is_none() && self.handicap.is_empty()
    }
}

/// Budgets offered for an army, in percent of what the ordinary army of the board costs.
pub const ARMY_BUDGETS: [u32; 4] = [70, 100, 130, 170];
/// The budget an army is checked against when none is named.
pub const DEFAULT_BUDGET: u32 = 100;
/// Most copies of a piece in an army, by what it costs: the strongest ones only once or twice.
/// Pieces cheaper than all of these are not limited.
const COPY_LIMITS: [(u32, usize); 3] = [(800, 1), (450, 2), (250, 4)];
/// A piece that starts in the front rank costs at most this: a strong one there would strike before
/// the other side has moved.
pub const FRONT_COST: u32 = 260;

/// How many of a piece that costs `cost` an army may have.
pub fn copy_limit(cost: u32) -> Option<usize> {
    COPY_LIMITS
        .iter()
        .find(|&&(from, _)| cost >= from)
        .map(|&(_, limit)| limit)
}

/// The rules an army is built under.
#[derive(Debug, Clone, PartialEq)]
pub struct Muster<'a> {
    /// The ordinary army of the board, from White's side: its squares are the ones to fill.
    pub home: Vec<(Square, &'a PieceDef)>,
    /// Every square a piece may start on, those of the ordinary army among them.
    pub squares: Vec<Square>,
    /// The squares of `squares` that count as the front: the foremost rank, on a hexagon the cells
    /// of the pawns.
    pub front: Vec<Square>,
    /// The pieces to choose from, besides the royal piece.
    pub pool: Vec<&'a PieceDef>,
    /// What an army may cost.
    pub budget: u32,
    /// The royal piece may start anywhere on the back rank, not only on the square it has.
    pub royal_anywhere: bool,
    /// Squares of the map of the board, with the pieces that cannot stand there (roadmap 33: the
    /// sea of Cờ Tư Lệnh). Empty on a board without a map.
    pub barred: Vec<(Square, Vec<String>)>,
}

/// What `piece` costs in an army, in hundredths of a pawn.
pub fn piece_cost(piece: &PieceDef) -> u32 {
    if piece.royal {
        0
    } else if piece.cost > 0 {
        piece.cost
    } else {
        piece.value
    }
}

/// What an army costs altogether.
pub fn army_cost<'a>(army: impl IntoIterator<Item = &'a PieceDef>) -> u32 {
    army.into_iter()
        .fold(0, |sum, piece| sum.saturating_add(piece_cost(piece)))
}

/// `percent` of `cost`, rounded up to half a pawn.
pub fn budget_of(cost: u32, percent: u32) -> u32 {
    (cost.saturating_mul(percent) / 100).div_ceil(50).saturating_mul(50)
}

impl<'a> Muster<'a> {
    fn find(&self, id: &str) -> Option<&'a PieceDef> {
        self.pool
            .iter()
            .copied()
            .chain(self.home.iter().map(|&(_, piece)| piece))
            .find(|piece| piece.id == id)
    }

    /// Checks `army` against every rule. The message names the first thing that is wrong.
    pub fn check(&self, army: &[ArmySlot], bans: &[String]) -> Result<(), CoreError> {
        let fail = |message: String| Err(CoreError::InvalidData(format!("army: {message}")));
        if army.len() > self.home.len() {
            return fail(format!(
                "it has {} pieces, at most {} allowed",
                army.len(),
                self.home.len()
            ));
        }
        let mut pieces: Vec<&PieceDef> = Vec::with_capacity(army.len());
        for (index, slot) in army.iter().enumerate() {
            if !self.squares.contains(&slot.square) {
                return fail(format!("nothing starts on {}", slot.square));
            }
            if army[..index].iter().any(|other| other.square == slot.square) {
                return fail(format!("two pieces start on {}", slot.square));
            }
            if bans.contains(&slot.piece) {
                return fail(format!("'{}' is banned", slot.piece));
            }
            let Some(piece) = self.find(&slot.piece) else {
                return fail(format!("'{}' cannot be brought to this game", slot.piece));
            };
            if self.is_barred(slot.square, &piece.id) {
                return fail(format!("the '{}' cannot stand on {}", piece.id, slot.square));
            }
            let at_home = self
                .home
                .iter()
                .any(|&(square, own)| square == slot.square && own.id == piece.id);
            if piece.royal && !self.royal_squares().contains(&slot.square) {
                return fail(format!("the '{}' cannot start on {}", piece.id, slot.square));
            }
            if !piece.royal && !at_home && self.in_front(slot.square) && piece_cost(piece) > FRONT_COST {
                return fail(format!(
                    "'{}' costs {} and is too strong for the front rank (at most {FRONT_COST})",
                    piece.id,
                    piece_cost(piece)
                ));
            }
            pieces.push(piece);
        }
        let royals = |list: &mut dyn Iterator<Item = &PieceDef>| list.filter(|piece| piece.royal).count();
        let wanted = royals(&mut self.home.iter().map(|&(_, piece)| piece));
        let found = royals(&mut pieces.iter().copied());
        if found != wanted {
            return fail(format!("it needs {wanted} royal piece, not {found}"));
        }
        for (index, piece) in pieces.iter().enumerate() {
            if pieces[..index].iter().any(|other| other.id == piece.id) {
                continue;
            }
            let copies = pieces.iter().filter(|other| other.id == piece.id).count();
            // The ordinary army is always allowed what it has.
            let own = self.home.iter().filter(|(_, other)| other.id == piece.id).count();
            if let Some(limit) = copy_limit(piece_cost(piece)).map(|limit| limit.max(own))
                && copies > limit
            {
                return fail(format!("'{}' comes {copies} times, at most {limit} allowed", piece.id));
            }
        }
        let cost = army_cost(pieces.iter().copied());
        if cost > self.budget {
            return fail(format!("it costs {cost}, more than the {} allowed", self.budget));
        }
        Ok(())
    }

    /// Whether `square` is one of the front.
    pub fn in_front(&self, square: Square) -> bool {
        self.front.contains(&square)
    }

    /// Whether the piece `id` cannot stand on `square`, for the tile there.
    pub fn is_barred(&self, square: Square, id: &str) -> bool {
        self.barred
            .iter()
            .any(|(at, ids)| *at == square && ids.iter().any(|other| other == id))
    }

    /// Where the royal piece may start: on the back rank of a board of chess, elsewhere only on
    /// the square it has.
    pub fn royal_squares(&self) -> Vec<Square> {
        let own: Vec<Square> = self
            .home
            .iter()
            .filter(|(_, piece)| piece.royal)
            .map(|&(square, _)| square)
            .collect();
        if self.royal_anywhere {
            self.squares.iter().copied().filter(|square| square.rank == 0).collect()
        } else {
            own
        }
    }

    /// The ordinary army of the board, with every banned piece swapped for the one closest to it
    /// in cost.
    pub fn ordinary(&self, bans: &[String]) -> Vec<ArmySlot> {
        self.home
            .iter()
            .filter_map(|&(square, piece)| {
                let chosen = if bans.contains(&piece.id) {
                    self.pool
                        .iter()
                        .copied()
                        .filter(|other| {
                            !bans.contains(&other.id)
                                && piece_cost(other) <= piece_cost(piece)
                                && !self.is_barred(square, &other.id)
                        })
                        .max_by_key(|other| (piece_cost(other), std::cmp::Reverse(&other.id)))?
                } else {
                    piece
                };
                Some(ArmySlot {
                    square,
                    piece: chosen.id.clone(),
                })
            })
            .collect()
    }

    /// An army drawn from `rng`: the royal piece and the front rank of the ordinary army, and
    /// pieces that together cost at least nine tenths of the budget when the pool allows it.
    pub fn draw(&self, bans: &[String], rng: &mut Rng) -> Vec<ArmySlot> {
        let mut best: Vec<ArmySlot> = Vec::new();
        let mut best_cost = 0;
        for _ in 0..24 {
            let army = self.draw_once(bans, rng);
            let cost = army_cost(army.iter().filter_map(|slot| self.find(&slot.piece)));
            if cost > best_cost && self.check(&army, bans).is_ok() {
                best_cost = cost;
                best = army;
            }
            if best_cost.saturating_mul(10) >= self.budget.saturating_mul(9) {
                break;
            }
        }
        if best.is_empty() { self.ordinary(bans) } else { best }
    }

    fn draw_once(&self, bans: &[String], rng: &mut Rng) -> Vec<ArmySlot> {
        let mut army: Vec<(Square, &PieceDef)> = Vec::new();
        let mut open: Vec<Square> = Vec::new();
        for &(square, piece) in &self.home {
            let stays = piece.royal || self.in_front(square);
            if stays && !bans.contains(&piece.id) {
                army.push((square, piece));
            } else {
                open.push(square);
            }
        }
        // Each open square gets about what is left for each, give or take half of it.
        while !open.is_empty() {
            let left = self
                .budget
                .saturating_sub(army_cost(army.iter().map(|&(_, piece)| piece)));
            let share = left / u32::try_from(open.len()).unwrap_or(1).max(1);
            let square = open.swap_remove(rng.index(open.len()));
            let low = share / 2;
            let high = if open.is_empty() {
                left
            } else {
                (share * 7 / 4).min(left)
            };
            let front = self.in_front(square);
            let fits = |piece: &PieceDef, low: u32| {
                let cost = piece_cost(piece);
                cost >= low
                    && cost <= high
                    && (!front || cost <= FRONT_COST)
                    && !bans.contains(&piece.id)
                    && !self.is_barred(square, &piece.id)
                    && copy_limit(cost)
                        .is_none_or(|limit| army.iter().filter(|(_, other)| other.id == piece.id).count() < limit)
            };
            let mut pool: Vec<&PieceDef> = self.pool.iter().copied().filter(|piece| fits(piece, low)).collect();
            if pool.is_empty() {
                pool = self.pool.iter().copied().filter(|piece| fits(piece, 0)).collect();
            }
            if !pool.is_empty() {
                army.push((square, pool[rng.index(pool.len())]));
            }
        }
        army.sort_by_key(|(square, _)| (square.rank, square.file));
        army.into_iter()
            .map(|(square, piece)| ArmySlot {
                square,
                piece: piece.id.clone(),
            })
            .collect()
    }

    /// The piece a bot bans next: one of the strong pieces of the pool nobody has banned yet,
    /// the stronger the likelier. It knows the pool, never the army of its opponent.
    pub fn ban(&self, bans: &[String], rng: &mut Rng) -> Option<&'a str> {
        let mut open: Vec<&PieceDef> = self
            .pool
            .iter()
            .copied()
            .filter(|piece| {
                !bans.contains(&piece.id) && piece_cost(piece) <= self.budget / 2 && self.may_ban(&piece.id)
            })
            .collect();
        open.sort_by_key(|piece| (std::cmp::Reverse(piece_cost(piece)), &piece.id));
        if open.is_empty() {
            return None;
        }
        // The better of two draws from the stronger half.
        let half = open.len().div_ceil(2);
        let pick = rng.index(half).min(rng.index(half));
        open.get(pick).map(|piece| piece.id.as_str())
    }

    /// Whether `id` may be banned: a piece of the pool, but not one the front rank of the ordinary
    /// army is made of (pawns, soldiers): nothing could take their place on so many squares.
    pub fn may_ban(&self, id: &str) -> bool {
        self.pool.iter().any(|piece| piece.id == id && !piece.royal)
            && !self
                .home
                .iter()
                .any(|&(square, piece)| self.in_front(square) && piece.id == id)
    }
}

/// Whether `piece` may be brought to a game of `mode`: a piece that stands on its own feet, without
/// other pieces, zones or tiles the variant would have to have.
pub(crate) fn stands_alone(piece: &PieceDef, fog: bool, checkmate: bool, single_moves: bool) -> bool {
    piece.promotes_to.is_empty() && stands_in_front(piece, fog, checkmate, single_moves)
}

/// Whether `piece` may be drawn for the front rank of a game (roadmap 34): one that stands on its
/// own feet, or one that promotes on the far rank, as pawns do.
pub(crate) fn stands_in_front(piece: &PieceDef, fog: bool, checkmate: bool, single_moves: bool) -> bool {
    !(piece.needs_fog() && !fog)
        && !(single_moves && piece.moves_twice())
        && !piece.royal
        && !piece.immobile
        && !piece.moves.is_empty()
        && piece.promotes_in.is_empty()
        && piece.becomes.is_empty()
        && piece.promotes_on_capture.is_empty()
        && piece.leaves.is_empty()
        && piece.leaves_tile.is_empty()
        && piece.combined_arms().is_none()
        && piece.grants.is_empty()
        && piece
            .moves
            .iter()
            .all(|rule| rule.from_zone.is_empty() && rule.to_zone.is_empty())
        && !(checkmate && piece.capture_royal_only().is_some())
}

/// Whether `piece` finds its way on the board of Cờ Tam Quốc, over the river where the middle file
/// forks and the halves turn round (roadmap 35): it leaps, slides or hops, and nothing it does goes
/// by the straight lines or the back ranks of a rectangle. [`Variant::build`] refuses the others.
pub(crate) fn crosses_seams(piece: &PieceDef) -> bool {
    piece
        .moves
        .iter()
        .all(|rule| matches!(rule.kind, MoveKind::Leap | MoveKind::Slide | MoveKind::Hop))
        && !piece.castling
        && !piece.en_passant
        && !piece.moves.iter().any(|rule| rule.remote.is_some())
        && !piece.withdraws
        && !piece.pinches
        && !piece.approaches
        && !piece.coordinates
        && !piece.pushes
}

/// Whether `piece` finds its way on a round board, over the last sector and the middle (roadmap 41):
/// every way of moving and every skill does since roadmap 43, but for the shots of combined arms.
/// With `old`, for a game from before that ([`Choices::legacy_round`]), only what leaps, slides and
/// hops, without a skill along a line.
pub(crate) fn goes_round(piece: &PieceDef, old: bool) -> bool {
    if !old {
        return !piece.moves.iter().any(|rule| rule.remote.is_some());
    }
    let plain = PieceDef {
        castling: false,
        en_passant: false,
        ..piece.clone()
    };
    crosses_seams(&plain) && !piece.moves.iter().any(|rule| rule.again.is_some())
}

/// Checks a game the players made up: the side to move may not be able to take the royal piece of
/// another at once. With `both`, for armies the players built, nobody may threaten that at the
/// start.
pub fn check_start(variant: &Variant, start: &GameState, both: bool) -> Result<(), CoreError> {
    if variant.win.has_no_royal() {
        return Ok(());
    }
    // Everybody but the side to move can still answer, or be saved by what somebody else does.
    let strikers = variant
        .players()
        .iter()
        .filter(|&&color| both || color == start.to_move);
    for &color in strikers {
        for (square, piece) in start.board.pieces() {
            let other = piece.color;
            if other != color
                && variant.kind(piece.kind).royal
                && movegen::is_attacked(variant, &start.board, square, color)
            {
                let from = attacker(variant, start, color, square);
                return Err(CoreError::InvalidData(format!(
                    "the {} of {other} on {square} can be taken at once{from}: change the pieces or where they stand",
                    variant.kind(piece.kind).id
                )));
            }
        }
    }
    Ok(())
}

/// " by the queen on d1", when a plain move shows who attacks `target`.
fn attacker(variant: &Variant, start: &GameState, color: Color, target: Square) -> String {
    start
        .board
        .pieces()
        .filter(|(_, piece)| piece.color == color)
        .find(|&(square, _)| movegen::destinations_from(variant, &start.board, square).contains(&target))
        .map(|(square, piece)| format!(" by the {} on {square}", variant.kind(piece.kind).id))
        .unwrap_or_default()
}

/// The first state of a game from `position`. A piece counts as not moved yet only where the
/// ordinary set-up of the board, `home`, has the same piece on the same square: a pawn put in the
/// middle of the board has no double step.
pub fn position_start(variant: &Variant, position: &PositionDef, home: &Variant) -> Result<GameState, CoreError> {
    let fail = |message: String| CoreError::InvalidData(format!("position: {message}"));
    let usual = home.initial_board();
    let mut board = variant.initial_board();
    let squares: Vec<Square> = board.squares().collect();
    for square in squares {
        board.set(square, None);
    }
    for placed in &position.pieces {
        if !board.contains(placed.square) {
            return Err(fail(format!("{} is not on the board", placed.square)));
        }
        if board.get(placed.square).is_some() {
            return Err(fail(format!("two pieces stand on {}", placed.square)));
        }
        let kind = variant
            .kind_by_id(&placed.piece)
            .ok_or_else(|| fail(format!("unknown piece '{}'", placed.piece)))?;
        let mut piece = Piece::new(placed.color, kind);
        piece.moved = !(usual.contains(placed.square)
            && usual
                .get(placed.square)
                .is_some_and(|own| own.color == placed.color && home.kind(own.kind).id == placed.piece));
        board.set(placed.square, Some(piece));
    }
    let start = GameState::from_setup(variant, Setup::new(board, position.to_move))?;
    check_start(variant, &start, false)?;
    Ok(start)
}

impl ModeDef {
    /// Whether pieces can be banned from this mode: it draws them, or the players bring theirs.
    pub fn draws_pieces(&self) -> bool {
        self.custom_pieces || !self.mix.is_empty() || self.front
    }
}
