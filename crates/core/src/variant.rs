use std::collections::BTreeMap;
use std::iter::Peekable;
use std::str::Chars;

use serde::{Deserialize, Serialize};

use crate::board::{Board, Cargo, KindId, Piece};
use crate::error::CoreError;
use crate::game::FIFTY_MOVE_LIMIT;
use crate::piece::{Again, Copies, MoveKind, MoveMode, PieceDef, Remote, Turn};
use crate::players::{self, Frame, Geometry, HEX_DIAGONALS, HEX_STEPS, KING_STEPS};
use crate::quick::{Quick, Ways, quick_kinds, quick_ways};
use crate::repetition::{DEFAULT_TIMES, MAX_REPETITION, PerpetualDef, PerpetualInfo, PerpetualRules};
use crate::scatter::ScatterDef;
use crate::tile::{PLAIN_TILE, TileDef, TileInfo, TileKind, TileTargets};
use crate::types::{COLORS, Color, MAX_BOARD_SIZE, MAX_SECTORS, Square, is_piece_id};

/// The tile of the squares that are not part of the board: the cells of a hexagonal grid
/// outside the hexagon, the cut corners of a cross. Nothing enters or crosses it, and pawns
/// promote in front of it as at the edge.
pub const VOID_TILE: &str = "void";

/// The tile that is the duck (`duck = true`, roadmap 45): nothing stands on it or slides through it.
pub const DUCK_TILE: &str = "duck";

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes the field by reference
fn is_false(value: &bool) -> bool {
    !*value
}

/// How a game is won.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum WinCondition {
    /// Capture every royal piece of the opponent. There is no check.
    CaptureRoyal,
    /// Standard chess: a royal piece may never be left attacked; no legal move while in check loses.
    Checkmate,
    /// No piece is royal: take every piece of the opponent (draughts, roadmap 22).
    CaptureAll,
    /// Losing chess (antichess, roadmap 29): no piece is royal, not even the king, and there is no
    /// castling. A side that has lost every piece, or has no move, wins.
    LoseAll,
}

impl WinCondition {
    /// No piece is royal: every piece counts the same (`capture_all`, `lose_all`).
    pub fn has_no_royal(self) -> bool {
        matches!(self, WinCondition::CaptureAll | WinCondition::LoseAll)
    }
}

fn default_max_plies() -> u32 {
    300
}

/// The `[ambush]` table of a variant file. Its presence turns the ambush action on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmbushRules {
    /// How many pieces a side may have in ambush at the same time.
    pub max_hidden: u8,
}

/// The `[drops]` table of a variant file (roadmap 22). Its presence puts captured pieces in the
/// hand of the side that took them, to be dropped on an empty square instead of a move. A kind
/// can never be dropped where it could not move any more (a pawn on its last rank).
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropDef {
    /// Kinds that may not be dropped on a file where the side already has one (the shogi pawn).
    #[serde(default)]
    pub one_per_file: Vec<String>,
    /// Kinds that may not give checkmate by being dropped (the shogi pawn).
    #[serde(default)]
    pub no_mate: Vec<String>,
    /// Kinds that may not be dropped on the first rank of their side (the chess pawn).
    #[serde(default)]
    pub not_first_rank: Vec<String>,
}

/// The drop rules resolved inside a variant; every list is indexed by kind.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DropRules {
    pub one_per_file: Vec<bool>,
    pub no_mate: Vec<bool>,
    pub not_first_rank: Vec<bool>,
    /// For each player and each kind: the squares (indexed like the board) where a piece of that kind
    /// would have no move on an empty board although it has some elsewhere.
    dead: Vec<Vec<Vec<bool>>>,
}

/// Public description of the drop rules: ids of the kinds each restriction is for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DropInfo {
    pub one_per_file: Vec<String>,
    pub no_mate: Vec<String>,
    pub not_first_rank: Vec<String>,
}

/// The `[trade]` table of a variant file (roadmap 24): the pieces of one kind may not be traded off
/// just like that (the lions of chu shogi). See `GameState::trade_allows`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeDef {
    /// The kind the rule is about.
    pub piece: String,
    /// Kinds that do not make up for the trade when they are taken on the way.
    #[serde(default)]
    pub small: Vec<String>,
}

/// The trade rule resolved inside a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TradeRules {
    pub kind: KindId,
    /// Indexed by kind.
    pub small: Vec<bool>,
}

/// Public description of the trade rule, with piece ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TradeInfo {
    pub piece: String,
    pub small: Vec<String>,
}

/// The `[promotions]` table of a variant file (roadmap 24). It takes the place of what the piece
/// files say: only the pieces it names promote, and each piece promotes once.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PromotionsDef {
    /// The zone where pieces promote.
    pub zone: String,
    /// Only a move into the zone, or a capture from or in it, promotes. Otherwise any move that
    /// starts or ends in the zone does.
    #[serde(default)]
    pub on_entry: bool,
    /// Piece id -> what it promotes to.
    pub pieces: BTreeMap<String, String>,
}

/// The `[counting]` table of a variant file (roadmap 22), the counting rule of makruk: once no
/// piece that promotes is left, the weaker side counts its own moves and the game is drawn when
/// it reaches the limit.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountingDef {
    /// The limit while both sides have more than their royal piece, and against a bare royal
    /// piece when none of `pieces` is left.
    pub board: u8,
    /// Piece id -> the limit against a bare royal piece for a side with one of them, and with two
    /// or more. The lowest applies, and the count starts from the number of pieces on the board.
    #[serde(default)]
    pub pieces: BTreeMap<String, [u8; 2]>,
}

/// The counting rule resolved inside a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountingRules {
    pub board: u8,
    /// Indexed by kind: the limits with one and with more pieces of that kind.
    pub limits: Vec<Option<[u8; 2]>>,
}

/// One `[[zones]]` table: a named area that move rules and promotions refer to. The squares are
/// written from White's side; Black gets the mirror image (ranks flipped).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneDef {
    pub id: String,
    /// Squares (`"e1"`) and rectangles given by two corners (`"d1:f3"`).
    pub squares: Vec<String>,
    /// The same squares for everybody, instead of turned towards each player (racing kings, where
    /// both sides run to the eighth rank). Roadmap 45.
    #[serde(default)]
    pub shared: bool,
}

/// One `[[events]]` table: tiles that change during the game. Events depend on the ply alone,
/// so the map evolves the same way in every game of the variant.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventDef {
    /// Happens once, when this ply is reached.
    #[serde(default)]
    pub at_ply: Option<u32>,
    /// Happens again every this many plies.
    #[serde(default)]
    pub every: Option<u32>,
    /// With `every`: the ply of the first occurrence. Defaults to `every`.
    #[serde(default)]
    pub first: Option<u32>,
    /// `[square, tile id]` pairs; `"plain"` turns a square back into an ordinary one.
    pub set: Vec<[String; 2]>,
}

/// The two ends of a portal. A piece that moves onto one end comes out of the other; on a
/// one-way portal only `a` is an entrance, and `b` is an ordinary square where pieces come out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Portal {
    pub a: Square,
    pub b: Square,
    pub one_way: bool,
}

/// The `[portal_cycle]` table of a variant file (roadmap 24): the two-way portals move on. They
/// start as `portals` says, and every `every` plies they go to the next stop, back to the start
/// after the last one.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortalCycleDef {
    /// How many plies the portals stay at a stop.
    pub every: u32,
    /// The pairs of squares joined at each stop after the first. An empty stop closes the portals
    /// for a while.
    pub stops: Vec<Vec<[String; 2]>>,
}

/// Public description of portals that move: where they are at each stop, the first one included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PortalCycle {
    /// The portals move every this many plies.
    pub every: u32,
    pub stops: Vec<Vec<Portal>>,
}

/// The `[goal]` table of a variant file: a side also wins when, at the end of a turn, one of the
/// listed pieces of its own stands in the zone (king of the hill, a race to the far side).
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalDef {
    /// The zone to reach, written from White's side like every zone (Black gets the mirror image).
    pub zone: String,
    /// The piece ids that count; empty means the royal pieces.
    #[serde(default)]
    pub pieces: Vec<String>,
    /// The side that moved second gets one more turn when the other one is there first: getting there
    /// too draws the game (racing kings). Roadmap 45.
    #[serde(default)]
    pub reply: bool,
}

/// One `[[losses]]` table of a variant file (roadmap 23): a side that has none of these pieces left
/// loses, whatever else it still has (both ships in Cờ Tư Lệnh). Carried pieces count.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LossDef {
    /// Piece ids: one piece of any of them is enough to stay in the game.
    pub pieces: Vec<String>,
}

/// What the points of a side are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PointsCount {
    /// The pieces the other side has lost (Cờ Tư Lệnh).
    #[default]
    Taken,
    /// The pieces it still has (janggi).
    Kept,
}

/// The `[points]` table of a variant file (roadmap 25, the "total war" form of Cờ Tư Lệnh, and 26,
/// janggi): pieces are worth points, and a game that would be drawn, for one because it reaches
/// `max_plies`, is won by the side with more points.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointsDef {
    /// Piece id -> what it is worth. Every piece of the variant is listed, those worth nothing with
    /// 0.
    pub pieces: BTreeMap<String, u32>,
    /// Whether a side scores for the pieces it takes or for those it keeps.
    #[serde(default)]
    pub counts: PointsCount,
    /// With `counts = "kept"`: what the player who moves second gets on top, in tenths of a point
    /// (janggi: 15). With a fraction no game ends level.
    #[serde(default)]
    pub second_tenths: u32,
    /// Added to the points of a side that wins on the board: by taking the last royal piece, or the
    /// last piece of a group of `[[losses]]`.
    #[serde(default)]
    pub bonus: u32,
}

/// The points rule resolved inside a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointRules {
    /// Indexed by kind.
    pub values: Vec<u32>,
    pub bonus: u32,
    pub counts: PointsCount,
    /// What Black gets on top, in tenths of a point.
    pub second_tenths: u32,
}

impl PointRules {
    /// What `piece` is worth, with everything it carries.
    pub fn worth(&self, piece: Piece) -> u32 {
        piece
            .real_members()
            .filter_map(|kind| self.values.get(usize::from(kind.0)))
            .fold(0, |sum, &value| sum.saturating_add(value))
    }
}

/// Public description of the points rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PointsInfo {
    /// What each piece is worth, indexed like `VariantInfo.pieces`.
    pub values: Vec<u32>,
    /// Added for a side that wins on the board.
    pub bonus: u32,
    /// The ply at which the points decide a game that nobody has won. Any other end that would be a
    /// draw goes by the points too, except one the players agree on.
    pub at_ply: u32,
    /// Whether a side scores for the pieces it takes or for those it keeps.
    pub counts: PointsCount,
    /// What Black, who moves second, gets on top, in tenths of a point. `PlayerView.points` leaves
    /// it out.
    pub second_tenths: u32,
}

/// One entry of the `[[lineups]]` table array of a variant file (roadmap 26): one of the ways a
/// side may set out some of its pieces before the first move (the horses and elephants of janggi).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineupDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    /// White's squares -> piece id. Black's stand the same way as seen by Black: turned half round.
    pub squares: BTreeMap<String, String>,
}

/// A way to set the pieces out, resolved inside a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lineup {
    pub id: String,
    pub name: String,
    pub name_en: String,
    white: Vec<(Square, KindId)>,
    black: Vec<(Square, KindId)>,
}

impl Lineup {
    /// Where the pieces of `color` go.
    pub fn places(&self, color: Color) -> &[(Square, KindId)] {
        if color == Color::Black {
            &self.black
        } else {
            &self.white
        }
    }
}

/// Public description of a way to set the pieces out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LineupInfo {
    /// What an `arrange` action names (`Move.promotion`).
    pub id: String,
    pub name: String,
    /// Empty when `name` serves both languages.
    pub name_en: String,
    /// The pieces, by id, from left to right as their player sees them.
    pub pieces: Vec<String>,
}

/// The goal rule resolved inside a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    /// Index into the zones of the variant.
    pub zone: usize,
    /// For each kind of the variant: does it count.
    pub kinds: Vec<bool>,
    /// The side that moved second may still draw by getting there with its next move.
    pub reply: bool,
}

/// Public description of the goal rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GoalInfo {
    /// Id of the zone (see `VariantInfo::zones`).
    pub zone: String,
    /// Ids of the pieces that count.
    pub pieces: Vec<String>,
    /// The side that moved second may still draw by getting there with its next move.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub reply: bool,
}

/// One tile change of a [`TerrainEvent`]. `tile` indexes the tile kinds of the variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TileChange {
    pub square: Square,
    pub tile: u8,
}

/// A scheduled change of the map: at ply `first`, then every `every` plies (0 = only once).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TerrainEvent {
    pub first: u32,
    pub every: u32,
    pub set: Vec<TileChange>,
}

impl TerrainEvent {
    /// True when the event happens as the game reaches `ply`.
    pub fn is_due(&self, ply: u32) -> bool {
        if self.every == 0 {
            ply == self.first
        } else {
            ply >= self.first && (ply - self.first) % self.every == 0
        }
    }

    /// The last occurrence at or before `ply`.
    fn last_at_or_before(&self, ply: u32) -> Option<u32> {
        if ply < self.first {
            None
        } else if self.every == 0 {
            Some(self.first)
        } else {
            Some(ply - (ply - self.first) % self.every)
        }
    }

    /// The first occurrence after `ply`.
    fn next_after(&self, ply: u32) -> Option<u32> {
        if ply < self.first {
            Some(self.first)
        } else if self.every == 0 {
            None
        } else {
            self.last_at_or_before(ply)?.checked_add(self.every)
        }
    }
}

/// A zone resolved to squares, for each colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone {
    pub id: String,
    /// By player, in turn order (`Color::index`); each indexed like the board.
    cells: Vec<Vec<bool>>,
}

/// Public description of a zone, sent to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ZoneInfo {
    pub id: String,
    /// The squares of the zone for each player, in turn order: White's first, then Black's…
    pub squares: Vec<Vec<Square>>,
}

/// How a player's own coordinates sit on the board, for the UI to turn the board towards them:
/// `board = m · own + t` (see [`Frame`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct FrameInfo {
    pub m: [[i8; 2]; 2],
    pub t: [i16; 2],
}

/// A variant as declared in `data/variants/<id>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantDef {
    pub id: String,
    pub name: String,
    pub description: String,
    /// English name and description for the English interface; empty when the Vietnamese text
    /// serves both languages.
    #[serde(default)]
    pub name_en: String,
    #[serde(default)]
    pub description_en: String,
    pub width: u8,
    pub height: u8,
    /// How many players; none means 2 (White and Black). Players take turns in the order of
    /// [`COLORS`]. With more than two, or on a hexagonal board, `setup`, `map` and zones are
    /// written for White only and carried over to the others (roadmap 15).
    #[serde(default)]
    pub players: Option<u8>,
    /// Squares, or hexagons for a hexagonal board.
    #[serde(default)]
    pub geometry: Geometry,
    /// Ids of the pieces available in this variant.
    pub pieces: Vec<String>,
    pub fog: bool,
    /// `"capture_royal"`, `"checkmate"`, `"capture_all"` or `"lose_all"`.
    pub win: String,
    /// The game is drawn at this ply; 0 means no limit.
    #[serde(default = "default_max_plies")]
    pub max_plies: u32,
    /// Rows from the top rank down, FEN-like, using piece symbols.
    pub setup: Vec<String>,
    #[serde(default)]
    pub ambush: Option<AmbushRules>,
    /// Piece id -> letter, for the pieces whose own symbol clashes inside this variant.
    #[serde(default)]
    pub symbols: BTreeMap<String, String>,
    /// Ids of the map tiles used by `map` and `events`.
    #[serde(default)]
    pub tiles: Vec<String>,
    /// Rows from the top rank down, like `setup`: tile symbols, and digits (or `.`) for plain
    /// squares. Empty means a plain board.
    #[serde(default)]
    pub map: Vec<String>,
    /// Tiles that lie over another tile of the map (roadmap 30): `over = { mud = "ground" }`. A piece
    /// enters or crosses such a tile only where the tile below lets it as well, and the square turns
    /// back into the tile below, not into a plain square, when what lies over it goes.
    #[serde(default)]
    pub over: BTreeMap<String, String>,
    /// Pairs of squares joined by a portal.
    #[serde(default)]
    pub portals: Vec<[String; 2]>,
    /// `[entrance, exit]` pairs: a piece that moves onto the entrance comes out on the exit, which
    /// is an ordinary square, and never the other way.
    #[serde(default)]
    pub one_way_portals: Vec<[String; 2]>,
    /// The two-way portals move on a schedule. Roadmap 24.
    #[serde(default)]
    pub portal_cycle: Option<PortalCycleDef>,
    /// A second way to win: bring a piece into a zone.
    #[serde(default)]
    pub goal: Option<GoalDef>,
    /// Every capture made by a move blows up everything within this many king steps of the
    /// captured piece, the capturer included, except `bomb_proof` pieces. 0: off.
    #[serde(default)]
    pub atomic: u8,
    /// Draughts rule: when the side to move can take a piece, it must (any capture will do).
    #[serde(default)]
    pub forced_capture: bool,
    /// Draughts rule: a piece that has just taken a piece with a `jump` rule must go on jumping
    /// with the same piece while it can take another; the turn ends when it cannot, or when it
    /// promotes or changes kind.
    #[serde(default)]
    pub chain_captures: bool,
    /// With more than two players: a player who takes another's last royal piece takes over that
    /// player's remaining pieces instead of their leaving the board (Cờ Tam Quốc, roadmap 19).
    #[serde(default)]
    pub annex: bool,
    /// Castling as in Chess960 (roadmap 32): the king and the partner may start on any files, and
    /// end on the files next to the edge that ordinary castling uses (g and f, c and d on a board
    /// of eight). Written as the king moving onto its partner. Two players, a board of squares.
    #[serde(default)]
    pub fischer_castling: bool,
    /// A side to move that has no move loses instead of drawing (xiangqi, shogi, shatranj).
    #[serde(default)]
    pub stalemate_loses: bool,
    /// A side that has lost every piece of a kind it started with loses (extinction chess).
    #[serde(default)]
    pub extinction: bool,
    /// Moves a side makes in each turn, with any of its pieces (Marseillais chess: 2); White's
    /// first turn has one. 0 and 1 mean one.
    #[serde(default)]
    pub moves_per_turn: u8,
    /// Every capture is made without moving: the capturing piece stays where it was (rifle chess).
    #[serde(default)]
    pub rifle: bool,
    /// A piece that captures (except a royal one) goes over to the side of the piece it took
    /// (Andernach chess, roadmap 21).
    #[serde(default)]
    pub andernach: bool,
    /// A non-royal piece that dies comes back on a starting square of its kind and side, when that
    /// side does not know of a piece there (Circe chess, roadmap 21).
    #[serde(default)]
    pub circe: bool,
    /// Moves White and Black make in each of their turns, from the first one (Monster chess:
    /// `[2, 1]`). Empty: `moves_per_turn` for both. Roadmap 21.
    #[serde(default)]
    pub moves_by_side: Vec<u8>,
    /// Turn k of the game (counting both sides from 1) has min(k, progressive) moves (Progressive
    /// chess). 0: off. Roadmap 21.
    #[serde(default)]
    pub progressive: u8,
    /// A side that has checked the opponent this many times wins (three-check chess: 3). 0: off.
    /// Roadmap 21.
    #[serde(default)]
    pub checks_to_win: u8,
    /// Captured pieces change sides and can be dropped again (crazyhouse, shogi). Roadmap 22.
    #[serde(default)]
    pub drops: Option<DropDef>,
    /// Nothing is captured: the enemy pieces the moved piece attacks from its new square join its
    /// side (Benedict chess). Roadmap 22.
    #[serde(default)]
    pub benedict: bool,
    /// With `forced_capture` and `chain_captures`: the side must take as many pieces as it can
    /// (international draughts). Roadmap 22.
    #[serde(default)]
    pub max_capture: bool,
    /// The counting rule of makruk. Roadmap 22.
    #[serde(default)]
    pub counting: Option<CountingDef>,
    /// Groups of pieces a side must not lose altogether (Cờ Tư Lệnh). Roadmap 23.
    #[serde(default)]
    pub losses: Vec<LossDef>,
    /// Pieces of other games that fight beside those of Cờ Tư Lệnh, as [`PieceDef::enlisted`] says.
    /// Roadmap 37.
    #[serde(default)]
    pub enlisted: Vec<String>,
    /// Points for the pieces taken, which decide the game at `max_plies` (Cờ Tư Lệnh). Roadmap 25.
    #[serde(default)]
    pub points: Option<PointsDef>,
    /// For a board where the setup is turned to every player: the pieces of each player after
    /// White, in turn order, written like the setup from White's side. Empty: they all have
    /// White's. Roadmap 28.
    #[serde(default)]
    pub rosters: Vec<Vec<String>>,
    /// The ways a side may set out some of its pieces before the game: Black chooses, then White
    /// (janggi). Empty: the setup is what it is. Roadmap 26.
    #[serde(default)]
    pub lineups: Vec<LineupDef>,
    /// How often the same position may occur: the game ends the last time (shogi: 4). None: 3
    /// under `checkmate` and `capture_all`, not counted under `capture_royal`. Roadmap 24.
    #[serde(default)]
    pub repetition: Option<u8>,
    /// Who loses when the position repeats because of them. Roadmap 24.
    #[serde(default)]
    pub perpetual: Option<PerpetualDef>,
    /// The pieces that may not be traded off (the lions of chu shogi). Roadmap 24.
    #[serde(default)]
    pub trade: Option<TradeDef>,
    /// Which pieces promote, and to what, whatever their files say. Roadmap 24.
    #[serde(default)]
    pub promotions: Option<PromotionsDef>,
    /// A side that is not in check may pass its turn (janggi). Roadmap 24.
    #[serde(default)]
    pub pass: bool,
    /// When the two royal pieces face each other on an open file, the side to move parts them or
    /// passes, which draws the game (janggi). Roadmap 24.
    #[serde(default)]
    pub bikjang: bool,
    /// A side left with nothing but its king loses, unless its next turn leaves the other side as
    /// bare, which draws (Byzantine chess). Roadmap 43.
    #[serde(default)]
    pub bare_king: bool,
    /// The ids of two pawns that run in opposite directions. When those of one side meet, the other
    /// side may lift both off the board before it moves (Byzantine chess). Empty: nobody lifts
    /// anything. Roadmap 43.
    #[serde(default)]
    pub blocked_pair: Vec<String>,
    #[serde(default)]
    pub zones: Vec<ZoneDef>,
    #[serde(default)]
    pub events: Vec<EventDef>,
    /// Terrain drawn for each game from its seed (roadmap 33): see [`crate::scatter`].
    #[serde(default)]
    pub scatter: Option<ScatterDef>,
    /// The pieces of every side start shuffled on its squares, face down (cờ úp): each moves like the
    /// piece that stands there in the setup, and is turned up by its first move. Roadmap 44.
    #[serde(default)]
    pub facedown: bool,
    /// No move may give check (racing kings). Roadmap 45.
    #[serde(default)]
    pub no_checks: bool,
    /// This side has no royal piece and loses once it has no piece left (the pawns of horde chess).
    /// Roadmap 45.
    #[serde(default)]
    pub kingless: Option<Color>,
    /// A side to move without a move wins, instead of drawing (duck chess). Roadmap 45.
    #[serde(default)]
    pub stalemate_wins: bool,
    /// Every turn ends by putting the duck (the tile `duck`) on another empty square, where it is in
    /// everybody's way. Roadmap 45.
    #[serde(default)]
    pub duck: bool,
    /// The piece every piece looks like until it is turned up (banqi, roadmap 46): the pieces of both
    /// sides start shuffled over all their squares, and nobody knows whose they are. A turn may turn
    /// one up; the first one to be turned up shows which side each player has. Empty: off.
    #[serde(default)]
    pub covered: String,
    /// The game is drawn after so many plies without a capture, a pawn move or a piece turned up.
    /// None: 100 (the fifty-move rule). Roadmap 46.
    #[serde(default)]
    pub quiet_limit: Option<u32>,
    /// 2: two boards of the same size side by side, four players in two teams, and what a player takes
    /// goes to the hand of their partner at the other board (bughouse, roadmap 46). The setup is
    /// White's, on the left. 0 and 1: one board.
    #[serde(default)]
    pub tables: u8,
    /// What the items of this game do (roadmap 51). Who carries which is not written here: the
    /// authority gives them out with `GameState::equip`.
    #[serde(default)]
    pub items: Vec<crate::items::ItemDef>,
    /// Pieces made for this game out of others (roadmap 52); `pieces` lists them by their ids. Never
    /// written in a file.
    #[serde(skip)]
    pub made: Vec<crate::synergy::MadePiece>,
    /// Piece id -> the letter its moves are written with, where it is not its symbol: a piece that
    /// was made keeps the letter players know it by (roadmap 52). Never written in a file.
    #[serde(skip)]
    pub letters: BTreeMap<String, char>,
    /// What the starting army of every player adds up to, in turn order (roadmap 52). Never written
    /// in a file: [`crate::synergy::add_synergy`] fills it in.
    #[serde(skip)]
    pub synergy: Option<crate::synergy::Synergy>,
}

