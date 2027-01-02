//! Game modes and boards (roadmap 14): a new game is a mode, a board and a seed.
//!
//! A [`ModeDef`] says which special rules a game has (fog, ambush, custom pieces, terrain,
//! objects, portals); a [`BoardDef`] gives the size of the board and its classic army. Since
//! roadmap 18 the mode files are two layers: one *army* (classic or custom pieces) and any number of
//! *rules* (fog, terrain…); [`ModeDef::combine`] merges a choice of them into one mode, written
//! `army+rule+rule` (`custom+fog`). [`compose`]
//! turns the three into an ordinary [`VariantDef`], which [`Variant::build`] then checks like every
//! hand-written variant. Everything random comes from the seed: the same mode, board and seed
//! always give the same game, so a saved game is rebuilt from them. Since roadmap 24 a game may mix
//! several armies (`classic+custom+arcane+fog`): every slot of the back rank is dealt to one of
//! them, the same way for every side.
//!
//! On a rectangle the two armies face each other under the vertical mirror (rank `r` <->
//! `height - 1 - r`), as in the classic set-up. On a cross (three or four players) and a hexagon
//! (two, three, five or six) every player's army is turned to their seat (roadmap 15). Those boards
//! are won by capturing the royal pieces when more than two play. Since roadmap 40 there are also
//! octagons, diamonds and rings of squares, whose missing squares are holes (`void`) like the
//! corners of a cross. The map is not symmetric (roadmap 34): every tile
//! and every end of a portal falls on a square of its own anywhere on the board, see [`crate::lay`].
//! Games saved before that have their mirrored map redrawn ([`Choices::legacy_maps`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::choices::{
    ArmySlot, Choices, FRONT_COST, Muster, PlacedPiece, PositionDef, army_cost, budget_of, crosses_seams, goes_round,
    piece_cost, stands_alone, stands_in_front,
};
use crate::error::CoreError;
use crate::game::{GameState, Setup};
use crate::ground::Ground;
use crate::lay::{self, Floor, Grid, Laid, Load, Standing};
use crate::movegen;
use crate::piece::{MoveKind, PieceDef};
use crate::players::{self, Frame, Geometry};
use crate::rng::Rng;
use crate::synergy::TraitDef;
use crate::tile::{PLAIN_TILE, TileDef};
use crate::types::{COLORS, Color, MAX_BOARD_SIZE, MAX_SECTORS, Square, is_piece_id};
use crate::variant::{
    AmbushRules, DUCK_TILE, LossDef, PointsCount, PortalCycleDef, VOID_TILE, Variant, VariantDef, WinCondition,
    is_variant_id, lower, upper,
};

/// Families whose pieces may stand in for the classic ones in a mode with custom pieces. The
/// pieces of xiangqi, janggi and shogi lean on palaces, rivers and promotion zones.
const CUSTOM_FAMILIES: [&str; 5] = ["original", "rogue", "fairy", "historic", "makruk"];

/// Families of pieces made of ways to capture: withdrawing, pinching, long leaps, coordination.
const FAMILIES_THAT_CAPTURE_THEIR_WAY: [&str; 2] = ["arcane", "legion"];

/// The families of the pieces that move on the cells of a hexagonal board, drawn there in place of
/// the ones of squares (roadmap 33; all but the first since roadmap 35), and last the weak ones
/// made for the front rank (roadmap 36).
const HEX_FAMILIES: [&str; 5] = ["hex_fairy", "hex_arcane", "hex_legion", "hex_eastern", "hex_light"];

/// The pawn of a hexagonal board, whose cells are the front of its army.
const HEX_PAWN: &str = "hex_pawn";

/// The family drawn on a hexagonal board for one of the families of squares.
fn on_hexagons(family: &str) -> &'static str {
    match family {
        "arcane" => HEX_FAMILIES[1],
        "legion" => HEX_FAMILIES[2],
        "xiangqi" | "janggi" | "shogi" => HEX_FAMILIES[3],
        _ => HEX_FAMILIES[0],
    }
}

/// Smallest board a mode can be played on: two ranks of pieces a side and two ranks between them.
pub const MIN_COMPOSED_SIZE: u8 = 6;

/// Which choice of the game set-up a mode file is (roadmap 18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ModeLayer {
    /// The pieces of the game: one per game, or several mixed (roadmap 24).
    #[default]
    Army,
    /// A special rule added to the game: any number, none included.
    Rule,
}

/// One of the armies mixed in a game (roadmap 24).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArmyShare {
    /// The army's pieces are drawn from the seed; `false`: the classic pieces.
    pub custom: bool,
    /// Families its pieces are drawn from, as [`ModeDef::families`].
    pub families: Vec<String>,
}

/// One file of `data/modes/`: an army or a special rule; or, from [`ModeDef::combine`], a whole
/// game mode.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeDef {
    /// For a combined mode: the ids of its parts joined by `+`, the armies first.
    pub id: String,
    pub layer: ModeLayer,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    pub description: String,
    #[serde(default)]
    pub description_en: String,
    /// Place in the list of its layer, lowest first.
    pub order: u8,
    /// `"capture_royal"`, `"checkmate"` or `"lose_all"` (losing chess, roadmap 29). A combined mode
    /// is lost by losing every piece when one of its parts is, else won by capturing the royal
    /// pieces when one of its parts is.
    pub win: String,
    #[serde(default)]
    pub fog: bool,
    /// How many pieces a side may hide at once; 0: no ambush.
    #[serde(default)]
    pub ambush: u8,
    /// The classic pieces of the back rank are swapped for custom pieces of about the same value,
    /// the same swap for both sides.
    #[serde(default)]
    pub custom_pieces: bool,
    /// Tiles scattered over the board.
    #[serde(default)]
    pub terrain: Vec<String>,
    /// How many squares get a terrain tile: a share of the empty ones between the armies, in
    /// percent (at most 50).
    #[serde(default)]
    pub terrain_percent: u8,
    /// Tiles placed once for each player, on their own part of the board.
    #[serde(default)]
    pub objects: Vec<String>,
    /// Portals for each player, joining two squares anywhere.
    #[serde(default)]
    pub portals: u8,
    /// How many places the portals of the game go round (`[portal_cycle]`, roadmap 24); 0 and 1:
    /// they stay.
    #[serde(default)]
    pub portal_stops: u8,
    /// After how many plies they move on; needed with `portal_stops`.
    #[serde(default)]
    pub portal_every: u32,
    /// Families the custom pieces are drawn from; empty: the families of the `custom` army
    /// (`original`, `rogue`, `fairy`, `historic`, `makruk`). Roadmap 20.
    #[serde(default)]
    pub families: Vec<String>,
    /// The back rank is shuffled for each game, the same for every side, bishops on squares of
    /// both colours and the king between two rooks (Fischer random chess).
    #[serde(default)]
    pub shuffle: bool,
    /// Every capture blows up everything within this many king steps (`atomic` of a variant).
    #[serde(default)]
    pub atomic: u8,
    /// A side that can take a piece must.
    #[serde(default)]
    pub forced_capture: bool,
    /// A side that loses every piece of a kind it started with loses.
    #[serde(default)]
    pub extinction: bool,
    /// Moves a side makes in a turn; 0 and 1 mean one.
    #[serde(default)]
    pub moves_per_turn: u8,
    /// Captures are made without moving.
    #[serde(default)]
    pub rifle: bool,
    /// A side to move without a move loses.
    #[serde(default)]
    pub stalemate_loses: bool,
    /// A piece that captures goes over to the side of the piece it took (roadmap 21).
    #[serde(default)]
    pub andernach: bool,
    /// A non-royal piece that dies comes back on a starting square of its kind (roadmap 21).
    #[serde(default)]
    pub circe: bool,
    /// Turn k has min(k, progressive) moves; 0: off (roadmap 21).
    #[serde(default)]
    pub progressive: u8,
    /// Checks that win the game; 0: off (roadmap 21).
    #[serde(default)]
    pub checks_to_win: u8,
    /// Captured pieces can be dropped again by the side that took them (roadmap 22).
    #[serde(default)]
    pub drops: bool,
    /// Nothing is captured: a moved piece turns the pieces it attacks (roadmap 22).
    #[serde(default)]
    pub benedict: bool,
    /// Every side draws its own custom pieces, of about the same worth altogether, instead of all
    /// getting the same (roadmap 28).
    #[serde(default)]
    pub uneven: bool,
    /// A river flows across the board, two ranks next to each other somewhere between the armies,
    /// with a ford or two left dry (roadmap 33); one rank only where the armies leave less than four
    /// (shogi, roadmap 40). Only on a board of squares for two players with [`RIVER_RANKS`] ranks or
    /// more: on fewer it leaves no room for the rest; and on the board of Cờ Tam Quốc, across every
    /// half (roadmap 39).
    #[serde(default)]
    pub river: bool,
    /// How many ranks an army fills, the pawns in front (roadmap 34); 0: as many as the board has
    /// by itself. The ranks between the back rank and the pawns repeat the back rank, a queen where
    /// the king is. Only on a board that keeps room between the armies: two empty ranks between
    /// those that face each other, a square between the arms of a cross. On a hexagon the pawns go
    /// forward and pieces of the army fill the cells behind them; on the board of another game the
    /// ranks behind its front are filled up (roadmap 36).
    #[serde(default)]
    pub ranks: u8,
    /// The front rank is not all pawns: weak pieces are drawn for it, two or more of each kind, the
    /// same for every side unless every side draws its own ([`ModeDef::uneven`]). Roadmap 34.
    #[serde(default)]
    pub front: bool,
    /// The pieces of every side start shuffled among its squares, face down (roadmap 44): see
    /// [`crate::FaceDown`].
    #[serde(default)]
    pub facedown: bool,
    /// Every turn ends by putting a duck, which blocks the way, on another empty square (roadmap 45);
    /// a side without a move wins then.
    #[serde(default)]
    pub duck: bool,
    /// The races and classes of the armies give their pieces bonuses (roadmap 52): see
    /// [`crate::synergy`].
    #[serde(default)]
    pub synergy: bool,
    /// The armies of a combined mode that mixes several (roadmap 24); empty with one army, whose
    /// `custom_pieces` and `families` then say it all. Never written in a file.
    #[serde(skip)]
    pub mix: Vec<ArmyShare>,
    /// What this mode adds to the game of a board that has its own (roadmap 28), for the name and
    /// description of a game there: the rules, and the army when it is not the classic one. Never
    /// written in a file.
    #[serde(skip)]
    pub added: Added,
    /// The texts of the rules alone, for a game whose pieces the players bring. Never written in a
    /// file.
    #[serde(skip)]
    pub rules: Added,
    /// What the players want on the map beside what the mode lays ([`crate::MapChoices`], roadmap
    /// 36). Never written in a file.
    #[serde(skip)]
    pub more: MoreMap,
}

/// Things laid on top of the usual map of a mode, as far as there is room for everybody's.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MoreMap {
    /// Tile ids, once for every copy each player gets.
    pub objects: Vec<String>,
    /// Portals for each player.
    pub portals: u8,
    /// What the description of the game says of its map, in Vietnamese and in English.
    pub told: String,
    pub told_en: String,
}

/// See [`ModeDef::added`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Added {
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
}

/// The outline of a board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum BoardShape {
    /// Two players facing each other.
    #[default]
    Rectangle,
    /// A square with its four corners cut off; four players, one on each side, or three with one
    /// side empty.
    Cross,
    /// A hexagon of hexagonal cells; two, three, five or six players on its corners.
    Hexagon,
    /// A square with its four corners cut off aslant; two to four players, one on each side
    /// (roadmap 40).
    Octagon,
    /// A square standing on its tip, its edges in steps of one square; two to four players, one at
    /// each tip (roadmap 40).
    Diamond,
    /// An octagon with a hole in the middle; two to four players (roadmap 40).
    Ring,
    /// A round board: `width` sectors that go round and `height` rings, the first at the rim; two to
    /// four players, each at the rim of as many sectors (roadmap 41).
    Round,
}

/// The fewest rings of a round board: over the middle there are twice as many ranks.
const LEAST_RINGS: u8 = 4;

/// One file of `data/boards/`: a board and its classic army.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    pub width: u8,
    pub height: u8,
    #[serde(default)]
    pub shape: BoardShape,
    /// How many players; none means 2. A cross seats 3 or 4, a hexagon 2, 3, 5 or 6, the shapes of
    /// roadmap 40 up to 4.
    #[serde(default)]
    pub players: Option<u8>,
    /// A cross, an octagon and a ring: how many squares each cut corner measures along a side.
    #[serde(default)]
    pub corner: u8,
    /// A ring: how many squares the hole in the middle measures from side to side; from four on its
    /// own corners are part of the board.
    #[serde(default)]
    pub hole: u8,
    /// A round board: how many rings, from the rim, are cut out of the last sector of every player,
    /// so that the armies do not strike each other along the rim. No army stands deeper.
    #[serde(default)]
    pub moat: u8,
    /// White's back rank from the left end of White's side, as piece ids; pawns fill the rank in
    /// front of it. The others get the same, turned towards them. Not on a hexagon or a diamond.
    #[serde(default)]
    pub back: Vec<String>,
    /// White's army, piece id -> squares, on a hexagon, a diamond, and an octagon or a ring without
    /// `back`; the others get the same, turned towards them. The pawns are its front.
    #[serde(default)]
    pub army: BTreeMap<String, Vec<String>>,
    /// The board of another game (roadmap 28): the id of the variant whose board, pieces and rules
    /// it has (xiangqi, shogi…). `back` and `army` are then left out, and the rules of a mode are
    /// laid over those of the variant.
    #[serde(default)]
    pub base: String,
    /// The board of Cờ Tư Lệnh (roadmap 37): the pieces of its game that give their places to
    /// custom ones; the others stay, whatever the army.
    #[serde(default)]
    pub stand_ins: Vec<String>,
}

/// Public description of a mode, for the mode picker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ModeInfo {
    pub id: String,
    pub layer: ModeLayer,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    pub win: WinCondition,
    pub fog: bool,
    pub ambush: bool,
    pub custom_pieces: bool,
    pub uneven: bool,
    pub terrain: bool,
    pub objects: bool,
    /// The rule draws or shuffles the pieces itself, so nobody brings an army or a position to its
    /// games (roadmap 34).
    pub arranges: bool,
    /// The front rank is drawn (roadmap 34).
    pub front: bool,
    /// How many ranks an army fills; 0: the mode does not say (roadmap 34).
    pub ranks: u8,
    /// The tiles the mode lays on the board (roadmap 34); the river of the rule of that name flows
    /// one way or the other.
    pub tiles: Vec<ModeTile>,
    /// How many pairs of portals the mode puts on the board for every player; 0: none.
    pub portals: u32,
    /// How many places the portals go round during the game, so there has to be a pair (roadmap
    /// 36); 0: they stay.
    pub portal_stops: u32,
    /// After how many plies they move on; 0: they stay.
    pub portal_every: u32,
    /// Ids of the boards this mode can be played on, in the order of the boards given.
    pub boards: Vec<String>,
    /// The other modes this one is not offered together with, and why (roadmaps 21 and 34).
    pub clashes: Vec<ModeClash>,
    /// Ids of the other rules this one already brings along (roadmap 34): the forest brings the fog.
    pub includes: Vec<String>,
}

/// How a mode lays a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum MapPart {
    /// So many for every player ([`ModeDef::objects`]).
    Object,
    /// On a share of the empty squares ([`ModeDef::terrain`]).
    Terrain,
    /// The river, always whole.
    River,
}

/// What a tile needs to do anything in a game (roadmap 36).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TileNeed {
    Nothing,
    /// It only lets pieces see further, so without the fog it is not laid.
    Fog,
    /// A lever: something for it to flip.
    Flipped,
    /// A gate: a lever.
    Lever,
}

impl TileNeed {
    pub(crate) fn of(tile: &TileDef) -> TileNeed {
        if tile.switch {
            TileNeed::Flipped
        } else if !tile.flips_to.is_empty() {
            TileNeed::Lever
        } else if !crate::lay::has_a_use(tile, false) {
            TileNeed::Fog
        } else {
            TileNeed::Nothing
        }
    }
}

/// A tile a mode lays, for its card in the picker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ModeTile {
    pub id: String,
    /// What it is laid as, which says how much of it the players may ask for (roadmap 36).
    pub part: MapPart,
    /// What has to be in the game with it, or it does nothing.
    pub needs: TileNeed,
    pub name: String,
    pub name_en: String,
    pub symbol: String,
}

/// Why two modes are not offered together, from the side of one of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ModeClash {
    /// The other mode.
    pub id: String,
    /// Why, in Vietnamese and in English: the end of the sentence "these two do not go together: …".
    pub reason: String,
    pub reason_en: String,
}

/// Why two modes do not go together ([`ModeDef::clash`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clash {
    pub reason: &'static str,
    pub reason_en: &'static str,
    /// The game has no rules for both at once: [`ModeDef::combine`] refuses it. Otherwise one of
    /// them would only undo or contradict the other: such a game is not offered any more, but one
    /// saved before still loads.
    pub hard: bool,
}

/// Public description of a board, for the board picker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BoardInfo {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub width: u8,
    pub height: u8,
    pub shape: BoardShape,
    pub players: u8,
    /// The variant whose game is played on it, for the board of another game than chess
    /// (roadmap 28).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub base: Option<String>,
}

impl ModeDef {
    pub fn from_toml(text: &str) -> Result<ModeDef, CoreError> {
        let def: ModeDef = toml::from_str(text).map_err(|error| CoreError::parse("mode", error.to_string()))?;
        def.validate()?;
        Ok(def)
    }

    /// Checks what can be checked without the pieces and tiles; [`compose`] checks the rest.
    pub fn validate(&self) -> Result<(), CoreError> {
        let fail = |message: String| Err(CoreError::InvalidData(format!("mode '{}': {message}", self.id)));
        if !self.id.split(COMBINE).all(is_variant_id) {
            return fail("id must be non-empty and use only a-z, 0-9, _ and -".to_string());
        }
        if self.name.trim().is_empty() {
            return fail("name must not be empty".to_string());
        }
        if !["capture_royal", "checkmate", "lose_all"].contains(&self.win.as_str()) {
            return fail(format!("unknown win condition '{}'", self.win));
        }
        if self.terrain_percent > 50 {
            return fail(format!("terrain_percent = {} is above 50", self.terrain_percent));
        }
        for family in &self.families {
            if !is_piece_id(family) {
                return fail(format!("'{family}' is not a family id"));
            }
        }
        if !self.families.is_empty() && !self.custom_pieces {
            return fail("families only says where custom pieces come from: it needs custom_pieces = true".to_string());
        }
        if self.atomic > MAX_BOARD_SIZE {
            return fail(format!("atomic = {} is larger than the largest board", self.atomic));
        }
        if self.moves_per_turn > crate::variant::MAX_MOVES_PER_TURN {
            return fail(format!(
                "moves_per_turn = {} is above {}",
                self.moves_per_turn,
                crate::variant::MAX_MOVES_PER_TURN
            ));
        }
        if self.win == "checkmate" && (self.atomic > 0 || self.moves_per_turn > 1) {
            return fail("atomic and moves_per_turn only work with win = \"capture_royal\"".to_string());
        }
        if self.win == "checkmate" && (self.circe || self.progressive > 0) {
            return fail("circe and progressive only work with win = \"capture_royal\"".to_string());
        }
        if self.win == "checkmate" && self.benedict {
            return fail("benedict only works with win = \"capture_royal\"".to_string());
        }
        if self.win == "checkmate" && self.synergy {
            return fail("synergy only works with win = \"capture_royal\"".to_string());
        }
        if self.win == "checkmate" && self.duck {
            return fail("duck only works with win = \"capture_royal\"".to_string());
        }
        if self.progressive == 1 || self.progressive > crate::variant::MAX_PROGRESSIVE {
            return fail(format!(
                "progressive = {} is outside 2..={}",
                self.progressive,
                crate::variant::MAX_PROGRESSIVE
            ));
        }
        if (self.portal_stops > 1) != (self.portal_every > 0) || self.portal_stops == 1 {
            return fail(
                "portal_stops (2 or more) and portal_every go together: both set or both left out".to_string(),
            );
        }
        if self.portal_stops > 1 && self.portals == 0 {
            return fail("portal_stops needs portals to move".to_string());
        }
        if self.checks_to_win > 9 {
            return fail(format!("checks_to_win = {} is above 9", self.checks_to_win));
        }
        if self.ranks != 0 && !(CHESS_RANKS + 1..=MAX_RANKS).contains(&self.ranks) {
            return fail(format!(
                "ranks = {} is outside {}..={MAX_RANKS}: an army has two ranks by itself",
                self.ranks,
                CHESS_RANKS + 1
            ));
        }
        if let Some(clash) = self.clash(self).filter(|clash| clash.hard) {
            return fail(clash.reason_en.to_string());
        }
        if self.terrain.is_empty() != (self.terrain_percent == 0) {
            return fail("terrain and terrain_percent go together: both set or both left out".to_string());
        }
        let mut seen: Vec<&str> = Vec::new();
        for id in self.terrain.iter().chain(&self.objects) {
            if !is_piece_id(id) {
                return fail(format!("'{id}' is not a tile id"));
            }
            if seen.contains(&id.as_str()) {
                return fail(format!("tile '{id}' is listed more than once"));
            }
            seen.push(id);
        }
        Ok(())
    }

    /// Whether this mode can be played on `board`; `Err` says why not.
    pub fn supports(&self, board: &BoardDef) -> Result<(), String> {
        // The board of another game says itself how deep its army may stand ([`deep_base`]).
        if self.ranks > 0 && board.base.is_empty() {
            if board.shape == BoardShape::Round {
                let depth = army_depth(board)?;
                if self.ranks <= depth {
                    return Err(format!("the army of this board already stands {depth} ranks deep"));
                }
                leaves_two_ranks(self.ranks, board.height * 2)?;
                if self.ranks > board.moat {
                    return Err(format!(
                        "armies of {} ranks would strike each other round the board: the gap between them is {} rings deep",
                        self.ranks, board.moat
                    ));
                }
                if board.lists_army() {
                    deep_cells(board, self.ranks).map(drop)?;
                }
            } else if board.lists_army() {
                deep_cells(board, self.ranks).map(drop)?;
            } else if board.player_count() == 2 {
                leaves_two_ranks(self.ranks, board.height)?;
            } else if self.ranks >= board.corner {
                return Err(format!(
                    "armies of {} ranks meet at the cut corners of the board: they need corners of {} squares, these have {}",
                    self.ranks,
                    self.ranks + 1,
                    board.corner
                ));
            }
            let before_the_hole = (board.height - board.hole) / 2;
            if board.shape == BoardShape::Ring && self.army_ranks() >= before_the_hole {
                return Err(format!(
                    "an army of {} ranks leaves no empty rank before the hole in the middle, {before_the_hole} ranks away",
                    self.ranks
                ));
            }
        }
        if !board.base.is_empty() && self.shuffle {
            return Err("only the back rank of chess is shuffled".to_string());
        }
        let two_players = self.win == "lose_all"
            || self.extinction
            || self.moves_per_turn > 1
            || self.progressive > 0
            || self.circe
            || self.checks_to_win > 0
            || self.drops
            || self.benedict
            || self.duck;
        if two_players && board.player_count() != 2 {
            return Err(format!(
                "losing every piece to win, extinction, several moves a turn, circe, counted checks, drops, benedict and the duck need two players, not {}",
                board.player_count()
            ));
        }
        if self.shuffle && board.lists_army() {
            return Err("this board has no back rank to shuffle".to_string());
        }
        let across = board.shape == BoardShape::Rectangle && board.height >= RIVER_RANKS;
        if self.river && !across && !board.has_kingdoms() {
            return Err(format!(
                "a river flows between two armies, across a board of squares with {RIVER_RANKS} ranks or more, or between the three kingdoms"
            ));
        }
        Ok(())
    }

    /// The description of this mode for the picker; `boards` and `tiles` are all there are.
    pub fn info(&self, boards: &[BoardDef], tiles: &[TileDef]) -> ModeInfo {
        ModeInfo {
            id: self.id.clone(),
            layer: self.layer,
            name: self.name.clone(),
            name_en: self.name_en.clone(),
            description: self.description.clone(),
            description_en: self.description_en.clone(),
            win: match self.win.as_str() {
                "checkmate" => WinCondition::Checkmate,
                "lose_all" => WinCondition::LoseAll,
                _ => WinCondition::CaptureRoyal,
            },
            fog: self.fog,
            ambush: self.ambush > 0,
            custom_pieces: self.custom_pieces,
            uneven: self.uneven,
            terrain: !self.terrain.is_empty() || self.river,
            objects: !self.objects.is_empty() || self.portals > 0,
            arranges: !self.takes_armies(),
            front: self.front,
            ranks: self.ranks,
            tiles: self
                .objects
                .iter()
                .map(|id| (id.as_str(), MapPart::Object))
                .chain(self.terrain.iter().map(|id| (id.as_str(), MapPart::Terrain)))
                .chain(self.river.then_some((RIVER_TILES[0], MapPart::River)))
                .filter_map(|(id, part)| tiles.iter().find(|tile| tile.id == id).map(|tile| (tile, part)))
                .map(|(tile, part)| ModeTile {
                    id: tile.id.clone(),
                    part,
                    needs: TileNeed::of(tile),
                    name: tile.name.clone(),
                    name_en: tile.name_en.clone(),
                    symbol: tile.symbol.clone(),
                })
                .collect(),
            portals: u32::from(self.portals),
            portal_stops: u32::from(self.portal_stops),
            portal_every: self.portal_every,
            boards: boards
                .iter()
                .filter(|board| self.supports(board).is_ok())
                .map(|board| board.id.clone())
                .collect(),
            clashes: Vec::new(),
            includes: Vec::new(),
        }
    }

