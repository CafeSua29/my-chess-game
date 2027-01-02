//! Runs of the PvE modes of Fog Chess (roadmap 51): a way of battles, shops, camps and events,
//! walked with an army that grows, relics that last the run, potions used in battle and gear the
//! units wear.
//!
//! Like `chess-core` this crate does no I/O and draws every random number from the seed of the
//! run. A battle is a game of `chess-core`: [`battle::compose`] writes its variant from a mode and
//! a board of the catalog and the two armies, and the host plays it like any other game.

pub mod battle;
mod data;
mod detour;
mod league;
mod map;
mod medal;
mod outfit;
mod run;
mod shop;
mod view;
mod world;

pub use battle::{
    Composed, compose, deepen, draw_army, enemy_traits, ground_of, hire_officers, scramble, square_on, traits_of, worth,
};
pub use data::{
    ArenaDef, Ban, Casualties, Count, CurseDef, EventDef, EventEffect, EventOption, FoeDef, GearDef, Goal, Layout,
    LootKind, MarkDef, MissionDef, NodeKind, PerkDef, PotionDef, PuzzleRules, QuestData, QuestModeDef, Rarity,
    RelicDef, RelicEffect, Step, TrialDef, TrialGoal, Unlock, WarbandDef, Who, Wild, geared_id,
};
pub use detour::DetourDef;
pub use league::Standing;
pub use medal::{Feat, FeatDef, MedalDef};
pub use outfit::{fielded, fielded_id};
pub use run::{
    Action, Battle, DEEP, Fought, Group, Loot, MAX_STAKE, Node, Note, POTION_SLOTS, Placed, ROSTER, Report, Run, Stage,
    Start, Stats, Trial, Unit, WIDTH, Ware, price_of, unit_rarity,
};
pub use shop::sale_price;
pub use view::{
    ArenaInfo, CurseInfo, EventAnswer, EventInfo, FoeInfo, MissionInfo, PerkInfo, QuestCodex, QuestEntry,
    QuestModeInfo, QuestRules, QuestView, StageView, StandingView, TrialInfo, UnitInfo, UnitView, WarbandInfo,
};
pub use world::{FRONT_UNIT_COST, Ground, World, added_rules, is_front};