impl VariantDef {
    /// Parses one variant file. Cross-checks against the pieces happen in [`Variant::build`].
    pub fn from_toml(text: &str) -> Result<VariantDef, CoreError> {
        toml::from_str(text).map_err(|error| CoreError::parse("variant", error.to_string()))
    }
}

/// One move rule with its symmetry already expanded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledRule {
    pub kind: MoveKind,
    /// `(file, rank)` offsets seen from White, without duplicates.
    pub vectors: Vec<(i8, i8)>,
    pub mode: MoveMode,
    pub max: u8,
    /// The fewest steps a slide or bent move may take; 0 and 1 mean no minimum.
    pub min: u8,
    /// Set on bent rules only.
    pub turn: Option<Turn>,
    pub only_unmoved: bool,
    pub lame: bool,
    pub royal_only: bool,
    /// Teleport captures: only on squares of the piece's own colour.
    pub same_color: bool,
    /// Index into the zones of the variant.
    pub from_zone: Option<usize>,
    pub to_zone: Option<usize>,
    /// Jump rules: it may land anywhere beyond and jump several pieces (roadmap 21).
    pub multi: bool,
    /// The capture may be made without moving (roadmap 23).
    pub remote: Option<Remote>,
    /// Tags of the pieces it may capture; empty: any piece.
    pub targets: Vec<String>,
    /// For each kind: may this rule capture it, by `targets` and `shuns`.
    pub target_kinds: Vec<bool>,
    /// Tags of the pieces that stand in its way; empty: any piece.
    pub blocked_by: Vec<String>,
    /// For each kind: does it stand in the way of this rule, by `blocked_by`.
    pub blocking_kinds: Vec<bool>,
    /// The piece may take a second step in the same turn (roadmap 24).
    pub again: Option<Again>,
    /// Tags of the pieces a hop leaves alone (roadmap 24).
    pub shuns: Vec<String>,
}

/// A piece kind resolved inside a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceKind {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub symbol: char,
    /// What its moves are written with: the symbol, but for a piece made out of another that one's.
    /// Two kinds of a game may share it.
    pub letter: char,
    pub value: u32,
    pub royal: bool,
    pub promotes_to: Vec<KindId>,
    pub castling: bool,
    pub castle_partner: bool,
    pub en_passant: bool,
    /// Zone from which its double step can be captured en passant; `None`: from anywhere.
    pub en_passant_from: Option<usize>,
    pub detect: u8,
    pub glyph: String,
    pub icon: String,
    pub family: String,
    pub tags: Vec<String>,
    /// Zone in which this kind may promote; `None` means the last rank, where it must.
    pub promotes_in: Option<usize>,
    /// For each tile kind of the variant: may this piece end a move on it.
    pub enter: Vec<bool>,
    /// For each tile kind of the variant: may this piece travel across it.
    pub pass: Vec<bool>,
    /// True when some rule of this kind only works before its first move.
    pub has_first_move_rule: bool,
    pub rules: Vec<CompiledRule>,
    /// The kind it turns into after each of its moves.
    pub becomes: Option<KindId>,
    /// The kind it turns into after a move that captures.
    pub promotes_on_capture: Option<KindId>,
    /// Only royal pieces may capture it.
    pub only_royal_captures: bool,
    /// A non-royal piece that captures it turns into this kind.
    pub infects: bool,
    /// After a capture the same piece must move once more in the turn.
    pub moves_again: bool,
    /// Moves it may make in one turn.
    pub steps: u8,
    pub copies: Option<Copies>,
    /// Extra vision: every square within this many king steps.
    pub sight: u8,
    /// Some rule of this kind is a teleport.
    pub teleports: bool,
    /// It has no move at all.
    pub immobile: bool,
    /// It never captures a royal piece.
    pub spares_royal: bool,
    /// Teleport captures cannot take it.
    pub warded: bool,
    /// When it dies it comes back in its side's corner.
    pub respawns: bool,
    /// When it dies it comes back in its side's corner as this kind (roadmap 52).
    pub revives_as: Option<KindId>,
    /// After a capture it turns into the kind it took.
    pub mirrors: bool,
    /// After a capture it goes back where it started.
    pub returns: bool,
    /// The kind of the piece it leaves on the square it moves from.
    pub leaves: Option<KindId>,
    /// The tile (index into the variant's tiles) the square it moves from becomes.
    pub leaves_tile: Option<u8>,
    /// The piece that captures it dies too.
    pub kills_captor: bool,
    /// When it dies, every piece within this many king steps dies; 0 when it does not blow up.
    pub explodes: u8,
    /// Bombs of the map spare it.
    pub bomb_proof: bool,
    /// The kind whose moves the pieces of its side next to it may also make.
    pub grants: Option<KindId>,
    /// The pieces next to it, of either side, cannot move (unless they freeze too).
    pub freezes: bool,
    /// Royal pieces of its side within this many king steps cannot be captured.
    pub shields: u8,
    /// Always concealed from the enemy, like a piece in a forest (roadmap 20).
    pub stealth: bool,
    /// Moving straight away from an enemy piece right behind it captures that piece.
    pub withdraws: bool,
    /// After its move, enemy pieces next to it along a file or rank with a piece of its side right
    /// behind are captured.
    pub pinches: bool,
    /// The enemy pieces next to it cannot move.
    pub paralyzes: bool,
    /// Non-royal pieces of its side within this many king steps (itself aside) cannot be captured.
    pub guards: u8,
    /// The non-royal piece it takes joins its side on the square it left.
    pub converts: bool,
    /// After a move that captures, it dies.
    pub perishes: bool,
    /// After a straight move, the enemy piece right in front of it is captured (roadmap 21).
    pub approaches: bool,
    /// After its move, the enemy pieces on the corners of its rectangle with a royal piece of its
    /// side are captured (roadmap 21).
    pub coordinates: bool,
    /// The non-royal piece it takes with a straight move is pushed one square on (roadmap 21).
    pub pushes: bool,
    /// The non-royal pieces of its side next to it are concealed from the enemy (roadmap 21).
    pub cloaks: bool,
    /// For each kind of the variant: may this one capture it. Empty: it captures any; short: not the
    /// kinds past the end ([`PieceKind::takes`]).
    pub prey: Vec<bool>,
    /// For each tile kind of the variant: does this piece break it by ending a move there.
    pub breaks: Vec<bool>,
    /// How many pieces it may have on board (roadmap 23).
    pub carries: u8,
    pub carries_tags: Vec<String>,
    /// For each kind of the variant: may this one carry it.
    pub loads: Vec<bool>,
    /// How far its anti-air fire reaches along files and ranks, and along diagonals; 0: not at all.
    pub flak: [u8; 2],
    /// Anti-air fire stops it.
    pub airborne: bool,
    /// The kind it becomes by threatening the enemy royal piece or by being left alone.
    pub hero: Option<KindId>,
    /// A piece of another game that moves beside the units of combined arms as it does everywhere
    /// else, not as a unit (roadmap 40).
    pub own_ways: bool,
    /// The race and the class of the piece (roadmap 52).
    pub traits: Vec<String>,
    /// The piece this one was made from for this game (roadmap 52); empty for a piece of a file.
    pub made_of: String,
}

impl PieceKind {
    /// True when a piece of this kind may share in the moves of other kinds: copying pieces never
    /// borrow from copying or teleporting kinds.
    pub fn may_be_copied(&self) -> bool {
        self.copies.is_none() && !self.teleports
    }

    /// Whether a piece of this kind may capture one of `kind`, as far as `prey` goes (roadmap 46).
    pub fn takes(&self, kind: KindId) -> bool {
        self.prey.is_empty() || self.prey.get(usize::from(kind.0)).copied().unwrap_or(false)
    }

    /// True when all its moves end in one zone or another: the guard of a palace, an elephant.
    pub fn is_confined(&self) -> bool {
        !self.rules.is_empty() && self.rules.iter().all(|rule| rule.to_zone.is_some())
    }

    /// True when a piece of this kind may take pieces besides the one it lands on or jumps over.
    pub fn takes_aside(&self) -> bool {
        self.withdraws || self.approaches || self.pinches || self.coordinates || self.copies == Some(Copies::Victims)
    }

    /// True when the moves it makes because a neighbour grants them may not capture: pieces that
    /// move again after a capture or blow up when they die only move with them.
    pub fn granted_moves_only(&self) -> bool {
        self.moves_again || self.explodes > 0
    }

    /// Whether a piece of this kind that dies comes back by itself, as itself or as another kind.
    pub fn comes_back(&self) -> bool {
        self.respawns || self.revives_as.is_some()
    }

    /// The id of the piece it is outside this game: what it was made from, or its own.
    pub fn source_id(&self) -> &str {
        if self.made_of.is_empty() {
            &self.id
        } else {
            &self.made_of
        }
    }
}

/// Public description of a piece kind, sent to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PieceInfo {
    pub id: String,
    pub name: String,
    /// English name; empty when `name` serves both languages.
    pub name_en: String,
    pub symbol: String,
    /// The letter its moves are written with, when it is not `symbol`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<String>", optional))]
    pub letter: String,
    pub value: u32,
    pub royal: bool,
    /// Distance at which this piece notices enemy pieces in ambush.
    pub detect: u8,
    /// What to draw on the piece instead of the symbol; empty when there is none.
    pub glyph: String,
    /// Picture of the piece in the UI's emblem library; empty lets the UI choose.
    pub icon: String,
    /// How it moves: its rules, vectors as White sees them.
    pub moves: Vec<RuleInfo>,
    /// Ids of the kinds it may promote to.
    pub promotes_to: Vec<String>,
    /// Zone where it may promote; empty when it must promote on the last rank.
    pub promotes_in: String,
    pub castling: bool,
    pub castle_partner: bool,
    pub en_passant: bool,
    /// `chess`, `xiangqi`, `shogi`, `fairy`, `original`... Empty when the file does not say.
    pub family: String,
    pub tags: Vec<String>,
    /// Id of the kind it turns into after each of its moves; empty when none.
    pub becomes: String,
    /// Id of the kind it turns into after capturing; empty when none.
    pub promotes_on_capture: String,
    pub only_royal_captures: bool,
    pub infects: bool,
    pub moves_again: bool,
    /// Moves it may make in one turn; 1 for ordinary pieces.
    pub steps: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub copies: Option<Copies>,
    /// Extra vision under fog: every square within this many king steps.
    pub sight: u8,
    /// Some rule of this kind teleports.
    pub teleports: bool,
    /// It has no move at all.
    pub immobile: bool,
    /// It never captures a royal piece.
    pub spares_royal: bool,
    /// Teleport captures cannot take it.
    pub warded: bool,
    /// When it dies it comes back in its side's corner.
    pub respawns: bool,
    /// Id of the kind it comes back as in its side's corner when it dies; empty when it does not.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<String>", optional))]
    pub revives_as: String,
    /// After a capture it turns into the kind it took.
    pub mirrors: bool,
    /// After a capture it goes back where it started.
    pub returns: bool,
    /// Id of the kind it leaves on the square it moves from; empty when none.
    pub leaves: String,
    /// Id of the tile the square it moves from becomes; empty when none.
    pub leaves_tile: String,
    /// The piece that captures it dies too.
    pub kills_captor: bool,
    /// Radius of its blast when it dies; 0 when it does not blow up.
    pub explodes: u8,
    /// Bombs of the map spare it.
    pub bomb_proof: bool,
    /// Id of the kind whose moves the pieces of its side next to it may also make; empty when none.
    pub grants: String,
    /// The pieces next to it cannot move.
    pub freezes: bool,
    /// Royal pieces of its side within this many king steps cannot be captured; 0 when none.
    pub shields: u8,
    /// The enemy only sees it when one of their pieces stands within its detection range.
    pub stealth: bool,
    /// Moving straight away from an enemy piece right behind it captures that piece.
    pub withdraws: bool,
    /// Enemy pieces it closes in between itself and a piece of its side along a line are captured.
    pub pinches: bool,
    /// The enemy pieces next to it cannot move.
    pub paralyzes: bool,
    /// Non-royal pieces of its side within this many king steps cannot be captured; 0 when none.
    pub guards: u8,
    /// The piece it takes joins its side.
    pub converts: bool,
    /// It dies after capturing.
    pub perishes: bool,
    /// After a straight move, the enemy piece right in front of it is captured.
    pub approaches: bool,
    /// After its move, the enemy pieces on the corners of its rectangle with a royal piece of its
    /// side are captured.
    pub coordinates: bool,
    /// The non-royal piece it takes with a straight move is pushed one square on instead of dying.
    pub pushes: bool,
    /// The non-royal pieces of its side next to it are concealed from the enemy.
    pub cloaks: bool,
    /// Ids of the only pieces it captures; empty: any piece.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
    pub prey: Vec<String>,
    /// How many pieces of its side it may carry; 0 when none.
    pub carries: u8,
    /// Tags of the pieces it may carry.
    pub carries_tags: Vec<String>,
    /// How far its anti-air fire reaches along files and ranks, and along diagonals.
    pub flak: [u8; 2],
    /// Anti-air fire stops it.
    pub airborne: bool,
    /// Id of the kind it becomes as a hero; empty when none.
    pub hero: String,
    /// Ids of its race and its class; empty for the pieces of boards without them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<String>>", optional))]
    pub traits: Vec<String>,
    /// Id of the piece this one was made from for this game, with what its army gives it (roadmap
    /// 52); empty for a piece of a file.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<String>", optional))]
    pub made_of: String,
}

/// Public description of one move rule of a piece, for the UI to put into words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RuleInfo {
    pub kind: MoveKind,
    /// `[file, rank]` offsets as White sees them, symmetry already applied.
    pub vectors: Vec<[i8; 2]>,
    pub mode: MoveMode,
    pub max: u8,
    pub min: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub turn: Option<Turn>,
    pub only_unmoved: bool,
    pub lame: bool,
    pub royal_only: bool,
    pub same_color: bool,
    /// Zone ids; empty when the rule works anywhere.
    pub from_zone: String,
    pub to_zone: String,
    /// A jump that may land anywhere beyond and take several pieces.
    pub multi: bool,
    /// Set when it may capture without moving.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub remote: Option<Remote>,
    /// Tags of the only pieces it captures; empty: any piece.
    pub targets: Vec<String>,
    /// Tags of the only pieces that stand in its way; empty: any piece.
    pub blocked_by: Vec<String>,
    /// Set when the piece may take a second step in the same turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub again: Option<Again>,
    /// Tags of the pieces a hop neither jumps over nor captures.
    pub shuns: Vec<String>,
}

/// Public description of a variant for a running game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VariantInfo {
    pub id: String,
    pub name: String,
    /// English name; empty when `name` serves both languages.
    pub name_en: String,
    pub width: u8,
    pub height: u8,
    /// How many players, who play in the order White, Black, Red, Blue, Green, Yellow.
    pub players: u8,
    pub geometry: Geometry,
    /// How each player's own coordinates sit on the board, in turn order.
    pub frames: Vec<FrameInfo>,
    pub fog: bool,
    pub win: WinCondition,
    /// How many pieces a side may hide at once with the ambush action; 0 when there is no ambush.
    pub max_hidden: u8,
    pub pieces: Vec<PieceInfo>,
    /// The tile kinds `PlayerView::tiles` indexes. Tile 0 is the plain square.
    pub tiles: Vec<TileInfo>,
    /// The portals at the start; see `portal_cycle` when they move.
    pub portals: Vec<Portal>,
    /// Set when the portals move on a schedule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub portal_cycle: Option<PortalCycle>,
    pub zones: Vec<ZoneInfo>,
    /// The scheduled map changes; the whole schedule is public.
    pub events: Vec<TerrainEvent>,
    /// Set when bringing a piece into a zone also wins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub goal: Option<GoalInfo>,
    /// Radius of the blast every capture sets off; 0 when captures do not blow up.
    pub atomic: u8,
    /// A side that can take a piece must.
    pub forced_capture: bool,
    /// A piece that took a piece by jumping goes on jumping while it can take another.
    pub chain_captures: bool,
    /// Taking a player's last royal piece takes over that player's pieces.
    pub annex: bool,
    /// Castling goes to fixed files from anywhere on the rank, written as king takes partner.
    pub fischer_castling: bool,
    /// A side to move without a move loses instead of drawing.
    pub stalemate_loses: bool,
    /// A side that has lost every piece of a kind it started with loses.
    pub extinction: bool,
    /// Moves a side makes in each turn (White's first turn has one); 1 for ordinary games.
    pub moves_per_turn: u8,
    /// Captures are made without moving.
    pub rifle: bool,
    /// A piece that captures goes over to the side of the piece it took (royal pieces aside).
    pub andernach: bool,
    /// A non-royal piece that dies comes back on a starting square of its kind.
    pub circe: bool,
    /// Moves White and Black make in each of their turns; empty unless they differ by side.
    pub moves_by_side: Vec<u8>,
    /// Turn k has min(k, progressive) moves; 0 when off.
    pub progressive: u8,
    /// Checks that win the game; 0 when checks are not counted.
    pub checks_to_win: u8,
    /// Set when captured pieces can be dropped again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub drops: Option<DropInfo>,
    /// Nothing is captured: the pieces a moved piece attacks join its side.
    pub benedict: bool,
    /// The side to move must take as many pieces as it can.
    pub max_capture: bool,
    /// The counting rule (makruk): the limit while both sides have pieces; 0 when off.
    pub counting: u8,
    /// Groups of piece ids: a side that has no piece of one of them left loses.
    pub losses: Vec<Vec<String>>,
    /// Set when points decide a game that would be drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub points: Option<PointsInfo>,
    /// The ways a side may set out its pieces before the game; empty when it cannot.
    pub lineups: Vec<LineupInfo>,
    /// The game ends the time a position occurs this often; 0 when positions are not counted.
    pub repetition: u8,
    /// Set when a side that forces the repetition loses instead of drawing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub perpetual: Option<PerpetualInfo>,
    /// Set when pieces of one kind may not be traded off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub trade: Option<TradeInfo>,
    /// Pieces promote only when they enter the promotion zone or capture there, and once.
    pub promotes_on_entry: bool,
    /// A side that is not in check may pass.
    pub pass: bool,
    /// Royal pieces that face each other must be parted; passing then draws the game.
    pub bikjang: bool,
    /// A side with nothing left but its royal piece loses, unless it leaves the other as bare at once.
    pub bare_king: bool,
    /// The ids of two pawns: the other side may lift a pair that blocks each other; empty when not.
    pub blocked_pair: Vec<String>,
    /// The pieces start shuffled and face down; a piece that has been turned up is not held in a zone
    /// that all its moves end in (unless it is royal). See [`crate::FaceDown`].
    pub facedown: bool,
    /// No move may give check.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub no_checks: bool,
    /// The side without a royal piece: it loses once it has no piece left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub kingless: Option<Color>,
    /// A side to move without a move wins.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub stalemate_wins: bool,
    /// Every turn ends by moving the duck, the tile `duck`.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub duck: bool,
    /// Id of the piece every piece looks like until it is turned up, whoever it belongs to (banqi):
    /// a turn may turn one up instead of moving.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<String>", optional))]
    pub covered: String,
    /// The game is drawn after so many plies without a capture or a piece turned up, where that is
    /// not the usual hundred.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub quiet_limit: Option<u32>,
    /// The partner of each player, in turn order, where two teams play (bughouse): the partner of the
    /// winner wins too, and gets what a player takes. Empty: everybody plays alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Color>>", optional))]
    pub partners: Vec<Color>,
    /// What the items of this game do (roadmap 51). What a player carries is in their view.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<crate::items::ItemDef>>", optional))]
    pub items: Vec<crate::items::ItemDef>,
    /// The races and classes of the armies and the bonuses they reach (roadmap 52), where they count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub synergy: Option<crate::synergy::Synergy>,
    /// The moves are also written by the file a piece leaves, counted from each player's right hand
    /// (`P2-5`), so the files round the board may be numbered that way. Whoever writes the moves sets
    /// it: [`Variant::info`] leaves it off.
    #[serde(default, skip_serializing_if = "is_false")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub counted_files: bool,
}

/// Short description of a variant for selection lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VariantSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    /// English name and description; empty when the Vietnamese text serves both languages.
    pub name_en: String,
    pub description_en: String,
    pub fog: bool,
    pub width: u8,
    pub height: u8,
    pub players: u8,
    pub geometry: Geometry,
    pub win: WinCondition,
    /// The variant has the ambush action.
    pub ambush: bool,
    /// The pieces start shuffled and face down (roadmap 44).
    pub facedown: bool,
    /// The variant has map tiles, portals or terrain events.
    pub map: bool,
    /// The pieces a side takes score points ([`Variant::scores_captures`]): the variant can be played
    /// as a match of two games.
    pub points: bool,
    /// The pieces lie face down, but a turn turns them up before everybody ([`VariantInfo::covered`]):
    /// nobody knows more than the others.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub covered: bool,
    /// The partner of each player, as in [`VariantInfo::partners`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<Color>>", optional))]
    pub partners: Vec<Color>,
}