    /// Why this mode and `other` are not one game (roadmap 21), or `None` when they go together:
    /// both say how many moves a turn has, one counts checks while the other hides pieces (fog,
    /// ambush), both say where a captured piece goes (circe, drops), one has no captures
    /// (benedict) while the other is about them; since roadmap 34 also two rules of which one
    /// undoes the other. A mode is checked against itself the same way.
    pub fn clash(&self, other: &ModeDef) -> Option<Clash> {
        let same = std::ptr::eq(self, other);
        // Whether one of the two is this and the other that.
        let pair = |one: &dyn Fn(&ModeDef) -> bool, two: &dyn Fn(&ModeDef) -> bool| {
            (one(self) && two(other)) || (one(other) && two(self))
        };
        let hard = |reason: &'static str, reason_en: &'static str| {
            Some(Clash {
                reason,
                reason_en,
                hard: true,
            })
        };
        let soft = |reason: &'static str, reason_en: &'static str| {
            Some(Clash {
                reason,
                reason_en,
                hard: false,
            })
        };
        let turns = |mode: &ModeDef| mode.moves_per_turn > 1 || mode.progressive > 0;
        if (!same && turns(self) && turns(other)) || (self.moves_per_turn > 1 && self.progressive > 0) {
            return hard(
                "cả hai đều quy định số nước đi trong một lượt",
                "both say how many moves a turn has",
            );
        }
        if !same && self.ranks > 0 && other.ranks > 0 {
            return hard(
                "cả hai đều quy định số hàng quân",
                "both say how many ranks an army fills",
            );
        }
        let hides = |mode: &ModeDef| mode.fog || mode.ambush > 0;
        if pair(&|mode| mode.checks_to_win > 0, &hides) {
            return hard(
                "số lần chiếu là công khai, nên sẽ làm lộ quân đang bị che",
                "counting the checks would tell of attackers out of sight",
            );
        }
        let covers = |mode: &ModeDef| hides(mode) || mode.terrain.iter().any(|tile| tile == "forest");
        if pair(&|mode| mode.duck, &covers) {
            return hard(
                "con vịt chỉ được đặt vào ô trống, nên sẽ làm lộ quân đang bị che",
                "the duck only goes to an empty square, which would tell of the pieces out of sight",
            );
        }
        if pair(&|mode| mode.duck, &|mode| {
            mode.stalemate_loses || mode.win == "lose_all"
        }) {
            return hard(
                "luật con vịt đã quy định ai hết nước đi thì thắng",
                "the duck says already that a side without a move wins",
            );
        }
        // Losing chess (roadmap 29): the pieces must all be in sight, gone for good, and the
        // only way to win must be to lose them.
        let spoils = |mode: &ModeDef| {
            hides(mode) || mode.circe || mode.drops || mode.checks_to_win > 0 || mode.extinction || mode.stalemate_loses
        };
        if pair(&|mode| mode.win == "lose_all", &spoils) {
            return hard(
                "cờ ngược cần thấy mọi quân, quân bị ăn phải mất hẳn, và không có cách thắng thua nào khác",
                "losing every piece to win needs every piece in sight, gone for good, and no other way to end the game",
            );
        }
        if pair(&|mode| mode.synergy, &|mode| mode.win == "lose_all") {
            return hard(
                "một bên thưởng cho đội quân mạnh lên, bên kia thắng bằng cách mất hết quân",
                "one rewards a strong army, the other is won by losing it",
            );
        }
        if pair(&|mode| mode.synergy, &|mode| mode.drops) {
            return hard(
                "tộc hệ đếm bộ quân mỗi bên có lúc bắt đầu, còn bên kia để quân đổi phe",
                "races and classes count the army each side starts with, while the other lets pieces change hands",
            );
        }
        if pair(&|mode| mode.synergy, &turns) {
            return hard(
                "có mốc tộc hệ cho quân ăn xong đi thêm một nước, mà luật kia đã quy định số nước trong một lượt",
                "some tiers let a piece move once more after a capture, while the other says how many moves a turn has",
            );
        }
        if pair(&|mode| mode.synergy, &|mode| mode.extinction) {
            return hard(
                "có mốc tộc hệ biến quân thành loại khác, mà luật kia xử thua khi một loại quân không còn",
                "some tiers turn a piece into another kind, while the other loses the game when a kind is gone",
            );
        }
        if pair(&|mode| mode.synergy, &|mode| mode.benedict) {
            return hard(
                "nhiều mốc tộc hệ thưởng cho việc ăn quân, mà luật kia không có nước ăn nào",
                "many tiers reward captures, and the other has none",
            );
        }
        if pair(&|mode| mode.circe, &|mode| mode.drops) {
            return hard(
                "cả hai đều quy định quân bị ăn đi về đâu",
                "both say where a captured piece goes",
            );
        }
        let captures = |mode: &ModeDef| {
            mode.atomic > 0
                || mode.forced_capture
                || mode.rifle
                || mode.andernach
                || mode.circe
                || mode.drops
                || mode.checks_to_win > 0
        };
        if pair(&|mode| mode.benedict, &captures) {
            return hard(
                "một bên không có nước ăn hay nước chiếu nào, bên kia lại là luật về ăn quân hay chiếu",
                "one of them has no captures and no check, which the other is about",
            );
        }
        if pair(&|mode| mode.uneven, &|mode| mode.shuffle) {
            return soft(
                "một bên cho mỗi người một bộ quân riêng, bên kia xáo hàng sau giống nhau cho mọi người",
                "one gives every player pieces of their own, the other shuffles the back rank the same way for everybody",
            );
        }
        if pair(&|mode| mode.atomic > 0, &|mode| mode.andernach) {
            return soft(
                "quân vừa ăn nổ tung luôn, không còn để đổi phe",
                "the piece that captures blows up, so there is nothing left to change sides",
            );
        }
        let trades_on_captures = |mode: &ModeDef| {
            mode.layer == ModeLayer::Army
                && mode
                    .families
                    .iter()
                    .any(|family| FAMILIES_THAT_CAPTURE_THEIR_WAY.contains(&family.as_str()))
        };
        if pair(&|mode| mode.benedict, &trades_on_captures) {
            return soft(
                "bộ quân này sống nhờ những cách ăn riêng, mà luật này không có nước ăn nào",
                "these pieces live on ways of capturing of their own, and the rule has no captures",
            );
        }
        None
    }

    /// Whether this rule already brings along all that `other` does (roadmap 34), so that adding
    /// `other` changes nothing: the forest comes with the fog, losing chess with forced captures.
    pub fn includes(&self, other: &ModeDef) -> bool {
        let both_rules = self.layer == ModeLayer::Rule && other.layer == ModeLayer::Rule;
        // What `other` says besides the fields compared below: it must say nothing there.
        let tame = |mode: &ModeDef| {
            mode.terrain.is_empty()
                && mode.objects.is_empty()
                && mode.portals == 0
                && !mode.shuffle
                && !mode.uneven
                && !mode.river
                && mode.ranks == 0
                && !mode.front
                && !mode.custom_pieces
        };
        let wins = other.win == "checkmate" || other.win == self.win || self.win == "lose_all";
        both_rules
            && self.id != other.id
            && tame(other)
            && wins
            && self.fog >= other.fog
            && self.ambush >= other.ambush
            && self.atomic >= other.atomic
            && self.forced_capture >= other.forced_capture
            && self.extinction >= other.extinction
            && self.moves_per_turn.max(1) >= other.moves_per_turn
            && self.rifle >= other.rifle
            && self.stalemate_loses >= other.stalemate_loses
            && self.andernach >= other.andernach
            && self.circe >= other.circe
            && self.progressive >= other.progressive
            && (other.checks_to_win == 0 || other.checks_to_win == self.checks_to_win)
            && self.drops >= other.drops
            && self.benedict >= other.benedict
            && self.facedown >= other.facedown
            && self.duck >= other.duck
            && self.synergy >= other.synergy
    }
}

/// Joins the ids of the parts of a combined mode: `custom+fog+terrain`.
pub const COMBINE: char = '+';

impl ModeDef {
    /// Whether the players may choose the pieces themselves, an army or a position (roadmap 28):
    /// rules that shuffle them or draw them have nothing left to do then.
    pub fn takes_armies(&self) -> bool {
        !self.shuffle && !self.uneven && !self.front
    }

    /// Whether this rule has something to do in a game of `parts`: drawing every side its own
    /// pieces takes an army that is drawn, or a front rank that is.
    pub fn suits(&self, parts: &[&ModeDef]) -> bool {
        !self.uneven || parts.iter().any(|part| part.custom_pieces || part.front)
    }

    /// One mode out of its parts (roadmap 18): `parts` is an army, or several to mix (roadmap 24),
    /// then the rules. Fog, custom pieces: any part; ambush: the most hidden pieces; terrain,
    /// objects: every tile of every part, the terrain shares added up (at most 50%); portals added
    /// up. The game is won by capturing the royal pieces when a part is. The rules of roadmap 20:
    /// any part shuffles, forces captures, counts extinction, shoots (rifle), loses on no move; the
    /// largest blast and number of moves a turn; the custom families of the army.
    pub fn combine(parts: &[&ModeDef]) -> Result<ModeDef, CoreError> {
        let fail = |message: String| Err(CoreError::InvalidData(message));
        let Some(first) = parts.first() else {
            return fail("a game mode needs an army".to_string());
        };
        if first.layer != ModeLayer::Army {
            return fail(format!("'{}' is a rule, not an army: name the army first", first.id));
        }
        let split = parts
            .iter()
            .position(|part| part.layer == ModeLayer::Rule)
            .unwrap_or(parts.len());
        let (armies, rules) = parts.split_at(split);
        if let Some(late) = rules.iter().find(|rule| rule.layer != ModeLayer::Rule) {
            return fail(format!("'{}' is an army: name the armies before the rules", late.id));
        }
        for (index, part) in parts.iter().enumerate() {
            if parts[..index].iter().any(|other| other.id == part.id) {
                return fail(format!("'{}' is given twice", part.id));
            }
            let hard = parts[..index]
                .iter()
                .find_map(|other| other.clash(part).filter(|clash| clash.hard).map(|clash| (other, clash)));
            if let Some((other, clash)) = hard {
                return fail(format!(
                    "'{}' and '{}' cannot be combined: {}",
                    other.id, part.id, clash.reason_en
                ));
            }
        }
        let added = Added::of(parts);
        let own_rules = Added::of(rules);
        if parts.len() == 1 {
            return Ok(ModeDef {
                added,
                rules: own_rules,
                ..(*first).clone()
            });
        }
        if let Some(uneven) = rules.iter().find(|rule| rule.uneven)
            && !uneven.suits(parts)
        {
            return fail(format!(
                "'{}' needs an army or a front rank whose pieces are drawn: '{}' is the same for everybody",
                uneven.id, first.id
            ));
        }
        let mixed = armies.len() > 1;
        // Losing every piece to win leaves no royal piece to capture.
        let royal_win =
            parts.iter().any(|part| part.win == "capture_royal") && !parts.iter().any(|part| part.win == "lose_all");
        let join = |text: fn(&ModeDef) -> &str, separator: &str| {
            parts
                .iter()
                .map(|part| text(part))
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(separator)
        };
        let mut terrain: Vec<String> = Vec::new();
        let mut objects: Vec<String> = Vec::new();
        for part in parts {
            for id in &part.terrain {
                if !terrain.contains(id) {
                    terrain.push(id.clone());
                }
            }
            for id in &part.objects {
                if !objects.contains(id) {
                    objects.push(id.clone());
                }
            }
        }
        let terrain_percent = parts
            .iter()
            .map(|part| u32::from(part.terrain_percent))
            .sum::<u32>()
            .min(50);
        Ok(ModeDef {
            id: parts
                .iter()
                .map(|part| part.id.as_str())
                .collect::<Vec<_>>()
                .join(&COMBINE.to_string()),
            layer: ModeLayer::Army,
            name: join(|part| part.name.as_str(), " + "),
            name_en: join(name_en_or_name, " + "),
            description: if mixed {
                let names: Vec<&str> = armies.iter().map(|army| army.name.as_str()).collect();
                let text = format!(
                    "Trộn quân: {}. Mỗi ô hàng sau (trừ Vua) được chia cho một loại rồi bốc thăm một quân cùng tầm sức của loại đó, mỗi ván một khác.",
                    names.join(", ")
                );
                rules.iter().fold(text, |text, rule| text + " " + &rule.description)
            } else {
                join(|part| part.description.as_str(), " ")
            },
            description_en: if mixed {
                let names: Vec<&str> = armies.iter().map(|army| name_en_or_name(army)).collect();
                let text = format!(
                    "Mixed armies: {}. Every slot of the back rank (the king's aside) goes to one of them, which draws a piece of about the same strength for it, another one each game.",
                    names.join(", ")
                );
                rules
                    .iter()
                    .fold(text, |text, rule| text + " " + description_en_or_description(rule))
            } else {
                join(description_en_or_description, " ")
            },
            order: first.order,
            win: if parts.iter().any(|part| part.win == "lose_all") {
                "lose_all".to_string()
            } else if royal_win {
                "capture_royal".to_string()
            } else {
                "checkmate".to_string()
            },
            fog: parts.iter().any(|part| part.fog),
            ambush: parts.iter().map(|part| part.ambush).max().unwrap_or(0),
            custom_pieces: parts.iter().any(|part| part.custom_pieces),
            terrain,
            terrain_percent: u8::try_from(terrain_percent).unwrap_or(50),
            objects,
            portals: parts.iter().map(|part| part.portals).fold(0, u8::saturating_add),
            portal_stops: parts.iter().map(|part| part.portal_stops).max().unwrap_or(0),
            portal_every: parts
                .iter()
                .map(|part| part.portal_every)
                .filter(|&every| every > 0)
                .min()
                .unwrap_or(0),
            families: if mixed { Vec::new() } else { first.families.clone() },
            shuffle: parts.iter().any(|part| part.shuffle),
            atomic: parts.iter().map(|part| part.atomic).max().unwrap_or(0),
            forced_capture: parts.iter().any(|part| part.forced_capture),
            extinction: parts.iter().any(|part| part.extinction),
            moves_per_turn: parts.iter().map(|part| part.moves_per_turn).max().unwrap_or(0),
            rifle: parts.iter().any(|part| part.rifle),
            stalemate_loses: parts.iter().any(|part| part.stalemate_loses),
            andernach: parts.iter().any(|part| part.andernach),
            circe: parts.iter().any(|part| part.circe),
            progressive: parts.iter().map(|part| part.progressive).max().unwrap_or(0),
            checks_to_win: parts
                .iter()
                .map(|part| part.checks_to_win)
                .filter(|&checks| checks > 0)
                .min()
                .unwrap_or(0),
            drops: parts.iter().any(|part| part.drops),
            benedict: parts.iter().any(|part| part.benedict),
            uneven: parts.iter().any(|part| part.uneven),
            river: parts.iter().any(|part| part.river),
            ranks: parts.iter().map(|part| part.ranks).max().unwrap_or(0),
            front: parts.iter().any(|part| part.front),
            facedown: parts.iter().any(|part| part.facedown),
            duck: parts.iter().any(|part| part.duck),
            synergy: parts.iter().any(|part| part.synergy),
            mix: if mixed {
                armies
                    .iter()
                    .map(|army| ArmyShare {
                        custom: army.custom_pieces,
                        families: army.families.clone(),
                    })
                    .collect()
            } else {
                Vec::new()
            },
            added,
            rules: own_rules,
            more: MoreMap::default(),
        })
    }

    /// Whether the game has any rule a plain game of chess has not.
    pub fn adds_rules(&self) -> bool {
        self.win != "checkmate"
            || self.fog
            || self.ambush > 0
            || !self.terrain.is_empty()
            || !self.objects.is_empty()
            || self.portals > 0
            || self.shuffle
            || self.atomic > 0
            || self.forced_capture
            || self.extinction
            || self.moves_per_turn > 1
            || self.rifle
            || self.stalemate_loses
            || self.andernach
            || self.circe
            || self.progressive > 0
            || self.checks_to_win > 0
            || self.drops
            || self.benedict
            || self.river
            || self.ranks > 0
            || self.front
            || self.facedown
            || self.duck
            || self.synergy
    }

    /// Whether this rule changes anything in the game of the variant `base` (roadmap 34): a side
    /// without a move loses in xiangqi anyway.
    pub fn adds_to(&self, base: &VariantDef) -> bool {
        let mut def = base.clone();
        lay_rules(&mut def, self, &base.pieces);
        def != *base
            || (self.win != "checkmate" && self.win != base.win)
            || !self.terrain.is_empty()
            || !self.objects.is_empty()
            || self.portals > 0
            || self.custom_pieces
            || self.shuffle
            || self.uneven
            || self.river
            || self.ranks > 0
            || self.front
            || self.synergy
    }

    /// How many ranks the army of a board of chess fills in this mode, or one listed cell by cell.
    fn army_ranks(&self) -> u8 {
        self.ranks.max(CHESS_RANKS)
    }

    /// The parts of this mode that are not offered together, when there are any (roadmap 34): a
    /// new game is not started with them, a saved one is.
    pub fn first_clash<'a>(parts: &[&'a ModeDef]) -> Option<(&'a ModeDef, &'a ModeDef, Clash)> {
        parts.iter().enumerate().find_map(|(index, part)| {
            parts[..index]
                .iter()
                .find_map(|other| other.clash(part).map(|clash| (*other, *part, clash)))
        })
    }
}

impl Added {
    /// The texts of `parts`, the classic army left out: the board brings its own.
    fn of(parts: &[&ModeDef]) -> Added {
        let told = |text: fn(&ModeDef) -> &str, separator: &str| {
            parts
                .iter()
                .filter(|part| part.layer == ModeLayer::Rule || part.custom_pieces)
                .map(|part| text(part))
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(separator)
        };
        Added {
            name: told(|part| part.name.as_str(), " + "),
            name_en: told(name_en_or_name, " + "),
            description: told(|part| part.description.as_str(), " "),
            description_en: told(description_en_or_description, " "),
        }
    }
}

/// The English name of a mode file, or its name when it has none.
fn name_en_or_name(part: &ModeDef) -> &str {
    if part.name_en.is_empty() {
        &part.name
    } else {
        &part.name_en
    }
}

fn description_en_or_description(part: &ModeDef) -> &str {
    if part.description_en.is_empty() {
        &part.description
    } else {
        &part.description_en
    }
}

impl BoardDef {
    /// Whether the cells are hexagons, with pieces of their own.
    fn hexagonal(&self) -> bool {
        self.shape == BoardShape::Hexagon
    }

    /// Whether the army is listed square by square, instead of standing in ranks: its front is its
    /// pawns.
    fn lists_army(&self) -> bool {
        !self.army.is_empty()
    }

    /// The pawn of the board.
    fn pawn(&self) -> &'static str {
        if self.hexagonal() { HEX_PAWN } else { "pawn" }
    }

    /// The grid of the board of a chess game.
    fn geometry(&self) -> Geometry {
        match self.shape {
            BoardShape::Hexagon => Geometry::Hex,
            BoardShape::Round => Geometry::Round,
            _ => Geometry::Square,
        }
    }

    fn grid(&self) -> Grid {
        Grid {
            geometry: self.geometry(),
            width: self.width,
            height: self.height,
        }
    }

    /// How many squares the back rank has.
    fn side(&self) -> u8 {
        if self.shape == BoardShape::Round {
            players::slice(self.width, usize::from(self.player_count())) - u8::from(self.moat > 0)
        } else {
            self.width - 2 * self.corner
        }
    }

    /// Whether this is the board of Cờ Tam Quốc: the only one of another game that seats three.
    fn has_kingdoms(&self) -> bool {
        !self.base.is_empty() && self.player_count() == 3
    }

    pub fn from_toml(text: &str) -> Result<BoardDef, CoreError> {
        let def: BoardDef = toml::from_str(text).map_err(|error| CoreError::parse("board", error.to_string()))?;
        def.validate()?;
        Ok(def)
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        let fail = |message: String| Err(CoreError::InvalidData(format!("board '{}': {message}", self.id)));
        if !is_variant_id(&self.id) {
            return fail("id must be non-empty and use only a-z, 0-9, _ and -".to_string());
        }
        // The board of another game is as small as that game allows (minishogi: 5x5).
        let least = if self.base.is_empty() { MIN_COMPOSED_SIZE } else { 4 };
        let (sectors, rings) = if self.shape == BoardShape::Round {
            (MAX_SECTORS, LEAST_RINGS)
        } else {
            (MAX_BOARD_SIZE, least)
        };
        for (label, size, least, most) in [
            ("width", self.width, least, sectors),
            ("height", self.height, rings, MAX_BOARD_SIZE),
        ] {
            if !(least..=most).contains(&size) {
                return fail(format!("{label} {size} is outside {least}..={most}"));
            }
        }
        let players = self.player_count();
        if !self.stand_ins.is_empty() && self.base.is_empty() {
            return fail("stand_ins names pieces of the game the board is based on: it needs base".to_string());
        }
        if !self.base.is_empty() {
            if !is_variant_id(&self.base) {
                return fail(format!("base '{}' is not a variant id", self.base));
            }
            let plain = self.shape == BoardShape::Rectangle && (self.corner, self.hole, self.moat) == (0, 0, 0);
            if !plain || !matches!(players, 2 | 3) {
                return fail(
                    "the board of another game is a rectangle for 2 players, or 3 on the board of Cờ Tam Quốc"
                        .to_string(),
                );
            }
            if !self.back.is_empty() || !self.army.is_empty() {
                return fail("base brings its own pieces: leave back and [army] out".to_string());
            }
            return Ok(());
        }
        match self.shape {
            BoardShape::Rectangle => {
                if players != 2 {
                    return fail(format!("a rectangle seats 2 players, not {players}"));
                }
            }
            BoardShape::Cross => {
                if !matches!(players, 3 | 4) {
                    return fail(format!("a cross seats 3 or 4 players, not {players}"));
                }
                if self.width != self.height {
                    return fail("a cross must be as wide as it is high".to_string());
                }
                if self.corner == 0 || usize::from(self.corner) * 2 + 4 > usize::from(self.width) {
                    return fail(format!(
                        "corner = {} leaves no room on a cross {} squares wide",
                        self.corner, self.width
                    ));
                }
            }
            BoardShape::Hexagon => {
                if self.width != self.height || self.width % 2 == 0 {
                    return fail("a hexagon needs an odd, square grid".to_string());
                }
                if !matches!(players, 2 | 3 | 5 | 6) {
                    return fail(format!("a hexagon seats 2, 3, 5 or 6 players, not {players}"));
                }
            }
            BoardShape::Octagon | BoardShape::Diamond | BoardShape::Ring => self.validate_holes().or_else(fail)?,
            BoardShape::Round => {
                players::frames(
                    &COLORS[..usize::from(players.min(6))],
                    Geometry::Round,
                    self.width,
                    self.height,
                )
                .map(drop)
                .or_else(fail)?;
                if self.moat >= self.height {
                    return fail(format!(
                        "moat = {} leaves no ring to pass between the armies of a board of {} rings",
                        self.moat, self.height
                    ));
                }
            }
        }
        let cuts = matches!(self.shape, BoardShape::Cross | BoardShape::Octagon | BoardShape::Ring);
        if self.corner != 0 && !cuts {
            return fail("corner is for a cross, an octagon or a ring".to_string());
        }
        if self.hole != 0 && self.shape != BoardShape::Ring {
            return fail("hole is for a ring".to_string());
        }
        if self.moat != 0 && self.shape != BoardShape::Round {
            return fail("moat is for a round board".to_string());
        }
        let needs_army = matches!(self.shape, BoardShape::Hexagon | BoardShape::Diamond);
        let may_list = needs_army || matches!(self.shape, BoardShape::Octagon | BoardShape::Ring | BoardShape::Round);
        if needs_army || (may_list && self.back.is_empty()) {
            if !self.back.is_empty() {
                return fail("a hexagon or a diamond lists its army in [army], not back".to_string());
            }
            if self.army.is_empty() {
                return fail("the board needs an [army]".to_string());
            }
            for (id, squares) in &self.army {
                if !is_piece_id(id) {
                    return fail(format!("'{id}' is not a piece id"));
                }
                if squares.is_empty() {
                    return fail(format!("army: '{id}' has no square"));
                }
            }
        } else {
            if !self.army.is_empty() {
                return fail(
                    if may_list {
                        "the army is either back or [army], not both"
                    } else {
                        "[army] is for a hexagon, a diamond, an octagon, a ring or a round board; use back"
                    }
                    .to_string(),
                );
            }
            let side = usize::from(self.side());
            if self.back.len() != side {
                return fail(format!(
                    "back lists {} pieces for a side {side} squares wide",
                    self.back.len()
                ));
            }
            if let Some(id) = self.back.iter().find(|id| !is_piece_id(id)) {
                return fail(format!("'{id}' is not a piece id"));
            }
        }
        Ok(())
    }

    /// Checks the outline of an octagon, a diamond or a ring.
    fn validate_holes(&self) -> Result<(), String> {
        let players = self.player_count();
        if !(2..=4).contains(&players) {
            return Err(format!("this shape seats 2 to 4 players, not {players}"));
        }
        if players > 2 && self.width != self.height {
            return Err("a board for more than two players must be as wide as it is high".to_string());
        }
        if self.shape == BoardShape::Diamond {
            if self.width != self.height || self.width % 2 != 0 {
                return Err("a diamond needs an even, square grid".to_string());
            }
            return Ok(());
        }
        let side = |size: u8| i16::from(size) - 2 * i16::from(self.corner);
        if self.corner == 0 || side(self.width) < 4 || side(self.height) < 4 {
            return Err(format!(
                "corner = {} does not make an octagon of a board of {}x{}",
                self.corner, self.width, self.height
            ));
        }
        if self.shape == BoardShape::Ring {
            let around = |size: u8| i16::from(size) - i16::from(self.hole);
            let fits = |size: u8| around(size) % 2 == 0 && around(size) >= 2 * i16::from(CHESS_RANKS + 1);
            if self.hole < 2 || !fits(self.width) || !fits(self.height) {
                return Err(format!(
                    "hole = {} is not in the middle of a board of {}x{} with room for the armies around it",
                    self.hole, self.width, self.height
                ));
            }
        }
        Ok(())
    }

    /// How many players sit at this board.
    pub fn player_count(&self) -> u8 {
        self.players.unwrap_or(2)
    }

    pub fn info(&self) -> BoardInfo {
        BoardInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            name_en: self.name_en.clone(),
            width: self.width,
            height: self.height,
            shape: self.shape,
            players: self.player_count(),
            base: (!self.base.is_empty()).then(|| self.base.clone()),
        }
    }
}

