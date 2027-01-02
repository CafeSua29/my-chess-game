//! Pure rules for Fog Chess.
//!
//! This crate does no I/O: no files, no stdout, no threads, no clock and no global randomness.
//! Data comes in as `&str`, randomness comes from an [`Rng`] seeded by the caller, and the same
//! seed always gives the same result.
//!
//! [`GameState`] is the full truth and must stay with the authority (host or server). Anything
//! shown to a player, a bot or the network is a [`PlayerView`] built by [`view_for`].

mod ambush;
mod amounts;
mod board;
mod choices;
pub mod compose;
mod corps;
mod error;
mod explain;
mod facedown;
mod fen;
mod flip;
mod game;
mod ground;
mod items;
mod lay;
pub mod movegen;
mod piece;
pub mod players;
mod quick;
mod repetition;
mod rng;
pub mod scatter;
pub mod sheet;
mod synergy;
mod terrain;
mod tile;
mod types;
mod variant;
mod view;
mod zatrikion;

pub use ambush::{AMBUSH_ACTION, is_covered, is_detected};
pub use amounts::{MOST_OF_A_KIND, MapChoices, PORTAL_EVERY, PORTAL_STOPS, TERRAIN_AMOUNTS};
pub use board::{Board, Borrowed, Cargo, Face, KindId, LastEnemy, MAX_CARGO, Piece};
pub use choices::{
    ARMY_BUDGETS, ArmySlot, Choices, DEFAULT_BUDGET, FRONT_COST, Muster, PlacedPiece, PlacedTile, PositionDef,
    army_cost, budget_of, check_start, copy_limit, piece_cost, position_start,
};
pub use compose::{
    BoardDef, BoardInfo, BoardShape, COMBINE, Clash, Guests, MapPart, ModeClash, ModeDef, ModeInfo, ModeLayer,
    ModeTile, Sources, TileNeed, add_items, compose, compose_game, compose_variant, compose_with, muster, placeable,
};
pub use corps::{flak_covers, is_shot_down};
pub use error::CoreError;
pub use explain::{Obstacle, ObstacleKind};
pub use facedown::{FaceDown, FaceDownPool, NOBODY, deal_under};
pub use flip::flipped;
pub use game::{
    ARRANGE_ACTION, Count, DROP_ACTION, DUCK_ACTION, DrawReason, FIRE_ACTION, FLIP_ACTION, GameState, Hands,
    LIFT_ACTION, MoveEvent, Outcome, PASS_ACTION, Pending, STOP_ACTION, Setup, WinReason, hands_of, perft,
};
pub use ground::Ground;
pub use items::{ItemDef, ItemEffect, LEAST_HASTE, MAX_ITEMS, MAX_SATCHEL, USE_ACTION};
pub use movegen::EnPassant;
pub use piece::{Again, Copies, MAX_STEPS, MoveKind, MoveMode, MoveRule, PieceDef, Remote, Symmetry, Turn};
pub use players::{Frame, Geometry};
pub use repetition::{PerpetualDef, PerpetualInfo, PerpetualRules};
pub use rng::Rng;
pub use sheet::{PieceCard, PieceSheet, piece_card, piece_sheet};
pub use synergy::{
    Boon, GroundTiers, MADE_SEPARATOR, MadePiece, Recipients, Synergy, TierDef, TierInfo, TraitAxis, TraitCount,
    TraitDef, TraitInfo, add_synergy, add_synergy_to, base_id, count_traits,
};
pub use terrain::Push;
pub use tile::{Access, PLAIN_TILE, TileDef, TileInfo, TileKind};
pub use types::{COLORS, Color, MAX_BOARD_SIZE, MAX_SECTORS, Move, Square};
pub use variant::{
    AmbushRules, CompiledRule, CountingDef, CountingRules, DropDef, DropInfo, DropRules, EventDef, FrameInfo, Goal,
    GoalDef, GoalInfo, Lineup, LineupDef, LineupInfo, LossDef, PieceInfo, PieceKind, PointRules, PointsCount,
    PointsDef, PointsInfo, Portal, PortalCycle, PortalCycleDef, PromotionsDef, RuleInfo, TerrainEvent, TileChange,
    TradeDef, TradeInfo, TradeRules, VOID_TILE, Variant, VariantDef, VariantInfo, VariantSummary, WinCondition, Zone,
    ZoneDef, ZoneInfo,
};
pub use view::{
    Carried, Collision, Continuation, Copying, HandPiece, PlayerHand, PlayerView, Promoted, ViewCell, revealed_view,
    view_for, visible_squares, watched_view,
};