/// A fully validated variant: resolved piece kinds plus the starting position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    pub id: String,
    pub name: String,
    pub description: String,
    pub name_en: String,
    pub description_en: String,
    pub width: u8,
    pub height: u8,
    pub fog: bool,
    pub win: WinCondition,
    pub max_plies: u32,
    pub ambush: Option<AmbushRules>,
    /// Radius of the blast every capture sets off; 0: off.
    pub atomic: u8,
    /// A side that can take a piece must (on the board it believes in).
    pub forced_capture: bool,
    /// After a capture by a `jump` rule the same piece must go on jumping while it can take.
    pub chain_captures: bool,
    /// Taking a player's last royal piece takes over that player's pieces (more than two players).
    pub annex: bool,
    /// Castling as in Chess960: the king moves onto the square of its partner.
    pub fischer_castling: bool,
    /// A side to move without a move loses.
    pub stalemate_loses: bool,
    /// A side that lost every piece of a kind it started with loses.
    pub extinction: bool,
    /// Moves a side makes in a turn (1 for ordinary games).
    pub moves_per_turn: u8,
    /// Captures are made without moving.
    pub rifle: bool,
    /// A piece that captures goes over to the side of the piece it took (royal pieces aside).
    pub andernach: bool,
    /// A non-royal piece that dies comes back on a starting square of its kind.
    pub circe: bool,
    /// Moves White and Black make in each of their turns, when they differ (Monster chess).
    pub moves_by_side: Option<[u8; 2]>,
    /// Turn k has min(k, progressive) moves; 0 when off.
    pub progressive: u8,
    /// Checks that win the game; 0 when checks are not counted.
    pub checks_to_win: u8,
    /// Nothing is captured: the pieces a moved piece attacks join its side.
    pub benedict: bool,
    /// The side to move must take as many pieces as it can.
    pub max_capture: bool,
    /// Captured pieces can be dropped again.
    pub drops: Option<DropRules>,
    /// The counting rule of makruk.
    pub counting: Option<CountingRules>,
    /// Points decide a game that would be drawn (Cờ Tư Lệnh, janggi).
    pub points: Option<PointRules>,
    /// The map is drawn for each game from its seed (`[scatter]`, roadmap 33): this variant is the
    /// one without it; [`crate::scatter::scattered`] gives that of a game.
    pub scatter: bool,
    lineups: Vec<Lineup>,
    /// Some rule jumps over a piece: putting a piece on the board may open an attack.
    screens: bool,
    /// On the three-kingdoms board: how far apart any two squares are ([`Variant::apart`]). Empty on
    /// the others, where it is worked out from the files and ranks.
    distances: Vec<u8>,
    /// With a goal, for each colour (by index): king steps from each square to the nearest goal
    /// square of that colour. Empty without a goal.
    goal_distance: Vec<Vec<u8>>,
    /// For each colour (by index): the kinds it starts with, for `extinction`.
    start_kinds: Vec<Vec<KindId>>,
    /// How many players, in the order of [`COLORS`].
    players: u8,
    geometry: Geometry,
    /// The rules as they were before roadmap 35 ([`Variant::with_old_rules`]).
    old_rules: bool,
    /// Won by checkmate alone, on plain squares: the game is drawn once nobody has enough left to
    /// mate (roadmap 35, [`Variant::is_dead`]).
    dies_out: bool,
    /// The frame of each player, in turn order.
    frames: Vec<Frame>,
    /// For each square: is it a hole (the `void` tile). Empty when the board has none.
    holes: Vec<bool>,
    goal: Option<Goal>,
    kinds: Vec<PieceKind>,
    initial: Board,
    tile_kinds: Vec<TileKind>,
    /// The portals of each stop; a single one unless they move (`portal_cycle`).
    portals: Vec<Vec<Portal>>,
    /// The portals move to the next stop every this many plies; 0: they stay.
    portal_every: u32,
    /// For each stop, for each square, where a piece that moves onto it comes out (the other end of
    /// its portal; one-way exits have none). Empty when the variant has no portal.
    exits: Vec<Vec<Option<Square>>>,
    /// For each square: is it an end of a portal at some stop, entrance or exit. Empty without
    /// portals.
    ends: Vec<bool>,
    zones: Vec<Zone>,
    events: Vec<TerrainEvent>,
    /// Some kind copies the moves of others: the game keeps what they may copy on the board.
    copiers: bool,
    /// Some kind teleports.
    teleporters: bool,
    /// Some kind freezes or shields: what a side may do depends on enemy pieces near its own.
    auras: bool,
    /// Some kind grants moves to its neighbours.
    granters: bool,
    /// Some kind breaks a tile of the map.
    breakers: bool,
    /// Some tile conceals the pieces on it.
    cover: bool,
    /// Some tile protects the pieces on it from capture.
    sanctuaries: bool,
    /// Some tile slows the pieces on it.
    slow: bool,
    /// Some tile makes the pieces on it drift.
    drifting: bool,
    /// The tiles may change with the moves: pieces break or leave tiles, treasures vanish,
    /// switches flip gates.
    map_moves: bool,
    /// For each kind, how far (in king steps) its captures reach at most; `None` without a bound.
    /// See [`capture_reaches`].
    reach: Vec<Option<u8>>,
    /// For each kind, whether [`crate::quick`] may walk it.
    quick: Vec<Quick>,
    /// See [`quick_ways`].
    ways: Vec<Ways>,
    /// See [`Variant::moves_do_no_more`].
    no_more: bool,
    /// Some piece uses a rule of combined arms (roadmap 23): moves go through [`crate::corps`].
    combined_arms: bool,
    /// Some kind shoots at aircraft.
    flak: bool,
    /// Some kind becomes a hero.
    heroes: bool,
    /// For each group of `losses`: is each kind in it.
    losses: Vec<Vec<bool>>,
    /// The game ends the time a position occurs this often; 0: positions are not counted.
    pub repetition: u8,
    /// Who loses by a repetition instead of drawing.
    pub perpetual: Option<PerpetualRules>,
    /// The pieces that may not be traded off.
    pub trade: Option<TradeRules>,
    /// A piece that has promoted never promotes again (`[promotions]`).
    pub promotes_once: bool,
    /// Only a move into the promotion zone, or a capture from or in it, promotes.
    pub promotes_on_entry: bool,
    /// A side that is not in check may pass.
    pub pass: bool,
    /// Royal pieces that face each other must be parted; passing then draws the game.
    pub bikjang: bool,
    /// A side with nothing left but its royal piece loses, unless it leaves the other as bare at once.
    pub bare_king: bool,
    /// The two pawns that may be lifted when they block each other.
    pub(crate) blocked_pair: Option<BlockedPair>,
    /// The pieces start shuffled and face down (`facedown`, roadmap 44).
    pub facedown: bool,
    /// No move may give check (roadmap 45).
    pub no_checks: bool,
    /// The side without a royal piece: it loses once it has no piece left (roadmap 45).
    pub kingless: Option<Color>,
    /// A side to move without a move wins (roadmap 45).
    pub stalemate_wins: bool,
    /// The tile of the duck, which every turn ends by moving (roadmap 45).
    pub duck: Option<u8>,
    /// What every piece looks like until it is turned up (`covered`, banqi, roadmap 46). Such a game
    /// has `facedown` as well.
    pub covered: Option<KindId>,
    /// How many plies without a capture, a pawn move or a piece turned up draw the game.
    pub quiet_limit: u32,
    /// Two boards side by side, for two teams of two (`tables = 2`, bughouse, roadmap 46).
    pub teams: bool,
    /// The items of this variant as its file lists them, and what each does (roadmap 51).
    pub(crate) item_defs: Vec<crate::items::ItemDef>,
    pub(crate) item_effects: Vec<crate::items::Effect>,
    /// The races and classes of the starting armies and the bonuses they reach (roadmap 52).
    synergy: Option<crate::synergy::Synergy>,
}

/// Two kinds of pawns that run in opposite directions (`blocked_pair`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BlockedPair {
    pub kinds: [KindId; 2],
    /// The step of the first one, as White sees it; the second one goes the other way.
    pub step: (i8, i8),
}

/// For each kind, whether `piece` may capture it (`prey`); empty when it takes anything. A variant need
/// not have all the pieces it may take: the catalog checks that they exist.
fn prey_of(piece: &PieceDef, kind_id: &dyn Fn(&str) -> Option<KindId>) -> Vec<bool> {
    let mut prey = vec![false; usize::from(!piece.prey.is_empty())];
    for kind in piece.prey.iter().filter_map(|id| kind_id(id)) {
        let index = usize::from(kind.0);
        if prey.len() <= index {
            prey.resize(index + 1, false);
        }
        prey[index] = true;
    }
    prey
}

/// What `covered` needs, and what does not go with it: until they are turned up the pieces have no
/// owner anybody could name, so no rule may ask for it.
fn check_covered(def: &VariantDef, cover: &PieceKind, players: u8, combined_arms: bool) -> Result<(), String> {
    if !cover.immobile {
        return Err(format!("covered = \"{}\": a covered piece is immobile", cover.id));
    }
    if def.win != "capture_all" || players != 2 || def.geometry != Geometry::Square {
        return Err("covered needs win = \"capture_all\" and two players on a board of squares".to_string());
    }
    let other = [
        (def.facedown, "facedown"),
        (def.duck, "duck"),
        (!def.tiles.is_empty() || def.scatter.is_some(), "a map"),
        (!def.portals.is_empty() || !def.one_way_portals.is_empty(), "portals"),
        (def.portal_cycle.is_some(), "[portal_cycle]"),
        (def.goal.is_some(), "[goal]"),
        (def.points.is_some(), "[points]"),
        (!def.lineups.is_empty(), "[[lineups]]"),
        (!def.losses.is_empty(), "[[losses]]"),
        (def.extinction, "extinction"),
        (def.atomic > 0, "atomic"),
        (def.circe, "circe"),
        (def.andernach, "andernach"),
        (def.rifle, "rifle"),
        (def.pass, "pass"),
        (
            def.forced_capture || def.chain_captures,
            "forced_capture and chain_captures",
        ),
        (def.checks_to_win > 0, "checks_to_win"),
        (
            def.moves_per_turn > 1 || !def.moves_by_side.is_empty(),
            "turns of several moves",
        ),
        (def.progressive > 0, "progressive"),
        (combined_arms, "combined arms"),
    ];
    match other.iter().find(|(set, _)| *set) {
        Some((_, what)) => Err(format!("covered does not go with {what}")),
        None => Ok(()),
    }
}

/// What `tables = 2` needs, and what does not go with it: rules that end the game for one player, or
/// that reach across the gap between the boards.
fn check_tables(def: &VariantDef, players: u8, pieces: &[PieceDef]) -> Result<(), String> {
    if players != 4 || def.geometry != Geometry::Square || def.win != "capture_royal" || def.drops.is_none() {
        return Err(
            "tables = 2 needs four players on boards of squares, win = \"capture_royal\" and [drops]".to_string(),
        );
    }
    let other = [
        (def.fog || def.ambush.is_some(), "fog or ambush"),
        (
            def.tiles.iter().any(|tile| tile != VOID_TILE) || def.scatter.is_some(),
            "a map",
        ),
        (!def.portals.is_empty() || !def.one_way_portals.is_empty(), "portals"),
        (
            def.portal_cycle.is_some() || !def.events.is_empty(),
            "a map that changes",
        ),
        (def.goal.is_some(), "[goal]"),
        (def.annex, "annex"),
        (def.atomic > 0, "atomic"),
        (def.rifle, "rifle"),
        (def.andernach, "andernach"),
        (
            def.forced_capture || def.chain_captures,
            "forced_capture and chain_captures",
        ),
        (def.perpetual.is_some(), "[perpetual]"),
        (def.trade.is_some(), "[trade]"),
        (def.facedown || !def.covered.is_empty(), "pieces face down"),
        (
            def.stalemate_loses || def.stalemate_wins,
            "stalemate_loses and stalemate_wins",
        ),
        (!def.rosters.is_empty(), "rosters"),
        (!def.enlisted.is_empty(), "combined arms"),
    ];
    if let Some((_, what)) = other.iter().find(|(set, _)| *set) {
        return Err(format!("tables = 2 does not go with {what}"));
    }
    let gap = i8::try_from(players::TABLE_GAP).unwrap_or(i8::MAX);
    for piece in pieces.iter().filter(|piece| def.pieces.contains(&piece.id)) {
        let plain = |rule: &crate::piece::MoveRule| {
            rule.kind == MoveKind::Slide
                || (rule.kind == MoveKind::Leap
                    && rule
                        .symmetry
                        .expand(&rule.vectors)
                        .iter()
                        .all(|[file, _]| file.unsigned_abs() <= gap.unsigned_abs()))
        };
        if !piece.moves.iter().all(plain) || piece.copies.is_some() || !piece.grants.is_empty() || piece.respawns {
            return Err(format!(
                "piece '{}' does more than slide and leap over up to {gap} files, and tables = 2 keeps every piece on its board",
                piece.id
            ));
        }
    }
    Ok(())
}

/// Resolves `blocked_pair`: both pieces make one kind of step, the one of the second against that of the
/// first.
fn build_blocked_pair(ids: &[String], kinds: &[PieceKind]) -> Result<Option<BlockedPair>, String> {
    let [first, second] = ids else {
        return match ids.len() {
            0 => Ok(None),
            count => Err(format!("blocked_pair names two pieces, not {count}")),
        };
    };
    let find = |id: &String| -> Result<(KindId, (i8, i8)), String> {
        let (index, kind) = (0u16..)
            .zip(kinds)
            .find(|(_, kind)| &kind.id == id)
            .ok_or_else(|| format!("blocked_pair names '{id}', which is not in the pieces of this variant"))?;
        let steps: Vec<(i8, i8)> = kind
            .rules
            .iter()
            .filter(|rule| rule.mode != MoveMode::Capture)
            .flat_map(|rule| rule.vectors.iter().copied())
            .collect();
        match steps.as_slice() {
            &[step] if !kind.royal => Ok((KindId(index), step)),
            _ => Err(format!(
                "blocked_pair names '{id}', which is no pawn that moves one way"
            )),
        }
    };
    let ((first, step), (second, back)) = (find(first)?, find(second)?);
    if back != (-step.0, -step.1) {
        return Err("the two pieces of blocked_pair must move in opposite directions".to_string());
    }
    Ok(Some(BlockedPair {
        kinds: [first, second],
        step,
    }))
}

/// Resolves `[[lineups]]`: every one of them puts the same pieces on the same squares as the setup,
/// in some order.
fn build_lineups(
    defs: &[LineupDef],
    kinds: &[PieceKind],
    initial: &Board,
    square_on_board: &dyn Fn(&str) -> Result<Square, String>,
) -> Result<Vec<Lineup>, String> {
    if defs.len() == 1 {
        return Err("[[lineups]] needs at least two entries to choose from".to_string());
    }
    let half_turn = |square: Square| Square {
        file: initial.width() - 1 - square.file,
        rank: initial.height() - 1 - square.rank,
    };
    let mut lineups: Vec<Lineup> = Vec::with_capacity(defs.len());
    for def in defs {
        let label = format!("[[lineups]] '{}'", def.id);
        let plain_id = !def.id.is_empty()
            && def
                .id
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_');
        if !plain_id {
            return Err(format!("{label}: the id must be made of a-z, 0-9 and _"));
        }
        if lineups.iter().any(|lineup| lineup.id == def.id) {
            return Err(format!("{label} is listed more than once"));
        }
        if def.name.trim().is_empty() {
            return Err(format!("{label}: name must not be empty"));
        }
        let mut white = Vec::with_capacity(def.squares.len());
        for (square, piece) in &def.squares {
            let square = square_on_board(square).map_err(|message| format!("{label}: {message}"))?;
            let kind = (0u16..)
                .zip(kinds)
                .find(|(_, kind)| &kind.id == piece)
                .ok_or_else(|| format!("{label} names '{piece}', which is not in the pieces of this variant"))?;
            if kind.1.royal || kind.1.has_first_move_rule || kind.1.castling || kind.1.castle_partner {
                return Err(format!(
                    "{label}: '{piece}' cannot be set out differently: its moves depend on where it starts"
                ));
            }
            white.push((square, KindId(kind.0)));
        }
        white.sort_by_key(|(square, _)| (square.rank, square.file));
        let mut black: Vec<(Square, KindId)> = white.iter().map(|&(square, kind)| (half_turn(square), kind)).collect();
        black.sort_by_key(|(square, _)| (square.rank, square.file));
        if lineups.first().is_some_and(|first| {
            !first
                .white
                .iter()
                .map(|(square, _)| square)
                .eq(white.iter().map(|(square, _)| square))
        }) {
            return Err(format!("{label} fills other squares than the first entry"));
        }
        for (color, places) in [(Color::White, &white), (Color::Black, &black)] {
            let mut wanted: Vec<u16> = places.iter().map(|(_, kind)| kind.0).collect();
            let mut there: Vec<u16> = places
                .iter()
                .filter_map(|&(square, _)| initial.get(square))
                .filter(|piece| piece.color == color)
                .map(|piece| piece.kind.0)
                .collect();
            wanted.sort_unstable();
            there.sort_unstable();
            if wanted.is_empty() || wanted != there {
                return Err(format!(
                    "{label}: {color} has other pieces on these squares in the setup"
                ));
            }
        }
        lineups.push(Lineup {
            id: def.id.clone(),
            name: def.name.clone(),
            name_en: def.name_en.clone(),
            white,
            black,
        });
    }
    Ok(lineups)
}

/// How far, in king steps, a piece of each kind may capture with its own moves: an upper bound, so
/// that attack tests skip the pieces too far away to matter. `None` when there is none: slides
/// without a limit, bent moves, hops, teleports, the edge, copying pieces, and every kind when the
/// map has portals (a move onto a portal lands anywhere). Moves a neighbour grants are not
/// included: see `movegen::may_capture_at`.
fn capture_reaches(kinds: &[PieceKind], portals: bool) -> Vec<Option<u8>> {
    fn rule_reach(rule: &CompiledRule) -> Option<u8> {
        if rule.mode == MoveMode::Move {
            return Some(0);
        }
        let longest = rule
            .vectors
            .iter()
            .map(|&(df, dr)| df.unsigned_abs().max(dr.unsigned_abs()))
            .max()
            .unwrap_or(0);
        match rule.kind {
            MoveKind::Leap => Some(longest),
            MoveKind::Slide if rule.max > 0 => longest.checked_mul(rule.max),
            // A fan step is the first step moved one square aside.
            MoveKind::Path => match rule.turn {
                Some(Turn::Fan) => longest.checked_add(1)?.checked_mul(rule.max),
                _ => longest.checked_mul(rule.max),
            },
            MoveKind::Swap => Some(0),
            // The piece taken is at most `max` steps away; the landing square does not count.
            MoveKind::Jump if rule.max > 0 => longest.checked_mul(rule.max),
            MoveKind::Slide | MoveKind::Bent | MoveKind::Hop | MoveKind::Teleport | MoveKind::Edge | MoveKind::Jump => {
                None
            }
        }
    }
    // None (no bound) wins over any number.
    let widest = |a: Option<u8>, b: Option<u8>| a.zip(b).map(|(a, b)| a.max(b));
    kinds
        .iter()
        .map(|kind| {
            if portals || kind.copies.is_some() {
                None
            } else {
                kind.rules.iter().map(rule_reach).fold(Some(0), widest)
            }
        })
        .collect()
}

/// Most moves a side may make in one turn under `moves_per_turn` and `moves_by_side`.
pub const MAX_MOVES_PER_TURN: u8 = 3;

/// Most moves a turn may have under `progressive` (roadmap 21).
pub const MAX_PROGRESSIVE: u8 = 8;

/// Variant ids may also contain `-` (for example `fantasy-fog`).
pub(crate) fn is_variant_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