/// The files a game is written from.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    pub pieces: &'a [PieceDef],
    pub tiles: &'a [TileDef],
    /// The variants a board may be based on ([`BoardDef::base`]).
    pub variants: &'a [VariantDef],
    /// Which pieces of other games fight on the board of Cờ Tư Lệnh.
    pub guests: Guests,
    /// Round boards take the pieces they took before roadmap 43 ([`Choices::legacy_round`]).
    pub old_rounds: bool,
    /// The races and classes of [`crate::synergy`] (roadmap 52), races first; none: no game counts
    /// them.
    pub traits: &'a [TraitDef],
}

/// The pieces of other games that fight beside those of Cờ Tư Lệnh, on the board of that game
/// (roadmap 37).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Guests {
    /// All that [`PieceDef::may_enlist`].
    #[default]
    All,
    /// Those that only leap and slide, without a skill: in a game from before roadmap 40.
    Plain,
}

impl Guests {
    fn take(self, piece: &PieceDef) -> bool {
        match self {
            Guests::All => piece.may_enlist(),
            Guests::Plain => piece.is_plain_guest(),
        }
    }
}

impl<'a> Sources<'a> {
    fn piece(&self, id: &str) -> Result<&'a PieceDef, String> {
        self.pieces
            .iter()
            .find(|piece| piece.id == id)
            .ok_or_else(|| format!("unknown piece '{id}'"))
    }

    fn tile(&self, id: &str) -> Result<&'a TileDef, String> {
        self.tiles
            .iter()
            .find(|tile| tile.id == id)
            .ok_or_else(|| format!("unknown tile '{id}'"))
    }

    /// Whether `board` is the one of Cờ Tam Quốc: three halves joined at the river.
    fn has_seams(&self, board: &BoardDef) -> bool {
        self.base(board)
            .ok()
            .flatten()
            .is_some_and(|base| base.geometry == Geometry::Kingdoms)
    }

    /// The pieces that may be drawn on `board` (roadmap 35): on the three kingdoms those that find
    /// their way over the river; the ones made for hexagons since then stay on hexagons (those from
    /// before stand in for banned pieces of older games).
    fn walkers(&self, board: &BoardDef) -> Vec<&'a PieceDef> {
        let seams = self.has_seams(board);
        let hexagon = board.hexagonal();
        let round = board.shape == BoardShape::Round;
        self.pieces
            .iter()
            .filter(|piece| !seams || (crosses_seams(piece) && !piece.family.starts_with("hex")))
            .filter(|piece| !round || goes_round(piece, self.old_rounds))
            .filter(|piece| hexagon || !HEX_FAMILIES[1..].contains(&piece.family.as_str()))
            .collect()
    }

    /// The pieces of the game of `board`, when they fight with combined arms (Cờ Tư Lệnh, roadmap
    /// 30). Pieces of other games go there as [`PieceDef::enlisted`] says (roadmap 37).
    pub fn fights_together(&self, board: &BoardDef) -> Option<Vec<&'a PieceDef>> {
        let base = self.base(board).ok().flatten()?;
        fights_with_combined_arms(base, self).then(|| base.pieces.iter().filter_map(|id| self.piece(id).ok()).collect())
    }

    /// The ground of a game on `board`, for the races and classes that count there.
    pub fn ground(&self, board: &BoardDef) -> Ground {
        let base = self.base(board).ok().flatten();
        let geometry = base.map_or_else(|| board.geometry(), |base| base.geometry);
        Ground::of(geometry, self.fights_together(board).is_some())
    }

    /// The variant `board` is based on, when it is the board of another game.
    pub fn base(&self, board: &BoardDef) -> Result<Option<&'a VariantDef>, String> {
        if board.base.is_empty() {
            return Ok(None);
        }
        let base = self
            .variants
            .iter()
            .find(|variant| variant.id == board.base)
            .ok_or_else(|| format!("unknown variant '{}'", board.base))?;
        // A map of tiles is kept, and what a mode lays goes over it (roadmap 30).
        if base.win == "capture_all"
            || !base.portals.is_empty()
            || !base.one_way_portals.is_empty()
            || base.portal_cycle.is_some()
            || !base.events.is_empty()
            || (base.players.is_some() && base.geometry != Geometry::Kingdoms)
        {
            return Err(format!(
                "'{}' cannot be the base of a board: it needs two players (or the board of Cờ Tam Quốc), royal pieces and a map that stays as it is, without portals",
                base.id
            ));
        }
        if base.players.unwrap_or(2) != board.player_count() {
            return Err(format!(
                "the board seats {} players but '{}' is played by {}",
                board.player_count(),
                base.id,
                base.players.unwrap_or(2)
            ));
        }
        if let Some(id) = board
            .stand_ins
            .iter()
            .find(|id| !base.pieces.contains(id) || !fights_with_combined_arms(base, self))
        {
            return Err(format!(
                "stand_ins names '{id}': only pieces of a game with combined arms give their places that way, and it has to be one of '{}'",
                base.id
            ));
        }
        if (base.width, base.height) != (board.width, board.height) {
            return Err(format!(
                "the board is {}x{} but '{}' is played on {}x{}",
                board.width, board.height, base.id, base.width, base.height
            ));
        }
        Ok(Some(base))
    }
}

/// The variant of a game of `mode` on `board` drawn from `seed`, checked like every variant. For a
/// mode that counts races and classes use [`compose_game`], whose [`Sources`] have them.
pub fn compose_variant(
    mode: &ModeDef,
    board: &BoardDef,
    pieces: &[PieceDef],
    tiles: &[TileDef],
    seed: u64,
) -> Result<Variant, CoreError> {
    let sources = Sources {
        pieces,
        tiles,
        variants: &[],
        guests: Guests::All,
        old_rounds: false,
        traits: &[],
    };
    compose_game(mode, board, &sources, seed, &Choices::default())
}

/// Writes the variant of a game of `mode` on `board`, drawing the custom pieces and the map from
/// `seed`. The result still has to go through [`Variant::build`] (see [`compose_variant`]).
pub fn compose(
    mode: &ModeDef,
    board: &BoardDef,
    pieces: &[PieceDef],
    tiles: &[TileDef],
    seed: u64,
) -> Result<VariantDef, CoreError> {
    let sources = Sources {
        pieces,
        tiles,
        variants: &[],
        guests: Guests::All,
        old_rounds: false,
        traits: &[],
    };
    compose_with(mode, board, &sources, seed, &Choices::default())
}

/// The pieces of one player on their starting squares, as White has them.
type Force<'a> = Vec<(Square, &'a PieceDef)>;

/// How many ranks the ordinary army of a board of chess fills.
const CHESS_RANKS: u8 = 2;
/// The most ranks an army may fill: two armies of so many on the highest board there is, with two
/// empty ranks between them.
const MAX_RANKS: u8 = (MAX_BOARD_SIZE - 2) / 2;
/// What stands where the king would on the ranks an army repeats its back rank on.
const KING_STAND_IN: &str = "queen";

/// The tiles of the river of [`ModeDef::river`] (roadmap 33): water flowing away from the a-file,
/// and towards it.
const RIVER_TILES: [&str; 2] = ["river_east", "river_west"];

/// The fewest ranks of a board with a river.
pub const RIVER_RANKS: u8 = 9;

/// Whether two armies of `ranks` ranks leave two empty ranks between them on a board `height` high.
fn leaves_two_ranks(ranks: u8, height: u8) -> Result<(), String> {
    if height < ranks * 2 + 2 {
        return Err(format!(
            "two armies of {ranks} ranks with two empty ranks between them need {} ranks, the board has {height}",
            ranks * 2 + 2
        ));
    }
    Ok(())
}

/// The squares of an army that is listed, piece by piece.
fn army_cells(board: &BoardDef) -> Result<Vec<(Square, &str)>, String> {
    let mut cells = Vec::new();
    for (id, squares) in &board.army {
        for text in squares {
            let square = Square::parse(text).map_err(|error| format!("army: {error}"))?;
            cells.push((square, id.as_str()));
        }
    }
    Ok(cells)
}

/// How many ranks the army of a round `board` stands deep without any rule.
fn army_depth(board: &BoardDef) -> Result<u8, String> {
    let front = army_cells(board)?.iter().map(|(square, _)| square.rank + 1).max();
    Ok(front.unwrap_or(CHESS_RANKS))
}

/// An army of `ranks` ranks on a `board` that lists its army, from White's side (roadmap 36): the
/// cells of its pawns, each `ranks - 2` cells further on, and the cells they leave behind them. `Err`
/// when there is no room: every cell next to an army, over a side or a corner, is empty or its own.
fn deep_cells(board: &BoardDef, ranks: u8) -> Result<(Vec<Square>, Vec<Square>), String> {
    // On a round board an army may be deeper than two ranks to begin with. Elsewhere its pawns follow
    // the outline of the board, and "three ranks" is one step more than usual.
    let usual = if board.shape == BoardShape::Round {
        army_depth(board)?
    } else {
        CHESS_RANKS
    };
    let steps = ranks.saturating_sub(usual);
    let cells = army_cells(board)?;
    let is_pawn = |id: &str| id == board.pawn();
    let pawns = || cells.iter().filter(|(_, id)| is_pawn(id)).map(|&(square, _)| square);
    let others = || cells.iter().filter(|(_, id)| !is_pawn(id)).map(|&(square, _)| square);
    let ahead = |square: Square, by: u8| Square::new(square.file, square.rank + by);
    let front: Vec<Square> = pawns().map(|square| ahead(square, steps)).collect();
    let no_room = |why: &str| format!("no room for an army of {ranks} ranks on this board: {why}");
    if front
        .iter()
        .any(|&square| !on_board(board, square) || others().any(|other| other == square))
    {
        return Err(no_room("its pawns would leave the board or run into its other pieces"));
    }
    let mut behind: Vec<Square> = Vec::new();
    for square in pawns().flat_map(|square| (0..steps).map(move |by| ahead(square, by))) {
        if !front.contains(&square) && !behind.contains(&square) && !others().any(|other| other == square) {
            behind.push(square);
        }
    }
    let army: Vec<Square> = others()
        .chain(behind.iter().copied())
        .chain(front.iter().copied())
        .collect();
    let players = usize::from(board.player_count());
    let frames = players::frames(&COLORS[..players], board.geometry(), board.width, board.height)?;
    let armies: Vec<Vec<Square>> = frames
        .iter()
        .map(|frame| {
            army.iter()
                .filter_map(|&square| frame.carry_round(square, board.geometry(), board.width, board.height))
                .collect()
        })
        .collect();
    let touches = |a: Square, b: Square| {
        let step = (
            i16::from(b.file) - i16::from(a.file),
            i16::from(b.rank) - i16::from(a.rank),
        );
        if !board.hexagonal() {
            return board.grid().apart(a, b) <= 1;
        }
        step == (0, 0)
            || players::HEX_STEPS
                .iter()
                .chain(&players::HEX_DIAGONALS)
                .any(|&(df, dr)| (i16::from(df), i16::from(dr)) == step)
    };
    for (index, one) in armies.iter().enumerate() {
        for other in &armies[..index] {
            if one.iter().any(|&a| other.iter().any(|&b| touches(a, b))) {
                return Err(no_room("the armies would stand next to each other"));
            }
        }
    }
    Ok((front, behind))
}

/// The front of an army that follows the outline of its board goes up in steps, and past a step the
/// diagonal of the piece behind it is open, all the way to the other side: on such places `filled`
/// gets pieces that do not ride along diagonals, exchanged with others of its own (roadmap 40).
fn cover_diagonals(board: &BoardDef, rest: &Force, filled: &mut Force) {
    let taken: Vec<Square> = rest.iter().chain(filled.iter()).map(|&(square, _)| square).collect();
    let open = |square: Square| {
        [square.file.checked_sub(1), square.file.checked_add(1)]
            .into_iter()
            .flatten()
            .map(|file| Square::new(file, square.rank + 1))
            .any(|ahead| on_board(board, ahead) && !taken.contains(&ahead))
    };
    let rides = |piece: &PieceDef| {
        piece.moves.iter().any(|rule| {
            rule.kind != MoveKind::Leap
                && rule
                    .symmetry
                    .expand(&rule.vectors)
                    .iter()
                    .any(|[file, rank]| *file != 0 && *rank != 0)
        })
    };
    for index in 0..filled.len() {
        let (square, piece) = filled[index];
        if !open(square) || !rides(piece) {
            continue;
        }
        let other = filled.iter().position(|&(at, other)| !open(at) && !rides(other));
        if let Some(other) = other {
            filled[index].1 = filled[other].1;
            filled[other].1 = piece;
        }
    }
}

/// The strongest piece of an army but for its royal one: what stands where the royal piece would on
/// the ranks filled up.
fn strongest<'a>(force: &Force<'a>) -> Option<&'a PieceDef> {
    force
        .iter()
        .map(|&(_, piece)| piece)
        .filter(|piece| !piece.royal)
        .max_by_key(|piece| (piece.value, std::cmp::Reverse(&piece.id)))
}

/// The army `home` of the game `base` made `ranks` ranks deep (roadmap 36): its front goes to the
/// last of them, and every place left between it and the back rank is filled with the piece the back
/// rank has on that file, or the strongest of the army where the royal piece or nothing is. `Err`
/// when the army already stands deeper or there is no room.
fn deep_base<'a>(
    board: &BoardDef,
    base: &VariantDef,
    sources: &Sources,
    home: Force<'a>,
    ranks: u8,
) -> Result<Force<'a>, String> {
    if fights_with_combined_arms(base, sources) {
        return Err(format!("the army of '{}' does not stand in ranks", base.id));
    }
    let front = front_rank(&home);
    if ranks <= front {
        return Err(format!(
            "the army of '{}' already stands {} ranks deep",
            base.id,
            front + 1
        ));
    }
    if base.geometry == Geometry::Kingdoms {
        // The soldiers stand on the bank of the river already.
        let half = board.height / 3;
        if ranks > half {
            return Err(format!("a half of the board has {half} ranks, not {ranks}"));
        }
    } else {
        leaves_two_ranks(ranks, board.height)?;
    }
    let Some(strong) = strongest(&home) else {
        return Err(format!("'{}' has nothing to fill the ranks with", base.id));
    };
    let at = |file: u8, rank: u8| {
        home.iter()
            .find(|(square, _)| *square == Square::new(file, rank))
            .map(|&(_, piece)| piece)
    };
    let mut force: Force = Vec::new();
    for rank in 0..ranks {
        for file in 0..board.width {
            let piece = if rank == ranks - 1 {
                at(file, front)
            } else if rank == 0 {
                at(file, 0)
            } else {
                at(file, rank)
                    .filter(|_| rank < front)
                    .or_else(|| at(file, 0).filter(|piece| !piece.royal))
                    .or(Some(strong))
            };
            force.extend(piece.map(|piece| (Square::new(file, rank), piece)));
        }
    }
    if force.len() == home.len() {
        return Err(format!("the {ranks} ranks of the army of '{}' are full", base.id));
    }
    Ok(force)
}

/// How long a game of `base` lasts, `plies` with its own army, when a side has `pieces`: larger armies
/// take longer games, as in chess. A game without an end (0) stays one.
fn longer(plies: u32, base: &VariantDef, pieces: usize, sources: &Sources) -> Result<u32, String> {
    let (own, _) = read_setup(base, sources)?;
    let more = pieces
        .saturating_sub(own.len())
        .div_ceil(usize::from(base.width).max(1));
    Ok(if plies == 0 {
        0
    } else {
        plies + 100 * u32::try_from(more).unwrap_or(0)
    })
}

/// The ordinary army of `board`, White's: back rank and pawns, with the back rank repeated in
/// between for an army of more than two `ranks`; the army it lists; or what White has in the
/// variant the board is based on. The last two are filled up for `ranks` ([`deep_cells`],
/// [`deep_base`]).
fn home_force<'a>(
    board: &BoardDef,
    base: Option<&VariantDef>,
    sources: &Sources<'a>,
    ranks: u8,
) -> Result<Force<'a>, String> {
    if let Some(base) = base {
        let (white, _) = read_setup(base, sources)?;
        return if ranks > 0 {
            deep_base(board, base, sources, white, ranks)
        } else {
            Ok(white)
        };
    }
    if board.lists_army() {
        let mut force: Force = Vec::new();
        for (square, id) in army_cells(board)? {
            force.push((square, sources.piece(id)?));
        }
        if ranks > CHESS_RANKS {
            let (front, mut behind) = deep_cells(board, ranks)?;
            let pawn = sources.piece(board.pawn())?;
            force.retain(|(_, piece)| piece.id != pawn.id);
            // The pieces of the army once more, the strongest in the middle.
            let mut pieces: Vec<&PieceDef> = force
                .iter()
                .filter_map(|&(_, piece)| if piece.royal { strongest(&force) } else { Some(piece) })
                .collect();
            pieces.sort_by_key(|piece| std::cmp::Reverse(piece.value));
            let middle = force.iter().find(|(_, piece)| piece.royal).map_or(0, |(at, _)| at.file);
            behind.sort_by_key(|square| (square.file.abs_diff(middle), square.file, square.rank));
            let mut filled: Force = behind.into_iter().zip(pieces.into_iter().cycle()).collect();
            force.extend(front.into_iter().map(|square| (square, pawn)));
            if !board.hexagonal() {
                cover_diagonals(board, &force, &mut filled);
            }
            force.extend(filled);
        }
        return Ok(force);
    }
    let pawn = sources.piece("pawn")?;
    let front = ranks.max(CHESS_RANKS) - 1;
    let mut force = Vec::with_capacity(board.back.len() * usize::from(front + 1));
    for rank in 0..front {
        for (file, id) in (board.corner..).zip(&board.back) {
            let piece = sources.piece(id)?;
            let piece = if rank > 0 && piece.royal {
                sources.piece(KING_STAND_IN)?
            } else {
                piece
            };
            force.push((Square::new(file, rank), piece));
        }
    }
    for (file, _) in (board.corner..).zip(&board.back) {
        force.push((Square::new(file, front), pawn));
    }
    Ok(force)
}

/// The setup of a variant of two players: White's pieces, then Black's, each on its square.
fn read_setup<'a>(base: &VariantDef, sources: &Sources<'a>) -> Result<(Force<'a>, Force<'a>), String> {
    let mut letters: Vec<(char, &'a PieceDef)> = Vec::new();
    for id in &base.pieces {
        let piece = sources.piece(id)?;
        letters.push((own_letter(piece, Some(base)), piece));
    }
    let (mut white, mut black): (Force, Force) = (Vec::new(), Vec::new());
    for (row, text) in (0u8..).zip(&base.setup) {
        let rank = base.height.saturating_sub(1).saturating_sub(row);
        let (mut file, mut run) = (0u32, 0u32);
        for c in text.chars() {
            if let Some(digit) = c.to_digit(10) {
                run = run * 10 + digit;
                continue;
            }
            file += run;
            run = 0;
            let letter = crate::variant::upper(c);
            let &(_, piece) = letters
                .iter()
                .find(|(own, _)| *own == letter)
                .ok_or_else(|| format!("the setup of '{}' uses '{c}', which is no piece of it", base.id))?;
            let square = Square::new(u8::try_from(file).unwrap_or(u8::MAX), rank);
            if c.is_uppercase() { &mut white } else { &mut black }.push((square, piece));
            file += 1;
        }
    }
    white.sort_by_key(|(square, _)| (square.rank, square.file));
    Ok((white, black))
}

/// The letter a piece has by itself, or in the variant `base`.
fn own_letter(piece: &PieceDef, base: Option<&VariantDef>) -> char {
    base.and_then(|base| base.symbols.get(&piece.id))
        .and_then(|text| text.chars().next())
        .unwrap_or_else(|| piece.symbol_char())
}

/// One letter for each of the pieces `ids`: its own symbol when free, else the first free letter.
/// Also the `[symbols]` table of the variant: the letters that are not the ones of the files.
type Letters = (BTreeMap<String, char>, BTreeMap<String, String>);
fn letters_of(ids: &[String], base: Option<&VariantDef>, sources: &Sources) -> Result<Letters, String> {
    let mut letters: BTreeMap<String, char> = BTreeMap::new();
    let mut symbols: BTreeMap<String, String> = BTreeMap::new();
    for id in ids {
        let piece = sources.piece(id)?;
        let own = own_letter(piece, base);
        let taken = |letter: char| letters.values().any(|other| *other == letter);
        let letter = if taken(own) {
            spare_letters()
                .find(|letter| !taken(*letter))
                .ok_or_else(|| "too many kinds of pieces".to_string())?
        } else {
            own
        };
        if letter != piece.symbol_char() {
            symbols.insert(id.clone(), letter.to_string());
        }
        letters.insert(id.clone(), letter);
    }
    Ok((letters, symbols))
}

/// The letters handed to pieces whose own is taken, in this order: those of the alphabet, then
/// accented, Greek and Cyrillic ones, then (roadmap 52: two large armies with different bonuses)
/// rarer accented and Armenian ones, all with a small letter of their own. More may only be added at
/// the end: saved games are composed again.
pub(crate) fn spare_letters() -> impl Iterator<Item = char> {
    let paired = |c: &char| c.is_uppercase() && lower(*c) != *c && upper(lower(*c)) == *c;
    ('A'..='Z')
        .chain("ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖØÙÚÛÜÝÞ".chars())
        .chain("ΓΔΘΛΞΠΦΨΩ".chars())
        .chain("БГДЖЗИЙЛПФЦЧШЩЪЫЬЭЮЯ".chars())
        .chain(('\u{100}'..='\u{17F}').filter(paired))
        .chain(('\u{531}'..='\u{556}').filter(paired))
}

/// The rank whose pieces are the front of an army: the pawns of chess, or the foremost rank of
/// the army of another game.
fn front_rank(home: &Force) -> u8 {
    home.iter().map(|(square, _)| square.rank).max().unwrap_or(0)
}

/// The front of the army `home` that [`ModeDef::front`] draws, from White's side: the rank of pawns
/// of chess, the pawns of an army that is listed; in another game the foremost rank with a piece on every other
/// file or more (the pawns of chu shogi stand behind two go-betweens). `Err` when it has none.
fn front_line<'a>(
    home: &Force<'a>,
    board: &BoardDef,
    base: Option<&VariantDef>,
    sources: &Sources,
) -> Result<Force<'a>, String> {
    let on_rank = |rank: u8| -> Force<'a> { home.iter().copied().filter(|(square, _)| square.rank == rank).collect() };
    let Some(base) = base else {
        return Ok(if board.lists_army() {
            home.iter()
                .copied()
                .filter(|(_, piece)| !piece.promotes_to.is_empty())
                .collect()
        } else {
            on_rank(front_rank(home))
        });
    };
    (1..=front_rank(home))
        .rev()
        .map(on_rank)
        .find(|line| line.len() * 2 >= usize::from(board.width))
        .filter(|_| !fights_with_combined_arms(base, sources))
        .ok_or_else(|| format!("the army of '{}' has no front rank to draw", base.id))
}