impl Variant {
    /// Validates `def` against the available `pieces` and `tiles` and builds the variant.
    pub fn build(def: &VariantDef, pieces: &[PieceDef], tiles: &[TileDef]) -> Result<Variant, CoreError> {
        let fail = |message: String| CoreError::InvalidData(format!("variant '{}': {message}", def.id));

        if !is_variant_id(&def.id) {
            return Err(fail("id must be non-empty and use only a-z, 0-9, _ and -".to_string()));
        }
        if def.tables > 2 {
            return Err(fail(format!("tables = {}: there are one or two", def.tables)));
        }
        let teams = def.tables == 2;
        let widest = if def.geometry == Geometry::Round || teams {
            MAX_SECTORS
        } else {
            MAX_BOARD_SIZE
        };
        for (label, size, most) in [("width", def.width, widest), ("height", def.height, MAX_BOARD_SIZE)] {
            if !(1..=most).contains(&size) {
                return Err(fail(format!("{label} {size} is outside 1..={most}")));
            }
        }
        let win = match def.win.as_str() {
            "capture_royal" => WinCondition::CaptureRoyal,
            "checkmate" => {
                if def.fog {
                    return Err(fail(
                        "win = \"checkmate\" cannot be combined with fog = true: the list of legal moves would reveal hidden attackers".to_string(),
                    ));
                }
                WinCondition::Checkmate
            }
            "capture_all" => {
                if def.fog || def.ambush.is_some() {
                    return Err(fail(
                        "win = \"capture_all\" does not go with fog or ambush yet (roadmap 22)".to_string(),
                    ));
                }
                if def.players.is_some_and(|players| players != 2) {
                    return Err(fail("win = \"capture_all\" needs two players".to_string()));
                }
                WinCondition::CaptureAll
            }
            "lose_all" => {
                let clashes = [
                    (def.fog, "fog"),
                    (def.ambush.is_some(), "[ambush]"),
                    (def.players.is_some_and(|players| players != 2), "more than two players"),
                    (def.drops.is_some(), "[drops]"),
                    (def.circe, "circe"),
                    (def.perpetual.is_some(), "[perpetual]"),
                    (def.goal.is_some(), "[goal]"),
                    (def.points.is_some(), "[points]"),
                    (!def.lineups.is_empty(), "[[lineups]]"),
                    (!def.losses.is_empty(), "[[losses]]"),
                    (def.extinction, "extinction"),
                    (def.checks_to_win > 0, "checks_to_win"),
                    (def.pass || def.bikjang, "pass and bikjang"),
                    (def.benedict, "benedict"),
                ];
                if let Some((_, what)) = clashes.iter().find(|(set, _)| *set) {
                    return Err(fail(format!(
                        "win = \"lose_all\" does not go with {what}: a side wins by losing every piece, which this would hide, prevent or contradict"
                    )));
                }
                WinCondition::LoseAll
            }
            other => return Err(fail(format!("unknown win condition '{other}'"))),
        };
        if def.pieces.is_empty() {
            return Err(fail("pieces must list at least one piece".to_string()));
        }
        if let Some(ambush) = def.ambush {
            if win == WinCondition::Checkmate && def.no_checks {
                return Err(fail(
                    "no_checks does not go with [ambush]: a move that is refused would tell of a hidden piece"
                        .to_string(),
                ));
            }
            if ambush.max_hidden == 0 {
                return Err(fail(
                    "[ambush] max_hidden must be at least 1; remove the table to turn ambush off".to_string(),
                ));
            }
        }
        if def.atomic > 0 {
            if win == WinCondition::Checkmate {
                return Err(fail(
                    "atomic only works with win = \"capture_royal\": a capture may blow up a royal piece".to_string(),
                ));
            }
            if def.atomic > MAX_BOARD_SIZE {
                return Err(fail(format!(
                    "atomic = {} is larger than the largest board ({MAX_BOARD_SIZE})",
                    def.atomic
                )));
            }
        }

        // Who plays, and how each player's coordinates sit on the board.
        let player_count = def.players.unwrap_or(2);
        if !(2..=6).contains(&player_count) {
            return Err(fail(format!("players = {player_count} is outside 2..=6")));
        }
        let colors = &COLORS[..usize::from(player_count)];
        let frames = if teams {
            check_tables(def, player_count, pieces).map_err(&fail)?;
            players::table_frames(def.width, def.height)
        } else {
            players::frames(colors, def.geometry, def.width, def.height)
        }
        .map_err(&fail)?;
        if player_count > 2 && win == WinCondition::Checkmate {
            return Err(fail(format!(
                "win = \"checkmate\" needs two players, not {player_count}: use \"capture_royal\""
            )));
        }
        if def.annex && player_count < 3 {
            return Err(fail(
                "annex = true needs more than two players: with two, taking the royal piece ends the game".to_string(),
            ));
        }
        if def.geometry == Geometry::Kingdoms && win == WinCondition::Checkmate {
            return Err(fail(
                "win = \"checkmate\" is not supported on the three-kingdoms board: use \"capture_royal\"".to_string(),
            ));
        }
        // Setups and zones of White are carried to the others instead of written out twice.
        let shared = player_count > 2 || matches!(def.geometry, Geometry::Hex | Geometry::Round);

        let area = usize::from(def.width) * usize::from(def.height);
        let index_of = |square: Square| usize::from(square.rank) * usize::from(def.width) + usize::from(square.file);
        let square_on_board = |text: &str| -> Result<Square, String> {
            let square = Square::parse(text).map_err(|error| error.to_string())?;
            if square.file < def.width && square.rank < def.height {
                Ok(square)
            } else {
                Err(format!(
                    "square {square} is outside the {}x{} board",
                    def.width, def.height
                ))
            }
        };

        // The map tiles of this variant; tile 0 is always the plain square.
        let mut tile_kinds = vec![TileKind::plain()];
        let mut tile_defs: Vec<&TileDef> = Vec::with_capacity(def.tiles.len());
        for id in &def.tiles {
            if id == PLAIN_TILE {
                return Err(fail(format!(
                    "tiles must not list '{PLAIN_TILE}': the plain square is always available"
                )));
            }
            if tile_kinds.iter().any(|tile| &tile.id == id) {
                return Err(fail(format!("tile '{id}' is listed more than once")));
            }
            let tile = tiles
                .iter()
                .find(|tile| &tile.id == id)
                .ok_or_else(|| fail(format!("unknown tile '{id}'")))?;
            tile.validate()?;
            if let Some(other) = tile_kinds.iter().find(|other| other.symbol == tile.symbol_char()) {
                return Err(fail(format!(
                    "tiles '{}' and '{}' share the symbol '{}'",
                    other.id, tile.id, tile.symbol
                )));
            }
            tile_kinds.push(TileKind::from_def(tile));
            tile_defs.push(tile);
        }
        if def.geometry == Geometry::Hex && !tile_kinds.iter().any(|tile| tile.id == VOID_TILE) {
            let void = tiles.iter().find(|tile| tile.id == VOID_TILE).ok_or_else(|| {
                fail(format!(
                    "a hexagonal board needs the '{VOID_TILE}' tile for the cells outside the hexagon"
                ))
            })?;
            void.validate()?;
            tile_kinds.push(TileKind::from_def(void));
            tile_defs.push(void);
        }
        if tile_kinds.len() > usize::from(u8::MAX) {
            return Err(fail(format!("uses {} tiles, the limit is 254", def.tiles.len())));
        }
        let mut flips: Vec<(usize, u8)> = Vec::new();
        for (index, tile) in tile_defs.iter().enumerate() {
            if tile.flips_to.is_empty() {
                continue;
            }
            let target = tile_position(&tile_kinds, &tile.flips_to).ok_or_else(|| {
                fail(format!(
                    "tile '{}' flips to '{}', which is not in the tiles of this variant",
                    tile.id, tile.flips_to
                ))
            })?;
            let target_kind = &tile_kinds[usize::from(target)];
            if target_kind.is_deadly() || target_kind.switch {
                return Err(fail(format!(
                    "tile '{}' flips to '{}': a switch may not lay bombs, traps or other switches",
                    tile.id, target_kind.id
                )));
            }
            flips.push((index + 1, target));
        }
        for (index, target) in flips {
            tile_kinds[index].flips_to = Some(target);
        }
        // What a tile becomes when a piece steps on it or leaves it (roadmap 24).
        for (index, tile) in tile_defs.iter().enumerate() {
            for (what, id, stepped) in [
                ("trodden_to", &tile.trodden_to, true),
                ("crumbles_to", &tile.crumbles_to, false),
            ] {
                if id.is_empty() {
                    continue;
                }
                let target = tile_position(&tile_kinds, id).ok_or_else(|| {
                    fail(format!(
                        "tile '{}' sets {what} = '{id}', which is not in the tiles of this variant",
                        tile.id
                    ))
                })?;
                let target_kind = &tile_kinds[usize::from(target)];
                if target_kind.is_deadly() || target_kind.id == VOID_TILE {
                    return Err(fail(format!(
                        "tile '{}' sets {what} = '{id}': bombs, traps and '{VOID_TILE}' are only placed by the map",
                        tile.id
                    )));
                }
                if stepped {
                    tile_kinds[index + 1].trodden_to = Some(target);
                } else {
                    tile_kinds[index + 1].crumbles_to = Some(target);
                }
            }
        }
        // Tiles laid over another one (roadmap 30).
        for (id, below) in &def.over {
            let (Some(top), Some(under)) = (tile_position(&tile_kinds, id), tile_position(&tile_kinds, below)) else {
                return Err(fail(format!(
                    "over: '{id}' = '{below}' names a tile that is not in the tiles of this variant"
                )));
            };
            if top == under
                || under == 0
                || def.over.contains_key(below)
                || tile_kinds[usize::from(under)].does_something()
            {
                return Err(fail(format!(
                    "over: '{id}' cannot lie over '{below}': the tile below must be another tile of the map that does nothing by itself and lies over nothing"
                )));
            }
            tile_kinds[usize::from(top)].under = Some(under);
        }
        if win == WinCondition::Checkmate
            && let Some((tile, what)) = tile_kinds.iter().find_map(|tile| {
                let what = [
                    (tile.fatal, "fatal"),
                    (tile.trodden_to.is_some(), "trodden_to"),
                    (tile.crumbles_to.is_some(), "crumbles_to"),
                ];
                what.iter().find(|(set, _)| *set).map(|(_, what)| (tile, *what))
            })
        {
            return Err(fail(format!(
                "tile '{}' sets {what}, which only works with win = \"capture_royal\": a step may then open a line to a royal piece",
                tile.id
            )));
        }
        if let Some(switch) = tile_kinds.iter().find(|tile| tile.switch) {
            if !tile_kinds.iter().any(|tile| tile.flips_to.is_some()) {
                return Err(fail(format!(
                    "tile '{}' is a switch, but no tile of this variant flips",
                    switch.id
                )));
            }
            if win == WinCondition::Checkmate {
                return Err(fail(format!(
                    "tile '{}' is a switch, which only works with win = \"capture_royal\": opening a gate may expose a royal piece",
                    switch.id
                )));
            }
        }
        if !def.fog
            && let Some(cover) = tile_kinds.iter().find(|tile| tile.conceals)
        {
            return Err(fail(format!(
                "tile '{}' conceals pieces, which needs fog = true",
                cover.id
            )));
        }
        if !def.fog
            && let Some(piece) = def
                .pieces
                .iter()
                .filter_map(|id| pieces.iter().find(|piece| piece.id == *id))
                .find(|piece| piece.needs_fog())
        {
            let what = if piece.stealth { "stealth" } else { "cloaks" };
            return Err(fail(format!(
                "piece '{}' sets {what}, which needs fog = true: without fog nothing is ever hidden",
                piece.id
            )));
        }

        // Zones are written from White's side and carried to the others by their frames (Black of
        // a two-player game: mirrored top to bottom).
        let mut zones: Vec<Zone> = Vec::with_capacity(def.zones.len());
        for zone in &def.zones {
            if !is_piece_id(&zone.id) {
                return Err(fail(format!(
                    "zone id '{}' must be non-empty and use only a-z, 0-9 and _",
                    zone.id
                )));
            }
            if zones.iter().any(|other| other.id == zone.id) {
                return Err(fail(format!("zone '{}' is defined more than once", zone.id)));
            }
            if zone.squares.is_empty() {
                return Err(fail(format!("zone '{}' has no squares", zone.id)));
            }
            let mut cells = vec![vec![false; area]; colors.len()];
            for text in &zone.squares {
                let (first, second) = text.split_once(':').unwrap_or((text.as_str(), text.as_str()));
                let corners = square_on_board(first).and_then(|a| square_on_board(second).map(|b| (a, b)));
                let (a, b) = corners.map_err(|message| fail(format!("zone '{}': \"{text}\": {message}", zone.id)))?;
                for rank in a.rank.min(b.rank)..=a.rank.max(b.rank) {
                    for file in a.file.min(b.file)..=a.file.max(b.file) {
                        for (player, frame) in cells.iter_mut().zip(&frames) {
                            // A cell of a hexagonal grid may turn off the grid: it is a hole. On the
                            // three-kingdoms board White's far side (the two other halves) goes
                            // round to the others' far sides, as every sector of a round board does.
                            let square = Square { file, rank };
                            if zone.shared {
                                player[index_of(square)] = true;
                                continue;
                            }
                            if let Some(square) = frame.carry_round(square, def.geometry, def.width, def.height) {
                                player[index_of(square)] = true;
                            }
                        }
                    }
                }
            }
            zones.push(Zone {
                id: zone.id.clone(),
                cells,
            });
        }
        let zone_index = |piece: &PieceDef, what: &str, id: &str| -> Result<Option<usize>, CoreError> {
            if id.is_empty() {
                return Ok(None);
            }
            zones.iter().position(|zone| zone.id == id).map(Some).ok_or_else(|| {
                fail(format!(
                    "piece '{}' {what} the zone '{id}', which this variant does not define",
                    piece.id
                ))
            })
        };

        // Resolve the piece list; KindId is the position in this list.
        for id in def.symbols.keys() {
            if !def.pieces.contains(id) {
                return Err(fail(format!(
                    "symbols names '{id}', which is not in the pieces of this variant"
                )));
            }
        }
        let enlisted = enlisted_pieces(def, pieces).map_err(&fail)?;
        let mut selected: Vec<(&PieceDef, char)> = Vec::with_capacity(def.pieces.len());
        for id in &def.pieces {
            if selected.iter().any(|(piece, _)| &piece.id == id) {
                return Err(fail(format!("piece '{id}' is listed more than once")));
            }
            // Enlisted pieces first: they are not what their files, or a bonus, made them.
            let piece = enlisted
                .iter()
                .chain(def.made.iter().map(|made| &made.piece))
                .chain(pieces)
                .find(|piece| &piece.id == id)
                .ok_or_else(|| fail(format!("unknown piece '{id}'")))?;
            // One that is enlisted was checked as its file has it.
            if !def.enlisted.contains(id) {
                piece.validate()?;
            }
            let symbol = match def.symbols.get(id) {
                None => piece.symbol_char(),
                Some(text) => {
                    let mut chars = text.chars();
                    match (chars.next(), chars.next()) {
                        // Accented letters too: some games have more kinds than the alphabet letters.
                        (Some(c), None) if c.is_uppercase() && upper(lower(c)) == c && lower(c) != c => c,
                        _ => {
                            return Err(fail(format!(
                                "symbols gives '{id}' the symbol '{text}', which is not one uppercase letter"
                            )));
                        }
                    }
                }
            };
            if let Some((other, _)) = selected.iter().find(|(_, other)| *other == symbol) {
                return Err(fail(format!(
                    "pieces '{}' and '{}' share the symbol '{symbol}'",
                    other.id, piece.id
                )));
            }
            selected.push((piece, symbol));
        }
        let kind_id = |id: &str| {
            selected
                .iter()
                .position(|(piece, _)| piece.id == id)
                .and_then(kind_id_from_index)
        };

        let transform = |piece: &PieceDef, what: &str, target: &str| -> Result<Option<KindId>, CoreError> {
            if target.is_empty() {
                return Ok(None);
            }
            kind_id(target).map(Some).ok_or_else(|| {
                fail(format!(
                    "piece '{}' {what} '{target}', which is not in this variant",
                    piece.id
                ))
            })
        };
        // For each kind, whether it has one of `tags`; `any` is the answer for an empty list.
        let tagged = |tags: &[String], any: bool| -> Vec<bool> {
            selected
                .iter()
                .map(|(piece, _)| {
                    if tags.is_empty() {
                        any
                    } else {
                        piece.tags.iter().any(|tag| tags.contains(tag))
                    }
                })
                .collect()
        };
        let mut kinds = Vec::with_capacity(selected.len());
        for &(piece, symbol) in &selected {
            // `[promotions]` takes the place of what the piece files say.
            let targets: Vec<&String> = match &def.promotions {
                None => piece.promotes_to.iter().collect(),
                Some(table) => table.pieces.get(&piece.id).into_iter().collect(),
            };
            let promotes_in = match &def.promotions {
                Some(table) if !targets.is_empty() => &table.zone,
                Some(_) => "",
                None => &piece.promotes_in,
            };
            let mut promotes_to = Vec::with_capacity(targets.len());
            for target in targets {
                let target_id = kind_id(target).ok_or_else(|| {
                    fail(format!(
                        "piece '{}' promotes to '{target}', which is not in this variant",
                        piece.id
                    ))
                })?;
                promotes_to.push(target_id);
            }
            let mut rules = Vec::with_capacity(piece.moves.len());
            for rule in &piece.moves {
                rules.push(CompiledRule {
                    kind: rule.kind,
                    vectors: rule
                        .symmetry
                        .expand(&rule.vectors)
                        .into_iter()
                        .map(|[f, r]| (f, r))
                        .collect(),
                    mode: rule.mode,
                    max: rule.max,
                    min: rule.min,
                    turn: rule.turn,
                    only_unmoved: rule.only_unmoved,
                    lame: rule.lame,
                    royal_only: rule.royal_only,
                    same_color: rule.same_color,
                    from_zone: zone_index(piece, "has a move rule that starts in", &rule.from_zone)?,
                    to_zone: zone_index(piece, "has a move rule that ends in", &rule.to_zone)?,
                    multi: rule.multi,
                    remote: rule.remote,
                    again: rule.again,
                    target_kinds: if rule.shuns.is_empty() {
                        tagged(&rule.targets, true)
                    } else {
                        tagged(&rule.shuns, false).iter().map(|shunned| !shunned).collect()
                    },
                    shuns: rule.shuns.clone(),
                    targets: rule.targets.clone(),
                    blocking_kinds: tagged(&rule.blocked_by, true),
                    blocked_by: rule.blocked_by.clone(),
                });
            }
            let leaves_tile = if piece.leaves_tile.is_empty() {
                None
            } else {
                let tile = tile_position(&tile_kinds, &piece.leaves_tile).ok_or_else(|| {
                    fail(format!(
                        "piece '{}' leaves the tile '{}', which is not in the tiles of this variant",
                        piece.id, piece.leaves_tile
                    ))
                })?;
                let kind = &tile_kinds[usize::from(tile)];
                if kind.is_deadly() || kind.switch || !tile_defs[usize::from(tile) - 1].transforms_to.is_empty() {
                    return Err(fail(format!(
                        "piece '{}' leaves the tile '{}': pieces may not lay bombs, traps, treasures or switches",
                        piece.id, kind.id
                    )));
                }
                Some(tile)
            };
            kinds.push(PieceKind {
                id: piece.id.clone(),
                name: piece.name.clone(),
                name_en: piece.name_en.clone(),
                symbol,
                letter: def.letters.get(&piece.id).copied().unwrap_or_else(|| {
                    if crate::synergy::base_id(&piece.id) == piece.id {
                        symbol
                    } else {
                        crate::synergy::letter_of(&def.symbols, piece)
                    }
                }),
                value: piece.value,
                // In losing chess the king is an ordinary piece and does not castle.
                royal: piece.royal && win != WinCondition::LoseAll,
                promotes_to,
                castling: piece.castling && win != WinCondition::LoseAll,
                castle_partner: piece.castle_partner,
                en_passant: piece.en_passant,
                en_passant_from: zone_index(piece, "can be captured en passant from", &piece.en_passant_from)?,
                detect: piece.detect,
                glyph: piece.glyph.clone(),
                icon: piece.icon.clone(),
                family: piece.family.clone(),
                tags: piece.tags.clone(),
                promotes_in: zone_index(piece, "promotes in", promotes_in)?,
                // A tile laid over another lets in and through what both let (roadmap 30).
                enter: tile_kinds
                    .iter()
                    .map(|tile| {
                        tile.lets_in(&piece.tags)
                            && tile
                                .under
                                .is_none_or(|under| tile_kinds[usize::from(under)].lets_in(&piece.tags))
                    })
                    .collect(),
                pass: tile_kinds
                    .iter()
                    .map(|tile| {
                        tile.lets_through(&piece.tags)
                            && tile
                                .under
                                .is_none_or(|under| tile_kinds[usize::from(under)].lets_through(&piece.tags))
                    })
                    .collect(),
                has_first_move_rule: rules.iter().any(|rule| rule.only_unmoved),
                teleports: rules.iter().any(|rule| rule.kind == MoveKind::Teleport),
                rules,
                becomes: transform(piece, "turns into", &piece.becomes)?,
                promotes_on_capture: transform(piece, "promotes on capture to", &piece.promotes_on_capture)?,
                only_royal_captures: piece.only_royal_captures,
                infects: piece.infects,
                moves_again: piece.moves_again,
                steps: piece.steps,
                copies: piece.copies,
                sight: piece.sight,
                immobile: piece.immobile,
                spares_royal: piece.spares_royal,
                warded: piece.warded,
                respawns: piece.respawns,
                revives_as: transform(piece, "comes back as", &piece.revives_as)?,
                mirrors: piece.mirrors,
                returns: piece.returns,
                leaves: transform(piece, "leaves", &piece.leaves)?,
                leaves_tile,
                kills_captor: piece.kills_captor,
                explodes: piece.explodes,
                bomb_proof: piece.bomb_proof,
                grants: transform(piece, "grants the moves of", &piece.grants)?,
                freezes: piece.freezes,
                shields: piece.shields,
                stealth: piece.stealth,
                withdraws: piece.withdraws,
                pinches: piece.pinches,
                paralyzes: piece.paralyzes,
                guards: piece.guards,
                converts: piece.converts,
                perishes: piece.perishes,
                approaches: piece.approaches,
                coordinates: piece.coordinates,
                pushes: piece.pushes,
                cloaks: piece.cloaks,
                prey: prey_of(piece, &kind_id),
                breaks: tile_kinds.iter().map(|tile| tile.broken_by_tags(&piece.tags)).collect(),
                carries: piece.carries,
                loads: tagged(&piece.carries_tags, false),
                carries_tags: piece.carries_tags.clone(),
                flak: piece.flak,
                airborne: piece.airborne,
                hero: transform(piece, "becomes the hero", &piece.hero)?,
                own_ways: def.enlisted.contains(&piece.id) && piece.has_own_ways(),
                traits: piece.traits.clone(),
                made_of: def
                    .made
                    .iter()
                    .find(|made| made.piece.id == piece.id)
                    .map(|made| made.of.clone())
                    .unwrap_or_default(),
            });
            if win == WinCondition::Checkmate
                && let Some(what) = piece.capture_royal_only()
            {
                return Err(fail(format!(
                    "piece '{}' sets {what}, which only works with win = \"capture_royal\"",
                    piece.id
                )));
            }
        }
        for (index, tile) in tile_defs.iter().enumerate() {
            if tile.transforms_to.is_empty() {
                continue;
            }
            let target = kind_id(&tile.transforms_to).ok_or_else(|| {
                fail(format!(
                    "tile '{}' turns pieces into '{}', which is not in the pieces of this variant",
                    tile.id, tile.transforms_to
                ))
            })?;
            if kinds[usize::from(target.0)].royal {
                return Err(fail(format!(
                    "tile '{}' turns pieces into the royal '{}': a side may not gain royal pieces",
                    tile.id, tile.transforms_to
                )));
            }
            tile_kinds[index + 1].transforms_to = Some(target);
        }
        if win == WinCondition::Checkmate
            && let Some(bomb) = tile_kinds.iter().find(|tile| tile.explodes > 0)
        {
            return Err(fail(format!(
                "tile '{}' explodes, which only works with win = \"capture_royal\"",
                bomb.id
            )));
        }

        // Starting position: rows are listed from the top rank down.
        if def.setup.len() != usize::from(def.height) {
            return Err(fail(format!(
                "setup has {} rows, expected {}",
                def.setup.len(),
                def.height
            )));
        }
        let mut initial = Board::empty(def.width, def.height);
        for (row_index, row) in def.setup.iter().enumerate() {
            let row_number = row_index + 1;
            let cells = parse_setup_row(row, def.width, &kinds)
                .map_err(|message| fail(format!("setup row {row_number} (\"{row}\") {message}")))?;
            // Row count equals height, so the subtraction cannot underflow.
            let rank = def.height - 1 - u8::try_from(row_index).unwrap_or(u8::MAX);
            for (file, cell) in (0u8..).zip(cells) {
                if shared && cell.is_some_and(|piece| piece.color != Color::White) {
                    return Err(fail(format!(
                        "setup row {row_number} (\"{row}\"): with {player_count} players, on a hexagonal and on a round board the setup lists White's pieces only (upper case); the others get theirs turned towards them"
                    )));
                }
                initial.set(Square { file, rank }, cell);
            }
        }
        if !def.rosters.is_empty() && (!shared || def.rosters.len() + 1 != usize::from(player_count)) {
            return Err(fail(format!(
                "rosters has {} setups: it needs one for every player after White, on a board where the setup is turned to every player",
                def.rosters.len()
            )));
        }
        if shared {
            let white: Vec<(Square, Piece)> = initial.pieces().collect();
            for (player, (&color, frame)) in colors.iter().zip(&frames).enumerate().skip(1) {
                let own = match def.rosters.get(player - 1) {
                    Some(rows) => roster(rows, def.width, def.height, &kinds)
                        .map_err(|message| fail(format!("rosters, {color}: {message}")))?,
                    None => white.clone(),
                };
                for &(square, piece) in &own {
                    let kind = &kinds[usize::from(piece.kind.0)];
                    // A position set up by hand has pieces in the halves of the others too.
                    let Some(target) = frame.carry_round(square, def.geometry, def.width, def.height) else {
                        return Err(fail(format!(
                            "{color}'s {} (White's on {square}) falls off the board",
                            kind.id
                        )));
                    };
                    if initial.get(target).is_some() {
                        return Err(fail(format!(
                            "{color}'s {} (White's on {square}) lands on {target}, which is already taken",
                            kind.id
                        )));
                    }
                    initial.set(target, Some(Piece { color, ..piece }));
                }
            }
        }

        if win.has_no_royal() {
            if let Some(royal) = kinds.iter().find(|kind| kind.royal) {
                return Err(fail(format!(
                    "win = \"capture_all\" is for games without a royal piece, but '{}' is royal",
                    royal.id
                )));
            }
            for &color in colors {
                if !initial.pieces().any(|(_, piece)| piece.color == color) {
                    return Err(fail(format!("{color} has no piece in the setup")));
                }
            }
        }
        if def.kingless.is_some() && (win.has_no_royal() || player_count != 2) {
            return Err(fail(
                "kingless needs two players and a game won by taking or mating a royal piece".to_string(),
            ));
        }
        for &color in colors.iter().filter(|_| !win.has_no_royal()) {
            let has_royal = initial
                .pieces()
                .any(|(_, piece)| piece.color == color && piece.members().any(|kind| kinds[usize::from(kind.0)].royal));
            if def.kingless == Some(color) {
                if has_royal || !initial.pieces().any(|(_, piece)| piece.color == color) {
                    return Err(fail(format!(
                        "kingless = \"{color}\": its setup must have pieces, and no royal one"
                    )));
                }
                continue;
            }
            if !has_royal {
                return Err(fail(format!("{color} has no royal piece in the setup")));
            }
        }

        // The map, in the same row order as the setup.
        if !def.map.is_empty() {
            if def.map.len() != usize::from(def.height) {
                return Err(fail(format!("map has {} rows, expected {}", def.map.len(), def.height)));
            }
            for (row_index, row) in def.map.iter().enumerate() {
                let row_number = row_index + 1;
                let row_tiles = parse_map_row(row, def.width, &tile_kinds)
                    .map_err(|message| fail(format!("map row {row_number} (\"{row}\") {message}")))?;
                let rank = def.height - 1 - u8::try_from(row_index).unwrap_or(u8::MAX);
                for (file, tile) in (0u8..).zip(row_tiles) {
                    initial.set_tile(Square { file, rank }, tile);
                }
            }
        }
        let void = tile_position(&tile_kinds, VOID_TILE);
        if def.geometry == Geometry::Hex
            && let Some(void) = void
        {
            for rank in 0..def.height {
                for file in 0..def.width {
                    let square = Square { file, rank };
                    if players::on_hexagon(square, def.width) {
                        continue;
                    }
                    match initial.tile(square) {
                        0 => initial.set_tile(square, void),
                        tile if tile == void => {}
                        tile => {
                            return Err(fail(format!(
                                "map puts '{}' on {square}, outside the hexagon",
                                tile_kinds[usize::from(tile)].id
                            )));
                        }
                    }
                }
            }
        }
        if teams {
            let gap = def.width / 2 - 1..=def.width / 2;
            let parted = (0..def.height)
                .flat_map(|rank| gap.clone().map(move |file| Square { file, rank }))
                .all(|square| void == Some(initial.tile(square)));
            if !parted {
                return Err(fail(format!(
                    "tables = 2 needs '{VOID_TILE}' on the two files between the boards"
                )));
            }
        }
        let holes: Vec<bool> = match void {
            Some(void) => (0..area)
                .map(|index| {
                    let square = Square {
                        file: u8::try_from(index % usize::from(def.width)).unwrap_or(0),
                        rank: u8::try_from(index / usize::from(def.width)).unwrap_or(0),
                    };
                    initial.tile(square) == void
                })
                .collect(),
            None => Vec::new(),
        };
        for (square, piece) in initial.pieces() {
            let kind = &kinds[usize::from(piece.kind.0)];
            let tile = &tile_kinds[usize::from(initial.tile(square))];
            if !tile.lets_in(&kind.tags) {
                return Err(fail(format!(
                    "setup puts the {} {} on {square}, a '{}' tile it cannot enter",
                    piece.color, kind.id, tile.id
                )));
            }
            if tile.is_deadly() {
                return Err(fail(format!(
                    "setup puts the {} {} on {square}, a bomb or a trap ('{}')",
                    piece.color, kind.id, tile.id
                )));
            }
        }

        // Portals come in pairs and sit on plain squares. Stop 0 is where they start; one-way
        // portals never move.
        let mut layouts: Vec<&[[String; 2]]> = vec![&def.portals];
        let mut portal_every = 0;
        if let Some(cycle) = &def.portal_cycle {
            if cycle.every == 0 {
                return Err(fail("[portal_cycle] every must be at least 1".to_string()));
            }
            if cycle.stops.is_empty() || cycle.stops.len() >= usize::from(u8::MAX) {
                return Err(fail(format!(
                    "[portal_cycle] has {} stops, between 1 and 254 are needed",
                    cycle.stops.len()
                )));
            }
            portal_every = cycle.every;
            layouts.extend(cycle.stops.iter().map(Vec::as_slice));
            if layouts.iter().all(|pairs| pairs.is_empty()) {
                return Err(fail("[portal_cycle] has no portal to move at any stop".to_string()));
            }
        }
        let any_portal = !def.one_way_portals.is_empty() || layouts.iter().any(|pairs| !pairs.is_empty());
        let mut portals: Vec<Vec<Portal>> = Vec::with_capacity(layouts.len());
        let mut exits: Vec<Vec<Option<Square>>> = Vec::new();
        let mut ends: Vec<bool> = if any_portal { vec![false; area] } else { Vec::new() };
        for (stop, layout) in layouts.iter().enumerate() {
            let mut joined = Vec::with_capacity(layout.len() + def.one_way_portals.len());
            let mut ways: Vec<Option<Square>> = if any_portal { vec![None; area] } else { Vec::new() };
            let mut taken: Vec<bool> = vec![false; ways.len()];
            let pairs = layout
                .iter()
                .map(|pair| (pair, false))
                .chain(def.one_way_portals.iter().map(|pair| (pair, true)));
            for (index, ([first, second], one_way)) in pairs.enumerate() {
                let name = if stop == 0 {
                    format!("portal {}", index + 1)
                } else {
                    format!("[portal_cycle] stop {stop}, portal {}", index + 1)
                };
                let squares = square_on_board(first).and_then(|a| square_on_board(second).map(|b| (a, b)));
                let (a, b) = squares.map_err(|message| fail(format!("{name}: {message}")))?;
                if a == b {
                    return Err(fail(format!("{name} joins {a} to itself")));
                }
                for end in [a, b] {
                    if taken[index_of(end)] {
                        return Err(fail(format!("{name}: {end} already belongs to another portal")));
                    }
                    // A tile that only lets pieces in or keeps them out may hold a portal (roadmap 30):
                    // the mainland or the sea of Cờ Tư Lệnh.
                    let tile = &tile_kinds[usize::from(initial.tile(end))];
                    if tile.does_something() || tile.id == VOID_TILE {
                        return Err(fail(format!(
                            "{name}: {end} is a '{}' tile, a portal needs a plain square or one that only lets pieces in or keeps them out",
                            tile.id
                        )));
                    }
                }
                ways[index_of(a)] = Some(b);
                if !one_way {
                    ways[index_of(b)] = Some(a);
                }
                for end in [a, b] {
                    taken[index_of(end)] = true;
                    ends[index_of(end)] = true;
                }
                joined.push(Portal { a, b, one_way });
            }
            portals.push(joined);
            if any_portal {
                exits.push(ways);
            }
        }

        // Scheduled tile changes.
        let mut events = Vec::with_capacity(def.events.len());
        for (index, event) in def.events.iter().enumerate() {
            let number = index + 1;
            let (first, every) = match (event.at_ply, event.every, event.first) {
                (Some(at), None, None) => (at, 0),
                (None, Some(every), first) => (first.unwrap_or(every), every),
                (Some(_), Some(_), _) => {
                    return Err(fail(format!(
                        "event {number} sets both at_ply and every; use one of them"
                    )));
                }
                (Some(_), None, Some(_)) => {
                    return Err(fail(format!("event {number}: first only goes with every")));
                }
                (None, None, _) => return Err(fail(format!("event {number} needs at_ply or every"))),
            };
            if first == 0 || event.every == Some(0) {
                return Err(fail(format!(
                    "event {number}: at_ply, every and first must be at least 1"
                )));
            }
            if event.set.is_empty() {
                return Err(fail(format!("event {number} changes no square")));
            }
            let mut set: Vec<TileChange> = Vec::with_capacity(event.set.len());
            for [square_text, tile_id] in &event.set {
                let square =
                    square_on_board(square_text).map_err(|message| fail(format!("event {number}: {message}")))?;
                let tile = tile_kinds
                    .iter()
                    .position(|tile| &tile.id == tile_id)
                    .and_then(|tile| u8::try_from(tile).ok())
                    .ok_or_else(|| {
                        fail(format!(
                            "event {number} uses the tile '{tile_id}', which is not in the tiles of this variant"
                        ))
                    })?;
                if ends.get(index_of(square)).copied().unwrap_or(false) {
                    return Err(fail(format!("event {number} changes {square}, which is a portal end")));
                }
                if tile_id == VOID_TILE || holes.get(index_of(square)).copied().unwrap_or(false) {
                    return Err(fail(format!(
                        "event {number} changes {square}: the '{VOID_TILE}' tile is not part of the board and never changes"
                    )));
                }
                if set.iter().any(|change| change.square == square) {
                    return Err(fail(format!("event {number} changes {square} more than once")));
                }
                if tile_kinds[usize::from(tile)].is_deadly() {
                    return Err(fail(format!(
                        "event {number} lays '{tile_id}': bombs and traps are only placed by the map"
                    )));
                }
                set.push(TileChange { square, tile });
            }
            events.push(TerrainEvent { first, every, set });
        }

        let goal = match &def.goal {
            None => None,
            Some(goal) => {
                let zone = zones.iter().position(|zone| zone.id == goal.zone).ok_or_else(|| {
                    fail(format!(
                        "[goal] names the zone '{}', which this variant does not define",
                        goal.zone
                    ))
                })?;
                let mut counted = vec![false; kinds.len()];
                if goal.pieces.is_empty() && win == WinCondition::CaptureAll {
                    return Err(fail("[goal] must list its pieces: no piece is royal".to_string()));
                }
                if goal.pieces.is_empty() {
                    for (index, kind) in kinds.iter().enumerate() {
                        counted[index] = kind.royal;
                    }
                }
                for id in &goal.pieces {
                    let kind = kind_id(id).ok_or_else(|| {
                        fail(format!(
                            "[goal] lists '{id}', which is not in the pieces of this variant"
                        ))
                    })?;
                    counted[usize::from(kind.0)] = true;
                }
                for (square, piece) in initial.pieces() {
                    let side = piece.color.index();
                    if counted[usize::from(piece.kind.0)] && zones[zone].cells[side][index_of(square)] {
                        return Err(fail(format!(
                            "setup puts the {} {} on {square}, inside its goal",
                            piece.color,
                            kinds[usize::from(piece.kind.0)].id
                        )));
                    }
                }
                if goal.reply && player_count != 2 {
                    return Err(fail("[goal] reply = true needs two players".to_string()));
                }
                if goal.reply && (def.fog || def.ambush.is_some()) {
                    return Err(fail(
                        "[goal] reply = true cannot be combined with fog or ambush: the game going on would tell what the second side can do".to_string(),
                    ));
                }
                Some(Goal {
                    zone,
                    kinds: counted,
                    reply: goal.reply,
                })
            }
        };
        if def.geometry == Geometry::Kingdoms {
            for kind in &kinds {
                if let Some(rule) = kind
                    .rules
                    .iter()
                    .find(|rule| !matches!(rule.kind, MoveKind::Leap | MoveKind::Slide | MoveKind::Hop))
                {
                    return Err(fail(format!(
                        "piece '{}' moves with a {:?} rule: the three-kingdoms board only knows leap, slide and hop moves yet (roadmap 19)",
                        kind.id, rule.kind
                    )));
                }
                let unsupported = [
                    (kind.castling, "castling"),
                    (kind.en_passant, "en passant"),
                    (kind.teleports, "teleports"),
                    (kind.withdraws, "withdraws"),
                    (kind.pinches, "pinches"),
                    (kind.approaches, "approaches"),
                    (kind.coordinates, "coordinates"),
                    (kind.pushes, "pushes"),
                ];
                if let Some((_, what)) = unsupported.iter().find(|(has, _)| *has) {
                    return Err(fail(format!(
                        "piece '{}' uses {what}, which the three-kingdoms board does not support yet (roadmap 19)",
                        kind.id
                    )));
                }
            }
        }
        // Every move finds its way round (roadmap 41, 43); a king castles along its own rim, where the
        // squares of Chess960 do not lie.
        if def.geometry == Geometry::Round
            && def.fischer_castling
            && let Some(kind) = kinds.iter().find(|kind| kind.castling)
        {
            return Err(fail(format!(
                "piece '{}' uses fischer_castling, which a round board does not support",
                kind.id
            )));
        }
        // Roadmap 20: the captures by withdrawal and custodian capture go by straight lines, which a
        // hexagonal board has too (roadmap 35); a rectangle with the royal piece it has not.
        if def.geometry == Geometry::Hex {
            for kind in &kinds {
                if kind.coordinates {
                    return Err(fail(format!(
                        "piece '{}' captures by coordinating, which only works on a board of squares",
                        kind.id
                    )));
                }
                let crooked = kind
                    .rules
                    .iter()
                    .filter(|rule| rule.kind == MoveKind::Leap && rule.lame)
                    .flat_map(|rule| &rule.vectors)
                    .find(|&&(df, dr)| crate::movegen::hex_legs(df, dr).is_none());
                if let Some((df, dr)) = crooked {
                    return Err(fail(format!(
                        "piece '{}' has a lame leap of [{df}, {dr}], which crosses no one cell of a hexagonal board",
                        kind.id
                    )));
                }
            }
        }
        let moves_per_turn = def.moves_per_turn.max(1);
        if moves_per_turn > MAX_MOVES_PER_TURN {
            return Err(fail(format!(
                "moves_per_turn = {} is outside 1..={MAX_MOVES_PER_TURN}",
                def.moves_per_turn
            )));
        }
        // Roadmap 21: the other ways to make turns of several moves.
        let moves_by_side = match def.moves_by_side.as_slice() {
            [] => None,
            &[white, black] => {
                if !(1..=MAX_MOVES_PER_TURN).contains(&white) || !(1..=MAX_MOVES_PER_TURN).contains(&black) {
                    return Err(fail(format!(
                        "moves_by_side = [{white}, {black}]: each side makes 1..={MAX_MOVES_PER_TURN} moves a turn"
                    )));
                }
                Some([white, black])
            }
            other => {
                return Err(fail(format!(
                    "moves_by_side needs two numbers, White's and Black's, not {}",
                    other.len()
                )));
            }
        };
        if def.progressive == 1 || def.progressive > MAX_PROGRESSIVE {
            return Err(fail(format!(
                "progressive = {} is outside 2..={MAX_PROGRESSIVE} (0 turns it off)",
                def.progressive
            )));
        }
        let several = [
            (moves_per_turn > 1, "moves_per_turn"),
            (moves_by_side.is_some(), "moves_by_side"),
            (def.progressive > 1, "progressive"),
        ];
        let mut turn_rules = several.iter().filter(|(set, _)| *set).map(|(_, what)| *what);
        if let Some(rule) = turn_rules.next() {
            if let Some(other) = turn_rules.next() {
                return Err(fail(format!(
                    "{rule} and {other} both say how many moves a turn has: pick one"
                )));
            }
            if win == WinCondition::Checkmate {
                return Err(fail(format!(
                    "{rule} only works with win = \"capture_royal\": check is not worked out across the moves of a turn"
                )));
            }
            if player_count != 2 {
                return Err(fail(format!("{rule} needs two players, not {player_count}")));
            }
            if def.chain_captures {
                return Err(fail(format!(
                    "{rule} cannot be combined with chain_captures: both make a turn of several moves"
                )));
            }
            if let Some((piece, _)) = selected.iter().find(|(piece, _)| piece.moves_twice()) {
                return Err(fail(format!(
                    "piece '{}' moves more than once a turn by itself (steps, moves_again or again), which cannot be combined with {rule}",
                    piece.id
                )));
            }
        }
        // Roadmap 45.
        if def.no_checks && (win != WinCondition::Checkmate || def.checks_to_win > 0) {
            return Err(fail(
                "no_checks only works with win = \"checkmate\", and without checks_to_win".to_string(),
            ));
        }
        if def.stalemate_wins && (def.stalemate_loses || win == WinCondition::LoseAll) {
            return Err(fail(
                "stalemate_wins says what a side without a move gets, as stalemate_loses and win = \"lose_all\" do: pick one"
                    .to_string(),
            ));
        }
        let duck = tile_position(&tile_kinds, DUCK_TILE);
        if def.duck {
            if duck.is_none() {
                return Err(fail(format!("duck = true needs '{DUCK_TILE}' in the tiles")));
            }
            if win == WinCondition::Checkmate {
                return Err(fail(
                    "duck only works without check: a duck may block an attack or let it through (win = \"capture_royal\")"
                        .to_string(),
                ));
            }
            if player_count != 2 {
                return Err(fail(format!("duck needs two players, not {player_count}")));
            }
            // Two passes in a row end the game, but the duck would come between them; an event may
            // lay a tile over the duck.
            if def.pass || !def.events.is_empty() {
                return Err(fail("duck cannot be combined with pass or [[events]]".to_string()));
            }
            // What the duck may stand on tells where nothing stands.
            if def.fog
                || def.ambush.is_some()
                || tile_kinds.iter().any(|tile| tile.conceals)
                || selected.iter().any(|(piece, _)| piece.stealth || piece.cloaks)
            {
                return Err(fail(
                    "duck cannot be combined with fog, ambush or cover: where it may go tells where nothing stands"
                        .to_string(),
                ));
            }
        }
        if def.circe {
            if win == WinCondition::Checkmate {
                return Err(fail(
                    "circe only works with win = \"capture_royal\": check is not worked out with the pieces that come back".to_string(),
                ));
            }
            if player_count != 2 {
                return Err(fail(format!("circe needs two players, not {player_count}")));
            }
        }
        if def.checks_to_win > 0 {
            if def.checks_to_win > 9 {
                return Err(fail(format!("checks_to_win = {} is outside 1..=9", def.checks_to_win)));
            }
            if player_count != 2 {
                return Err(fail(format!("checks_to_win needs two players, not {player_count}")));
            }
            if def.fog || def.ambush.is_some() {
                return Err(fail(
                    "checks_to_win cannot be combined with fog or ambush: counting the checks would tell of attackers out of sight".to_string(),
                ));
            }
        }
        if def.extinction {
            if player_count != 2 {
                return Err(fail(format!("extinction needs two players, not {player_count}")));
            }
            if let Some(kind) = kinds.iter().find(|kind| kind.becomes.is_some()) {
                return Err(fail(format!(
                    "piece '{}' turns into another kind after every move, which cannot be combined with extinction: its kind would die out by itself",
                    kind.id
                )));
            }
        }
        let combined_arms = check_combined_arms(def, &selected, &kinds, &tile_kinds).map_err(&fail)?;
        // Roadmap 46.
        let covered = match def.covered.as_str() {
            "" => None,
            id => {
                let kind = kind_id(id).ok_or_else(|| {
                    fail(format!(
                        "covered names '{id}', which is not in the pieces of this variant"
                    ))
                })?;
                check_covered(def, &kinds[usize::from(kind.0)], player_count, combined_arms).map_err(&fail)?;
                if initial.pieces().any(|(_, piece)| piece.kind == kind) {
                    return Err(fail(format!(
                        "covered = \"{id}\": the setup lists what the pieces are, not what covers them"
                    )));
                }
                Some(kind)
            }
        };
        if def.quiet_limit.is_some() && (win == WinCondition::CaptureRoyal || def.quiet_limit == Some(0)) {
            return Err(fail(
                "quiet_limit must be at least 1, and does not go with win = \"capture_royal\": such a game has no fifty-move rule"
                    .to_string(),
            ));
        }
        // Roadmap 22: drops, Benedict, the most captures, the counting rule.
        let flags = |label: &str, ids: &[String]| -> Result<Vec<bool>, CoreError> {
            let mut flags = vec![false; kinds.len()];
            for id in ids {
                let kind = kind_id(id).ok_or_else(|| {
                    fail(format!(
                        "{label} lists '{id}', which is not in the pieces of this variant"
                    ))
                })?;
                flags[usize::from(kind.0)] = true;
            }
            Ok(flags)
        };
        let drops = match &def.drops {
            None => None,
            Some(table) => {
                if (player_count != 2 && !teams) || def.geometry == Geometry::Kingdoms {
                    return Err(fail("[drops] needs two players, or two tables".to_string()));
                }
                if win == WinCondition::CaptureAll {
                    return Err(fail(
                        "[drops] cannot be combined with win = \"capture_all\": no side would ever run out of pieces"
                            .to_string(),
                    ));
                }
                if def.circe {
                    return Err(fail(
                        "[drops] and circe both say where a captured piece goes: pick one".to_string(),
                    ));
                }
                if !table.no_mate.is_empty() && win != WinCondition::Checkmate {
                    return Err(fail(
                        "[drops] no_mate needs win = \"checkmate\": there is no mate to forbid".to_string(),
                    ));
                }
                if !table.no_mate.is_empty() && def.ambush.is_some() {
                    return Err(fail(
                        "[drops] no_mate does not go with [ambush]: a drop that is refused would tell of a hidden piece"
                            .to_string(),
                    ));
                }
                Some(DropRules {
                    one_per_file: flags("[drops] one_per_file", &table.one_per_file)?,
                    no_mate: flags("[drops] no_mate", &table.no_mate)?,
                    not_first_rank: flags("[drops] not_first_rank", &table.not_first_rank)?,
                    dead: Vec::new(),
                })
            }
        };
        if def.benedict {
            if win != WinCondition::CaptureRoyal {
                return Err(fail(
                    "benedict only works with win = \"capture_royal\": the game is won by turning the royal piece"
                        .to_string(),
                ));
            }
            if player_count != 2 {
                return Err(fail(format!("benedict needs two players, not {player_count}")));
            }
            let about_captures = [
                (def.forced_capture, "forced_capture"),
                (def.chain_captures, "chain_captures"),
                (def.rifle, "rifle"),
                (def.atomic > 0, "atomic"),
                (def.andernach, "andernach"),
                (def.circe, "circe"),
                (def.drops.is_some(), "[drops]"),
                (def.checks_to_win > 0, "checks_to_win"),
            ];
            if let Some((_, rule)) = about_captures.iter().find(|(set, _)| *set) {
                return Err(fail(format!(
                    "benedict has no captures and no check, so it cannot be combined with {rule}"
                )));
            }
        }
        if def.max_capture {
            if !def.forced_capture || !def.chain_captures {
                return Err(fail(
                    "max_capture needs forced_capture = true and chain_captures = true".to_string(),
                ));
            }
            if def.fog || def.ambush.is_some() {
                return Err(fail(
                    "max_capture does not go with fog or ambush: the list of moves would tell of pieces out of sight"
                        .to_string(),
                ));
            }
        }
        let counting = match &def.counting {
            None => None,
            Some(table) => {
                if player_count != 2 || def.fog || def.ambush.is_some() || win != WinCondition::Checkmate {
                    return Err(fail(
                        "[counting] needs two players and win = \"checkmate\" (no fog, no ambush)".to_string(),
                    ));
                }
                if table.board == 0 || table.pieces.values().flatten().any(|&limit| limit == 0) {
                    return Err(fail("[counting] limits must be at least 1".to_string()));
                }
                let mut limits = vec![None; kinds.len()];
                for (id, &pair) in &table.pieces {
                    let kind = kind_id(id).ok_or_else(|| {
                        fail(format!(
                            "[counting] lists '{id}', which is not in the pieces of this variant"
                        ))
                    })?;
                    limits[usize::from(kind.0)] = Some(pair);
                }
                Some(CountingRules {
                    board: table.board,
                    limits,
                })
            }
        };
        let hides = def.fog || def.ambush.is_some();
        let repetition = match def.repetition {
            None if win == WinCondition::CaptureRoyal => 0,
            None => 3,
            Some(times) => {
                if !(2..=MAX_REPETITION).contains(&times) {
                    return Err(fail(format!("repetition = {times} is outside 2..={MAX_REPETITION}")));
                }
                if hides {
                    return Err(fail(
                        "repetition does not go with fog or ambush: a draw would tell of moves out of sight (see [perpetual] times)"
                            .to_string(),
                    ));
                }
                times
            }
        };
        let perpetual = match &def.perpetual {
            None => None,
            Some(table) => {
                if win == WinCondition::CaptureAll {
                    return Err(fail(
                        "[perpetual] needs a royal piece to check: it does not go with win = \"capture_all\""
                            .to_string(),
                    ));
                }
                let times = match (table.times, hides) {
                    (None, true) => DEFAULT_TIMES,
                    (Some(times), true) => times,
                    (None, false) => repetition,
                    (Some(_), false) => {
                        return Err(fail(
                            "[perpetual] times is for fog and ambush: here repetition says how often a position may occur"
                                .to_string(),
                        ));
                    }
                };
                if times == 0 {
                    return Err(fail(
                        "[perpetual] needs repetition: how often a position may occur".to_string(),
                    ));
                }
                if !(2..=MAX_REPETITION).contains(&times) {
                    return Err(fail(format!(
                        "[perpetual] times = {times} is outside 2..={MAX_REPETITION}"
                    )));
                }
                if !table.chase && !(table.free.is_empty() && table.prized.is_empty()) {
                    return Err(fail(
                        "[perpetual] free and prized only matter with chase = true".to_string(),
                    ));
                }
                Some(PerpetualRules {
                    chase: table.chase,
                    free: flags("[perpetual] free", &table.free)?,
                    prized: flags("[perpetual] prized", &table.prized)?,
                    times,
                    by_sight: hides,
                })
            }
        };
        let plain_pair = player_count == 2 && !hides;
        let trade = match &def.trade {
            None => None,
            Some(table) => {
                let kind = kind_id(&table.piece).ok_or_else(|| {
                    fail(format!(
                        "[trade] names '{}', which is not in the pieces of this variant",
                        table.piece
                    ))
                })?;
                Some(TradeRules {
                    kind,
                    small: flags("[trade] small", &table.small)?,
                })
            }
        };
        if let Some(table) = &def.promotions {
            if def.drops.is_some() {
                return Err(fail("[promotions] does not go with [drops] yet".to_string()));
            }
            if let Some(id) = table.pieces.keys().find(|id| !def.pieces.contains(id)) {
                return Err(fail(format!(
                    "[promotions] names '{id}', which is not in the pieces of this variant"
                )));
            }
        }
        if def.fischer_castling && (player_count != 2 || def.geometry != Geometry::Square) {
            return Err(fail(
                "fischer_castling needs two players on a board of squares".to_string(),
            ));
        }
        if def.pass {
            if player_count != 2 {
                return Err(fail(format!("pass needs two players, not {player_count}")));
            }
            let other = [
                (def.forced_capture, "forced_capture"),
                (def.moves_per_turn > 1, "moves_per_turn"),
                (!def.moves_by_side.is_empty(), "moves_by_side"),
                (def.progressive > 0, "progressive"),
                (def.stalemate_loses, "stalemate_loses"),
                (combined_arms, "combined arms"),
            ];
            if let Some((_, what)) = other.iter().find(|(set, _)| *set) {
                return Err(fail(format!("pass does not go with {what}")));
            }
        }
        if def.bikjang {
            if !def.pass || win != WinCondition::Checkmate {
                return Err(fail(
                    "bikjang needs pass = true and win = \"checkmate\": the side to move parts the generals or passes"
                        .to_string(),
                ));
            }
            if !plain_pair {
                return Err(fail("bikjang needs two players, without fog or ambush".to_string()));
            }
            for color in [Color::White, Color::Black] {
                let royals = initial
                    .pieces()
                    .filter(|(_, piece)| piece.color == color && kinds[usize::from(piece.kind.0)].royal)
                    .count();
                if royals != 1 {
                    return Err(fail(format!(
                        "bikjang needs exactly one royal piece a side, and {color} has {royals}"
                    )));
                }
            }
        }
        // Roadmap 43: both rules are about what everybody sees, in turns of one move.
        if def.bare_king || !def.blocked_pair.is_empty() {
            let what = if def.bare_king { "bare_king" } else { "blocked_pair" };
            if win != WinCondition::Checkmate || !plain_pair {
                return Err(fail(format!(
                    "{what} needs win = \"checkmate\" and two players, without fog or ambush"
                )));
            }
            let other = [
                (def.drops.is_some(), "[drops]"),
                (def.points.is_some(), "[points]"),
                (def.forced_capture, "forced_capture"),
                (def.circe, "circe"),
                (def.benedict, "benedict"),
                (def.andernach, "andernach"),
                (def.moves_per_turn > 1, "moves_per_turn"),
                (!def.moves_by_side.is_empty(), "moves_by_side"),
                (def.progressive > 0, "progressive"),
                (def.pass, "pass"),
                (!def.lineups.is_empty(), "[[lineups]]"),
                (combined_arms, "combined arms"),
            ];
            if let Some((_, other)) = other.iter().find(|(set, _)| *set) {
                return Err(fail(format!("{what} does not go with {other}")));
            }
        }
        let blocked_pair = build_blocked_pair(&def.blocked_pair, &kinds).map_err(&fail)?;
        let mut losses = Vec::with_capacity(def.losses.len());
        for (index, group) in def.losses.iter().enumerate() {
            let label = format!("[[losses]] {}", index + 1);
            if win != WinCondition::CaptureRoyal || player_count != 2 || def.drops.is_some() {
                return Err(fail(format!(
                    "{label} needs two players and win = \"capture_royal\", without [drops]"
                )));
            }
            let flags = flags(&label, &group.pieces)?;
            for color in [Color::White, Color::Black] {
                if !initial
                    .pieces()
                    .any(|(_, piece)| piece.color == color && piece.members().any(|kind| flags[usize::from(kind.0)]))
                {
                    return Err(fail(format!(
                        "{label}: {color} starts without any of these pieces, so it would have lost already"
                    )));
                }
            }
            losses.push(flags);
        }
        let points = match &def.points {
            None => None,
            Some(table) => {
                match table.counts {
                    PointsCount::Taken => {
                        if !combined_arms {
                            return Err(fail(
                                "[points] for the pieces taken only goes with the pieces of Cờ Tư Lệnh yet (roadmap 25): use counts = \"kept\""
                                    .to_string(),
                            ));
                        }
                        if table.second_tenths > 0 {
                            return Err(fail("[points] second_tenths needs counts = \"kept\"".to_string()));
                        }
                    }
                    PointsCount::Kept => {
                        // Under fog or ambush the players are told the points once the game is
                        // over (roadmap 33).
                        if player_count != 2 {
                            return Err(fail(format!(
                                "[points] counts = \"kept\" needs two players, not {player_count}"
                            )));
                        }
                        if table.bonus > 0 {
                            return Err(fail("[points] bonus needs counts = \"taken\"".to_string()));
                        }
                    }
                }
                if def.max_plies == 0 {
                    return Err(fail(
                        "[points] needs max_plies: the points decide the game once it is that long".to_string(),
                    ));
                }
                let mut values = vec![None; kinds.len()];
                for (id, &points) in &table.pieces {
                    let kind = kind_id(id).ok_or_else(|| {
                        fail(format!(
                            "[points] lists '{id}', which is not in the pieces of this variant"
                        ))
                    })?;
                    values[usize::from(kind.0)] = Some(points);
                }
                let values = values
                    .iter()
                    .zip(&kinds)
                    .map(|(points, kind)| {
                        points.ok_or_else(|| {
                            fail(format!(
                                "[points] does not say what '{}' is worth (0 when nothing)",
                                kind.id
                            ))
                        })
                    })
                    .collect::<Result<Vec<u32>, CoreError>>()?;
                Some(PointRules {
                    values,
                    bonus: table.bonus,
                    counts: table.counts,
                    second_tenths: table.second_tenths,
                })
            }
        };
        if !def.lineups.is_empty() {
            let other = [
                (player_count != 2, "more than two players"),
                (def.geometry != Geometry::Square, "a board that is not square"),
                (combined_arms, "combined arms"),
                (def.circe, "circe"),
                (def.facedown, "facedown: the pieces are shuffled already"),
            ];
            if let Some((_, what)) = other.iter().find(|(set, _)| *set) {
                return Err(fail(format!("[[lineups]] does not go with {what}")));
            }
        }
        let lineups = build_lineups(&def.lineups, &kinds, &initial, &square_on_board).map_err(&fail)?;
        if let Some(rules) = &def.scatter {
            crate::scatter::check(rules, tiles).map_err(&fail)?;
        }
        let screens = kinds.iter().any(|kind| {
            kind.rules
                .iter()
                .any(|rule| matches!(rule.kind, MoveKind::Hop | MoveKind::Jump))
        });
        let start_kinds = kinds_on(&initial);
        if def.chain_captures && win == WinCondition::Checkmate {
            return Err(fail(
                "chain_captures only works with win = \"capture_royal\": check is not worked out across the jumps of a chain".to_string(),
            ));
        }
        if def.chain_captures
            && !kinds
                .iter()
                .any(|kind| kind.rules.iter().any(|rule| rule.kind == MoveKind::Jump))
        {
            return Err(fail(
                "chain_captures = true needs a piece that captures by jumping (a rule with kind = \"jump\")"
                    .to_string(),
            ));
        }
        let kinds_copy = kinds.iter().any(|kind| kind.copies.is_some());
        let kinds_teleport = kinds.iter().any(|kind| kind.teleports);
        let kinds_aura = kinds
            .iter()
            .any(|kind| kind.freezes || kind.shields > 0 || kind.paralyzes || kind.guards > 0);
        let kinds_grant = kinds.iter().any(|kind| kind.grants.is_some());
        let kinds_break = kinds.iter().any(|kind| kind.breaks.iter().any(|&breaks| breaks));
        let has_tile = |what: fn(&TileKind) -> bool| tile_kinds.iter().any(what);
        let (cover, sanctuaries, slow, drifting) = (
            has_tile(|tile| tile.conceals) || kinds.iter().any(|kind| kind.stealth || kind.cloaks),
            has_tile(|tile| tile.sanctuary),
            has_tile(|tile| tile.slows),
            has_tile(|tile| tile.drift.is_some()),
        );
        let map_moves = kinds_break
            || def.duck
            || kinds.iter().any(|kind| kind.leaves_tile.is_some())
            || tile_kinds.iter().any(|tile| {
                tile.switch
                    || tile.transforms_to.is_some()
                    || tile.fatal
                    || tile.trodden_to.is_some()
                    || tile.crumbles_to.is_some()
            });
        // Items (roadmap 51) only go with the plainest kind of game: two players who take the royal
        // piece, each piece what it seems to be and where it was put.
        let item_effects = {
            let barred = [
                (
                    win != WinCondition::CaptureRoyal,
                    "a win other than \"capture_royal\": using one answers no check",
                ),
                (def.players.is_some_and(|players| players != 2), "more than two players"),
                (teams, "two boards"),
                (def.drops.is_some(), "[drops]"),
                (def.facedown || covered.is_some(), "pieces that lie face down"),
                (def.duck, "the duck"),
                (combined_arms, "combined arms"),
                (!def.lineups.is_empty(), "[[lineups]]"),
            ]
            .into_iter()
            .find(|(has, _)| *has)
            .map(|(_, what)| what);
            let ground = crate::items::Ground {
                kinds: &kinds,
                tile_kinds: &tile_kinds,
                barred,
            };
            crate::items::compile(&def.items, &ground).map_err(&fail)?
        };
        let map_moves = map_moves
            || item_effects
                .iter()
                .any(|effect| matches!(effect, crate::items::Effect::Tile(_)));
        // Distances on the grid mean nothing across the seams of a board: no bound there.
        let reach = if def.geometry.has_seams() {
            vec![None; kinds.len()]
        } else {
            capture_reaches(&kinds, !exits.is_empty())
        };
        let ordinary = exits.is_empty() && !kinds_aura && !kinds_grant && !slow && !sanctuaries && !combined_arms;
        let quick = quick_kinds(&kinds, def.geometry, ordinary);
        let ways = quick_ways(&kinds, &quick, &frames);
        let no_more = quick.iter().all(|quick| quick.walks)
            && !kinds
                .iter()
                .any(|kind| kind.returns || kind.leaves.is_some() || kind.leaves_tile.is_some())
            && !(kinds_break || cover || drifting)
            && def.events.is_empty()
            && def.ambush.is_none()
            && !(def.andernach || def.rifle || def.bikjang || def.no_checks);
        // Whatever else ends a game, brings pieces back or changes the board could still win it.
        let dies_out = win == WinCondition::Checkmate
            && player_count == 2
            && def.geometry == Geometry::Square
            && tile_kinds.len() == 1
            && exits.is_empty()
            && drops.is_none()
            && !(def.circe || def.andernach || def.rifle || def.benedict || def.extinction || def.stalemate_loses)
            && !(def.pass || def.bikjang || def.bare_king)
            && def.atomic == 0
            && def.checks_to_win == 0
            && (moves_per_turn, def.progressive) == (1, 0)
            && moves_by_side.is_none()
            && goal.is_none()
            && counting.is_none()
            && points.is_none()
            && losses.is_empty()
            && !(def.no_checks || def.stalemate_wins)
            && def.kingless.is_none();
        let mut variant = Variant {
            id: def.id.clone(),
            name: def.name.clone(),
            description: def.description.clone(),
            name_en: def.name_en.clone(),
            description_en: def.description_en.clone(),
            width: def.width,
            height: def.height,
            fog: def.fog,
            win,
            max_plies: def.max_plies,
            ambush: def.ambush,
            atomic: def.atomic,
            forced_capture: def.forced_capture,
            chain_captures: def.chain_captures,
            annex: def.annex,
            fischer_castling: def.fischer_castling && kinds.iter().any(|kind| kind.castling),
            stalemate_loses: def.stalemate_loses,
            extinction: def.extinction,
            moves_per_turn,
            rifle: def.rifle,
            andernach: def.andernach,
            circe: def.circe,
            moves_by_side,
            progressive: def.progressive,
            checks_to_win: def.checks_to_win,
            benedict: def.benedict,
            max_capture: def.max_capture,
            drops,
            counting,
            points,
            scatter: def.scatter.is_some(),
            lineups,
            screens,
            distances: Vec::new(),
            goal_distance: Vec::new(),
            start_kinds,
            players: player_count,
            geometry: def.geometry,
            old_rules: false,
            dies_out,
            frames,
            holes,
            goal,
            combined_arms,
            flak: kinds.iter().any(|kind| kind.flak != [0, 0]),
            heroes: kinds.iter().any(|kind| kind.hero.is_some()),
            losses,
            repetition,
            perpetual,
            trade,
            promotes_once: def.promotions.is_some(),
            promotes_on_entry: def.promotions.as_ref().is_some_and(|table| table.on_entry),
            pass: def.pass,
            bikjang: def.bikjang,
            bare_king: def.bare_king,
            blocked_pair,
            facedown: def.facedown || covered.is_some(),
            no_checks: def.no_checks,
            kingless: def.kingless,
            stalemate_wins: def.stalemate_wins,
            duck: duck.filter(|_| def.duck),
            covered,
            quiet_limit: def.quiet_limit.unwrap_or(FIFTY_MOVE_LIMIT),
            teams,
            item_defs: def.items.clone(),
            synergy: def.synergy.clone(),
            item_effects,
            kinds,
            initial,
            tile_kinds,
            portals,
            portal_every,
            exits,
            ends,
            zones,
            events,
            copiers: kinds_copy,
            teleporters: kinds_teleport,
            auras: kinds_aura,
            granters: kinds_grant,
            breakers: kinds_break,
            cover,
            sanctuaries,
            slow,
            drifting,
            map_moves,
            reach,
            quick,
            ways,
            no_more,
        };
        variant.measure_distances();
        variant.find_dead_drops();
        variant.measure_goal();
        let nothing_to_deal = |&color: &Color| variant.dealt_squares(color).is_empty();
        if def.facedown && variant.players().iter().all(nothing_to_deal) {
            return Err(fail(
                "facedown = true needs pieces to shuffle: no side has two kinds that could stand on each other's squares"
                    .to_string(),
            ));
        }
        Ok(variant)
    }

    /// Works out how far every square is from the goal of each player.
    fn measure_goal(&mut self) {
        let Some(goal) = &self.goal else {
            return;
        };
        let squares: Vec<Square> = self.initial.squares().collect();
        self.goal_distance = crate::types::COLORS
            .iter()
            .map(|&color| {
                if !self.plays(color) {
                    return Vec::new();
                }
                let targets: Vec<Square> = squares
                    .iter()
                    .copied()
                    .filter(|&square| self.in_zone(goal.zone, color, square))
                    .collect();
                squares
                    .iter()
                    .map(|&square| {
                        targets
                            .iter()
                            .map(|&target| self.apart(square, target))
                            .min()
                            .unwrap_or(u8::MAX)
                    })
                    .collect()
            })
            .collect();
    }

    /// King steps from `square` to the goal of `color`, for a piece of `kind` that wins by
    /// reaching it; `None` for other pieces and in variants without a goal.
    pub fn goal_distance(&self, color: Color, kind: KindId, square: Square) -> Option<u8> {
        let goal = self.goal.as_ref()?;
        if !goal.kinds[usize::from(kind.0)] {
            return None;
        }
        self.goal_distance
            .get(color.index())?
            .get(self.index_of(square))
            .copied()
            .filter(|&distance| distance < u8::MAX)
    }