/// Why a piece of another game does not go on the board of Cờ Tư Lệnh (roadmap 37).
const FIGHTS_TOGETHER: &str = "on this board the pieces fight with combined arms, and of the other games those fight along that are not royal and neither copy, lend, convert nor infect others";
/// What a game says when pieces of other games fight beside those of Cờ Tư Lệnh, in both languages.
const GUESTS_FIGHT: [&str; 2] = [
    "Quân của cờ khác đánh như quân bộ: đứng trên đất liền và bờ, bắn được tàu ngoài biển mà không rời chỗ, quân nhẹ lên xe, máy bay, tàu như bộ binh; quân bay là máy bay (phòng không bắn rơi), quân biết bơi xuống biển được. Quân có cách đi hay kỹ năng riêng giữ nguyên luật của nó, nhưng không lên xe. Chúng tính vào nhóm quân cùng loại khi xét mất hết một nhóm, không chở ai và không thành anh hùng.",
    "Pieces of other games fight as troops: they stand on the mainland and the coast, shoot ships at sea without moving, and light ones go on board tanks, aircraft and ships like infantry; flying pieces are aircraft (anti-air guns shoot them down), swimming ones go to sea. A piece with a way of moving or a skill of its own keeps its rules, but never goes on board. They count for the group of their kind when a side loses a whole group, carry nobody and never become heroes.",
];
/// The arms of Cờ Tư Lệnh, by the tag their pieces share: a piece of another game counts for the
/// `[[losses]]` of its own.
const ARMS: [&str; 3] = ["land", "ship", "aircraft"];

/// Where an army of a `board` that lists it stands, from White's side (roadmap 39): the cells of
/// `home`, its ordinary one, and the empty ones behind its pawns; then the cells of the pawns, its front.
fn home_cells(board: &BoardDef, home: &Force) -> (Vec<Square>, Vec<Square>) {
    let front: Vec<Square> = home
        .iter()
        .filter(|(_, piece)| !piece.promotes_to.is_empty())
        .map(|&(square, _)| square)
        .collect();
    let behind = front
        .iter()
        .flat_map(|pawn| (0..pawn.rank).map(|rank| Square::new(pawn.file, rank)))
        .filter(|&square| on_board(board, square));
    let mut cells: Vec<Square> = home.iter().map(|&(square, _)| square).chain(behind).collect();
    cells.sort_by_key(|square| (square.rank, square.file));
    cells.dedup();
    (cells, front)
}

/// The army of `board` and the pieces to build another one from, for a game of `mode` (roadmap 28).
/// `percent`: the budget, in percent of what the ordinary army costs.
pub fn muster<'a>(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources<'a>,
    percent: u32,
) -> Result<Muster<'a>, CoreError> {
    let fail = |message: String| CoreError::InvalidData(format!("board '{}': {message}", board.id));
    let hexagon = board.hexagonal();
    let base = sources.base(board).map_err(&fail)?;
    let home = home_force(board, base, sources, mode.ranks).map_err(&fail)?;
    let checkmate = game_win(mode, board, base, false) == "checkmate";
    let single_moves = mode.moves_per_turn > 1 || mode.progressive > 0;
    let mut pool: Vec<&PieceDef> = Vec::new();
    for &(_, piece) in &home {
        if !piece.royal && !pool.iter().any(|other| other.id == piece.id) {
            pool.push(piece);
        }
    }
    // On the board of Cờ Tư Lệnh the pieces of other games fight as troops (roadmap 37).
    let corps = sources.fights_together(board);
    let mut others = sources.walkers(board);
    others
        .retain(|piece| piece.family.starts_with("hex") == hexagon && (corps.is_none() || sources.guests.take(piece)));
    for piece in others {
        if stands_alone(piece, mode.fog, checkmate, single_moves) && !pool.iter().any(|other| other.id == piece.id) {
            pool.push(piece);
        }
    }
    let (squares, front) = if board.lists_army() {
        home_cells(board, &home)
    } else {
        let front = front_rank(&home);
        let (first, last) = if board.shape == BoardShape::Round {
            (0, board.side())
        } else {
            (board.corner, board.width - board.corner)
        };
        let rank_of = |rank: u8| (first..last).map(move |file| Square::new(file, rank));
        ((0..=front).flat_map(rank_of).collect(), rank_of(front).collect())
    };
    let budget = budget_of(army_cost(home.iter().map(|&(_, piece)| piece)), percent);
    // What stands where on the map of the other game (roadmap 33: no tank goes to sea).
    let mut barred: Vec<(Square, Vec<String>)> = Vec::new();
    if let Some(base) = base {
        let tiles = map_tiles(base, sources).map_err(&fail)?;
        for &square in &squares {
            let at = usize::from(square.rank) * usize::from(base.width) + usize::from(square.file);
            let Some(id) = tiles.get(at).copied().flatten() else {
                continue;
            };
            let tile = sources.tile(id).map_err(&fail)?;
            let ids: Vec<String> = pool
                .iter()
                .chain(home.iter().map(|(_, piece)| piece))
                .filter(|piece| match &corps {
                    Some(own) if !own.iter().any(|other| other.id == piece.id) => {
                        !tile.lets_stand(&piece.enlisted().tags)
                    }
                    _ => !tile.lets_stand(&piece.tags),
                })
                .map(|piece| piece.id.clone())
                .collect();
            if !ids.is_empty() {
                barred.push((square, ids));
            }
        }
    }
    Ok(Muster {
        royal_anywhere: base.is_none() && !board.lists_army(),
        home,
        squares,
        front,
        pool,
        budget,
        barred,
    })
}

/// The pieces that may be put on `board` for a position set up by hand, in a game of `mode`
/// (roadmap 28): royal ones too, and every piece whose zones the board has and whose rules go with
/// the game, together with all it may turn into. On a hexagon the pieces made for it, on the board
/// of Cờ Tam Quốc those that find their way over the river (roadmap 39).
pub fn placeable<'a>(mode: &ModeDef, board: &BoardDef, sources: &Sources<'a>) -> Result<Vec<&'a PieceDef>, CoreError> {
    let fail = |message: String| CoreError::InvalidData(format!("board '{}': {message}", board.id));
    // A position of Cờ Tư Lệnh is set up with its own pieces, the heroes too (roadmap 33), and with
    // those of other games that fight along (roadmap 37).
    if let Some(mut own) = sources.fights_together(board) {
        let base = sources.base(board).map_err(&fail)?;
        for piece in sources.pieces {
            if fights_as_a_guest(piece, mode, base, sources).map_err(&fail)? {
                own.push(piece);
            }
        }
        return Ok(own);
    }
    let base = sources.base(board).map_err(&fail)?;
    let checkmate = game_win(mode, board, base, false) == "checkmate";
    let single_moves = mode.moves_per_turn > 1 || mode.progressive > 0;
    let has_zone =
        |zone: &String| zone.is_empty() || base.is_some_and(|base| base.zones.iter().any(|own| own.id == *zone));
    // A tile that hides pieces is nothing without the fog.
    let hides = |piece: &PieceDef| {
        sources
            .tiles
            .iter()
            .any(|tile| tile.conceals && tile.id == piece.leaves_tile)
    };
    let seams = sources.has_seams(board);
    let own_ground = |piece: &PieceDef| {
        let hexagonal = piece.family.starts_with("hex");
        match board.shape {
            BoardShape::Hexagon => hexagonal,
            _ if seams => !hexagonal && crosses_seams(piece),
            BoardShape::Rectangle => true,
            BoardShape::Round => !hexagonal && goes_round(piece, sources.old_rounds),
            _ => !hexagonal,
        }
    };
    let fits = |piece: &PieceDef| {
        own_ground(piece)
            && !((piece.needs_fog() || hides(piece)) && !mode.fog)
            && !(single_moves && piece.moves_twice())
            && !(checkmate && piece.capture_royal_only().is_some())
            && piece.combined_arms().is_none()
            && has_zone(&piece.promotes_in)
            && piece
                .moves
                .iter()
                .all(|rule| has_zone(&rule.from_zone) && has_zone(&rule.to_zone))
    };
    let mut out = Vec::new();
    for piece in sources.pieces {
        let mut family = vec![piece.id.clone()];
        name_dependents(&mut family, base, sources).map_err(&fail)?;
        let all = family
            .iter()
            .map(|id| sources.piece(id))
            .collect::<Result<Vec<_>, String>>()
            .map_err(&fail)?;
        if all.into_iter().all(fits) {
            out.push(piece);
        }
    }
    Ok(out)
}

/// Whether `piece` may be put on the board of Cờ Tư Lệnh by hand in a game of `mode`: it fights
/// along, and so does everything it may turn into or leave behind (roadmap 40).
fn fights_as_a_guest(
    piece: &PieceDef,
    mode: &ModeDef,
    base: Option<&VariantDef>,
    sources: &Sources,
) -> Result<bool, String> {
    let mut family = vec![piece.id.clone()];
    name_dependents(&mut family, base, sources)?;
    for id in &family {
        let piece = sources.piece(id)?;
        let alone = PieceDef {
            promotes_to: Vec::new(),
            becomes: String::new(),
            promotes_on_capture: String::new(),
            leaves: String::new(),
            ..piece.clone()
        };
        if !sources.guests.take(piece) || !stands_alone(&alone, mode.fog, false, false) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// How a game of `mode` on `board` is won. Boards for more than two are always won by taking the
/// royal pieces, and so was a hexagon for two before roadmap 35 (`old_hexagons`); the board of
/// another game as that game is, unless a rule hides something.
fn game_win<'a>(mode: &'a ModeDef, board: &BoardDef, base: Option<&'a VariantDef>, old_hexagons: bool) -> &'a str {
    let for_two = board.player_count() == 2 && !(board.hexagonal() && old_hexagons);
    if board.shape != BoardShape::Rectangle && !for_two {
        return "capture_royal";
    }
    match base {
        Some(base) if mode.win == "checkmate" => &base.win,
        _ => &mode.win,
    }
}

/// Mixed into the seed for the stream that draws the pieces of the other sides, when every side
/// has its own.
const UNEVEN_STREAM: u64 = 0x554E_4556_454E_2121;
/// How often a side draws for an army worth what White's is, and the difference it settles for
/// (half a pawn).
const UNEVEN_TRIES: usize = 200;
const UNEVEN_GAP: u32 = 50;

/// Mixed into the seed for the stream that draws the front rank (roadmap 34).
const FRONT_STREAM: u64 = 0x4652_4F4E_5452_414E;
/// The cheapest piece drawn for the front rank, and the most kinds there.
const FRONT_LEAST: u32 = 60;
const FRONT_KINDS: usize = 6;

/// Whose army a front rank is drawn for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrontOf {
    Chess,
    Hexagon,
    /// Of the game a board is based on, whose own soldiers may stay whatever they are, and where
    /// nothing drawn promotes: the far rank is not where its pieces do.
    OtherGame,
}

/// Draws the front rank of an army (roadmap 34): weak pieces instead of the pawns of `line`, about
/// half as many kinds as there are places, so that each comes twice or more, on places drawn too.
/// They come from the families the custom pieces of the game do, pawns among them.
fn draw_front<'a>(
    line: &mut [&'a PieceDef],
    mode: &ModeDef,
    pieces: &[&'a PieceDef],
    checkmate: bool,
    bans: &[String],
    rng: &mut Rng,
    whose: FrontOf,
) {
    let mut families: Vec<&str> = if whose == FrontOf::Hexagon {
        vec![HEX_FAMILIES[0], HEX_FAMILIES[4]]
    } else {
        CUSTOM_FAMILIES.to_vec()
    };
    let own = mode
        .families
        .iter()
        .chain(mode.mix.iter().flat_map(|army| &army.families));
    for family in own {
        let family = if whose == FrontOf::Hexagon {
            on_hexagons(family)
        } else {
            family.as_str()
        };
        if !families.contains(&family) {
            families.push(family);
        }
    }
    let single_moves = mode.moves_per_turn > 1 || mode.progressive > 0;
    let weak = |piece: &&PieceDef| {
        let own = line.iter().any(|own| own.id == piece.id);
        if whose == FrontOf::OtherGame && (own || !piece.promotes_to.is_empty()) {
            return own && !bans.contains(&piece.id);
        }
        (families.contains(&piece.family.as_str()) || own)
            && !bans.contains(&piece.id)
            && (FRONT_LEAST..=FRONT_COST).contains(&piece_cost(piece))
            && stands_in_front(piece, mode.fog, checkmate, single_moves)
    };
    let mut pool: Vec<&PieceDef> = pieces.iter().copied().filter(weak).collect();
    let mut kinds: Vec<&PieceDef> = Vec::new();
    while kinds.len() < (line.len() / 2).clamp(1, FRONT_KINDS) && !pool.is_empty() {
        kinds.push(pool.swap_remove(rng.index(pool.len())));
    }
    if kinds.is_empty() {
        return;
    }
    let mut places: Vec<usize> = (0..line.len()).collect();
    for number in 0..line.len() {
        let place = places.swap_remove(rng.index(places.len()));
        line[place] = kinds[number % kinds.len()];
    }
}

/// Swaps the pieces of `line`, the royal one aside, for those the armies of `mode` draw. An army
/// that is not drawn keeps them. `corps`: the pieces fight beside those of Cờ Tư Lệnh, these may.
#[allow(clippy::too_many_arguments)]
fn draw_line<'a>(
    line: &mut [&'a PieceDef],
    mode: &ModeDef,
    pieces: &[&'a PieceDef],
    checkmate: bool,
    bans: &[String],
    rng: &mut Rng,
    hexagons: bool,
    corps: Option<Guests>,
) {
    let single_moves = mode.moves_per_turn > 1 || mode.progressive > 0;
    if !mode.mix.is_empty() {
        let shares: Vec<Option<Vec<&str>>> = mode
            .mix
            .iter()
            .map(|army| army.custom.then(|| families_drawn(&army.families, hexagons)))
            .collect();
        deal_armies(line, &shares, pieces, rng, |families| Room {
            families,
            checkmate,
            fog: mode.fog,
            single_moves,
            bans,
            corps,
        });
    } else if mode.custom_pieces {
        let families = families_drawn(&mode.families, hexagons);
        let room = Room {
            families: &families,
            checkmate,
            fog: mode.fog,
            single_moves,
            bans,
            corps,
        };
        let mut swaps: Vec<(String, &PieceDef)> = Vec::new();
        for classic in line.iter().copied() {
            if classic.royal || swaps.iter().any(|(id, _)| *id == classic.id) {
                continue;
            }
            let pool: Vec<&PieceDef> = pieces
                .iter()
                .copied()
                .filter(|piece| fits(piece, classic.value, &room))
                .filter(|piece| !swaps.iter().any(|(_, chosen)| chosen.id == piece.id))
                .collect();
            if !pool.is_empty() {
                swaps.push((classic.id.clone(), pool[rng.index(pool.len())]));
            }
        }
        for slot in line.iter_mut() {
            if let Some((_, custom)) = swaps.iter().find(|(id, _)| *id == slot.id) {
                *slot = custom;
            }
        }
    }
    if corps.is_some() {
        // The pieces of Cờ Tư Lệnh that are banned give way to others of their own game.
        return;
    }
    // A banned piece the draw left where it was: the closest one in cost takes its place.
    for slot in line {
        if bans.contains(&slot.id) {
            let stand_in = pieces
                .iter()
                .copied()
                .filter(|piece| {
                    !bans.contains(&piece.id)
                        && piece_cost(piece) <= piece_cost(slot)
                        && stands_alone(piece, mode.fog, checkmate, single_moves)
                })
                .max_by_key(|piece| (piece_cost(piece), std::cmp::Reverse(&piece.id)));
            if let Some(piece) = stand_in {
                *slot = piece;
            }
        }
    }
}

/// The armies of a game nobody brought any to, from White's side: one when they are all alike,
/// else one per player.
#[allow(clippy::too_many_arguments)]
fn draw_forces<'a>(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources<'a>,
    home: &Force<'a>,
    bans: &[String],
    seed: u64,
    rng: &mut Rng,
    care: &Care,
    old_hexagons: bool,
) -> Result<Vec<Force<'a>>, String> {
    let base = sources.base(board)?;
    let walkers = sources.walkers(board);
    let checkmate = game_win(mode, board, base, old_hexagons) == "checkmate";
    let draws_front = mode.front && !care.careful;
    let kept_out: Vec<String> = bans.iter().chain(&care.barred).chain(&care.slayers).cloned().collect();
    let bans: &[String] = &bans.iter().chain(&care.slayers).cloned().collect::<Vec<_>>();
    if board.lists_army() {
        if !mode.custom_pieces && mode.mix.is_empty() && !draws_front {
            return Ok(vec![home.clone()]);
        }
        let hexagonal = board.hexagonal();
        // Custom pieces in an army that is listed (roadmap 33): every kind but the royal one and the pawns
        // (the pieces that promote) is swapped, the same swap for everybody unless every side
        // draws its own (roadmap 35).
        let (line, pawns): (Force, Force) = home
            .iter()
            .copied()
            .partition(|(_, piece)| piece.promotes_to.is_empty());
        // What fills the cells behind the pawns is drawn by itself (roadmap 36).
        let own: Vec<Square> = army_cells(board)?
            .into_iter()
            .filter(|(_, id)| *id != board.pawn())
            .map(|(square, _)| square)
            .collect();
        let (line, more): (Force, Force) = line.into_iter().partition(|(square, _)| own.contains(square));
        let army = |rng: &mut Rng, shuffle: u64| -> Force<'a> {
            let mut force: Force = Vec::with_capacity(home.len());
            for part in [&line, &more] {
                let mut pieces: Vec<&PieceDef> = part.iter().map(|&(_, piece)| piece).collect();
                draw_line(&mut pieces, mode, &walkers, checkmate, bans, rng, hexagonal, None);
                force.extend(part.iter().map(|&(square, _)| square).zip(pieces));
            }
            let mut front: Vec<&PieceDef> = pawns.iter().map(|&(_, piece)| piece).collect();
            if draws_front {
                let mut own = Rng::new(shuffle ^ FRONT_STREAM);
                let whose = if hexagonal { FrontOf::Hexagon } else { FrontOf::Chess };
                draw_front(&mut front, mode, &walkers, checkmate, &kept_out, &mut own, whose);
            }
            force.extend(pawns.iter().map(|&(square, _)| square).zip(front));
            force.sort_by_key(|(square, _)| (square.rank, square.file));
            force
        };
        return Ok(armies_for(mode, board, seed, rng, &army));
    }
    if sources.fights_together(board).is_some() {
        return draw_corps(mode, board, sources, home, bans, &care.barred, seed, rng);
    }
    // The pieces that may be swapped, in order: everything behind the front.
    let front = front_rank(home);
    let (rear, ahead): (Force, Force) = home.iter().copied().partition(|(square, _)| square.rank < front);
    // The ranks an army repeats its back rank on (roadmap 34) are drawn once, and shuffled each by
    // itself; what fills the ranks of another game (roadmap 36) is drawn once, all of it.
    let own: Force = match base {
        Some(base) if mode.ranks > 0 => {
            let (own, _) = read_setup(base, sources)?;
            let front = front_rank(&own);
            own.into_iter().filter(|(square, _)| square.rank < front).collect()
        }
        _ => Vec::new(),
    };
    let (rear, more): (Force, Force) = rear.into_iter().partition(|(square, _)| {
        if base.is_some() {
            mode.ranks == 0 || own.iter().any(|(at, _)| at == square)
        } else {
            mode.ranks == 0 || square.rank == 0
        }
    });
    let width = if base.is_some() { more.len() } else { rear.len() };
    let line_in_front = if draws_front {
        front_line(home, board, base, sources)?
    } else {
        Vec::new()
    };
    let whose = if base.is_some() {
        FrontOf::OtherGame
    } else {
        FrontOf::Chess
    };
    let army = |rng: &mut Rng, shuffle: u64| -> Force<'a> {
        let mut line: Vec<&PieceDef> = rear.iter().map(|&(_, piece)| piece).collect();
        draw_line(&mut line, mode, &walkers, checkmate, bans, rng, false, None);
        // Shuffled from a stream of its own, so that the rest of the game is drawn as without it.
        let mut order = Rng::new(shuffle);
        if mode.shuffle {
            shuffle_back(&mut line, &mut order);
        }
        if !more.is_empty() {
            let mut next: Vec<&PieceDef> = more[..width].iter().map(|&(_, piece)| piece).collect();
            draw_line(&mut next, mode, &walkers, checkmate, bans, rng, false, None);
            for _ in 0..more.len() / width {
                if mode.shuffle {
                    shuffle_back(&mut next, &mut order);
                }
                line.extend(&next);
            }
        }
        let places = rear.iter().chain(&more).map(|&(square, _)| square);
        let mut force: Force = places.zip(line).chain(ahead.iter().copied()).collect();
        if draws_front {
            let mut front: Vec<&PieceDef> = line_in_front.iter().map(|&(_, piece)| piece).collect();
            let mut own = Rng::new(shuffle ^ FRONT_STREAM);
            draw_front(&mut front, mode, &walkers, checkmate, &kept_out, &mut own, whose);
            for (&(square, _), piece) in line_in_front.iter().zip(front) {
                if let Some(slot) = force.iter_mut().find(|(at, _)| *at == square) {
                    slot.1 = piece;
                }
            }
        }
        force
    };
    Ok(armies_for(mode, board, seed, rng, &army))
}

/// The armies `army` draws for the players of a game: one when they are all alike, else one each,
/// worth about as much. `army` takes the stream it draws from and the seed of its shuffle.
fn armies_for<'a>(
    mode: &ModeDef,
    board: &BoardDef,
    seed: u64,
    rng: &mut Rng,
    army: &dyn Fn(&mut Rng, u64) -> Force<'a>,
) -> Vec<Force<'a>> {
    let white = army(rng, seed ^ SHUFFLE_STREAM);
    if !mode.uneven {
        return vec![white];
    }
    // Every other side draws until its army is worth about what White's is.
    let worth = |force: &Force| army_cost(force.iter().map(|&(_, piece)| piece));
    let target = worth(&white);
    let mut own = Rng::new(seed ^ UNEVEN_STREAM);
    let mut forces = vec![white];
    for _ in 1..board.player_count() {
        let mut best: Option<(u32, Force)> = None;
        for _ in 0..UNEVEN_TRIES {
            let shuffle = own.next_u64();
            let force = army(&mut own, shuffle);
            let gap = worth(&force).abs_diff(target);
            if !forces.contains(&force) && best.as_ref().is_none_or(|(least, _)| gap < *least) {
                best = Some((gap, force));
            }
            if best.as_ref().is_some_and(|(least, _)| *least <= UNEVEN_GAP) {
                break;
            }
        }
        // With so few pieces to draw from that there is no other army, this one is like White's.
        let force = best.map_or_else(|| forces[0].clone(), |(_, force)| force);
        forces.push(force);
    }
    forces
}

/// The armies of a game on the board of Cờ Tư Lệnh (roadmaps 33 and 37): the pieces the board names
/// give their places to those the armies of `mode` draw, everything else stays, and a banned piece
/// gives its place to the one of its own game closest to it in cost. No piece of `barred` is drawn.
#[allow(clippy::too_many_arguments)]
fn draw_corps<'a>(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources<'a>,
    home: &Force<'a>,
    bans: &[String],
    barred: &[String],
    seed: u64,
    rng: &mut Rng,
) -> Result<Vec<Force<'a>>, String> {
    let draws = mode.custom_pieces || !mode.mix.is_empty();
    let places: Vec<usize> = (0..home.len())
        .filter(|&place| draws && board.stand_ins.contains(&home[place].1.id))
        .collect();
    if draws && places.is_empty() {
        return Err("no piece of this board gives its place to another: see stand_ins".to_string());
    }
    // An army none of whose pieces can fight here would leave the game as it is, without a word.
    let single_moves = mode.moves_per_turn > 1 || mode.progressive > 0;
    let own = mode.custom_pieces.then_some(&mode.families);
    let mixed = mode.mix.iter().filter(|army| army.custom).map(|army| &army.families);
    for families in own.filter(|_| mode.mix.is_empty()).into_iter().chain(mixed) {
        let families = families_or_default(families);
        let room = Room {
            families: &families,
            checkmate: false,
            fog: mode.fog,
            single_moves,
            bans: &[],
            corps: Some(sources.guests),
        };
        let fights = |piece: &PieceDef| places.iter().any(|&place| fits(piece, home[place].1.value, &room));
        if !sources.pieces.iter().any(fights) {
            return Err(format!(
                "no piece of the families {families:?} goes here: {FIGHTS_TOGETHER}"
            ));
        }
    }
    // The pieces of the board as the bans leave them.
    let mut kept = home.clone();
    for slot in &mut kept {
        if bans.contains(&slot.1.id) {
            slot.1 = home
                .iter()
                .map(|&(_, piece)| piece)
                .filter(|other| !other.royal && !bans.contains(&other.id))
                .filter(|other| piece_cost(other) <= piece_cost(slot.1))
                .max_by_key(|other| (piece_cost(other), std::cmp::Reverse(&other.id)))
                .ok_or_else(|| format!("nothing of Cờ Tư Lệnh is left to stand in for '{}'", slot.1.id))?;
        }
    }
    let kept_out: Vec<String> = bans.iter().chain(barred).cloned().collect();
    let walkers = sources.walkers(board);
    let army = |rng: &mut Rng, _: u64| -> Force<'a> {
        let mut line: Vec<&PieceDef> = places.iter().map(|&place| home[place].1).collect();
        let guests = Some(sources.guests);
        draw_line(&mut line, mode, &walkers, false, &kept_out, rng, false, guests);
        let mut force = kept.clone();
        for (&place, piece) in places.iter().zip(line) {
            // Nothing was drawn for a piece that is still there.
            if piece.id != home[place].1.id {
                force[place].1 = piece;
            }
        }
        force
    };
    Ok(armies_for(mode, board, seed, rng, &army))
}

/// Two squares of the middle joined by a portal, anywhere, and the same for the other side: one
/// pair when it is its own image, else two. The squares come out of `free`, which holds one of
/// each square and its image; `spare` of them are left when that is possible.
fn join_anywhere(
    free: &mut Vec<Square>,
    rng: &mut Rng,
    mirror: &dyn Fn(Square) -> Square,
    spare: usize,
) -> Option<Vec<(Square, Square)>> {
    let a = take(free, rng)?;
    let far = |square: Square| a.file.abs_diff(square.file).max(a.rank.abs_diff(square.rank)) >= 2;
    // The other end: another square or its image, or the image of the first.
    let mut ends: Vec<Square> = Vec::new();
    if free.len() > spare {
        ends = free
            .iter()
            .flat_map(|&square| [square, mirror(square)])
            .filter(|&square| far(square))
            .collect();
    }
    if far(mirror(a)) || ends.is_empty() {
        ends.push(mirror(a));
    }
    let b = ends[rng.index(ends.len())];
    free.retain(|&square| square != b && mirror(square) != b);
    let mut pairs = vec![(a, b)];
    if b != mirror(a) {
        pairs.push((mirror(a), mirror(b)));
    }
    Some(pairs)
}

pub(crate) fn named_pairs(pairs: impl IntoIterator<Item = (Square, Square)>) -> impl Iterator<Item = [String; 2]> {
    pairs.into_iter().map(|(a, b)| [a.to_string(), b.to_string()])
}

/// `first`, then `second`, those there are.
fn joined(first: &str, separator: &str, second: &str) -> String {
    if second.is_empty() {
        first.to_string()
    } else if first.is_empty() {
        second.to_string()
    } else {
        format!("{first}{separator}{second}")
    }
}

/// What `mode` adds to the game of a board, with what the players chose: armies of their own, a
/// position, bans.
fn prepared_texts(mode: &ModeDef, choices: &Choices, sources: &Sources) -> Result<Added, String> {
    let mut texts = mode.added.clone();
    let own = if choices.position.is_some() {
        Some((
            "Thế cờ tự xếp",
            "Custom position",
            "Ván bắt đầu từ thế cờ do người chơi xếp.",
            "The game starts from a position the players set up.",
        ))
    } else if choices.armies.is_empty() {
        None
    } else {
        Some((
            "Đội hình tự chọn",
            "Chosen armies",
            "Mỗi bên mang đội hình của mình vào ván; đội hình ban đầu của các bên là công khai.",
            "Every side brings its own army; the armies the game starts with are known to all.",
        ))
    };
    if let Some((name, name_en, description, description_en)) = own {
        // The rules only: the armies of the mode are not in the game.
        let rules = &mode.rules;
        texts = Added {
            name: joined(name, " + ", &rules.name),
            name_en: joined(name_en, " + ", &rules.name_en),
            description: joined(description, " ", &rules.description),
            description_en: joined(description_en, " ", &rules.description_en),
        };
    }
    if !choices.bans.is_empty() {
        let mut names = Vec::new();
        let mut names_en = Vec::new();
        for id in &choices.bans {
            let piece = sources.piece(id)?;
            names.push(piece.name.as_str());
            names_en.push(name_or(&piece.name_en, &piece.name));
        }
        texts.description = joined(
            &texts.description,
            if texts.description.is_empty() { "" } else { " " },
            &format!("Quân bị cấm: {}.", names.join(", ")),
        );
        texts.description_en = joined(
            &texts.description_en,
            if texts.description_en.is_empty() { "" } else { " " },
            &format!("Banned pieces: {}.", names_en.join(", ")),
        );
    }
    texts.description = joined(&texts.description, " ", &mode.more.told);
    texts.description_en = joined(&texts.description_en, " ", &mode.more.told_en);
    Ok(texts)
}

/// What a game of `mode` won by `win` for `players` adds to its description: whether the sides
/// share the pieces that are drawn, and how the game is won when there is no checkmate.
fn closing_words(mode: &ModeDef, choices: &Choices, win: &str, players: u8) -> (String, String) {
    let shared = if mode.draws_pieces() && !mode.uneven && choices.position.is_none() && choices.armies.is_empty() {
        (
            "Mọi bên dùng chung bộ quân bốc được.",
            "Every side plays the same drawn pieces.",
        )
    } else {
        ("", "")
    };
    let ending = if win != "capture_royal" {
        ("", "")
    } else if mode.benedict {
        (
            "Không có chiếu: làm Vua đối thủ đổi phe để thắng.",
            "There is no check: turn the enemy king to win.",
        )
    } else if players > 2 {
        (
            "Không có chiếu: Vua bị bắt là bị loại, người còn lại cuối cùng thắng.",
            "There is no check: a player whose king is captured is out, and the last one left wins.",
        )
    } else if mode.checks_to_win > 0 {
        (
            "Không bắt buộc đỡ chiếu: bắt Vua đối thủ cũng là thắng.",
            "Nobody has to answer a check: capturing the enemy king wins too.",
        )
    } else if mode.atomic > 0 {
        (
            "Không có chiếu: Vua nổ tung hay bị bắt là thua.",
            "There is no check: a king blown up or captured loses.",
        )
    } else {
        (
            "Không có chiếu: bắt Vua đối thủ để thắng.",
            "There is no check: capture the enemy king to win.",
        )
    };
    (joined(shared.0, " ", ending.0), joined(shared.1, " ", ending.1))
}

/// The texts of a game of `mode` on a board of chess: those of the mode, or, when the players
/// brought something, `added` alone.
fn game_texts(mode: &ModeDef, choices: &Choices, added: Added) -> Added {
    if choices.position.is_some() || !choices.armies.is_empty() {
        return added;
    }
    // The bans are told after what the mode says.
    let bans = |added: &str, own: &str| added.strip_prefix(own).unwrap_or_default().trim_start().to_string();
    let (told, told_en) = (
        bans(&added.description, &mode.added.description),
        bans(&added.description_en, &mode.added.description_en),
    );
    Added {
        name: mode.name.clone(),
        name_en: mode.name_en.clone(),
        description: joined(&mode.description, " ", &told),
        description_en: joined(&mode.description_en, " ", &told_en),
    }
}

impl ModeDef {
    /// The name of a game of this mode on `board`, in Vietnamese and in English (empty when it has
    /// none), as far as it does not depend on what the players chose. `base`: the variant of a
    /// board that has a game of its own ([`BoardDef::base`]).
    pub fn title_on(&self, board: &BoardDef, base: Option<&Variant>) -> (String, String) {
        match base {
            Some(base) => (
                joined(&base.name, " · ", &self.added.name),
                joined(name_or(&base.name_en, &base.name), " · ", &self.added.name_en),
            ),
            None => title(&self.name, &self.name_en, board),
        }
    }
}

/// The name of a game called `name` on a board of chess, in both languages.
fn title(name: &str, name_en: &str, board: &BoardDef) -> (String, String) {
    let name_en = if name_en.is_empty() {
        String::new()
    } else {
        let board_name = if board.name_en.is_empty() {
            &board.name
        } else {
            &board.name_en
        };
        format!("{name_en} · {board_name}")
    };
    (format!("{name} · {}", board.name), name_en)
}

/// Ranks of each half of the board of Cờ Tam Quốc, counted from its back rank, where a mode lays its
/// tiles: the soldiers' and the river bank, in front of the palace. Since roadmap 34 they only say
/// how many tiles there are: these go anywhere but the back ranks.
const KINGDOM_FRONT: std::ops::Range<u8> = 3..5;

/// A point under water, with the id of its tile.
type Water = (Square, &'static str);

/// The river of the board of Cờ Tam Quốc (roadmap 39): one rank of water across the half of every
/// kingdom, in front of the palace: the free one behind the soldiers, or the bank when nobody stands
/// there. It flows away from the middle file or towards it, alike on every half; that file is a
/// ford, and so are one file left and one right of it, the images of each other. When the armies
/// leave no rank free (five ranks of them) the bank is under water where the soldiers stand, as in
/// Red Cliffs, and the points between them stay free for the rest of the map. `free` says which
/// squares nothing stands or lies on, `bears` which ones may be under water. The answer: the points
/// of the half of the first kingdom that are taken, fords included, and the water.
fn kingdoms_river(
    board: &BoardDef,
    free: &dyn Fn(Square) -> bool,
    bears: &dyn Fn(Square) -> bool,
    rng: &mut Rng,
) -> Result<(Vec<Square>, Vec<Water>), String> {
    let half = board.height / 3;
    let everywhere = |holds: &dyn Fn(Square) -> bool, file: u8, rank: u8| {
        (0..3).all(|kingdom| holds(Square::new(file, kingdom * half + rank)))
    };
    let middle = board.width / 2;
    let image = |file: u8| board.width - 1 - file;
    let dry: Vec<u8> = KINGDOM_FRONT
        .filter(|&rank| (0..board.width).all(|file| everywhere(free, file, rank)))
        .collect();
    let (rank, taken, wet): (u8, Vec<u8>, Vec<u8>) = if dry.is_empty() {
        let bank = KINGDOM_FRONT.end - 1;
        let pairs = (0..middle).filter(|&file| [file, image(file)].iter().all(|&file| everywhere(bears, file, bank)));
        let (open, manned): (Vec<u8>, Vec<u8>) =
            pairs.partition(|&file| [file, image(file)].iter().all(|&file| everywhere(free, file, bank)));
        let pairs = if manned.is_empty() { open } else { manned };
        let wet: Vec<u8> = pairs.iter().flat_map(|&file| [file, image(file)]).collect();
        (bank, wet.clone(), wet)
    } else {
        let rank = dry[rng.index(dry.len())];
        let ford = u8::try_from(rng.index(usize::from(middle.saturating_sub(1)).max(1))).unwrap_or(0);
        let across: Vec<u8> = (0..board.width).collect();
        let wet = across
            .iter()
            .copied()
            .filter(|file| ![middle, ford, image(ford)].contains(file))
            .collect();
        (rank, across, wet)
    };
    if wet.is_empty() {
        return Err("no room left on the board for a river".to_string());
    }
    let [east, west] = RIVER_TILES;
    let (left, right) = if rng.index(2) == 0 { (west, east) } else { (east, west) };
    let water = (0..3)
        .flat_map(|kingdom| wet.iter().map(move |&file| Square::new(file, kingdom * half + rank)))
        .map(|square| (square, if square.file < middle { left } else { right }))
        .collect();
    let taken = taken.into_iter().map(|file| Square::new(file, rank)).collect();
    Ok((taken, water))
}

/// A game of `mode` on the board of Cờ Tam Quốc (roadmap 33): its rules as they are, with the rules
/// of the mode laid over them, and its tiles anywhere on the three halves, one of each object on
/// each (before roadmap 34 alike in the three, each seen from its owner). `forces`: the armies from
/// the side of the first player, one when they are alike; since roadmap 35 they may be drawn or
/// brought like on any other board.
#[allow(clippy::too_many_arguments)]
fn compose_kingdoms(
    mode: &ModeDef,
    board: &BoardDef,
    base: &VariantDef,
    sources: &Sources,
    rng: &mut Rng,
    choices: &Choices,
    forces: &[Force],
    care: &Care,
) -> Result<VariantDef, String> {
    let half = board.height / 3;
    let width = usize::from(board.width);
    // The pieces: those of the armies, what they turn into, and what a treasure turns them into.
    let mut ids: Vec<String> = Vec::new();
    name_all(
        &mut ids,
        base.pieces
            .iter()
            .map(String::as_str)
            .filter(|id| forces.iter().flatten().any(|(_, piece)| piece.id == *id)),
    );
    name_all(&mut ids, forces.iter().flatten().map(|&(_, piece)| piece.id.as_str()));
    let by_hand = choices.position.as_ref();
    let own_tiles = by_hand
        .iter()
        .flat_map(|position| &position.tiles)
        .map(|tile| &tile.tile);
    for id in mode.objects.iter().chain(&mode.terrain).chain(own_tiles.clone()) {
        name_all(&mut ids, [sources.tile(id)?.transforms_to.as_str()]);
    }
    name_dependents(&mut ids, Some(base), sources)?;
    let (letters, symbols) = letters_of(&ids, Some(base), sources)?;
    let mut rosters: Vec<Vec<String>> = Vec::with_capacity(forces.len());
    for force in forces {
        let mut cells: Vec<Option<char>> = vec![None; width * usize::from(board.height)];
        for &(square, piece) in force {
            // Pieces set out by hand stand in the halves of the others too.
            let far = if by_hand.is_some() { board.height } else { half };
            if square.file >= board.width || square.rank >= far {
                return Err(format!("army: {square} is not on the half of the first kingdom"));
            }
            let cell = &mut cells[usize::from(square.rank) * width + usize::from(square.file)];
            if cell.is_some() {
                return Err(format!("army: two pieces start on {square}"));
            }
            *cell = letters.get(&piece.id).copied();
        }
        rosters.push(cells.chunks(width).rev().map(row_text).collect());
    }
    let mut known = base.tiles.clone();
    name_left(&mut known, &ids, sources)?;
    let own = VariantDef {
        pieces: ids.clone(),
        symbols,
        tiles: known,
        setup: rosters.remove(0),
        rosters,
        ..base.clone()
    };
    let mut bare = VariantDef {
        // Nothing is known yet of the pieces the lists of the game name.
        perpetual: None,
        // Not with anything hidden.
        repetition: None,
        ..own.clone()
    };
    lay_rules(&mut bare, mode, &ids);
    let start = Variant::build(&bare, sources.pieces, sources.tiles).map_err(|error| error.to_string())?;
    let ground = start.initial_board();
    // A square of the first half, free in all three.
    let mut room: Vec<Square> = (0..board.width)
        .flat_map(|file| KINGDOM_FRONT.map(move |rank| Square::new(file, rank)))
        .filter(|square| {
            (0..3).all(|kingdom| {
                let square = Square::new(square.file, square.rank + kingdom * half);
                ground.get(square).is_none() && ground.tile(square) == 0
            })
        })
        .collect();
    let placed: Vec<Square> = by_hand
        .iter()
        .flat_map(|position| position.tiles.iter().map(|tile| tile.square))
        .collect();
    let (mut river, mut wet) = (Vec::new(), Vec::new());
    if mode.river {
        let plain = |square: Square| ground.tile(square) == 0 && !placed.contains(&square);
        let free = |square: Square| ground.get(square).is_none() && plain(square);
        let bears =
            |square: Square| plain(square) && ground.get(square).is_none_or(|piece| !start.kind(piece.kind).royal);
        // The fords stay dry.
        (wet, river) = kingdoms_river(board, &free, &bears, rng)?;
        room.retain(|square| !wet.contains(square));
    }
    let number = room.len() * usize::from(mode.terrain_percent) / 100;
    let number = if mode.terrain.is_empty() { 0 } else { number.max(1) };
    let mut laid = Laid::default();
    if choices.legacy_maps {
        if room.len() < mode.objects.len() + number {
            return Err(format!(
                "no room for {} tiles in each kingdom: {} squares are free",
                mode.objects.len() + number,
                room.len()
            ));
        }
        let mut first: Vec<(Square, &str)> = Vec::new();
        for id in &mode.objects {
            first.push((room.remove(rng.index(room.len())), id));
        }
        for _ in 0..number {
            let square = room.remove(rng.index(room.len()));
            first.push((square, &mode.terrain[rng.index(mode.terrain.len())]));
        }
        for (square, id) in first {
            laid.tiles
                .extend((0..3).map(|kingdom| (Square::new(square.file, square.rank + kingdom * half), id)));
        }
    } else {
        let part = |kingdom: u8| -> Vec<Square> {
            ground
                .squares()
                .filter(|square| square.rank / half == kingdom)
                .collect()
        };
        let royals: Vec<Square> = ground
            .pieces()
            .filter(|(_, piece)| start.kind(piece.kind).royal)
            .map(|(square, _)| square)
            .collect();
        // The back ranks stay clear.
        let (mut under, empty): (Vec<Square>, Vec<Square>) = ground
            .squares()
            .filter(|&square| ground.tile(square) == 0 && (by_hand.is_some() || square.rank % half > 0))
            .filter(|square| !placed.contains(square))
            .filter(|square| !wet.contains(&Square::new(square.file, square.rank % half)))
            .partition(|&square| ground.get(square).is_some());
        if by_hand.is_some() || (mode.portals > 0 && care.opens_portals()) {
            under.clear();
        }
        let floor = Floor {
            empty,
            under,
            near_royal: board.grid().around(&royals),
            homes: (0..3).map(part).collect(),
            grid: board.grid(),
        };
        let tiles = |ids: &[String]| {
            ids.iter()
                .map(|id| sources.tile(id))
                .collect::<Result<Vec<_>, String>>()
        };
        let more = tiles(&mode.more.objects)?;
        let mut load = mode.load(tiles(&mode.objects)?, more, tiles(&mode.terrain)?, 0, 3);
        load.count = number * 3;
        laid = lay::lay(&floor, &load, rng)?;
    }
    laid.tiles.extend(river);
    let mut map = GameMap {
        tiles: ground
            .squares()
            .map(|square| {
                Some(ground.tile(square))
                    .filter(|&tile| tile != 0)
                    .map(|tile| start.tile_kind(tile).symbol)
            })
            .collect(),
        used: base.tiles.clone(),
        portals: Vec::new(),
        portal_cycle: mode.goes_round(&laid),
    };
    lay_by_hand(by_hand, board, sources, &|_| false, &mut map.tiles)?;
    name_all(&mut map.used, own_tiles.map(String::as_str));
    map.add(&laid, board, sources)?;
    name_left(&mut map.used, &ids, sources)?;
    name_targets(&mut map.used, |id| sources.tile(id).map_err(CoreError::InvalidData))
        .map_err(|error| error.to_string())?;
    let mut hides = mode.fog || mode.ambush > 0;
    for id in &map.used {
        hides |= sources.tile(id)?.conceals;
    }
    let added = prepared_texts(mode, choices, sources)?;
    let mut def = VariantDef {
        id: format!("{}-{}", mode.id.replace(COMBINE, "_"), board.id),
        name: joined(&base.name, " · ", &added.name),
        name_en: joined(name_or(&base.name_en, &base.name), " · ", &added.name_en),
        description: joined(&base.description, " ", &added.description),
        description_en: joined(
            name_or(&base.description_en, &base.description),
            " ",
            &added.description_en,
        ),
        win: game_win(mode, board, Some(base), false).to_string(),
        map: if map.used.is_empty() {
            Vec::new()
        } else {
            map.tiles
                .chunks(width)
                .rev()
                .map(|row| row.iter().map(|cell| cell.unwrap_or('.')).collect())
                .collect()
        },
        tiles: map.used,
        portals: map.portals,
        portal_cycle: map.portal_cycle,
        // A draw by repetition would tell of moves out of sight; perpetual checks and chases are
        // judged by what each player sees.
        repetition: if hides { None } else { base.repetition },
        ..own
    };
    if let Some(perpetual) = &mut def.perpetual {
        perpetual.free.retain(|id| ids.contains(id));
        perpetual.prized.retain(|id| ids.contains(id));
    }
    if mode.ranks > 0 {
        let pieces = home_force(board, Some(base), sources, mode.ranks)?.len();
        def.max_plies = longer(def.max_plies, base, pieces, sources)?;
    }
    lay_rules(&mut def, mode, &ids);
    Ok(def)
}

/// The rules of `mode` on top of what `def` has: nothing is switched off.
fn lay_rules(def: &mut VariantDef, mode: &ModeDef, ids: &[String]) {
    def.fog |= mode.fog;
    if mode.ambush > 0 {
        def.ambush = Some(AmbushRules {
            max_hidden: mode.ambush,
        });
    }
    def.atomic = def.atomic.max(mode.atomic);
    def.forced_capture |= mode.forced_capture;
    def.stalemate_loses |= mode.stalemate_loses;
    def.extinction |= mode.extinction;
    def.moves_per_turn = def.moves_per_turn.max(mode.moves_per_turn);
    def.rifle |= mode.rifle;
    def.andernach |= mode.andernach;
    def.circe |= mode.circe;
    def.progressive = def.progressive.max(mode.progressive);
    if mode.checks_to_win > 0 {
        def.checks_to_win = mode.checks_to_win;
    }
    if mode.drops && def.drops.is_none() {
        def.drops = Some(drop_rules(ids));
    }
    def.benedict |= mode.benedict;
    def.facedown |= mode.facedown;
    if mode.duck {
        def.duck = true;
        // Nobody is mated under the duck: who has no move left has shut themselves in and wins.
        def.stalemate_wins = true;
        def.stalemate_loses = false;
        if !def.tiles.iter().any(|tile| tile == DUCK_TILE) {
            def.tiles.push(DUCK_TILE.to_string());
        }
    }
}

/// The variant `base` made ready for a game of `mode` won by `win` with the pieces `ids`: what it
/// says of pieces that are not in the game any more goes, and so do its rules that do not go with
/// those of the mode: the ones that need a checkmate when the game is won by taking the royal
/// piece, the ones that look at every piece when something `hides` pieces. `changed`: the pieces do
/// not stand as the variant has them.
fn fitted_base(
    base: &VariantDef,
    mode: &ModeDef,
    win: &str,
    ids: &[String],
    sources: &Sources,
    changed: bool,
    hides: bool,
) -> VariantDef {
    let mut def = base.clone();
    if hides {
        def.repetition = None;
        def.perpetual = None;
        def.trade = None;
        // The points of the pieces kept are told once the game is over (roadmap 33).
        if def
            .points
            .as_ref()
            .is_some_and(|points| points.counts != PointsCount::Kept)
        {
            def.points = None;
        }
    }
    // Passing would get round these, and generals that face each other are parted by a move or a
    // pass.
    if mode.forced_capture || mode.stalemate_loses || mode.moves_per_turn > 1 || mode.progressive > 0 || mode.duck {
        def.pass = false;
        def.bikjang = false;
    }
    let plays = |id: &String| ids.contains(id);
    // The ways to set out the pieces are for the pieces the game has; both sides know what the
    // other chose, under fog as well (roadmap 33). Pieces dealt face down are set out by chance.
    if changed || mode.circe || mode.facedown {
        def.lineups.clear();
    }
    if let Some(perpetual) = &mut def.perpetual {
        perpetual.free.retain(plays);
        perpetual.prized.retain(plays);
    }
    if let Some(drops) = &mut def.drops {
        for list in [&mut drops.one_per_file, &mut drops.no_mate, &mut drops.not_first_rank] {
            list.retain(plays);
        }
    }
    if let Some(counting) = &mut def.counting {
        counting.pieces.retain(|id, _| plays(id));
    }
    if let Some(promotions) = &mut def.promotions {
        promotions.pieces.retain(|id, _| plays(id));
    }
    if def.promotions.as_ref().is_some_and(|table| table.pieces.is_empty()) {
        def.promotions = None;
    }
    if let Some(trade) = &mut def.trade {
        trade.small.retain(plays);
    }
    if def.trade.as_ref().is_some_and(|trade| !plays(&trade.piece)) {
        def.trade = None;
    }
    if let Some(points) = &mut def.points {
        points.pieces.retain(|id, _| plays(id));
        for id in ids {
            if !points.pieces.contains_key(id) {
                let worth = sources.piece(id).map_or(0, |piece| piece_cost(piece).div_ceil(100));
                points.pieces.insert(id.clone(), worth);
            }
        }
    }
    // Neither do they with something hidden: a player would learn of it.
    if win != "checkmate" || hides {
        def.counting = None;
        def.bikjang = false;
        def.perpetual = None;
        if let Some(drops) = &mut def.drops {
            drops.no_mate.clear();
        }
        if def.max_plies == 0 {
            def.max_plies = 400;
        }
    }
    def
}

/// Writes the variant of a game of `mode` on `board`, with what the players chose beforehand
/// (roadmap 28). Without choices it is [`compose`]; the same mode, board, seed and choices always
/// give the same game. What is drawn is drawn again until the game starts fairly
/// ([`starts_fairly`]).
pub fn compose_with(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources,
    seed: u64,
    choices: &Choices,
) -> Result<VariantDef, CoreError> {
    draw_game(mode, board, sources, seed, choices).map(|(def, _)| def)
}

/// The variant [`compose_with`] writes, checked like every variant.
pub fn compose_game(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources,
    seed: u64,
    choices: &Choices,
) -> Result<Variant, CoreError> {
    let variant = match draw_game(mode, board, sources, seed, choices)? {
        (_, Some(variant)) => variant,
        (def, None) => Variant::build(&def, sources.pieces, sources.tiles)?,
    };
    Ok(if choices.legacy_rules {
        variant.with_old_rules()
    } else {
        variant
    })
}

/// What a game of `mode` is written as, with the variant built from it when its start was checked.
fn draw_game(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources,
    seed: u64,
    choices: &Choices,
) -> Result<(VariantDef, Option<Variant>), CoreError> {
    mode.validate()?;
    board.validate()?;
    let older;
    let mode = if choices.legacy_ambush && mode.ambush > 0 && mode.win == "checkmate" {
        older = ModeDef {
            win: "capture_royal".to_string(),
            ..mode.clone()
        };
        &older
    } else {
        mode
    };
    let own;
    let mode = if choices.map.is_empty() {
        mode
    } else {
        if choices.legacy_maps {
            return Err(CoreError::InvalidData(
                "a game from before roadmap 34 has the map its rules say, whole".to_string(),
            ));
        }
        own = choices
            .map
            .laid_by(mode, sources.tiles)
            .map_err(CoreError::InvalidData)?;
        &own
    };
    let mut care = Care::default();
    // Drawn pieces see far on the open board of Cờ Tư Lệnh (roadmap 37).
    let unfair = mode.may_start_unfairly(new_ground(mode, board, sources))
        || (mode.draws_pieces() && (sources.fights_together(board).is_some() || !choices.legacy_starts));
    if choices.legacy_maps || !unfair || choices.position.is_some() {
        return Ok((write_game(mode, board, sources, seed, choices, &care)?, None));
    }
    let front = drawn_front(mode, board, sources)
        .map_err(|message| CoreError::InvalidData(format!("mode '{}' on board '{}': {message}", mode.id, board.id)))?;
    let mut seeds = Rng::new(seed ^ RETRY_STREAM);
    let mut own = seed;
    for tried in 0..START_TRIES {
        let def = write_game(mode, board, sources, own, choices, &care)?;
        let Ok(variant) = Variant::build(&def, sources.pieces, sources.tiles) else {
            own = seeds.next_u64();
            continue;
        };
        match starts_fairly(&variant, mode, choices, &front) {
            Start::Fair => return Ok((def, Some(variant))),
            // The same game with other pieces in their places.
            Start::Strikes(kinds) => care.barred.extend(kinds),
            // The same armies on another map.
            Start::PortalStrikes => care.maps += 1,
            // Long lines cross everywhere on a hexagon for five or six: after a few other armies the
            // pieces that reach a king go.
            Start::TakesRoyal(kinds) if tried >= OTHER_ARMIES && !choices.legacy_starts => care.slayers.extend(kinds),
            Start::TakesRoyal(_) | Start::Unfair => own = seeds.next_u64(),
        }
    }
    care.careful = true;
    Ok((write_game(mode, board, sources, own, choices, &care)?, None))
}

/// The squares of the front rank a game of `mode` draws, from White's side; none when it draws none.
fn drawn_front(mode: &ModeDef, board: &BoardDef, sources: &Sources) -> Result<Vec<Square>, String> {
    if !mode.front {
        return Ok(Vec::new());
    }
    mode.supports(board)?;
    let base = sources.base(board)?;
    let home = home_force(board, base, sources, mode.ranks)?;
    let line = front_line(&home, board, base, sources)?;
    Ok(line.into_iter().map(|(square, _)| square).collect())
}

/// Whether pieces are drawn where they were not before roadmap 35: every army is checked there, not
/// only those of some rules. On the three kingdoms, whose halves are five ranks deep, on a hexagon
/// but for the custom army alone, and on the shapes of roadmap 40.
fn new_ground(mode: &ModeDef, board: &BoardDef, sources: &Sources) -> bool {
    match board.shape {
        BoardShape::Hexagon => !mode.families.is_empty() || !mode.mix.is_empty(),
        BoardShape::Octagon | BoardShape::Diamond | BoardShape::Ring | BoardShape::Round => true,
        BoardShape::Rectangle | BoardShape::Cross => sources.has_seams(board),
    }
}

/// What a game drawn again keeps clear of.
#[derive(Debug, Clone, Default)]
struct Care {
    /// Pieces that would strike from the front rank, or on the board of Cờ Tư Lệnh from anywhere,
    /// before the other side has moved.
    barred: Vec<String>,
    /// Pieces that would take a king with the first move: nobody has them anywhere.
    slayers: Vec<String>,
    /// How many maps let a side take something through a portal at once.
    maps: u64,
    /// The last resort: the pawns stay in the front rank and no portal starts under a piece, which
    /// leaves nothing of the map to be unfair.
    careful: bool,
}

impl Care {
    /// Where many pieces see many squares nearly every portal under an army strikes: after a few
    /// maps the portals of the game start on empty squares, where nothing is taken.
    fn opens_portals(&self) -> bool {
        self.careful || self.maps >= 3
    }

    /// The stream the map is drawn from: another one for every map thrown away.
    fn map_stream(&self, seed: u64) -> u64 {
        seed ^ MAP_STREAM.wrapping_add(self.maps)
    }
}

/// What [`starts_fairly`] finds.
enum Start {
    Fair,
    /// Something can be taken through a portal.
    PortalStrikes,
    /// Only these kinds are wrong: in the front rank, or drawn for the board of Cờ Tư Lệnh.
    Strikes(Vec<String>),
    /// These kinds take a royal piece with the first move.
    TakesRoyal(Vec<String>),
    Unfair,
}

/// Mixed into the seed for the stream of the seeds a game is drawn from again, and how often.
const RETRY_STREAM: u64 = 0x5245_5452_5921_2121;
const START_TRIES: usize = 16;
/// How many times whole armies are drawn again before the kinds that take a king are kept out.
const OTHER_ARMIES: usize = 4;
/// Mixed into the seed for the stream the map is drawn from (roadmap 34).
const MAP_STREAM: u64 = 0x4D41_5053_5452_4541;

impl ModeDef {
    /// Whether what this mode draws may give a side something at once ([`starts_fairly`]): a map,
    /// or pieces that do not stand where the classic ones do; with `new_ground`, any that are drawn.
    fn may_start_unfairly(&self, new_ground: bool) -> bool {
        !self.terrain.is_empty()
            || !self.objects.is_empty()
            || self.portals > 0
            || self.front
            || (self.draws_pieces() && (self.ranks > 0 || self.uneven || self.shuffle || new_ground))
    }
}

/// Whether nobody has the game in hand before the first move (roadmap 34): no side can take a
/// piece through a portal, a royal piece, or anything with its front rank, and every side has
/// moves enough. Under benedict no first move wins. `front`: the squares of the front rank that is
/// drawn, from White's side.
fn starts_fairly(variant: &Variant, mode: &ModeDef, choices: &Choices, front: &[Square]) -> Start {
    let board = variant.initial_board();
    // Pieces the players chose are checked, with a message, where they are chosen.
    let drawn = choices.armies.is_empty();
    let least = usize::from(variant.width) * 3 / 4;
    let mut strikers: Vec<String> = Vec::new();
    let mut slayers: Vec<String> = Vec::new();
    // Nothing can be taken at once in Cờ Tư Lệnh, nor with drawn pieces in it (roadmap 37).
    let corps = drawn && variant.has_combined_arms();
    let mut portal_strikes = false;
    // The front is a rank, or the squares of the pawns in an army that is listed.
    let by_square = variant.geometry() == Geometry::Hex || front.windows(2).any(|pair| pair[0].rank != pair[1].rank);
    for &color in variant.players() {
        let moves = movegen::candidates_for(variant, &board, None, None, color);
        if moves.len() < least || (mode.benedict && wins_at_once(variant, color)) {
            return Start::Unfair;
        }
        // A whole rank goes whichever way round the others have theirs.
        let stands_in_front = |square: Square| {
            let (file, rank) = variant.own(color, square);
            front
                .iter()
                .any(|at| i16::from(at.rank) == rank && (!by_square || i16::from(at.file) == file))
        };
        for candidate in moves.iter().filter(|candidate| candidate.takes(&board)) {
            let royal = board
                .get(candidate.taken_on())
                .is_some_and(|victim| variant.kind(victim.kind).royal);
            if drawn && !corps && royal && !variant.win.has_no_royal() && candidate.landing == candidate.to {
                let id = variant.kind(candidate.piece.kind).source_id();
                if !slayers.iter().any(|other| other == id) {
                    slayers.push(id.to_string());
                }
                continue;
            }
            if candidate.landing != candidate.to {
                portal_strikes = true;
                continue;
            }
            let id = variant.kind(candidate.piece.kind).source_id();
            if (corps || stands_in_front(candidate.from)) && !strikers.iter().any(|other| other == id) {
                strikers.push(id.to_string());
            }
        }
    }
    if !slayers.is_empty() {
        Start::TakesRoyal(slayers)
    } else if portal_strikes {
        Start::PortalStrikes
    } else if strikers.is_empty() {
        Start::Fair
    } else {
        Start::Strikes(strikers)
    }
}

/// Whether one move of `color` wins from the starting position.
fn wins_at_once(variant: &Variant, color: Color) -> bool {
    let Ok(start) = GameState::from_setup(variant, Setup::new(variant.initial_board(), color)) else {
        return false;
    };
    start.legal_moves(variant).iter().any(|mv| {
        let mut next = start.clone();
        next.apply(variant, mv).is_ok() && next.outcome.is_some()
    })
}

/// Whether `square`, inside the grid of `board`, is a hole of it: the cut corners of a cross or an
/// octagon, what a diamond leaves of its grid, the middle of a ring, the cells of a hexagon's grid
/// outside it, the gaps between the armies on a round board.
fn is_cut(board: &BoardDef, square: Square) -> bool {
    // How far the square is from the closest edge, file and rank.
    let (x, y) = (
        square.file.min(board.width - 1 - square.file),
        square.rank.min(board.height - 1 - square.rank),
    );
    match board.shape {
        BoardShape::Cross => x < board.corner && y < board.corner,
        BoardShape::Hexagon => !players::on_hexagon(square, board.width),
        BoardShape::Rectangle => false,
        BoardShape::Round => {
            let own = players::slice(board.width, usize::from(board.player_count()));
            square.file % own == own - 1 && square.rank < board.moat
        }
        BoardShape::Octagon => x + y < board.corner,
        BoardShape::Diamond => x + y < board.width / 2 - 1,
        BoardShape::Ring => {
            // The first file and rank of the hole.
            let (left, low) = ((board.width - board.hole) / 2, (board.height - board.hole) / 2);
            let inside = x >= left && y >= low && (board.hole < 4 || (x, y) != (left, low));
            x + y < board.corner || inside
        }
    }
}

/// Whether `square` is one of `board`.
fn on_board(board: &BoardDef, square: Square) -> bool {
    square.file < board.width && square.rank < board.height && !is_cut(board, square)
}

/// The pieces of `position` on a board whose set-up is turned to every player (roadmap 39), as each
/// of them has them from its own side, White's first.
fn set_out<'a>(
    position: &PositionDef,
    board: &BoardDef,
    seams: bool,
    sources: &Sources<'a>,
) -> Result<Vec<Force<'a>>, String> {
    let colors = &COLORS[..usize::from(board.player_count())];
    let geometry = if seams { Geometry::Kingdoms } else { board.geometry() };
    let frames = players::frames(colors, geometry, board.width, board.height)?;
    let mut forces: Vec<Force> = vec![Vec::new(); colors.len()];
    for (index, stone) in position.pieces.iter().enumerate() {
        let PlacedPiece { square, color, piece } = stone;
        if position.pieces[..index].iter().any(|other| other.square == *square) {
            return Err(format!("two pieces start on {square}"));
        }
        let player = colors
            .iter()
            .position(|own| own == color)
            .ok_or_else(|| format!("{color} does not play on this board"))?;
        let own = Some(*square)
            .filter(|&square| on_board(board, square))
            .and_then(|square| frames[player].round_home(square, geometry, board.width, board.height))
            .ok_or_else(|| format!("{square} is not on the board"))?;
        forces[player].push((own, sources.piece(piece)?));
    }
    Ok(forces)
}