    /// True when some piece takes others than the one it lands on or jumps over: by withdrawing,
    /// approaching, pinching or coordinating.
    pub fn has_side_captures(&self) -> bool {
        !self.benedict && self.kinds.iter().any(PieceKind::takes_aside)
    }

    /// Works out where each kind could never move again if it were dropped there.
    fn find_dead_drops(&mut self) {
        if self.drops.is_none() {
            return;
        }
        let empty = Board::empty(self.width, self.height);
        let of = |color: Color| -> Vec<Vec<bool>> {
            (0..self.kinds.len())
                .filter_map(kind_id_from_index)
                .map(|kind| {
                    let rules = &self.kind(kind).rules;
                    // A kind that never leaves a zone (the advisor of a palace) belongs inside it, unless
                    // it is let out (facedown).
                    let confined = self.kind(kind).is_confined() && !self.is_let_out(kind);
                    let stuck: Vec<bool> = empty
                        .squares()
                        .map(|square| {
                            let inside = |rule: &CompiledRule| {
                                rule.to_zone.is_some_and(|zone| self.in_zone(zone, color, square))
                            };
                            if confined && !rules.iter().any(inside) {
                                return true;
                            }
                            let mut board = empty.clone();
                            let mut piece = Piece::new(color, kind);
                            piece.moved = true;
                            board.set(square, Some(piece));
                            crate::movegen::candidates_from(self, &board, None, None, square).is_empty()
                        })
                        .collect();
                    // A kind without any move on an empty board may stand anywhere.
                    if stuck.iter().all(|&stuck| stuck) {
                        vec![false; stuck.len()]
                    } else {
                        stuck
                    }
                })
                .collect()
        };
        let dead = self.players().iter().map(|&color| of(color)).collect();
        if let Some(drops) = &mut self.drops {
            drops.dead = dead;
        }
    }

    /// Under `[drops]`: true when a piece of `kind` dropped on `square` by `color` could never
    /// move again.
    pub(crate) fn dead_drop(&self, color: Color, kind: KindId, square: Square) -> bool {
        self.drops
            .as_ref()
            .and_then(|drops| drops.dead.get(color.index()))
            .and_then(|kinds| kinds.get(usize::from(kind.0)))
            .is_some_and(|squares| squares[self.index_of(square)])
    }

    /// True when some rule of the variant jumps over a piece, so that a piece put on the board
    /// may open an attack instead of only closing lines.
    pub(crate) fn has_screens(&self) -> bool {
        self.screens
    }

    /// Whether losing every piece like `kind` ends the game: the royal pieces, or every piece
    /// when none is royal (`capture_all` loses then, `lose_all` wins).
    pub fn is_vital(&self, kind: KindId) -> bool {
        self.win.has_no_royal() || self.kind(kind).royal
    }

    /// Whether a piece remembers what it was before it promoted: it goes to a hand as that, or may
    /// not promote again.
    pub fn remembers_promotions(&self) -> bool {
        self.drops.is_some() || self.promotes_once
    }

    /// Under `[drops]` or `[promotions]`: the kind a piece of `kind` was before it promoted, when no side starts with
    /// `kind`: such a piece cannot be anything else.
    pub fn implied_origin(&self, kind: KindId) -> Option<KindId> {
        if self.start_kinds.iter().any(|kinds| kinds.contains(&kind)) {
            return None;
        }
        self.promotes_from(kind)
    }

    /// The first kind that promotes into `kind`, if one does.
    pub fn promotes_from(&self, kind: KindId) -> Option<KindId> {
        (0..self.kinds.len())
            .filter_map(kind_id_from_index)
            .find(|&other| self.kind(other).promotes_to.contains(&kind))
    }

    /// Whether `color` starts the game with a piece of `kind` on `square`.
    pub(crate) fn starts_on(&self, color: Color, kind: KindId, square: Square) -> bool {
        self.initial
            .get(square)
            .is_some_and(|home| home.color == color && home.kind == kind)
    }