/// Lays the tiles of a position set up by hand on `tiles`, by `rank * width + file`, `None` for a
/// plain square. `hole`: what is no square of the board.
fn lay_by_hand(
    position: Option<&PositionDef>,
    board: &BoardDef,
    sources: &Sources,
    hole: &dyn Fn(Square) -> bool,
    tiles: &mut [Option<char>],
) -> Result<(), String> {
    for tile in position.iter().flat_map(|position| &position.tiles) {
        let square = tile.square;
        if square.file >= board.width || square.rank >= board.height || hole(square) {
            return Err(format!("{square} is not on the board"));
        }
        let cell = &mut tiles[usize::from(square.rank) * usize::from(board.width) + usize::from(square.file)];
        if cell.is_some() {
            return Err(format!("two tiles lie on {square}"));
        }
        *cell = Some(sources.tile(&tile.tile)?.symbol_char());
    }
    Ok(())
}

/// One draw of a game for [`compose_with`], with the bonuses of its armies when the mode has any.
fn write_game(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources,
    seed: u64,
    choices: &Choices,
    care: &Care,
) -> Result<VariantDef, CoreError> {
    let mut def = write_plain_game(mode, board, sources, seed, choices, care)?;
    if mode.synergy {
        crate::synergy::add_synergy(&mut def, sources)?;
    }
    Ok(def)
}

/// One draw of a game: the armies, the map and the rules.
fn write_plain_game(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources,
    seed: u64,
    choices: &Choices,
    care: &Care,
) -> Result<VariantDef, CoreError> {
    let fail =
        |message: String| CoreError::InvalidData(format!("mode '{}' on board '{}': {message}", mode.id, board.id));
    let base = sources.base(board).map_err(&fail)?;
    mode.supports(board).map_err(&fail)?;
    let mut rng = Rng::new(seed);
    let shared = board.shape != BoardShape::Rectangle;
    let win = game_win(mode, board, base, choices.legacy_rules);
    let seams = base.is_some_and(|base| base.geometry == Geometry::Kingdoms);
    let players = usize::from(board.player_count());
    let home = home_force(board, base, sources, mode.ranks).map_err(&fail)?;
    if !choices.armies.is_empty() && choices.armies.len() != players {
        let brought = choices.armies.len();
        return Err(fail(format!("{brought} armies for {players} players")));
    }
    if !mode.takes_armies() && (choices.position.is_some() || !choices.armies.is_empty()) {
        return Err(fail(
            "the pieces are chosen by hand, so none can be drawn or shuffled: leave 'shuffle', 'uneven' and 'front' out"
                .to_string(),
        ));
    }
    if choices.position.is_some() && !choices.armies.is_empty() {
        return Err(fail("a position is set up instead of the armies".to_string()));
    }

    // The armies, White's first; only one when they are all alike.
    let mut forces: Vec<Force> = if let Some(position) = &choices.position {
        if shared || seams {
            set_out(position, board, seams, sources).map_err(&fail)?
        } else {
            vec![home.clone()]
        }
    } else if choices.armies.is_empty() {
        draw_forces(
            mode,
            board,
            sources,
            &home,
            &choices.bans,
            seed,
            &mut rng,
            care,
            choices.legacy_rules,
        )
        .map_err(&fail)?
    } else {
        let mut brought = Vec::with_capacity(players);
        for army in &choices.armies {
            let mut force: Force = Vec::with_capacity(army.len());
            for ArmySlot { square, piece } in army {
                force.push((*square, sources.piece(piece).map_err(&fail)?));
            }
            force.sort_by_key(|(square, _)| (square.rank, square.file));
            brought.push(force);
        }
        brought
    };
    if forces.windows(2).all(|pair| pair[0] == pair[1]) {
        forces.truncate(1);
    }
    let deeper = base.is_some() && mode.ranks > 0;
    let changed = choices.position.is_some() || forces.len() > 1 || forces[0] != home || deeper;
    // The pieces of Cờ Tư Lệnh fight together (roadmap 30), and those of other games with them as
    // troops, when they can (roadmap 37).
    let corps = base.is_some_and(|base| fights_with_combined_arms(base, sources));
    let mut guests: Vec<PieceDef> = Vec::new();
    if let Some(base) = base.filter(|_| corps) {
        let placed = forces.iter().flatten().map(|&(_, piece)| piece.id.as_str());
        let set_out = choices
            .position
            .iter()
            .flat_map(|position| &position.pieces)
            .map(|stone| stone.piece.as_str());
        let mut family: Vec<String> = Vec::new();
        for id in placed.chain(set_out) {
            if base.pieces.iter().any(|own| own == id) || family.iter().any(|known| known == id) {
                continue;
            }
            let piece = sources.piece(id).map_err(&fail)?;
            if !fights_as_a_guest(piece, mode, Some(base), sources).map_err(&fail)? {
                return Err(fail(format!("'{id}' does not go here: {FIGHTS_TOGETHER}")));
            }
            family.push(id.to_string());
        }
        // With those they may turn into and those they leave behind (roadmap 40).
        name_dependents(&mut family, Some(base), sources).map_err(&fail)?;
        for id in family {
            guests.push(sources.piece(&id).map_err(&fail)?.enlisted());
        }
    }
    if let Some(base) = base
        && !changed
        && !mode.adds_rules()
    {
        // The other game as it is, under its own name.
        return Ok(base.clone());
    }
    if let Some(base) = base.filter(|_| seams) {
        let map = &mut Rng::new(care.map_stream(seed));
        let rng = if choices.legacy_maps { &mut rng } else { map };
        return compose_kingdoms(mode, board, base, sources, rng, choices, &forces, care).map_err(&fail);
    }

    // The board as it starts, for two players. Black's army faces White's across the middle, as in
    // chess, unless the other game turns it half round (shogi).
    let (width, height) = (usize::from(board.width), usize::from(board.height));
    let index = |square: Square| usize::from(square.rank) * width + usize::from(square.file);
    let on_board = |square: Square| square.file < board.width && square.rank < board.height;
    let across = |square: Square| Square::new(square.file, board.height - 1 - square.rank);
    let turned = |square: Square| Square::new(board.width - 1 - square.file, board.height - 1 - square.rank);
    let half_turn = match base {
        None => false,
        Some(base) => {
            let (white, black) = read_setup(base, sources).map_err(&fail)?;
            let faces = |image: &dyn Fn(Square) -> Square| {
                let same = |&(square, piece): &(Square, &PieceDef)| {
                    black
                        .iter()
                        .any(|&(at, other)| at == image(square) && other.id == piece.id)
                };
                white.len() == black.len() && white.iter().all(same)
            };
            if !faces(&across) && !faces(&turned) {
                return Err(fail(format!("the two sides of '{}' do not start alike", base.id)));
            }
            !faces(&across)
        }
    };
    let mirror = |square: Square| if half_turn { turned(square) } else { across(square) };
    let mut grid: Vec<Option<(Color, &PieceDef)>> = vec![None; width * height];
    if !shared {
        let mut placed: Vec<(Square, Color, &PieceDef)> = Vec::new();
        if let Some(position) = &choices.position {
            for stone in &position.pieces {
                placed.push((stone.square, stone.color, sources.piece(&stone.piece).map_err(&fail)?));
            }
        } else {
            let black = forces.last().unwrap_or(&home);
            if let Some((square, _)) = forces[0]
                .iter()
                .chain(black)
                .find(|(square, _)| !on_board(*square) || square.rank >= board.height / 2)
            {
                return Err(fail(format!("{square} is not on White's half of the board")));
            }
            placed.extend(forces[0].iter().map(|&(square, piece)| (square, Color::White, piece)));
            placed.extend(
                black
                    .iter()
                    .map(|&(square, piece)| (mirror(square), Color::Black, piece)),
            );
        }
        for (square, color, piece) in placed {
            if !on_board(square) {
                return Err(fail(format!("{square} is not on the board")));
            }
            if grid[index(square)].is_some() {
                return Err(fail(format!("two pieces start on {square}")));
            }
            grid[index(square)] = Some((color, piece));
        }
    }

    // Every piece the game may see: those on the board and what they turn into, then what the
    // tiles turn pieces into.
    let mut ids: Vec<String> = Vec::new();
    if shared {
        name_all(&mut ids, forces.iter().flatten().map(|&(_, piece)| piece.id.as_str()));
    } else {
        name_all(&mut ids, grid.iter().flatten().map(|&(_, piece)| piece.id.as_str()));
    }
    name_dependents(&mut ids, base, sources).map_err(&fail)?;
    // Pieces of Cờ Tư Lệnh meet no treasure (roadmap 30).
    let treasures = |id: &&String| corps && sources.tile(id).is_ok_and(|tile| !tile.transforms_to.is_empty());
    for id in mode.objects.iter().chain(&mode.terrain).filter(|id| !treasures(id)) {
        name_all(&mut ids, [sources.tile(id).map_err(&fail)?.transforms_to.as_str()]);
    }
    if let Some(position) = &choices.position {
        for tile in &position.tiles {
            let kind = sources.tile(&tile.tile).map_err(&fail)?;
            name_all(&mut ids, [kind.transforms_to.as_str()]);
        }
    }
    name_dependents(&mut ids, base, sources).map_err(&fail)?;

    let (letters, symbols) = letters_of(&ids, base, sources).map_err(&fail)?;
    let letter = |id: &str| letters.get(id).copied().unwrap_or('?');

    if shared {
        let lettered = |force: &Force| -> Vec<(char, Square)> {
            force
                .iter()
                .map(|&(square, piece)| (letter(&piece.id), square))
                .collect()
        };
        let map = &mut Rng::new(care.map_stream(seed));
        return compose_shared(
            mode,
            board,
            sources,
            &fail,
            if choices.legacy_maps { &mut rng } else { map },
            SharedArmy {
                letters: forces.iter().map(lettered).collect(),
                forces: &forces,
                ids,
                symbols,
                legacy_portals: choices.legacy_portals,
                legacy_maps: choices.legacy_maps,
                open_portals: care.opens_portals(),
                position: choices.position.as_ref(),
                win,
            },
            {
                let (closing, closing_en) = closing_words(mode, choices, win, board.player_count());
                let texts = game_texts(mode, choices, prepared_texts(mode, choices, sources).map_err(&fail)?);
                Added {
                    description: joined(&texts.description, " ", &closing),
                    description_en: joined(&texts.description_en, " ", &closing_en),
                    ..texts
                }
            },
        );
    }

    // The set-up, top rank first.
    let setup: Vec<String> = (0..height)
        .rev()
        .map(|rank| {
            let cells: Vec<Option<char>> = grid[rank * width..(rank + 1) * width]
                .iter()
                .map(|cell| {
                    cell.map(|(color, piece)| match color {
                        Color::White => letter(&piece.id),
                        _ => crate::variant::lower(letter(&piece.id)),
                    })
                })
                .collect();
            row_text(&cells)
        })
        .collect();

    // The middle of the board: what lies between the armies, or everything around the pieces of a
    // position. White's half of it.
    let low = match (&choices.position, base) {
        (Some(_), _) => 0,
        (None, Some(_)) => front_rank(&home),
        (None, None) => mode.army_ranks(),
    };
    let laid: Vec<Square> = choices
        .position
        .iter()
        .flat_map(|position| position.tiles.iter().map(|tile| tile.square))
        .collect();
    let mut free: Vec<Square> = (low..board.height / 2)
        .flat_map(|rank| (0..board.width).map(move |file| Square::new(file, rank)))
        .filter(|&square| {
            [square, mirror(square)]
                .iter()
                .all(|&square| grid[index(square)].is_none() && !laid.contains(&square))
        })
        .collect();
    // On the map of another game (roadmap 30) what the mode lays goes on one ground only, the one
    // most of the free squares have (the mainland of Cờ Tư Lệnh), and lies over it there.
    let ground = match base {
        Some(base) => map_tiles(base, sources).map_err(&fail)?,
        None => vec![None; width * height],
    };
    let land: Option<&str> = most_common(free.iter().map(|&square| ground[index(square)])).flatten();
    free.retain(|&square| ground[index(square)] == land && ground[index(mirror(square))] == land);
    let mut map = GameMap {
        tiles: vec![None; width * height],
        used: Vec::new(),
        portals: Vec::new(),
        portal_cycle: None,
    };
    for (cell, id) in map.tiles.iter_mut().zip(&ground) {
        if let Some(id) = id {
            *cell = Some(sources.tile(id).map_err(&fail)?.symbol_char());
            name_all(&mut map.used, [*id]);
        }
    }
    let below: Vec<String> = map.used.clone();
    let by_hand = choices.position.as_ref();
    lay_by_hand(by_hand, board, sources, &|_| false, &mut map.tiles).map_err(&fail)?;
    let of_objects = |ids: &[String]| -> Result<Vec<&TileDef>, CoreError> {
        ids.iter()
            .filter(|id| !treasures(id))
            .map(|id| sources.tile(id))
            .collect::<Result<_, _>>()
            .map_err(&fail)
    };
    let objects = of_objects(&mode.objects)?;
    let terrain: Vec<&TileDef> = mode
        .terrain
        .iter()
        .map(|id| sources.tile(id))
        .collect::<Result<_, _>>()
        .map_err(&fail)?;
    if choices.legacy_maps {
        let site = MirroredSite {
            mode,
            half_turn,
            board,
            position: choices.position.as_ref(),
            river: if mode.river {
                RIVER_TILES
                    .iter()
                    .map(|id| sources.tile(id))
                    .collect::<Result<_, _>>()
                    .map_err(&fail)?
            } else {
                Vec::new()
            },
            objects,
            terrain,
            legacy_portals: choices.legacy_portals,
        };
        mirrored_map(&site, free, &mut map, &mut rng).map_err(&fail)?;
    } else {
        let mut rng = Rng::new(care.map_stream(seed));
        let standing: Vec<Standing> = (0..board.height)
            .flat_map(|rank| (0..board.width).map(move |file| Square::new(file, rank)))
            .filter_map(|square| {
                grid[index(square)].map(|(_, piece)| Standing {
                    square,
                    royal: piece.royal,
                })
            })
            .collect();
        let by_hand = choices.position.is_some();
        // Nothing lies under a piece on the map of another game, whose squares say who may stand
        // there, nor under one set out by hand.
        let under = !care.opens_portals() && !by_hand && base.is_none_or(|base| base.map.is_empty());
        let usable = |square: Square| ground[index(square)] == land && !laid.contains(&square);
        let mut floor = Floor::facing(board.width, board.height, &standing, &usable, under, !by_hand);
        let mut middle = 2 * free.len();
        if mode.river {
            let dry: Vec<u8> = (0..board.height)
                .filter(|&rank| {
                    (0..board.width).all(|file| floor.empty.contains(&Square::new(file, rank)))
                        && (by_hand || (low..board.height - low).contains(&rank))
                })
                .collect();
            let ranks = lay::river_ranks(&dry, &mut rng)
                .ok_or_else(|| fail("no room left on the board for a river".to_string()))?;
            let flow = RIVER_TILES[rng.index(RIVER_TILES.len())];
            let fords = lay::fords(board.width, &mut rng);
            let symbol = sources.tile(flow).map_err(&fail)?.symbol_char();
            for &rank in &ranks {
                for file in (0..board.width).filter(|file| !fords.contains(file)) {
                    map.tiles[index(Square::new(file, rank))] = Some(symbol);
                }
            }
            name_all(&mut map.used, [flow]);
            // The fords stay dry.
            floor.empty.retain(|square| !ranks.contains(&square.rank));
            middle = middle.saturating_sub(ranks.len() * width);
        }
        if let Some(position) = &choices.position {
            name_all(&mut map.used, position.tiles.iter().map(|tile| tile.tile.as_str()));
        }
        let load = mode.load(objects, of_objects(&mode.more.objects)?, terrain, middle, 2);
        let drawn = lay::lay(&floor, &load, &mut rng).map_err(&fail)?;
        map.add(&drawn, board, sources).map_err(&fail)?;
        map.portal_cycle = mode.goes_round(&drawn);
    }
    let GameMap {
        tiles,
        used: mut used_tiles,
        portals,
        portal_cycle,
    } = map;
    name_left(&mut used_tiles, &ids, sources).map_err(&fail)?;
    name_targets(&mut used_tiles, |id| sources.tile(id).map_err(&fail))?;
    // Everything the mode lays lies over the ground it was laid on.
    let over: BTreeMap<String, String> = match land {
        Some(land) => used_tiles
            .iter()
            .filter(|id| !below.contains(id))
            .map(|id| (id.clone(), land.to_string()))
            .collect(),
        None => BTreeMap::new(),
    };
    let map: Vec<String> = if used_tiles.is_empty() {
        Vec::new()
    } else {
        (0..height)
            .rev()
            .map(|rank| {
                (0..width)
                    .map(|file| tiles[rank * width + file].unwrap_or('.'))
                    .collect()
            })
            .collect()
    };

    // Fog, ambush and forests keep things from the players.
    let mut hides = mode.fog || mode.ambush > 0;
    for id in &used_tiles {
        hides |= sources.tile(id).map_err(&fail)?.conceals;
    }
    let mut added = prepared_texts(mode, choices, sources).map_err(&fail)?;
    if !guests.is_empty() {
        added.description = joined(&added.description, " ", GUESTS_FIGHT[0]);
        added.description_en = joined(&added.description_en, " ", GUESTS_FIGHT[1]);
    }
    // The other game says itself how it is won, unless a rule of the mode changes that.
    let told = if base.is_some_and(|base| base.win == win) {
        ""
    } else {
        win
    };
    let (closing, closing_en) = closing_words(mode, choices, told, board.player_count());
    let mut def = match base {
        Some(base) => VariantDef {
            name: joined(&base.name, " · ", &added.name),
            name_en: joined(name_or(&base.name_en, &base.name), " · ", &added.name_en),
            description: joined(
                &joined(&joined(&base.description, " ", &added.description), " ", &closing),
                " ",
                if corps && mode.objects.iter().any(|id| treasures(&id)) {
                    "Quân Cờ Tư Lệnh không gặp kho báu: không có ô kho báu."
                } else {
                    ""
                },
            ),
            description_en: joined(
                &joined(
                    &joined(
                        name_or(&base.description_en, &base.description),
                        " ",
                        &added.description_en,
                    ),
                    " ",
                    &closing_en,
                ),
                " ",
                if corps && mode.objects.iter().any(|id| treasures(&id)) {
                    "The pieces of Commander Chess meet no treasure: there are none."
                } else {
                    ""
                },
            ),
            ..fitted_base(base, mode, win, &ids, sources, changed, hides)
        },
        None => {
            let texts = game_texts(mode, choices, added);
            let (name, name_en) = title(&texts.name, &texts.name_en, board);
            VariantDef {
                name,
                name_en,
                description: joined(&texts.description, " ", &closing),
                description_en: joined(&texts.description_en, " ", &closing_en),
                width: board.width,
                height: board.height,
                // Larger boards and armies take longer games.
                max_plies: if width * height > 100 { 600 } else { 300 }
                    + 100 * u32::from(mode.army_ranks() - CHESS_RANKS),
                ..VariantDef::default()
            }
        }
    };
    if let Some(base) = base.filter(|_| deeper) {
        def.max_plies = longer(def.max_plies, base, home.len(), sources).map_err(&fail)?;
    }
    // Before roadmap 33 the board's own game lost these where something hides pieces.
    if base.is_some() && hides && choices.legacy_lineups {
        def.lineups.clear();
        def.points = None;
    }
    // A side loses a group of pieces it starts with (Cờ Tư Lệnh): of the pieces in the game, and
    // only where both sides start with some of it, the armies and bans of the players being what
    // they are (roadmap 33).
    if !shared {
        join_losses(&mut def.losses, &guests, sources);
        def.losses.retain_mut(|group| {
            group.pieces.retain(|id| ids.contains(id));
            [Color::White, Color::Black].iter().all(|&color| {
                grid.iter()
                    .flatten()
                    .any(|&(side, piece)| side == color && group.pieces.contains(&piece.id))
            })
        });
    }
    def.tiles = used_tiles;
    lay_rules(&mut def, mode, &ids);
    if let Some(drops) = def.drops.as_mut().filter(|_| mode.front && base.is_none()) {
        // The pieces drawn for the front rank that promote are dropped as pawns are.
        for id in &ids {
            if !drops.not_first_rank.contains(id) && !sources.piece(id).map_err(&fail)?.promotes_to.is_empty() {
                drops.not_first_rank.push(id.clone());
            }
        }
    }
    Ok(VariantDef {
        id: format!("{}-{}", mode.id.replace(COMBINE, "_"), board.id),
        pieces: ids,
        win: win.to_string(),
        setup,
        symbols,
        map,
        over,
        portals,
        portal_cycle,
        fischer_castling: mode.shuffle && !choices.legacy_castling,
        enlisted: guests.into_iter().map(|guest| guest.id).collect(),
        ..def
    })
}

/// Counts `guests`, enlisted pieces of other games, for the groups of the arm they fight in (roadmap 37).
pub(crate) fn join_losses(losses: &mut [LossDef], guests: &[PieceDef], sources: &Sources) {
    for group in losses {
        let arms: Vec<&str> = ARMS
            .into_iter()
            .filter(|arm| {
                let own = |id: &String| {
                    sources
                        .piece(id)
                        .is_ok_and(|piece| piece.tags.iter().any(|tag| tag == arm))
                };
                group.pieces.iter().any(own)
            })
            .collect();
        let of_this_arm = |guest: &&PieceDef| guest.tags.iter().any(|tag| arms.contains(&tag.as_str()));
        group
            .pieces
            .extend(guests.iter().filter(of_this_arm).map(|guest| guest.id.clone()));
    }
}

/// The map of a game while it is written.
struct GameMap {
    /// The symbol of the tile of each square, by `rank * width + file`; `None` for a plain one.
    tiles: Vec<Option<char>>,
    /// Ids of the tiles in it.
    used: Vec<String>,
    portals: Vec<[String; 2]>,
    portal_cycle: Option<PortalCycleDef>,
}

impl GameMap {
    /// Lays what was drawn.
    fn add(&mut self, laid: &Laid, board: &BoardDef, sources: &Sources) -> Result<(), String> {
        for &(square, id) in &laid.tiles {
            let index = usize::from(square.rank) * usize::from(board.width) + usize::from(square.file);
            self.tiles[index] = Some(sources.tile(id)?.symbol_char());
            name_all(&mut self.used, [id]);
        }
        self.portals.extend(named_pairs(laid.portals.iter().copied()));
        Ok(())
    }
}

impl ModeDef {
    /// What this mode lays on a board with `middle` empty squares between the armies: of
    /// `objects`, `more` of them and `terrain`, its own, the tiles that do something in its games.
    /// The squares of terrain are rounded up to as many for each of the `players`.
    fn load<'a>(
        &self,
        objects: Vec<&'a TileDef>,
        more: Vec<&'a TileDef>,
        terrain: Vec<&'a TileDef>,
        middle: usize,
        players: usize,
    ) -> Load<'a> {
        let useful = |tiles: Vec<&'a TileDef>| -> Vec<&'a TileDef> {
            tiles
                .into_iter()
                .filter(|tile| lay::has_a_use(tile, self.fog))
                .collect()
        };
        let terrain = useful(terrain);
        Load {
            objects: useful(objects),
            count: if terrain.is_empty() {
                0
            } else {
                (middle * usize::from(self.terrain_percent))
                    .div_ceil(100 * players)
                    .max(1)
                    * players
            },
            terrain,
            portals: usize::from(self.portals),
            more: useful(more),
            more_portals: usize::from(self.more.portals),
            stops: usize::from(self.portal_stops.saturating_sub(1)),
            ..Load::default()
        }
    }

    /// The `[portal_cycle]` of a game with the portals of `laid`.
    fn goes_round(&self, laid: &Laid) -> Option<PortalCycleDef> {
        (!laid.portals.is_empty() && !laid.stops.is_empty()).then(|| PortalCycleDef {
            every: self.portal_every,
            stops: laid
                .stops
                .iter()
                .map(|stop| named_pairs(stop.iter().copied()).collect())
                .collect(),
        })
    }
}

/// What [`mirrored_map`] draws for.
struct MirroredSite<'a> {
    mode: &'a ModeDef,
    board: &'a BoardDef,
    /// The far side is this one turned half round, not mirrored (shogi).
    half_turn: bool,
    position: Option<&'a PositionDef>,
    /// The two tiles of the river, when the mode has one.
    river: Vec<&'a TileDef>,
    objects: Vec<&'a TileDef>,
    terrain: Vec<&'a TileDef>,
    legacy_portals: bool,
}

/// The map of a game for two as it was drawn before roadmap 34 ([`Choices::legacy_maps`]), added to
/// `map`: `free`, White's half of the squares between the armies, is drawn, the other half is its
/// image, and the river flows across the very middle.
fn mirrored_map(site: &MirroredSite, mut free: Vec<Square>, map: &mut GameMap, rng: &mut Rng) -> Result<(), String> {
    let MirroredSite { mode, board, .. } = *site;
    let width = usize::from(board.width);
    let index = |square: Square| usize::from(square.rank) * width + usize::from(square.file);
    let mirror = |square: Square| {
        let file = if site.half_turn {
            board.width - 1 - square.file
        } else {
            square.file
        };
        Square::new(file, board.height - 1 - square.rank)
    };
    let room = |what: &str| format!("no room left in the middle of the board for {what}");
    // The river (roadmap 33): the last rank of White's half and its image, flowing the same way
    // for both sides, a ford or two left dry. Drawn first, so that nothing else changes for a
    // game without it.
    let mut river: Vec<Square> = Vec::new();
    let mut flow = RIVER_TILES[0];
    if mode.river {
        let rank = board.height / 2 - 1;
        if (0..board.width).any(|file| !free.contains(&Square::new(file, rank))) {
            return Err(room("a river"));
        }
        free.retain(|square| square.rank != rank);
        flow = RIVER_TILES[rng.index(RIVER_TILES.len())];
        let fords = lay::fords(board.width, rng);
        river = (0..board.width)
            .filter(|file| !fords.contains(file))
            .map(|file| Square::new(file, rank))
            .collect();
    }
    let half = free.len();
    for _ in 0..mode.portals {
        if site.legacy_portals {
            let square = take(&mut free, rng).ok_or_else(|| room("a portal"))?;
            map.portals.push([square.to_string(), mirror(square).to_string()]);
        } else {
            // Room is kept for the objects, and for a square of terrain.
            let spare = mode.objects.len() + usize::from(!mode.terrain.is_empty());
            let pairs = join_anywhere(&mut free, rng, &mirror, spare).ok_or_else(|| room("a portal"))?;
            map.portals.extend(named_pairs(pairs));
        }
    }
    let place = |tile: &TileDef, squares: &[Square], map: &mut GameMap| {
        for &square in squares {
            map.tiles[index(square)] = Some(tile.symbol_char());
        }
        name_all(&mut map.used, [tile.id.as_str()]);
    };
    if !river.is_empty() {
        // Under a half turn (shogi) the image flows the other way, the same way for its owner.
        let image = if site.half_turn {
            RIVER_TILES.iter().find(|id| **id != flow).copied().unwrap_or(flow)
        } else {
            flow
        };
        let across: Vec<Square> = river.iter().map(|&square| mirror(square)).collect();
        for (id, squares) in [(flow, &river), (image, &across)] {
            let tile = site.river.iter().find(|tile| tile.id == id).ok_or_else(|| room(id))?;
            place(tile, squares, map);
        }
    }
    if let Some(position) = site.position {
        name_all(&mut map.used, position.tiles.iter().map(|tile| tile.tile.as_str()));
    }
    for tile in &site.objects {
        let square = take(&mut free, rng).ok_or_else(|| room(&tile.id))?;
        place(tile, &[square, mirror(square)], map);
    }
    if !site.terrain.is_empty() {
        let count = (half * usize::from(mode.terrain_percent)).div_ceil(100).max(1);
        for number in 0..count {
            let tile = site.terrain[rng.index(site.terrain.len())];
            let Some(square) = take(&mut free, rng) else {
                // Portals at both ends of the board and many objects may leave less room than the
                // share asks for; one square is the least, unless a river took the room (it is
                // terrain enough).
                if (number > 0 || !river.is_empty()) && !site.legacy_portals {
                    break;
                }
                return Err(room(&tile.id));
            };
            place(tile, &[square, mirror(square)], map);
        }
    }
    let portals = map.portals.clone();
    map.portal_cycle = if site.legacy_portals {
        // Free squares, or else squares they stand on at another stop.
        portal_cycle(mode, &portals, |stops| {
            let mut stop: Vec<[String; 2]> = Vec::new();
            for _ in 0..portals.len() {
                let pair = match take(&mut free, rng) {
                    Some(square) => [square.to_string(), mirror(square).to_string()],
                    None => {
                        let known: Vec<&[String; 2]> = portals
                            .iter()
                            .chain(stops.iter().flatten())
                            .filter(|pair| !stop.contains(pair))
                            .collect();
                        known[rng.index(known.len())].clone()
                    }
                };
                stop.push(pair);
            }
            stop
        })
    } else {
        // Every stop is drawn afresh from the squares without a tile.
        let mut open = free.clone();
        for square in portals.iter().flatten().filter_map(|text| Square::parse(text).ok()) {
            let low = if square.rank < board.height / 2 {
                square
            } else {
                mirror(square)
            };
            if !open.contains(&low) {
                open.push(low);
            }
        }
        open.sort_by_key(|square| (square.rank, square.file));
        portal_cycle(mode, &portals, |_| {
            let mut left = open.clone();
            let mut stop: Vec<[String; 2]> = Vec::new();
            for _ in 0..mode.portals {
                if let Some(pairs) = join_anywhere(&mut left, rng, &mirror, 0) {
                    stop.extend(named_pairs(pairs));
                }
            }
            stop
        })
    };
    Ok(())
}

/// Whether the pieces of `base` fight with combined arms (roadmap 23, Cờ Tư Lệnh).
fn fights_with_combined_arms(base: &VariantDef, sources: &Sources) -> bool {
    base.pieces
        .iter()
        .any(|id| sources.piece(id).is_ok_and(|piece| piece.combined_arms().is_some()))
}

/// The tile of every square of the map of `base`, by `rank * width + file`; `None` for a plain
/// square.
fn map_tiles<'a>(base: &'a VariantDef, sources: &Sources) -> Result<Vec<Option<&'a str>>, String> {
    let (width, height) = (usize::from(base.width), usize::from(base.height));
    let mut out = vec![None; width * height];
    let mut symbols: Vec<(char, &str)> = Vec::with_capacity(base.tiles.len());
    for id in &base.tiles {
        symbols.push((sources.tile(id)?.symbol_char(), id.as_str()));
    }
    for (row, text) in base.map.iter().enumerate() {
        let rank = height
            .checked_sub(row + 1)
            .ok_or_else(|| format!("the map of '{}' has too many rows", base.id))?;
        let mut file = 0;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if let Some(digit) = c.to_digit(10) {
                // A run of digits is one number of plain squares.
                let mut count = usize::try_from(digit).unwrap_or(0);
                while let Some(next) = chars.peek().and_then(|next| next.to_digit(10)) {
                    count = count * 10 + usize::try_from(next).unwrap_or(0);
                    chars.next();
                }
                file += count;
                continue;
            }
            if c != '.' {
                let id = symbols
                    .iter()
                    .find(|(symbol, _)| *symbol == c)
                    .map(|(_, id)| *id)
                    .ok_or_else(|| format!("the map of '{}' uses '{c}', which is no tile of it", base.id))?;
                if file < width {
                    out[rank * width + file] = Some(id);
                }
            }
            file += 1;
        }
    }
    Ok(out)
}

/// The value that comes most often, the first of them on a tie.
fn most_common<T: PartialEq + Copy>(values: impl Iterator<Item = T>) -> Option<T> {
    let mut counts: Vec<(T, usize)> = Vec::new();
    for value in values {
        match counts.iter_mut().find(|(known, _)| *known == value) {
            Some((_, count)) => *count += 1,
            None => counts.push((value, 1)),
        }
    }
    let mut best: Option<(T, usize)> = None;
    for (value, count) in counts {
        if best.is_none_or(|(_, most)| count > most) {
            best = Some((value, count));
        }
    }
    best.map(|(value, _)| value)
}

/// `text`, or `other` when it is empty.
fn name_or<'a>(text: &'a str, other: &'a str) -> &'a str {
    if text.is_empty() { other } else { text }
}

/// Adds the piece ids `more` to `ids`, each once.
pub(crate) fn name_all<'a>(ids: &mut Vec<String>, more: impl IntoIterator<Item = &'a str>) {
    for id in more {
        if !id.is_empty() && !ids.iter().any(|other| other == id) {
            ids.push(id.to_string());
        }
    }
}

/// Adds to `ids` every piece that one of them may turn into (a hero too), leave behind or lend its
/// moves from.
fn name_dependents(ids: &mut Vec<String>, base: Option<&VariantDef>, sources: &Sources) -> Result<(), String> {
    let promotions = base.and_then(|base| base.promotions.as_ref());
    let mut next = 0;
    while next < ids.len() {
        let piece = sources.piece(&ids[next])?;
        // The table of a variant takes the place of what the piece files say.
        match promotions {
            Some(table) => name_all(ids, table.pieces.get(&piece.id).map(String::as_str)),
            None => name_all(ids, piece.promotes_to.iter().map(String::as_str)),
        }
        name_all(
            ids,
            [
                piece.becomes.as_str(),
                piece.promotes_on_capture.as_str(),
                piece.leaves.as_str(),
                piece.grants.as_str(),
                piece.hero.as_str(),
                piece.revives_as.as_str(),
            ],
        );
        next += 1;
    }
    Ok(())
}

/// The `[portal_cycle]` of a mode whose portals start as `portals`: `next` says where they go, given
/// the stops chosen so far.
fn portal_cycle(
    mode: &ModeDef,
    portals: &[[String; 2]],
    mut next: impl FnMut(&[Vec<[String; 2]>]) -> Vec<[String; 2]>,
) -> Option<PortalCycleDef> {
    if mode.portal_stops < 2 || portals.is_empty() {
        return None;
    }
    let mut stops: Vec<Vec<[String; 2]>> = Vec::new();
    for _ in 1..mode.portal_stops {
        let stop = next(&stops);
        stops.push(stop);
    }
    Some(PortalCycleDef {
        every: mode.portal_every,
        stops,
    })
}

/// Adds to `used` what the pieces `ids` lay on the squares they leave: it is part of the game,
/// though the map does not start with it.
fn name_left(used: &mut Vec<String>, ids: &[String], sources: &Sources) -> Result<(), String> {
    for id in ids {
        name_all(used, [sources.piece(id)?.leaves_tile.as_str()]);
    }
    Ok(())
}

/// Adds to `used` the tiles that those of the map turn into.
fn name_targets<'a>(
    used: &mut Vec<String>,
    find_tile: impl Fn(&str) -> Result<&'a TileDef, CoreError>,
) -> Result<(), CoreError> {
    let mut index = 0;
    while index < used.len() {
        let tile = find_tile(&used[index])?;
        for target in [&tile.flips_to, &tile.trodden_to, &tile.crumbles_to] {
            if !target.is_empty() && target != PLAIN_TILE && !used.contains(target) {
                used.push(target.clone());
            }
        }
        index += 1;
    }
    Ok(())
}

/// The drop rules of a mode with these pieces: those of crazyhouse.
fn drop_rules(ids: &[String]) -> crate::variant::DropDef {
    crate::variant::DropDef {
        not_first_rank: ids.iter().filter(|id| *id == "pawn").cloned().collect(),
        ..crate::variant::DropDef::default()
    }
}

/// The armies on any board but a rectangle, in the letters of the variant.
struct SharedArmy<'a> {
    /// Each army from White's side, White's first; only one when they are all alike.
    letters: Vec<Vec<(char, Square)>>,
    /// The same, with the pieces.
    forces: &'a [Force<'a>],
    ids: Vec<String>,
    symbols: BTreeMap<String, String>,
    /// [`Choices::legacy_portals`].
    legacy_portals: bool,
    /// [`Choices::legacy_maps`].
    legacy_maps: bool,
    /// [`Care::opens_portals`].
    open_portals: bool,
    /// The position the game starts from, when one was set up by hand.
    position: Option<&'a PositionDef>,
    /// How the game is won.
    win: &'a str,
}