    /// The players, in turn order.
    pub fn players(&self) -> &'static [Color] {
        &COLORS[..usize::from(self.players)]
    }

    /// Whether `color` plays in this variant.
    pub fn plays(&self, color: Color) -> bool {
        color.index() < usize::from(self.players)
    }

    pub fn geometry(&self) -> Geometry {
        self.geometry
    }

    /// The same game without the fog: by its rules a guess of the whole board is judged (roadmap 41).
    pub fn without_fog(&self) -> Variant {
        Variant {
            fog: false,
            ..self.clone()
        }
    }

    /// Something may be hidden from a player: fog (with everything that needs it) or ambush. What
    /// lies under a piece face down is hidden from everybody alike: see [`Variant::has_secrets`].
    pub fn hides(&self) -> bool {
        self.fog || self.ambush.is_some()
    }

    /// One player may know what another does not: something is hidden, or a piece taken face down was
    /// seen by the one who took it.
    pub fn has_secrets(&self) -> bool {
        self.hides() || self.facedown
    }

    /// What one player sees and knows, every other one does too: nothing is hidden, or nobody knows it
    /// (banqi, where a covered piece is turned up for everybody and never taken).
    pub fn shows_all_the_same(&self) -> bool {
        !self.has_secrets() || (self.covered.is_some() && !self.hides())
    }

    /// The ways a side may set its pieces out before the game (`[[lineups]]`).
    pub fn lineups(&self) -> &[Lineup] {
        &self.lineups
    }

    /// The player after `color` in turn order.
    pub fn next_player(&self, color: Color) -> Color {
        COLORS[(color.index() + 1) % usize::from(self.players)]
    }

    /// Where two teams play: who `color` plays with.
    pub fn partner(&self, color: Color) -> Option<Color> {
        self.teams.then(|| COLORS[(color.index() + 2) % 4])
    }

    /// Where two teams play: the opponent of `color` at the same table.
    pub fn rival(&self, color: Color) -> Option<Color> {
        self.teams.then(|| COLORS[3 - color.index().min(3)])
    }

    /// Whether `a` and `b` win and lose together: the same player, or partners.
    pub fn same_side(&self, a: Color, b: Color) -> bool {
        a == b || self.partner(a) == Some(b)
    }

    /// At which table `color` sits, 0 or 1; always 0 where there is one.
    pub fn table(&self, color: Color) -> u8 {
        u8::from(self.teams && matches!(color, Color::Black | Color::Red))
    }

    /// On which table `square` lies.
    pub fn table_at(&self, square: Square) -> u8 {
        u8::from(self.teams && square.file >= self.width / 2)
    }

    /// Who sits at `table`, where two teams play: at the bottom of the board, and at the top.
    pub fn at_the_table(&self, table: u8) -> (Color, Color) {
        if table == 0 {
            (Color::White, Color::Blue)
        } else {
            (Color::Red, Color::Black)
        }
    }

    /// The square on `file` and `rank` of `table`, where two teams play; see [`Variant::on_its_table`].
    pub fn square_at_table(&self, table: u8, file: u8, rank: u8) -> Square {
        let shift = if table == 0 {
            0
        } else {
            players::table_shift(self.width)
        };
        Square {
            file: file + shift,
            rank,
        }
    }

    /// `square` on a table of its own: the file counted from the edge of its board, and how wide that
    /// is. The whole board where there is one table.
    pub fn on_its_table(&self, square: Square) -> (u8, u8) {
        if !self.teams {
            return (square.file, self.width);
        }
        let shift = players::table_shift(self.width);
        (square.file % shift, self.width - shift)
    }

    /// How `color`'s own coordinates sit on the board.
    pub fn frame(&self, color: Color) -> Frame {
        self.frames.get(color.index()).copied().unwrap_or(Frame::IDENTITY)
    }

    /// The vector `(df, dr)` of a rule, as `color` moves it.
    pub fn orient(&self, color: Color, df: i8, dr: i8) -> (i8, i8) {
        self.frame(color).orient(df, dr)
    }

    /// Whether `square` is a hole: a `void` square, not part of the board.
    pub fn is_hole(&self, square: Square) -> bool {
        self.holes.get(self.index_of(square)).copied().unwrap_or(false)
    }

    /// Whether `square` lies in a half of the three-kingdoms board other than `color`'s own: there
    /// `color`'s pieces move turned half round (forward is towards that half's back rank). On a
    /// round board: whether it lies in the sectors of another player, where forward is outwards, to
    /// that player's back rank on the rim.
    pub fn abroad(&self, color: Color, square: Square) -> bool {
        let owner = match self.geometry {
            Geometry::Square | Geometry::Hex => return false,
            Geometry::Kingdoms => players::kingdom_half(square, self.height).0,
            Geometry::Round => square.file / players::slice(self.width, usize::from(self.players)).max(1),
        };
        usize::from(owner) != color.index()
    }

    /// The vector `(df, dr)` of a rule, as `color` moves it from `square`. Only a board with seams
    /// depends on the square (see [`Variant::abroad`]).
    pub fn orient_at(&self, color: Color, square: Square, df: i8, dr: i8) -> (i8, i8) {
        let (df, dr) = self.orient(color, df, dr);
        if self.abroad(color, square) {
            self.geometry.turn(df, dr)
        } else {
            (df, dr)
        }
    }

    /// The coordinates of `square` as `color` sees the board, from its own back rank (rank 0)
    /// forward. On the three-kingdoms board both other halves look like the far side of a xiangqi
    /// board: ranks `h..2h`. So do the sectors of the others on a round board, the rim last; sectors
    /// are counted from the player's first one.
    pub fn own(&self, color: Color, square: Square) -> (i16, i16) {
        if self.geometry == Geometry::Round {
            let file = self.frame(color).own(square).0.rem_euclid(i16::from(self.width));
            let rank = i16::from(square.rank);
            let rank = if self.abroad(color, square) {
                2 * i16::from(self.height) - 1 - rank
            } else {
                rank
            };
            return (file, rank);
        }
        if self.geometry != Geometry::Kingdoms {
            return self.frame(color).own(square);
        }
        let half = i16::from(self.height / 3);
        let (_, rank) = players::kingdom_half(square, self.height);
        if self.abroad(color, square) {
            (
                i16::from(self.width) - 1 - i16::from(square.file),
                2 * half - 1 - i16::from(rank),
            )
        } else {
            (i16::from(square.file), i16::from(rank))
        }
    }

    /// One step `(df, dr)` from `square`: the squares it reaches (two where the three-kingdoms
    /// board forks), each with whether the rest of the move runs turned (see [`Geometry::turn`]).
    pub fn step(&self, square: Square, df: i8, dr: i8) -> [Option<(Square, bool)>; 2] {
        match self.geometry {
            Geometry::Kingdoms => players::kingdom_step(square, df, dr, self.width, self.height),
            Geometry::Round => [players::round_step(square, df, dr, self.width, self.height), None],
            Geometry::Square | Geometry::Hex => [
                square.offset(df, dr, self.width, self.height).map(|to| (to, false)),
                None,
            ],
        }
    }

    /// Where a move of `(df, dr)`, as its colour runs, leads from `square`, and whether it runs turned
    /// from there; `turned`: it already does at `square` (see [`Geometry::turn`]). The one place that
    /// knows both a plain grid and a round board (roadmap 43). On the three-kingdoms board, where a
    /// way may fork, it only follows the grid: use `crate::movegen::seamed_leaps`.
    pub(crate) fn stride(&self, square: Square, (df, dr): (i8, i8), turned: bool) -> Option<(Square, bool)> {
        if self.geometry != Geometry::Round {
            return square.offset(df, dr, self.width, self.height).map(|to| (to, turned));
        }
        let round = |(at, turned): (Square, bool), (x, y): (i8, i8)| {
            let (x, y) = if turned { self.geometry.turn(x, y) } else { (x, y) };
            players::round_step(at, x, y, self.width, self.height).map(|(to, seam)| (to, turned ^ seam))
        };
        if df.abs() <= 1 && dr.abs() <= 1 {
            return round((square, turned), (df, dr));
        }
        players::unit_steps(df, dr)
            .into_iter()
            .try_fold((square, turned), round)
    }

    /// The squares between `from` and `to` on the way of a piece of `color` along `step`, or `None`
    /// when that way does not lead there. Round a ring it ends where it began.
    pub(crate) fn straight_way(&self, from: Square, to: Square, step: (i8, i8), color: Color) -> Option<Vec<Square>> {
        let mut out = Vec::new();
        let mut at = (from, self.abroad(color, from));
        while let Some(next) = self.stride(at.0, step, at.1).filter(|(next, _)| *next != from) {
            if next.0 == to {
                return Some(out);
            }
            out.push(next.0);
            at = next;
        }
        None
    }

    /// How many king steps lie between two squares: over cells that share an edge on a hexagonal
    /// board, across the river on the three-kingdoms board (roadmap 35), round and over the middle of
    /// a round board (roadmap 41). What reaches the squares around a piece or a tile (blasts, sight,
    /// detection, auras) is measured with it.
    pub fn apart(&self, a: Square, b: Square) -> u8 {
        let straight = a.file.abs_diff(b.file).max(a.rank.abs_diff(b.rank));
        match self.geometry {
            Geometry::Square => straight,
            // Axial coordinates: the third axis is the sum of the two.
            Geometry::Hex => {
                let sum = |square: Square| square.file.saturating_add(square.rank);
                straight.max(sum(a).abs_diff(sum(b)))
            }
            Geometry::Round => players::grid_apart(self.geometry, a, b, self.width, self.height),
            Geometry::Kingdoms => {
                let area = usize::from(self.width) * usize::from(self.height);
                self.distances
                    .get(self.index_of(a) * area + self.index_of(b))
                    .copied()
                    .unwrap_or(u8::MAX)
            }
        }
    }

    /// How far a blast, the sight of a piece or a tile and the way to safety go: [`Variant::apart`],
    /// but for the hexagons of old games, measured on the squares of their grid.
    pub(crate) fn reach_apart(&self, a: Square, b: Square) -> u8 {
        if self.old_rules && self.geometry == Geometry::Hex {
            a.file.abs_diff(b.file).max(a.rank.abs_diff(b.rank))
        } else {
            self.apart(a, b)
        }
    }

    /// How close two squares are, for a rough judgement (which piece is near a king): king steps on
    /// the grid of the board, and on a round board, whose grid closes on itself, [`Variant::apart`].
    pub fn nearness(&self, a: Square, b: Square) -> u8 {
        players::grid_apart(self.geometry, a, b, self.width, self.height)
    }

    /// The squares one king step from `square` (see [`Variant::apart`]), holes included.
    pub fn neighbours(&self, square: Square) -> impl Iterator<Item = Square> + use<> {
        let mut out = [None; 12];
        let steps = if self.geometry == Geometry::Hex {
            &HEX_STEPS[..]
        } else {
            &KING_STEPS[..]
        };
        let mut found = 0;
        for &(df, dr) in steps {
            for (next, _) in self.step(square, df, dr).into_iter().flatten() {
                if found < out.len() && !out.contains(&Some(next)) {
                    out[found] = Some(next);
                    found += 1;
                }
            }
        }
        out.into_iter().flatten()
    }

    /// Whether a king could go from `a` to `b` in one move: on a hexagonal board along a diagonal
    /// too. A piece stuck in mud goes no further.
    pub fn is_king_move(&self, a: Square, b: Square) -> bool {
        self.reach_apart(a, b) <= 1
            || (self.geometry == Geometry::Hex
                && !self.old_rules
                && HEX_DIAGONALS
                    .iter()
                    .any(|&(df, dr)| a.offset(df, dr, self.width, self.height) == Some(b)))
    }

    /// The single step of a move of `(df, dr)` along one line of the board, or `None` when it runs
    /// along none: ranks, files and diagonals; on a hexagonal board the lines of the hexagonal rook
    /// and bishop.
    pub fn line_step(&self, df: i16, dr: i16) -> Option<(i16, i16)> {
        if self.geometry != Geometry::Hex {
            let straight = df == 0 || dr == 0 || df.abs() == dr.abs();
            return (straight && (df, dr) != (0, 0)).then_some((df.signum(), dr.signum()));
        }
        HEX_STEPS
            .iter()
            .chain(&HEX_DIAGONALS)
            .map(|&(x, y)| (i16::from(x), i16::from(y)))
            .find(|&(x, y)| {
                let times = if x != 0 { df / x } else { dr / y };
                times > 0 && (x * times, y * times) == (df, dr)
            })
    }

    /// Works out how far apart the squares of the three-kingdoms board are.
    fn measure_distances(&mut self) {
        if self.geometry != Geometry::Kingdoms {
            return;
        }
        let area = usize::from(self.width) * usize::from(self.height);
        let mut distances = vec![u8::MAX; area * area];
        for start in self.initial.squares() {
            let row = self.index_of(start) * area;
            distances[row + self.index_of(start)] = 0;
            let mut frontier = vec![start];
            let mut far = 0u8;
            while !frontier.is_empty() {
                far = far.saturating_add(1);
                let mut next = Vec::new();
                for &square in &frontier {
                    for near in self.neighbours(square) {
                        let at = row + self.index_of(near);
                        if distances[at] == u8::MAX {
                            distances[at] = far;
                            next.push(near);
                        }
                    }
                }
                frontier = next;
            }
        }
        self.distances = distances;
    }

    /// Whether `square` is the end of the board for `color`: every square straight ahead is off the
    /// board or a hole. A hole with more of the board behind it (the middle of a ring, roadmap 40)
    /// only stands in the way. Pawns without a promotion zone promote at the end.
    pub fn at_far_end(&self, color: Color, square: Square) -> bool {
        let (mut df, mut dr) = self.orient_at(color, square, 0, 1);
        let mut from = square;
        // Ahead of a hole on a grid there is one square, or none.
        while let Some((ahead, turned)) = self.step(from, df, dr).into_iter().flatten().next() {
            if !self.is_hole(ahead) {
                return false;
            }
            if turned {
                (df, dr) = self.geometry.turn(df, dr);
            }
            from = ahead;
        }
        true
    }

    /// What the armies add up to in races and classes (roadmap 52); `None` where they do not count.
    pub fn synergy(&self) -> Option<&crate::synergy::Synergy> {
        self.synergy.as_ref()
    }

    /// The piece kind behind `id`. The id must come from this variant.
    pub fn kind(&self, id: KindId) -> &PieceKind {
        self.kinds.get(usize::from(id.0)).unwrap_or_else(|| {
            panic!(
                "kind id {} does not belong to variant '{}' ({} kinds)",
                id.0,
                self.id,
                self.kinds.len()
            )
        })
    }

    /// Some kind copies the moves of other kinds.
    pub fn has_copiers(&self) -> bool {
        self.copiers
    }

    /// Some kind teleports.
    pub fn has_teleporters(&self) -> bool {
        self.teleporters
    }

    /// Whether a piece of `kind` goes back where it started after a capture: it `returns`, or the
    /// variant is rifle chess.
    pub fn returns_after_capture(&self, kind: &PieceKind) -> bool {
        kind.returns || self.rifle
    }

    /// How many moves `color` makes in its turn that starts at `ply` (roadmap 20, 21): the
    /// turn's number under `progressive` (up to its cap), the side's own count under
    /// `moves_by_side`, otherwise `moves_per_turn`, except that White's first turn has a single
    /// move then.
    pub fn moves_in_turn(&self, color: Color, ply: u32) -> u8 {
        if self.progressive > 1 {
            return u8::try_from(ply.saturating_add(1))
                .unwrap_or(u8::MAX)
                .min(self.progressive);
        }
        if let Some([white, black]) = self.moves_by_side {
            return if color == Color::White { white } else { black };
        }
        if ply == 0 && color == Color::White {
            1
        } else {
            self.moves_per_turn
        }
    }

    /// True when some turn of the game has more than one move, with any piece.
    pub fn has_long_turns(&self) -> bool {
        self.moves_per_turn > 1 || self.moves_by_side.is_some() || self.progressive > 1
    }

    /// The kinds `color` starts the game with (what `extinction` counts).
    pub fn start_kinds(&self, color: Color) -> &[KindId] {
        self.start_kinds.get(color.index()).map_or(&[], Vec::as_slice)
    }

    /// Some kind freezes its neighbours or shields royal pieces.
    pub fn has_auras(&self) -> bool {
        self.auras
    }

    /// Some kind grants its moves to its neighbours.
    pub fn has_granters(&self) -> bool {
        self.granters
    }

    /// The map has portals.
    pub(crate) fn has_portals(&self) -> bool {
        !self.exits.is_empty()
    }

    /// Some kind breaks a tile of the map.
    pub fn has_breakers(&self) -> bool {
        self.breakers
    }

    /// The tiles may change with the moves, not only with the plies: pieces break or leave tiles,
    /// treasures and traps vanish, switches flip gates, ground gives way.
    pub fn map_changes_with_moves(&self) -> bool {
        self.map_moves
    }

    /// The map may change during a game, by the moves or by the schedule.
    pub fn map_may_change(&self) -> bool {
        self.map_moves || !self.events.is_empty() || self.portals_move()
    }

    /// The portals move on a schedule (`[portal_cycle]`).
    pub fn portals_move(&self) -> bool {
        self.portal_every > 0
    }

    /// Which stop the portals are at once the game has reached `ply`; 0 when they stay.
    pub fn portal_stop(&self, ply: u32) -> u8 {
        let stops = u32::try_from(self.portals.len()).unwrap_or(1).max(1);
        ply.checked_div(self.portal_every)
            .map_or(0, |moves| u8::try_from(moves % stops).unwrap_or(0))
    }

    /// The portals of stop number `stop`.
    pub fn portals_at(&self, stop: u8) -> &[Portal] {
        self.portals.get(usize::from(stop)).map_or(&[], Vec::as_slice)
    }

    /// The portals of every stop, in turn: one stop when they stay where they are.
    pub fn portal_stops(&self) -> impl Iterator<Item = &[Portal]> {
        self.portals.iter().map(Vec::as_slice)
    }

    /// Some tile conceals the non-royal pieces standing on it.
    pub fn has_cover(&self) -> bool {
        self.cover
    }

    /// Some tile protects the non-royal pieces standing on it from capture.
    pub fn has_sanctuaries(&self) -> bool {
        self.sanctuaries
    }

    /// Some tile slows the pieces standing on it.
    pub fn has_slow_tiles(&self) -> bool {
        self.slow
    }

    /// Some tile makes the pieces standing on it drift.
    pub fn has_drift(&self) -> bool {
        self.drifting
    }

    /// Some piece uses a rule of combined arms (roadmap 23): pieces that carry others, shoot without
    /// moving, shoot at aircraft or become heroes. Its moves go through [`crate::corps`].
    pub fn has_combined_arms(&self) -> bool {
        self.combined_arms
    }

    /// Some kind shoots at aircraft.
    pub fn has_flak(&self) -> bool {
        self.flak
    }

    /// Some kind becomes a hero.
    pub(crate) fn has_heroes(&self) -> bool {
        self.heroes
    }

    /// The pieces a side takes score points for it (`[points]` with `counts = "taken"`).
    pub fn scores_captures(&self) -> bool {
        self.points
            .as_ref()
            .is_some_and(|rules| rules.counts == PointsCount::Taken)
    }

    /// The two kinds of pawns that leave the board together when they block each other and the other
    /// side lifts them (`blocked_pair`); none in other variants.
    pub fn lifted_kinds(&self) -> impl Iterator<Item = &PieceKind> {
        self.blocked_pair
            .iter()
            .flat_map(|pair| pair.kinds)
            .map(|id| self.kind(id))
    }

    /// The groups of pieces a side must not lose altogether: for each, whether each kind is in it.
    pub fn losses(&self) -> &[Vec<bool>] {
        &self.losses
    }

    /// The goal rule, when the variant has one.
    pub fn goal(&self) -> Option<&Goal> {
        self.goal.as_ref()
    }

    /// Whether a piece of `kind` moves as a unit of combined arms (roadmap 23): everything does in a
    /// variant that has them, but the pieces of other games with ways of their own (roadmap 40).
    pub fn moves_as_a_unit(&self, kind: KindId) -> bool {
        self.has_combined_arms() && !self.kind(kind).own_ways
    }

    /// True when the square is an end of a portal (two-way, or either end of a one-way portal), at any
    /// stop of portals that move.
    pub fn is_portal_end(&self, square: Square) -> bool {
        !self.ends.is_empty()
            && square.file < self.width
            && square.rank < self.height
            && self.ends[self.index_of(square)]
    }

    /// How far, in king steps, a piece of `kind` may capture with its own moves at most; `None`
    /// when there is no bound.
    pub(crate) fn capture_reach(&self, kind: KindId) -> Option<u8> {
        self.reach.get(usize::from(kind.0)).copied().flatten()
    }

    /// How far [`crate::quick`] may walk a piece of `kind`.
    pub(crate) fn quick(&self, kind: KindId) -> Quick {
        self.quick[usize::from(kind.0)]
    }

    /// The ways `kind` could take something along in the hands of `color`; only for a kind that
    /// [`crate::quick`] walks. `None` when `color` does not play here.
    pub(crate) fn quick_ways(&self, kind: KindId, color: Color) -> Option<&Ways> {
        let players = self.frames.len();
        (color.index() < players).then(|| &self.ways[usize::from(kind.0) * players + color.index()])
    }

    /// Whether [`crate::quick`] walks every piece, and a move only brings a piece from one square to
    /// another, taking what stands there, as far as the safety of a royal piece goes: nobody is hidden,
    /// nothing on the board changes besides, and no other rule has a say.
    pub(crate) fn moves_do_no_more(&self) -> bool {
        self.no_more
    }

    /// This variant with every piece walked by the one walker that knows all the rules, so that a test
    /// can hold the short way of [`crate::quick`] against it.
    #[doc(hidden)]
    pub fn without_short_ways(mut self) -> Variant {
        for quick in &mut self.quick {
            quick.walks = false;
        }
        self.no_more = false;
        self
    }

    /// Some tile of the map is a bomb.
    pub fn has_bombs(&self) -> bool {
        self.tile_kinds.iter().any(|tile| tile.explodes > 0)
    }

    pub fn kinds(&self) -> &[PieceKind] {
        &self.kinds
    }

    pub fn kind_by_id(&self, id: &str) -> Option<KindId> {
        self.kinds
            .iter()
            .position(|kind| kind.id == id)
            .and_then(kind_id_from_index)
    }

    /// A fresh copy of the starting position, map included.
    pub fn initial_board(&self) -> Board {
        self.initial.clone()
    }

    /// The tile kinds of this variant; tile 0 is the plain square.
    pub fn tile_kinds(&self) -> &[TileKind] {
        &self.tile_kinds
    }

    /// The tile kind behind a tile index of a board of this variant.
    pub fn tile_kind(&self, tile: u8) -> &TileKind {
        self.tile_kinds.get(usize::from(tile)).unwrap_or(&self.tile_kinds[0])
    }

    /// What a square of the tile `tile` becomes when that tile goes (a trap sprung, a treasure or a
    /// bomb used up, a rock broken): the tile it lies over (roadmap 30), or a plain square.
    pub fn bare(&self, tile: u8) -> u8 {
        self.tile_kind(tile).under.unwrap_or(0)
    }

    pub fn tile_by_id(&self, id: &str) -> Option<u8> {
        self.tile_kinds
            .iter()
            .position(|tile| tile.id == id)
            .and_then(|tile| u8::try_from(tile).ok())
    }

    /// The portals at the start of the game.
    pub fn portals(&self) -> &[Portal] {
        self.portals_at(0)
    }

    /// The other end of the portal on `square`, if there is one while the portals are at `stop`
    /// ([`crate::Board::portal_stop`]).
    pub fn portal_exit(&self, stop: u8, square: Square) -> Option<Square> {
        if self.exits.is_empty() || square.file >= self.width || square.rank >= self.height {
            return None;
        }
        self.exits.get(usize::from(stop))?[self.index_of(square)]
    }

    pub fn zones(&self) -> &[Zone] {
        &self.zones
    }

    /// Whether `square` lies in zone number `zone` as seen by `color`.
    pub fn in_zone(&self, zone: usize, color: Color, square: Square) -> bool {
        if square.file >= self.width || square.rank >= self.height {
            return false;
        }
        self.zones.get(zone).is_some_and(|zone| {
            zone.cells
                .get(color.index())
                .is_some_and(|cells| cells[self.index_of(square)])
        })
    }

    pub fn events(&self) -> &[TerrainEvent] {
        &self.events
    }

    /// True when the variant has map tiles, portals or terrain events.
    pub fn has_map(&self) -> bool {
        self.tile_kinds.len() > 1 || self.has_portals() || !self.events.is_empty() || self.scatter
    }

    /// The tile grid once the game has reached `ply`: the starting map with every event up to
    /// then applied. The map depends on the ply alone, never on the moves.
    pub fn tiles_at(&self, ply: u32) -> Vec<u8> {
        let mut tiles = self.initial.tiles().to_vec();
        // For each square, the latest change wins; events of the same ply apply in file order.
        let mut stamps: Vec<Option<(u32, usize)>> = vec![None; tiles.len()];
        for (order, event) in self.events.iter().enumerate() {
            let Some(time) = event.last_at_or_before(ply) else {
                continue;
            };
            for change in &event.set {
                let index = self.index_of(change.square);
                if stamps[index].is_none_or(|stamp| (time, order) >= stamp) {
                    stamps[index] = Some((time, order));
                    tiles[index] = change.tile;
                }
            }
        }
        tiles
    }

    /// The ply of the next change of the map by its schedule after `ply`: a terrain event, or the
    /// portals moving on.
    pub fn next_terrain_change(&self, ply: u32) -> Option<u32> {
        let portals = ply
            .checked_div(self.portal_every)
            .and_then(|moves| moves.checked_add(1)?.checked_mul(self.portal_every));
        self.events
            .iter()
            .filter_map(|event| event.next_after(ply))
            .chain(portals)
            .min()
    }

    fn index_of(&self, square: Square) -> usize {
        usize::from(square.rank) * usize::from(self.width) + usize::from(square.file)
    }

    /// This variant for a game saved before roadmap 35: on hexagons blasts, sight and mud are
    /// measured on the squares of the grid, and a game goes on when nobody can mate any more.
    pub fn with_old_rules(mut self) -> Variant {
        self.old_rules = true;
        self.dies_out = false;
        self
    }

    /// Whether nobody can ever mate with what is on `board` (roadmap 35): the kings alone, one knight
    /// or bishop besides, or only bishops that all stand on squares of one colour.
    pub fn is_dead(&self, board: &Board) -> bool {
        if !self.dies_out || board.pieces().any(|(_, piece)| piece.is_down()) {
            return false;
        }
        let (mut knights, mut bishops) = (0u32, [0u32; 2]);
        for (square, piece) in board.pieces() {
            match self.kind(piece.kind).id.as_str() {
                "king" => {}
                "knight" => knights += 1,
                "bishop" => bishops[usize::from((square.file + square.rank) % 2)] += 1,
                _ => return false,
            }
        }
        match knights {
            0 => bishops.contains(&0),
            1 => bishops == [0, 0],
            _ => false,
        }
    }

    /// Whether `color` has nothing left but its king, in a game that is drawn when nobody can mate:
    /// the other side cannot lose to it, not even on time.
    pub fn is_bare(&self, board: &Board, color: Color) -> bool {
        self.dies_out
            && board
                .pieces()
                .filter(|(_, piece)| piece.color == color)
                .all(|(_, piece)| self.kind(piece.kind).id == "king")
    }

    /// This variant without the pieces that start on `squares`: what a stronger player gives away
    /// (roadmap 45). The game is the same otherwise, and everybody knows what is missing.
    pub fn with_handicap(mut self, squares: &[Square]) -> Result<Variant, CoreError> {
        let fail = |why: String| Err(CoreError::InvalidData(format!("variant '{}': {why}", self.id)));
        if !self.lineups.is_empty() || self.facedown {
            return fail("its pieces are set out or dealt first: none can be left out".to_string());
        }
        let mut board = self.initial.clone();
        for &square in squares {
            let piece = if square.file < self.width && square.rank < self.height {
                board.get(square)
            } else {
                None
            };
            let Some(piece) = piece else {
                return fail(format!("no piece starts on {square}"));
            };
            if self.holds_royal(piece) {
                return fail(format!("the royal piece on {square} cannot be left out"));
            }
            board.set(square, None);
        }
        let start_kinds = kinds_on(&board);
        for (&color, (before, after)) in self.players().iter().zip(self.start_kinds.iter().zip(&start_kinds)) {
            // Without any piece, or the last of a group it must not lose, a side would have lost.
            let gone = |kind: &&KindId| !after.contains(kind);
            let spoils = after.is_empty()
                || (!self.losses.is_empty() && before.iter().any(|kind| gone(&kind)))
                || (self.points.is_some() && before.iter().any(|kind| gone(&kind)));
            if spoils {
                return fail(format!("{color} cannot do without so many pieces here"));
            }
        }
        self.initial = board;
        self.start_kinds = start_kinds;
        Ok(self)
    }

    /// This variant with castling as in Chess960, for a game that started from a shuffled rank
    /// (roadmap 32). `None` when nothing castles here, or the board has no such castling.
    pub fn with_fischer_castling(mut self) -> Option<Variant> {
        let fits = self.players().len() == 2
            && self.geometry() == Geometry::Square
            && self.kinds.iter().any(|kind| kind.castling);
        self.fischer_castling = true;
        fits.then_some(self)
    }

    pub fn info(&self) -> VariantInfo {
        let squares_of = |cells: &[bool]| -> Vec<Square> {
            self.initial
                .squares()
                .zip(cells)
                .filter_map(|(square, inside)| inside.then_some(square))
                .collect()
        };
        VariantInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            name_en: self.name_en.clone(),
            width: self.width,
            height: self.height,
            players: self.players,
            geometry: self.geometry,
            frames: self
                .frames
                .iter()
                .map(|frame| FrameInfo { m: frame.m, t: frame.t })
                .collect(),
            fog: self.fog,
            win: self.win,
            max_hidden: self.ambush.map_or(0, |ambush| ambush.max_hidden),
            pieces: self
                .kinds
                .iter()
                .map(|kind| PieceInfo {
                    id: kind.id.clone(),
                    name: kind.name.clone(),
                    name_en: kind.name_en.clone(),
                    symbol: kind.symbol.to_string(),
                    letter: if kind.letter == kind.symbol {
                        String::new()
                    } else {
                        kind.letter.to_string()
                    },
                    value: kind.value,
                    royal: kind.royal,
                    detect: kind.detect,
                    glyph: kind.glyph.clone(),
                    icon: kind.icon.clone(),
                    moves: kind.rules.iter().map(|rule| self.rule_info(rule)).collect(),
                    promotes_to: kind.promotes_to.iter().map(|&id| self.kind(id).id.clone()).collect(),
                    promotes_in: kind
                        .promotes_in
                        .map(|zone| self.zones[zone].id.clone())
                        .unwrap_or_default(),
                    castling: kind.castling,
                    castle_partner: kind.castle_partner,
                    en_passant: kind.en_passant,
                    family: kind.family.clone(),
                    tags: kind.tags.clone(),
                    becomes: kind.becomes.map(|id| self.kind(id).id.clone()).unwrap_or_default(),
                    promotes_on_capture: kind
                        .promotes_on_capture
                        .map(|id| self.kind(id).id.clone())
                        .unwrap_or_default(),
                    only_royal_captures: kind.only_royal_captures,
                    infects: kind.infects,
                    moves_again: kind.moves_again,
                    steps: kind.steps,
                    copies: kind.copies,
                    sight: kind.sight,
                    teleports: kind.teleports,
                    immobile: kind.immobile,
                    spares_royal: kind.spares_royal,
                    warded: kind.warded,
                    respawns: kind.respawns,
                    revives_as: kind.revives_as.map(|id| self.kind(id).id.clone()).unwrap_or_default(),
                    mirrors: kind.mirrors,
                    returns: kind.returns,
                    leaves: kind.leaves.map(|id| self.kind(id).id.clone()).unwrap_or_default(),
                    leaves_tile: kind
                        .leaves_tile
                        .map(|tile| self.tile_kind(tile).id.clone())
                        .unwrap_or_default(),
                    kills_captor: kind.kills_captor,
                    explodes: kind.explodes,
                    bomb_proof: kind.bomb_proof,
                    grants: kind.grants.map(|id| self.kind(id).id.clone()).unwrap_or_default(),
                    freezes: kind.freezes,
                    shields: kind.shields,
                    stealth: kind.stealth,
                    withdraws: kind.withdraws,
                    pinches: kind.pinches,
                    paralyzes: kind.paralyzes,
                    guards: kind.guards,
                    converts: kind.converts,
                    perishes: kind.perishes,
                    approaches: kind.approaches,
                    coordinates: kind.coordinates,
                    pushes: kind.pushes,
                    cloaks: kind.cloaks,
                    prey: self
                        .kinds
                        .iter()
                        .zip(&kind.prey)
                        .filter(|(_, prey)| **prey)
                        .map(|(prey, _)| prey.id.clone())
                        .collect(),
                    carries: kind.carries,
                    carries_tags: kind.carries_tags.clone(),
                    flak: kind.flak,
                    airborne: kind.airborne,
                    hero: kind.hero.map(|id| self.kind(id).id.clone()).unwrap_or_default(),
                    traits: kind.traits.clone(),
                    made_of: kind.made_of.clone(),
                })
                .collect(),
            tiles: self
                .tile_kinds
                .iter()
                .map(|tile| {
                    let tile_id = |to: Option<u8>| to.map(|to| self.tile_kind(to).id.clone()).unwrap_or_default();
                    TileInfo::new(
                        tile,
                        TileTargets {
                            transforms_to: tile
                                .transforms_to
                                .map(|id| self.kind(id).id.clone())
                                .unwrap_or_default(),
                            flips_to: tile_id(tile.flips_to),
                            trodden_to: tile_id(tile.trodden_to),
                            crumbles_to: tile_id(tile.crumbles_to),
                        },
                    )
                })
                .collect(),
            portals: self.portals().to_vec(),
            portal_cycle: self.portals_move().then(|| PortalCycle {
                every: self.portal_every,
                stops: self.portals.clone(),
            }),
            zones: self
                .zones
                .iter()
                .map(|zone| ZoneInfo {
                    id: zone.id.clone(),
                    squares: zone.cells.iter().map(|cells| squares_of(cells)).collect(),
                })
                .collect(),
            events: self.events.clone(),
            goal: self.goal.as_ref().map(|goal| GoalInfo {
                zone: self.zones[goal.zone].id.clone(),
                pieces: self
                    .kinds
                    .iter()
                    .zip(&goal.kinds)
                    .filter(|(_, counted)| **counted)
                    .map(|(kind, _)| kind.id.clone())
                    .collect(),
                reply: goal.reply,
            }),
            atomic: self.atomic,
            forced_capture: self.forced_capture,
            chain_captures: self.chain_captures,
            annex: self.annex,
            fischer_castling: self.fischer_castling,
            stalemate_loses: self.stalemate_loses,
            extinction: self.extinction,
            moves_per_turn: self.moves_per_turn,
            rifle: self.rifle,
            andernach: self.andernach,
            circe: self.circe,
            moves_by_side: self.moves_by_side.map(|sides| sides.to_vec()).unwrap_or_default(),
            progressive: self.progressive,
            checks_to_win: self.checks_to_win,
            drops: self.drops.as_ref().map(|drops| {
                let ids = |flags: &[bool]| {
                    self.kinds
                        .iter()
                        .zip(flags)
                        .filter(|(_, flag)| **flag)
                        .map(|(kind, _)| kind.id.clone())
                        .collect()
                };
                DropInfo {
                    one_per_file: ids(&drops.one_per_file),
                    no_mate: ids(&drops.no_mate),
                    not_first_rank: ids(&drops.not_first_rank),
                }
            }),
            benedict: self.benedict,
            max_capture: self.max_capture,
            counting: self.counting.as_ref().map_or(0, |counting| counting.board),
            losses: self
                .losses
                .iter()
                .map(|group| {
                    self.kinds
                        .iter()
                        .zip(group)
                        .filter(|(_, inside)| **inside)
                        .map(|(kind, _)| kind.id.clone())
                        .collect()
                })
                .collect(),
            points: self.points.as_ref().map(|points| PointsInfo {
                values: points.values.clone(),
                bonus: points.bonus,
                at_ply: self.max_plies,
                counts: points.counts,
                second_tenths: points.second_tenths,
            }),
            lineups: self
                .lineups
                .iter()
                .map(|lineup| LineupInfo {
                    id: lineup.id.clone(),
                    name: lineup.name.clone(),
                    name_en: lineup.name_en.clone(),
                    pieces: lineup
                        .white
                        .iter()
                        .map(|&(_, kind)| self.kind(kind).id.clone())
                        .collect(),
                })
                .collect(),
            repetition: self.repetition,
            perpetual: self.perpetual.as_ref().map(|rules| PerpetualInfo {
                chase: rules.chase,
                free: self
                    .kinds
                    .iter()
                    .zip(&rules.free)
                    .filter(|(_, free)| **free)
                    .map(|(kind, _)| kind.id.clone())
                    .collect(),
                times: rules.times,
                by_sight: rules.by_sight,
            }),
            trade: self.trade.as_ref().map(|rules| TradeInfo {
                piece: self.kind(rules.kind).id.clone(),
                small: self
                    .kinds
                    .iter()
                    .zip(&rules.small)
                    .filter(|(_, small)| **small)
                    .map(|(kind, _)| kind.id.clone())
                    .collect(),
            }),
            promotes_on_entry: self.promotes_on_entry,
            pass: self.pass,
            bikjang: self.bikjang,
            bare_king: self.bare_king,
            blocked_pair: self
                .blocked_pair
                .iter()
                .flat_map(|pair| pair.kinds)
                .map(|kind| self.kind(kind).id.clone())
                .collect(),
            facedown: self.facedown,
            no_checks: self.no_checks,
            kingless: self.kingless,
            stalemate_wins: self.stalemate_wins,
            duck: self.duck.is_some(),
            covered: self.covered.map(|kind| self.kind(kind).id.clone()).unwrap_or_default(),
            quiet_limit: (self.quiet_limit != FIFTY_MOVE_LIMIT).then_some(self.quiet_limit),
            partners: self.partners(),
            items: self.item_defs.clone(),
            synergy: self.synergy.clone(),
            counted_files: false,
        }
    }

    /// A rule of one of the kinds of this variant, for the UI.
    pub fn rule_info(&self, rule: &CompiledRule) -> RuleInfo {
        let zone_id = |zone: Option<usize>| zone.map(|zone| self.zones[zone].id.clone()).unwrap_or_default();
        RuleInfo {
            kind: rule.kind,
            vectors: rule.vectors.iter().map(|&(f, r)| [f, r]).collect(),
            mode: rule.mode,
            max: rule.max,
            min: rule.min,
            turn: rule.turn,
            only_unmoved: rule.only_unmoved,
            lame: rule.lame,
            royal_only: rule.royal_only,
            same_color: rule.same_color,
            from_zone: zone_id(rule.from_zone),
            to_zone: zone_id(rule.to_zone),
            multi: rule.multi,
            remote: rule.remote,
            targets: rule.targets.clone(),
            blocked_by: rule.blocked_by.clone(),
            again: rule.again,
            shuns: rule.shuns.clone(),
        }
    }

    /// The partner of each player in turn order; empty where everybody plays alone.
    fn partners(&self) -> Vec<Color> {
        self.players().iter().filter_map(|&color| self.partner(color)).collect()
    }

    pub fn summary(&self) -> VariantSummary {
        VariantSummary {
            id: self.id.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            name_en: self.name_en.clone(),
            description_en: self.description_en.clone(),
            fog: self.fog,
            width: self.width,
            height: self.height,
            players: self.players,
            geometry: self.geometry,
            win: self.win,
            ambush: self.ambush.is_some(),
            facedown: self.facedown,
            map: self.has_map(),
            points: self.scores_captures(),
            covered: self.covered.is_some(),
            partners: self.partners(),
        }
    }
}