/// The floor of a board that is no rectangle for [`lay::lay`], with `forces` turned to every seat.
/// The back ranks stay clear; where armies are not in ranks (a hexagon) a piece only has something
/// under it when it is a pawn. In a position set up `by_hand` nothing lies under a piece,
/// and no rank stays clear.
fn shared_floor(
    board: &BoardDef,
    forces: &[Force],
    hole: &dyn Fn(Square) -> bool,
    open_portals: bool,
    by_hand: bool,
) -> Result<Floor, String> {
    let players = usize::from(board.player_count());
    let frames: Vec<Frame> = players::frames(&COLORS[..players], board.geometry(), board.width, board.height)?;
    let mut standing: Vec<(Square, &PieceDef)> = Vec::new();
    let mut royals: Vec<Vec<Square>> = Vec::with_capacity(players);
    let mut clear: Vec<Square> = Vec::new();
    for (player, frame) in frames.iter().enumerate() {
        let Some(force) = forces.get(player).or(forces.first()) else {
            continue;
        };
        let mut own: Vec<Square> = Vec::new();
        for &(square, piece) in force {
            let Some(at) = frame.carry_round(square, board.geometry(), board.width, board.height) else {
                continue;
            };
            standing.push((at, piece));
            if piece.royal {
                own.push(at);
            }
        }
        if !board.lists_army() && !by_hand {
            let backs: Vec<u8> = force
                .iter()
                .filter(|(_, piece)| piece.royal)
                .map(|(square, _)| square.rank)
                .collect();
            for rank in backs {
                clear.extend((0..board.width).filter_map(|file| {
                    frame.carry_round(Square::new(file, rank), board.geometry(), board.width, board.height)
                }));
            }
        }
        royals.push(own);
    }
    let squares: Vec<Square> = (0..board.height)
        .flat_map(|rank| (0..board.width).map(move |file| Square::new(file, rank)))
        .filter(|&square| !hole(square))
        .collect();
    let far = |from: Square, to: &[Square]| {
        to.iter()
            .map(|&to| board.grid().apart(from, to))
            .min()
            .unwrap_or(u8::MAX)
    };
    // A square is the part of the board of the player whose royal piece is closest; on a round board
    // of the one whose sectors it is in.
    let homes: Vec<Vec<Square>> = royals
        .iter()
        .zip(0u8..)
        .map(|(own, player)| {
            squares
                .iter()
                .copied()
                .filter(|&square| {
                    if board.shape == BoardShape::Round {
                        return square.file / players::slice(board.width, players) == player;
                    }
                    royals.iter().all(|other| far(square, own) <= far(square, other))
                })
                .collect()
        })
        .collect();
    let all_royals: Vec<Square> = royals.iter().flatten().copied().collect();
    Ok(Floor {
        empty: squares
            .iter()
            .copied()
            .filter(|square| !clear.contains(square) && standing.iter().all(|(at, _)| at != square))
            .collect(),
        under: standing
            .iter()
            .filter(|(square, piece)| {
                !open_portals
                    && !by_hand
                    && !piece.royal
                    && !clear.contains(square)
                    && (!board.lists_army() || !piece.promotes_to.is_empty())
            })
            .map(|&(square, _)| square)
            .collect(),
        near_royal: board.grid().around(&all_royals),
        homes,
        grid: board.grid(),
    })
}

/// The rest of [`write_game`] for a board that is no rectangle: the armies are written from White's side
/// and the variant turns them to every seat. The map lies anywhere; before roadmap 34 it was drawn
/// by orbits, every square together with its images at the other seats.
fn compose_shared(
    mode: &ModeDef,
    board: &BoardDef,
    sources: &Sources,
    fail: &dyn Fn(String) -> CoreError,
    rng: &mut Rng,
    army: SharedArmy,
    texts: Added,
) -> Result<VariantDef, CoreError> {
    let find_tile = |id: &str| sources.tile(id).map_err(fail);
    let width = usize::from(board.width);
    let height = usize::from(board.height);
    let players = board.player_count();
    let geometry = board.geometry();
    // Every seat of the board, the ones left empty too: the map looks the same from each.
    let seats = usize::from(players::seats(players, geometry));
    let frames: Vec<Frame> = players::frames(&COLORS[..seats], geometry, board.width, board.height).map_err(fail)?;
    let index = |square: Square| usize::from(square.rank) * width + usize::from(square.file);
    let squares = || (0..board.height).flat_map(move |rank| (0..board.width).map(move |file| Square::new(file, rank)));

    let hole = |square: Square| is_cut(board, square);

    // The pieces as White would have them; the variant turns them to the other seats.
    let mut rosters: Vec<Vec<String>> = Vec::with_capacity(army.letters.len());
    // Every square a piece of any player starts on.
    let mut taken = vec![false; width * height];
    for (player, force) in army.letters.iter().enumerate() {
        let mut pieces: Vec<Option<char>> = vec![None; width * height];
        for &(letter, square) in force {
            if square.file >= board.width || square.rank >= board.height || hole(square) {
                return Err(fail(format!("army: {square} is not on the board")));
            }
            if pieces[index(square)].is_some() {
                return Err(fail(format!("army: two pieces start on {square}")));
            }
            pieces[index(square)] = Some(letter);
            // An army drawn for a seat keeps the room of it at every one; a position is what it is.
            let seats = if army.position.is_some() {
                &frames[player..=player]
            } else {
                &frames[..]
            };
            for frame in seats {
                if let Some(image) = frame.carry_round(square, geometry, board.width, board.height) {
                    taken[index(image)] = true;
                }
            }
        }
        rosters.push(
            (0..board.height)
                .rev()
                .map(|rank| row_text(&pieces[usize::from(rank) * width..(usize::from(rank) + 1) * width]))
                .collect(),
        );
    }
    let mut setup = rosters.remove(0);
    if players == 2 && geometry == Geometry::Square {
        // The set-up of a board of squares for two names the pieces of both.
        let mut cells: Vec<Option<char>> = vec![None; width * height];
        for (player, frame) in frames.iter().enumerate() {
            let own = army.letters.get(player).or(army.letters.first());
            for &(letter, square) in own.into_iter().flatten() {
                let at = frame
                    .carry(square, board.width, board.height)
                    .ok_or_else(|| fail(format!("army: {square} is not on the board")))?;
                if cells[index(at)].is_some() {
                    return Err(fail(format!("army: two pieces start on {at}")));
                }
                cells[index(at)] = Some(if player == 0 {
                    letter
                } else {
                    crate::variant::lower(letter)
                });
            }
        }
        setup = cells.chunks(width).rev().map(row_text).collect();
        rosters.clear();
    }
    // Tiles keep a square away from the armies.
    let armies: Vec<Square> = squares().filter(|&square| taken[index(square)]).collect();
    let near_army = |square: Square| armies.iter().any(|&other| board.grid().apart(square, other) <= 1);
    // Tiles go a square away from the armies when there is room, else on any empty square (the
    // crowded six-player hexagon).
    let mut grid: Vec<Option<char>> = vec![None; width * height];
    let mut used_tiles: Vec<String> = Vec::new();
    let use_tile = |id: &str, used_tiles: &mut Vec<String>| -> Result<char, CoreError> {
        let symbol = find_tile(id)?.symbol_char();
        if !used_tiles.iter().any(|other| other == id) {
            used_tiles.push(id.to_string());
        }
        Ok(symbol)
    };
    // The variant itself puts the holes around a hexagon.
    if !board.hexagonal() {
        let void = use_tile(VOID_TILE, &mut used_tiles)?;
        for square in squares().filter(|&square| hole(square)) {
            grid[index(square)] = Some(void);
        }
    }
    lay_by_hand(army.position, board, sources, &hole, &mut grid).map_err(fail)?;
    for tile in army.position.iter().flat_map(|position| &position.tiles) {
        use_tile(&tile.tile, &mut used_tiles)?;
    }

    let mut portals: Vec<[String; 2]> = Vec::new();
    let portal_cycle = if army.legacy_maps {
        if geometry == Geometry::Round {
            return Err(fail("round boards are newer than this game".to_string()));
        }
        let mut free: Vec<Square> = squares()
            .filter(|&square| !hole(square) && !near_army(square))
            .collect();
        let mut spare: Vec<Square> = squares()
            .filter(|&square| !hole(square) && !taken[index(square)] && near_army(square))
            .collect();
        let orbit = |square: Square| -> Vec<Square> {
            let mut out: Vec<Square> = Vec::with_capacity(frames.len());
            for frame in &frames {
                if let Some(image) = frame.carry(square, board.width, board.height)
                    && !out.contains(&image)
                {
                    out.push(image);
                }
            }
            out
        };
        let half_turn = |square: Square| Square::new(board.width - 1 - square.file, board.height - 1 - square.rank);
        let orbits = {
            let mut left = free.clone();
            let mut count = 0usize;
            while let Some(&square) = left.first() {
                let images = orbit(square);
                left.retain(|other| !images.contains(other));
                count += 1;
            }
            count
        };
        let room = |what: &str| fail(format!("no room left in the middle of the board for {what}"));

        // Portals join a square to the one facing it across the middle, at every seat.
        let fits = |pool: &[Square]| -> Vec<Square> {
            pool.iter()
                .copied()
                .filter(|&square| half_turn(square) != square && pool.contains(&half_turn(square)))
                .collect()
        };
        let join = |free: &mut Vec<Square>, spare: &mut Vec<Square>, rng: &mut Rng| -> Option<Vec<(Square, Square)>> {
            let mut candidates = fits(free);
            if candidates.is_empty() {
                let both: Vec<Square> = free.iter().chain(spare.iter()).copied().collect();
                candidates = fits(&both);
            }
            // Anywhere: two squares whose images at all the seats are squares of their own, when there
            // is room for so many.
            let mut chosen: Option<Vec<(Square, Square)>> = None;
            if !army.legacy_portals && free.len() >= frames.len() * 4 {
                for _ in 0..40 {
                    let (a, b) = (free[rng.index(free.len())], free[rng.index(free.len())]);
                    let (starts, ends) = (orbit(a), orbit(b));
                    let apart = starts.len() == frames.len()
                        && ends.len() == frames.len()
                        && !starts.contains(&b)
                        && a.file.abs_diff(b.file).max(a.rank.abs_diff(b.rank)) >= 2;
                    if apart {
                        chosen = Some(starts.into_iter().zip(ends).collect());
                        break;
                    }
                }
            }
            if chosen.is_none() && candidates.is_empty() {
                return None;
            }
            let pairs = chosen.unwrap_or_else(|| {
                let square = candidates[rng.index(candidates.len())];
                let mut pairs: Vec<(Square, Square)> = Vec::new();
                for frame in &frames {
                    let (Some(a), Some(b)) = (
                        frame.carry(square, board.width, board.height),
                        frame.carry(half_turn(square), board.width, board.height),
                    ) else {
                        continue;
                    };
                    if !pairs.iter().any(|&(x, y)| (x, y) == (a, b) || (x, y) == (b, a)) {
                        pairs.push((a, b));
                    }
                }
                pairs
            });
            for &(a, b) in &pairs {
                free.retain(|&other| other != a && other != b);
                spare.retain(|&other| other != a && other != b);
            }
            Some(pairs)
        };
        for _ in 0..mode.portals {
            let pairs = join(&mut free, &mut spare, rng).ok_or_else(|| room("a portal"))?;
            portals.extend(named_pairs(pairs));
        }
        let mut place = |id: &str, grid: &mut Vec<Option<char>>, rng: &mut Rng| -> Result<(), CoreError> {
            let square = take(&mut free, rng)
                .or_else(|| take(&mut spare, rng))
                .ok_or_else(|| room(id))?;
            let symbol = use_tile(id, &mut used_tiles)?;
            for image in orbit(square) {
                free.retain(|&other| other != image);
                spare.retain(|&other| other != image);
                grid[index(image)] = Some(symbol);
            }
            Ok(())
        };
        for id in &mode.objects {
            place(id, &mut grid, rng)?;
        }
        if !mode.terrain.is_empty() {
            let count = (orbits * usize::from(mode.terrain_percent)).div_ceil(100).max(1);
            for _ in 0..count {
                let id = &mode.terrain[rng.index(mode.terrain.len())];
                place(id, &mut grid, rng)?;
            }
        }
        // Where the portals go next; with no room left they come back to where they started.
        portal_cycle(mode, &portals, |_| {
            let mut stop: Vec<[String; 2]> = Vec::new();
            for _ in 0..mode.portals {
                match join(&mut free, &mut spare, rng) {
                    Some(pairs) => stop.extend(named_pairs(pairs)),
                    None => return portals.clone(),
                }
            }
            stop
        })
    } else {
        let ids = |ids: &[String]| {
            ids.iter()
                .map(|id| find_tile(id))
                .collect::<Result<Vec<_>, CoreError>>()
        };
        // As many tiles of terrain as a share of the squares that are not next to an army.
        let middle = squares().filter(|&square| !hole(square) && !near_army(square)).count();
        let seats = usize::from(board.player_count());
        let more = ids(&mode.more.objects)?;
        let load = mode.load(ids(&mode.objects)?, more, ids(&mode.terrain)?, middle, seats);
        let mut floor =
            shared_floor(board, army.forces, &hole, army.open_portals, army.position.is_some()).map_err(fail)?;
        if let Some(position) = army.position {
            floor
                .empty
                .retain(|square| position.tiles.iter().all(|tile| tile.square != *square));
        }
        let laid = lay::lay(&floor, &load, rng).map_err(fail)?;
        for &(square, id) in &laid.tiles {
            grid[index(square)] = Some(use_tile(id, &mut used_tiles)?);
        }
        portals.extend(named_pairs(laid.portals.iter().copied()));
        mode.goes_round(&laid)
    };
    name_left(&mut used_tiles, &army.ids, sources).map_err(fail)?;
    name_targets(&mut used_tiles, find_tile)?;
    let map: Vec<String> = if used_tiles.is_empty() {
        Vec::new()
    } else {
        (0..height)
            .rev()
            .map(|rank| {
                (0..width)
                    .map(|file| grid[rank * width + file].unwrap_or('.'))
                    .collect()
            })
            .collect()
    };

    let (name, name_en) = title(&texts.name, &texts.name_en, board);
    let base_plies: u32 =
        if width * height > 100 { 600 } else { 300 } + 100 * u32::from(mode.army_ranks() - CHESS_RANKS);
    let mut def = VariantDef {
        id: format!("{}-{}", mode.id.replace(COMBINE, "_"), board.id),
        name,
        name_en,
        description: texts.description,
        description_en: texts.description_en,
        width: board.width,
        height: board.height,
        players: Some(players),
        geometry,
        win: army.win.to_string(),
        // Every player moves in turn: more players, longer games.
        max_plies: base_plies * u32::from(players) / 2,
        setup,
        rosters,
        symbols: army.symbols,
        tiles: used_tiles,
        map,
        portals,
        portal_cycle,
        ..VariantDef::default()
    };
    lay_rules(&mut def, mode, &army.ids);
    def.pieces = army.ids;
    Ok(def)
}

/// The families custom pieces are drawn from: the ones a mode names, or the default ones.
fn families_or_default(families: &[String]) -> Vec<&str> {
    if families.is_empty() {
        CUSTOM_FAMILIES.to_vec()
    } else {
        families.iter().map(String::as_str).collect()
    }
}

/// The same; on hexagons the families made for them.
fn families_drawn(families: &[String], hexagons: bool) -> Vec<&str> {
    let mut own = families_or_default(families);
    if hexagons {
        for family in &mut own {
            *family = on_hexagons(family);
        }
        own.dedup();
    }
    own
}

/// Deals the slots of the back rank over several armies (roadmap 24): slot by slot in random
/// order, each to one of the armies with the fewest slots so far, so that every army plays when
/// there are as many slots as armies. The classic army (`None`) keeps the classic piece; a custom
/// one draws a piece of its families that may stand in for it, one it has not drawn yet if it can.
/// An army without a piece for a slot leaves it to the others. The royal piece stays.
fn deal_armies<'p, 'f>(
    back: &mut [&'p PieceDef],
    armies: &'f [Option<Vec<&'f str>>],
    pieces: &[&'p PieceDef],
    rng: &mut Rng,
    room: impl Fn(&'f [&'f str]) -> Room<'f>,
) {
    let mut slots: Vec<usize> = (0..back.len()).filter(|&slot| !back[slot].royal).collect();
    let mut dealt = vec![0usize; armies.len()];
    let mut drawn: Vec<&str> = Vec::new();
    while !slots.is_empty() {
        let slot = slots.swap_remove(rng.index(slots.len()));
        let classic = back[slot];
        let pools: Vec<(usize, Vec<&PieceDef>)> = armies
            .iter()
            .enumerate()
            .map(|(army, families)| {
                let pool = match families {
                    None => vec![classic],
                    Some(families) => {
                        let room = room(families);
                        let all: Vec<&PieceDef> = pieces
                            .iter()
                            .copied()
                            .filter(|piece| fits(piece, classic.value, &room))
                            .collect();
                        let fresh: Vec<&PieceDef> = all
                            .iter()
                            .copied()
                            .filter(|piece| !drawn.contains(&piece.id.as_str()))
                            .collect();
                        if fresh.is_empty() { all } else { fresh }
                    }
                };
                (army, pool)
            })
            .filter(|(_, pool)| !pool.is_empty())
            .collect();
        let Some(fewest) = pools.iter().map(|(army, _)| dealt[*army]).min() else {
            continue;
        };
        let next: Vec<&(usize, Vec<&PieceDef>)> = pools.iter().filter(|(army, _)| dealt[*army] == fewest).collect();
        let (army, pool) = next[rng.index(next.len())];
        let piece = pool[rng.index(pool.len())];
        dealt[*army] += 1;
        if armies[*army].is_some() {
            drawn.push(&piece.id);
        }
        back[slot] = piece;
    }
}

/// Mixed into the seed for the stream that shuffles the back rank.
const SHUFFLE_STREAM: u64 = 0x5348_5546_464C_4521;

/// Shuffles a back rank the way Fischer random chess does, for any width and army: pieces bound
/// to squares of one colour (every vector of every rule has an even sum, like a bishop) are spread
/// over both colours, one kind at a time; the king (a piece that castles) goes between two of its
/// castling partners when there are two; the rest goes anywhere.
fn shuffle_back(back: &mut [&PieceDef], rng: &mut Rng) {
    let width = back.len();
    let mut slots: Vec<Option<&PieceDef>> = vec![None; width];
    let mut left: Vec<&PieceDef> = back.to_vec();
    let free = |slots: &[Option<&PieceDef>], parity: Option<usize>| -> Vec<usize> {
        (0..slots.len())
            .filter(|&file| slots[file].is_none() && parity.is_none_or(|parity| file % 2 == parity))
            .collect()
    };
    // Colour-bound pieces first, alternating the colour within each kind.
    let bound = |piece: &PieceDef| {
        !piece.moves.is_empty()
            && piece
                .moves
                .iter()
                .all(|rule| !rule.vectors.is_empty() && rule.vectors.iter().all(|[f, r]| (f + r) % 2 == 0))
    };
    let mut kinds: Vec<&str> = Vec::new();
    for piece in &left {
        if bound(piece) && !kinds.contains(&piece.id.as_str()) {
            kinds.push(&piece.id);
        }
    }
    for kind in kinds {
        let mut parity = rng.index(2);
        while let Some(index) = left.iter().position(|piece| piece.id == kind) {
            let mut squares = free(&slots, Some(parity));
            if squares.is_empty() {
                squares = free(&slots, None);
            }
            let file = squares[rng.index(squares.len())];
            slots[file] = Some(left.remove(index));
            parity = 1 - parity;
        }
    }
    // The king between two castling partners.
    let king = left.iter().position(|piece| piece.castling);
    let partners: Vec<usize> = (0..left.len()).filter(|&index| left[index].castle_partner).collect();
    if let Some(king) = king
        && partners.len() >= 2
    {
        let mut squares = free(&slots, None);
        let mut chosen: Vec<usize> = Vec::new();
        for _ in 0..3 {
            chosen.push(squares.swap_remove(rng.index(squares.len())));
        }
        chosen.sort_unstable();
        let (outer_left, middle, outer_right) = (chosen[0], chosen[1], chosen[2]);
        let (first, second) = (partners[0], partners[1]);
        slots[outer_left] = Some(left[first]);
        slots[outer_right] = Some(left[second]);
        slots[middle] = Some(left[king]);
        let mut taken = [king, first, second];
        taken.sort_unstable();
        for index in taken.into_iter().rev() {
            left.remove(index);
        }
    }
    // The rest anywhere.
    while !left.is_empty() {
        let squares = free(&slots, None);
        let file = squares[rng.index(squares.len())];
        slots[file] = Some(left.remove(rng.index(left.len())));
    }
    for (slot, piece) in back.iter_mut().zip(slots) {
        if let Some(piece) = piece {
            *slot = piece;
        }
    }
}

/// A row of a set-up: letters, and runs of empty squares as numbers.
fn row_text(cells: &[Option<char>]) -> String {
    let mut out = String::new();
    let mut empty = 0usize;
    for cell in cells {
        match cell {
            Some(letter) => {
                if empty > 0 {
                    out.push_str(&empty.to_string());
                    empty = 0;
                }
                out.push(*letter);
            }
            None => empty += 1,
        }
    }
    if empty > 0 {
        out.push_str(&empty.to_string());
    }
    out
}

/// Takes one of `free` at random.
fn take(free: &mut Vec<Square>, rng: &mut Rng) -> Option<Square> {
    if free.is_empty() {
        return None;
    }
    let index = rng.index(free.len());
    Some(free.swap_remove(index))
}

/// What a game leaves room for, when custom pieces are drawn for it.
struct Room<'a> {
    families: &'a [&'a str],
    checkmate: bool,
    fog: bool,
    /// Several moves a turn: no piece may move more than once by itself.
    single_moves: bool,
    /// Pieces the players banned (roadmap 28).
    bans: &'a [String],
    /// Only pieces that fight beside those of Cờ Tư Lệnh (roadmap 37), and which do.
    corps: Option<Guests>,
}

/// True when `piece` may stand in for a classic piece worth `value` in a mode with custom pieces:
/// a piece of a custom family, about as strong, that refers to no other piece, tile or zone, and
/// that the rules of the game allow.
fn fits(piece: &PieceDef, value: u32, room: &Room) -> bool {
    room.families.contains(&piece.family.as_str())
        && !room.bans.contains(&piece.id)
        && piece.value >= value * 3 / 5
        && piece.value <= value * 3 / 2
        && stands_alone(piece, room.fog, room.checkmate, room.single_moves)
        && room.corps.is_none_or(|guests| guests.take(piece))
}

/// Adds `items` (roadmap 51) to the composed game `def`, with every piece and tile they need that
/// the game does not have yet; a new piece whose letter is taken gets a free one. An item `def`
/// lists already is left as it is. Whether the game may have items at all is for
/// [`crate::Variant::build`] to say.
pub fn add_items(def: &mut VariantDef, items: &[crate::ItemDef], sources: &Sources) -> Result<(), CoreError> {
    let fail = |message: String| CoreError::InvalidData(format!("variant '{}': {message}", def.id));
    let mut ids = def.pieces.clone();
    let mut tiles = def.tiles.clone();
    for item in items {
        match &item.effect {
            crate::ItemEffect::Summon { piece }
            | crate::ItemEffect::Transform { piece, .. }
            | crate::ItemEffect::Hex { piece, .. } => {
                name_all(&mut ids, [piece.as_str()]);
            }
            crate::ItemEffect::Tile { tile } => name_all(&mut tiles, [tile.as_str()]),
            crate::ItemEffect::Strike { .. }
            | crate::ItemEffect::Charm { .. }
            | crate::ItemEffect::Haste { .. }
            | crate::ItemEffect::Blast { .. }
            | crate::ItemEffect::Swap => {}
        }
    }
    name_dependents(&mut ids, Some(def), sources).map_err(&fail)?;
    // What a tile turns into has to be there as well.
    let mut next = def.tiles.len();
    while next < tiles.len() {
        let tile = sources.tile(&tiles[next]).map_err(&fail)?;
        let becomes = [&tile.flips_to, &tile.trodden_to, &tile.crumbles_to];
        name_all(
            &mut tiles,
            becomes
                .into_iter()
                .map(String::as_str)
                .filter(|id| *id != crate::tile::PLAIN_TILE),
        );
        name_all(&mut ids, [tile.transforms_to.as_str()]);
        next += 1;
    }
    let mut taken: Vec<char> = Vec::with_capacity(ids.len());
    for id in &def.pieces {
        taken.push(own_letter(sources.piece(id).map_err(&fail)?, Some(def)));
    }
    let mut symbols = def.symbols.clone();
    for id in &ids[def.pieces.len()..] {
        let piece = sources.piece(id).map_err(&fail)?;
        let own = piece.symbol_char();
        let letter = if taken.contains(&own) {
            spare_letters()
                .find(|letter| !taken.contains(letter))
                .ok_or_else(|| fail("too many kinds of pieces".to_string()))?
        } else {
            own
        };
        if letter != own {
            symbols.insert(id.clone(), letter.to_string());
        }
        taken.push(letter);
    }
    def.pieces = ids;
    def.symbols = symbols;
    def.tiles = tiles;
    for item in items {
        if !def.items.iter().any(|other| other.id == item.id) {
            def.items.push(item.clone());
        }
    }
    Ok(())
}