/// The pieces `enlisted` names, as they fight beside the troops of Cờ Tư Lệnh (roadmap 37).
fn enlisted_pieces(def: &VariantDef, pieces: &[PieceDef]) -> Result<Vec<PieceDef>, String> {
    let made = def.made.iter().map(|made| &made.piece);
    let find = |id: &String| made.clone().chain(pieces).find(|piece| &piece.id == id);
    let mut out: Vec<PieceDef> = Vec::with_capacity(def.enlisted.len());
    for id in &def.enlisted {
        if !def.pieces.contains(id) {
            return Err(format!(
                "enlisted names '{id}', which is not in the pieces of this variant"
            ));
        }
        if out.iter().any(|piece| &piece.id == id) {
            return Err(format!("enlisted names '{id}' twice"));
        }
        let piece = find(id).ok_or_else(|| format!("unknown piece '{id}'"))?;
        if !piece.may_enlist() {
            return Err(format!(
                "enlisted names '{id}', which cannot fight with combined arms: it is royal, a piece of Cờ Tư Lệnh or of the hexagon, castles, or shares its nature with others (copies, grants, converts, infects, mirrors, leaves_tile)"
            ));
        }
        piece.validate().map_err(|error| error.to_string())?;
        out.push(piece.enlisted());
    }
    for piece in &out {
        let others = [
            &piece.becomes,
            &piece.promotes_on_capture,
            &piece.leaves,
            &piece.revives_as,
        ];
        for id in piece.promotes_to.iter().chain(others).filter(|id| !id.is_empty()) {
            if !out.iter().any(|other| &other.id == id) {
                return Err(format!(
                    "enlisted names '{}', which turns into or leaves '{id}': name that one as well",
                    piece.id
                ));
            }
        }
    }
    let fights = |id: &String| find(id).is_some_and(|piece| piece.combined_arms().is_some());
    if !out.is_empty() && !def.pieces.iter().any(fights) {
        return Err("enlisted needs pieces of Cờ Tư Lệnh to fight beside".to_string());
    }
    Ok(out)
}

/// Whether a piece of the variant uses a rule of combined arms (roadmap 23), and if so, that nothing
/// else is in the way: these rules only go with plain moves on a board of squares, with the tiles,
/// portals and terrain events of the map (roadmap 30) but treasures. The pieces `enlisted` go their
/// own way beside them (roadmap 40).
fn check_combined_arms(
    def: &VariantDef,
    selected: &[(&PieceDef, char)],
    kinds: &[PieceKind],
    tiles: &[TileKind],
) -> Result<bool, String> {
    let Some((piece, rule)) = selected
        .iter()
        .find_map(|(piece, _)| piece.combined_arms().map(|rule| (*piece, rule)))
    else {
        return Ok(false);
    };
    let who = format!("piece '{}' sets {rule}", piece.id);
    let variant_rules = [
        (def.win != "capture_royal", "any win but \"capture_royal\""),
        (def.players.is_some_and(|players| players != 2), "more than two players"),
        (def.geometry != Geometry::Square, "a board that is not made of squares"),
        (def.drops.is_some(), "[drops]"),
        (def.goal.is_some(), "[goal]"),
        // forced_capture, extinction and checks_to_win go (roadmap 30): they only judge whole
        // moves and the pieces left, carried ones included.
        (def.atomic > 0, "atomic"),
        (def.chain_captures, "chain_captures"),
        (def.moves_per_turn > 1, "moves_per_turn"),
        (!def.moves_by_side.is_empty(), "moves_by_side"),
        (def.progressive > 0, "progressive"),
        (def.rifle, "rifle"),
        (def.andernach, "andernach"),
        (def.circe, "circe"),
        (def.benedict, "benedict"),
        (def.duck, "duck"),
        (def.kingless.is_some(), "kingless"),
    ];
    if let Some((_, what)) = variant_rules.iter().find(|(set, _)| *set) {
        return Err(format!("{who}, which does not go with {what} yet (roadmap 23)"));
    }
    if let Some((other, what)) = selected
        .iter()
        .filter(|(piece, _)| !def.enlisted.contains(&piece.id))
        .find_map(|(piece, _)| piece.beyond_combined_arms().map(|what| (piece, what)))
    {
        return Err(format!(
            "{who}, which does not go with {what} (piece '{}') yet (roadmap 23)",
            other.id
        ));
    }
    // A treasure would turn a stack into a piece that may not carry it, or stand where it is.
    if let Some(tile) = tiles.iter().find(|tile| tile.transforms_to.is_some()) {
        return Err(format!(
            "{who}, which does not go with the tile '{}': it turns pieces into others (roadmap 30)",
            tile.id
        ));
    }
    for (index, kind) in kinds.iter().enumerate() {
        if kind.loads[index] {
            return Err(format!("piece '{}' may not carry its own kind", kind.id));
        }
        if let Some(hero) = kind.hero {
            let hero = &kinds[usize::from(hero.0)];
            if hero.royal || hero.hero.is_some() {
                return Err(format!(
                    "piece '{}' becomes the hero '{}', which is royal or becomes a hero itself",
                    kind.id, hero.id
                ));
            }
            // A hero stays where it is, with what it carries, or on board of what carries it.
            let hero_index = usize::from(kind.hero.map_or(0, |id| id.0));
            let as_good = hero.carries >= kind.carries
                && kind.loads.iter().zip(&hero.loads).all(|(old, new)| *new || !*old)
                && kinds
                    .iter()
                    .all(|carrier| carrier.loads[hero_index] || !carrier.loads[index])
                && kind.enter.iter().zip(&hero.enter).all(|(old, new)| *new || !*old);
            if !as_good {
                return Err(format!(
                    "piece '{}' becomes the hero '{}', which must carry, board and stand wherever it does",
                    kind.id, hero.id
                ));
            }
        }
    }
    Ok(true)
}

/// The index of the tile `id` among `tiles`.
fn tile_position(tiles: &[TileKind], id: &str) -> Option<u8> {
    tiles
        .iter()
        .position(|tile| tile.id == id)
        .and_then(|index| u8::try_from(index).ok())
}

pub(crate) fn kind_id_from_index(index: usize) -> Option<KindId> {
    u16::try_from(index).ok().map(KindId)
}

/// Splits a setup or map row into cells: a run of consecutive digits is one number of empty
/// cells (`"12"` means twelve), any other character is handed to `cell`.
fn parse_row<T: Clone>(
    row: &str,
    width: u8,
    empty: T,
    mut cell: impl FnMut(char, &mut Peekable<Chars>) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let mut cells: Vec<T> = Vec::with_capacity(usize::from(width));
    let mut covered: u64 = 0;
    let mut chars = row.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(digit) = c.to_digit(10) {
            let mut count = u64::from(digit);
            while let Some(next) = chars.peek().and_then(|next| next.to_digit(10)) {
                count = count.saturating_mul(10).saturating_add(u64::from(next));
                chars.next();
            }
            if count == 0 {
                return Err("contains an empty-square count of 0".to_string());
            }
            covered = covered.saturating_add(count);
            // Rows that are too long are reported below; do not allocate for them.
            if covered <= u64::from(width) {
                cells.extend((0..count).map(|_| empty.clone()));
            }
        } else {
            covered = covered.saturating_add(1);
            cells.push(cell(c, &mut chars)?);
        }
    }
    if covered != u64::from(width) {
        return Err(format!("covers {covered} files, expected {width}"));
    }
    Ok(cells)
}

/// `c` as a capital letter, `c` itself when it has none of one character.
pub(crate) fn upper(c: char) -> char {
    let mut letters = c.to_uppercase();
    match (letters.next(), letters.next()) {
        (Some(letter), None) => letter,
        _ => c,
    }
}

/// `c` as a small letter, `c` itself when it has none of one character.
pub(crate) fn lower(c: char) -> char {
    let mut letters = c.to_lowercase();
    match (letters.next(), letters.next()) {
        (Some(letter), None) => letter,
        _ => c,
    }
}

/// The pieces of one player's setup on a board where it is turned to every player, as White has
/// them.
fn roster(rows: &[String], width: u8, height: u8, kinds: &[PieceKind]) -> Result<Vec<(Square, Piece)>, String> {
    if rows.len() != usize::from(height) {
        return Err(format!("{} rows, expected {height}", rows.len()));
    }
    let mut pieces = Vec::new();
    for (rank, row) in (0..height).rev().zip(rows) {
        let cells = parse_setup_row(row, width, kinds).map_err(|message| format!("row \"{row}\" {message}"))?;
        for (file, cell) in (0u8..).zip(cells) {
            if let Some(piece) = cell {
                if piece.color != Color::White {
                    return Err(format!("row \"{row}\" must be written in upper case, as White's"));
                }
                pieces.push((Square { file, rank }, piece));
            }
        }
    }
    Ok(pieces)
}

/// Parses one setup row. Letters are piece symbols (uppercase White, lowercase Black); a run of
/// consecutive digits is one number of empty squares, so `"12"` means twelve. Letters in brackets
/// share a square: `(NFI)` is a carrier N with F and I on board (roadmap 23).
pub(crate) fn parse_setup_row(row: &str, width: u8, kinds: &[PieceKind]) -> Result<Vec<Option<Piece>>, String> {
    let piece_of = |c: char| -> Result<Piece, String> {
        if !c.is_alphabetic() {
            return Err(format!("contains the unexpected character '{c}'"));
        }
        let symbol = upper(c);
        let index = kinds
            .iter()
            .position(|kind| kind.symbol == symbol)
            .ok_or_else(|| format!("uses '{c}', which is not the symbol of any piece in this variant"))?;
        let kind = kind_id_from_index(index).ok_or_else(|| "has too many piece kinds".to_string())?;
        let color = if c.is_uppercase() { Color::White } else { Color::Black };
        Ok(Piece::new(color, kind))
    };
    parse_row(row, width, None, |c, rest| {
        if c != '(' {
            return piece_of(c).map(Some);
        }
        let mut stack: Vec<Piece> = Vec::new();
        loop {
            match rest.next() {
                Some(')') => break,
                Some(letter) => stack.push(piece_of(letter)?),
                None => return Err("opens a bracket that nothing closes".to_string()),
            }
        }
        let Some((&carrier, carried)) = stack.split_first() else {
            return Err("has an empty pair of brackets".to_string());
        };
        let kind = &kinds[usize::from(carrier.kind.0)];
        let riders: Vec<KindId> = carried.iter().map(|piece| piece.kind).collect();
        let fits = carried.len() <= usize::from(kind.carries)
            && carried
                .iter()
                .all(|piece| piece.color == carrier.color && kind.loads[usize::from(piece.kind.0)]);
        let cargo = Cargo::new(&riders).filter(|cargo| fits && !cargo.is_empty());
        let cargo = cargo.ok_or_else(|| format!("puts pieces on board of '{}' that it cannot carry", kind.id))?;
        Ok(Some(Piece { cargo, ..carrier }))
    })
}

/// Parses one map row: tile symbols, with digits (or `.`) for plain squares.
fn parse_map_row(row: &str, width: u8, tiles: &[TileKind]) -> Result<Vec<u8>, String> {
    parse_row(row, width, 0u8, |c, _| {
        tiles
            .iter()
            .position(|tile| tile.symbol == c)
            .and_then(|tile| u8::try_from(tile).ok())
            .ok_or_else(|| format!("uses '{c}', which is not the symbol of any tile in this variant"))
    })
}

/// The kinds each colour has on `board`, those on board of others included (combined arms).
fn kinds_on(board: &Board) -> Vec<Vec<KindId>> {
    COLORS
        .iter()
        .map(|&color| {
            let mut found: Vec<KindId> = board
                .pieces()
                .filter(|(_, piece)| piece.color == color)
                .flat_map(|(_, piece)| piece.members())
                .collect();
            found.sort_by_key(|kind| kind.0);
            found.dedup();
            found
        })
        .collect()
}
