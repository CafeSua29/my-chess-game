//! A run: the way through the acts, the army, what it carries, and every choice on the way.
//!
//! [`Run`] is the whole truth about a run and is what the host keeps on disk. Every random draw
//! comes from the seed of the run and the number of draws made so far, so a run loaded from its
//! file goes on exactly as it would have.

use serde::{Deserialize, Serialize};

use chess_core::{PieceDef, Rng, TraitDef, piece_cost};

use crate::battle;
use crate::data::{
    Ban, Casualties, Count, EventEffect, FoeDef, Layout, LootKind, NodeKind, QuestModeDef, Rarity, RelicEffect,
    TrialDef, TrialGoal,
};
use crate::detour;
use crate::league::{self, Standing};
use crate::map;
use crate::outfit::{bans_of, fielded_id};
use crate::world::{World, is_front};

/// Files of the boards battles are fought on.
pub const WIDTH: u8 = 8;
/// Most units of an army: the two ranks it starts a battle on.
pub const ROSTER: usize = 16;
/// Potions carried without a relic that makes room for more.
pub const POTION_SLOTS: usize = 3;
/// The acts the files tell apart: a later one is met like this one.
const LAST_TOLD_ACT: u8 = 3;
/// The order the squares of an army are filled in, from the middle outwards: the back rank, then
/// the front rank. A square is `rank * WIDTH + file` from White's side.
pub(crate) const BACK: [u8; 8] = [4, 3, 5, 2, 6, 1, 7, 0];
pub(crate) const FRONT: [u8; 8] = [12, 11, 13, 10, 14, 9, 15, 8];
/// The steps the longest run with a last act takes before its last fight. Only a run without end
/// goes deeper: there the enemies grow faster with every step, since the army of the player does.
pub const DEEP: u32 = 20;
/// No army costs what an enemy may spend at this depth: the strength of enemies ends here.
const DEEPEST: u32 = 200;
/// How much faster they grow: this much, in hundredths of a pawn, times the square of the steps past
/// [`DEEP`].
const DEEP_PACE: u32 = 3;
/// Steps past [`DEEP`] until an enemy hires officers for all that its usual army leaves of its
/// budget.
const OFFICERS_FULL: u32 = 20;
/// Steps past [`DEEP`], after the officers, until an enemy fills a third rank with all that is still
/// left of its budget (roadmap 57): sixteen squares hold no more than the dearest pieces.
const THIRD_RANK_FULL: u32 = 30;
/// Of the budget of an enemy whose army always stands on three ranks, the share of its usual two.
const HORDE_SHARE: u32 = 70;
/// Where three armies meet, each enemy has this percent of the budget: they fight each other too.
const RIVAL_SHARE: u32 = 70;
/// Three units of a kind merge into a piece that costs between these percents of one of them.
const MERGED_COST: (u32, u32) = (150, 260);
/// How many units of a kind merge into one.
const MERGE: usize = 3;
/// Steps past [`DEEP`] for each further level of the enemy's bot.
const DEEP_LEVEL: u32 = 15;
/// How many armies are drawn for an enemy before the battle is left to the player's line-up.
const TRIES: u32 = 24;
/// How often, in percent, a unit offered is one of a race or class the army has begun.
const LEANING: u32 = 35;
/// How often, in percent, gear is the emblem of a race or class.
const EMBLEMS: u32 = 30;
/// Where a leader starts.
pub(crate) const LEADER_SLOT: u8 = 4;
/// How often the stake of a battle may be raised (roadmap 60).
pub const MAX_STAKE: u8 = 2;
/// What each raise adds to what the enemy may spend, and to the gold the battle is worth, in percent.
const STAKE_BUDGET: u32 = 30;
const STAKE_GOLD: u32 = 60;
/// The least a reward offers to choose from, whatever the curses.
const LEAST_CHOICES: u32 = 2;
/// The score of a run that is over leaves a shard for each of these.
const SCORE_PER_SHARD: u32 = 10;
/// What a point in the table of a league adds to the score.
const LEAGUE_POINT: u32 = 15;
/// What a trial met or a puzzle solved adds to the score.
const SIDE_STEP_SCORE: u32 = 15;
/// The least a trial or a puzzle offers to choose from besides its gold.
const SIDE_CHOICES: usize = 2;

/// One step of the way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestNode"))]
pub struct Node {
    pub kind: NodeKind,
    /// The steps of the next floor it leads to, by their place there.
    pub next: Vec<u8>,
    /// The enemy the mode names for this step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub foe: Option<String>,
}

/// One piece of the army.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    pub id: u32,
    /// Piece id.
    pub piece: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gear: Option<String>,
    /// The mark engraved on it (roadmap 63).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<String>,
    /// The medal it bears (roadmap 67).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub medal: Option<String>,
    /// The square it starts a battle on: `rank * 8 + file` from White's side.
    pub slot: u8,
    /// It sits out the next battle.
    pub wounded: bool,
    /// The battles won that it fought in since its mark was engraved, where the mark fades.
    #[serde(default)]
    pub marked_for: u32,
    /// The battles won that it fought in since it was given its medal.
    #[serde(default)]
    pub decorated_for: u32,
}

impl Unit {
    /// A unit of `piece` as it joins an army: it wears and bears nothing.
    fn new(id: u32, piece: &str, slot: u8) -> Unit {
        Unit {
            id,
            piece: piece.to_string(),
            gear: None,
            mark: None,
            medal: None,
            slot,
            wounded: false,
            marked_for: 0,
            decorated_for: 0,
        }
    }
}

/// A piece of an enemy army on the square it starts on, from White's side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placed {
    pub slot: u8,
    pub piece: String,
}

/// Something to gain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestLoot"))]
pub enum Loot {
    Unit {
        piece: String,
    },
    Relic {
        id: String,
    },
    Potion {
        id: String,
    },
    /// Worn by the unit the player names.
    Gear {
        id: String,
    },
    /// Engraved on the unit the player names (roadmap 63).
    Mark {
        id: String,
    },
    /// Given to the unit the player names (roadmap 67).
    Medal {
        id: String,
    },
    Gold {
        amount: u32,
    },
    Life,
}

impl Loot {
    /// The kind of ware it is; gold and a life are none.
    fn kind(&self) -> Option<LootKind> {
        match self {
            Loot::Unit { .. } => Some(LootKind::Unit),
            Loot::Relic { .. } => Some(LootKind::Relic),
            Loot::Potion { .. } => Some(LootKind::Potion),
            Loot::Gear { .. } => Some(LootKind::Gear),
            Loot::Mark { .. } => Some(LootKind::Mark),
            Loot::Medal { .. } => Some(LootKind::Medal),
            Loot::Gold { .. } | Loot::Life => None,
        }
    }
}

/// A line told to the player about what just happened, in both languages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestNote"))]
pub struct Note {
    pub text: String,
    pub text_en: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestStats"))]
pub struct Stats {
    /// Fights won, of every kind.
    pub battles: u32,
    pub elites: u32,
    pub bosses: u32,
    /// Steps of the way taken.
    pub steps: u32,
    /// Units wounded or lost in battles won.
    pub lost: u32,
    /// Gold earned.
    pub gold: u32,
    /// Trials whose goal was met (roadmap 63).
    #[serde(default)]
    pub trials: u32,
    /// Puzzles solved.
    #[serde(default)]
    pub puzzles: u32,
    /// Battles passed by on a detour (roadmap 67).
    #[serde(default)]
    pub detours: u32,
}

/// The trial a battle is: what it asks for, and whether that was done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trial {
    /// One `[[trial]]` of the data.
    pub id: String,
    /// The piece a hunt is after; empty for every other goal.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quarry: String,
    /// The goal was met while the game went on.
    #[serde(default)]
    pub met: bool,
}

/// A fight, before it starts and while it is played.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battle {
    pub kind: NodeKind,
    pub foe: String,
    pub arena: String,
    pub seed: u32,
    pub enemy: Vec<Placed>,
    /// The armies of the further enemies, where more than two meet (roadmap 57).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<Vec<Placed>>,
    /// 0: the greedy bot; else the level of the searching one.
    pub level: u8,
    /// How many times it was lost or drawn.
    pub tries: u8,
    /// Won by lasting this many turns of both sides; 0: by taking the leader.
    pub survive: u32,
    /// The game was started: until it is over the army is not touched.
    pub started: bool,
    /// The moves played so far, as the host writes them, to go on after a restart.
    pub moves: Vec<String>,
    /// Moves taken back so far.
    pub taken_back: u8,
    /// The races and classes of both armies count (roadmap 52). Not in a battle that was under way
    /// before they did: its moves are played again when it is loaded.
    #[serde(default)]
    pub synergy: bool,
    /// Won only within this many turns of each side (roadmap 60); 0: it has no such end.
    #[serde(default)]
    pub deadline: u32,
    /// How often its stake was raised.
    #[serde(default)]
    pub stake: u8,
    /// The rule of the game drawn for it, added to those of its ground; empty: none, or the
    /// enemy's own.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub twist: String,
    /// The trial it is (roadmap 63); none: a fight like any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trial: Option<Trial>,
    /// The detour that leads round it (roadmap 67), one `[[detour]]` of the data; none: it is fought.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detour: Option<String>,
}

/// What a battle is planned from.
#[derive(Clone, Copy)]
struct Plan<'a> {
    kind: NodeKind,
    /// The enemy the step names; none: one is drawn.
    foe: Option<&'a str>,
    stake: u8,
    trial: Option<&'a TrialDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestGroup"))]
pub struct Group {
    pub loot: Vec<Loot>,
    /// One of them was taken: the others are gone.
    pub taken: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestWare"))]
pub struct Ware {
    pub loot: Loot,
    /// Before any discount.
    pub price: u32,
    pub sold: bool,
}

/// Where the run stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum Stage {
    /// The next step is to be chosen.
    Path,
    /// Boxed: a battle is far larger than any other stage.
    Battle(Box<Battle>),
    /// One thing may be taken from each group.
    Reward {
        gold: u32,
        groups: Vec<Group>,
    },
    Shop {
        stock: Vec<Ware>,
        /// How often it showed other wares (roadmap 67).
        #[serde(default)]
        restocks: u8,
    },
    Camp,
    Event {
        id: String,
    },
    /// A unit trains: it becomes one of these pieces.
    Upgrade {
        unit: u32,
        options: Vec<String>,
    },
    /// A puzzle waits (roadmap 63). The host has the puzzles: it draws one of `variant` near
    /// `rating` with `seed`, and tells the run how each move went.
    Puzzle {
        variant: String,
        rating: u32,
        seed: u32,
        /// Wrong moves so far.
        wrong: u8,
    },
    Over {
        won: bool,
    },
}

/// What the player does outside a battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestAction"))]
pub enum Action {
    /// Takes a step of the next floor.
    Go { node: u32 },
    /// Takes one thing of a group of a reward; `unit` wears it when it is gear.
    Take {
        group: u32,
        index: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        unit: Option<u32>,
    },
    Buy {
        index: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        unit: Option<u32>,
    },
    /// `rest`, `train` (with the unit), `brew` or `muster`.
    Camp {
        option: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        unit: Option<u32>,
    },
    /// An answer to an event.
    Answer { option: u32 },
    /// What the training unit becomes.
    Promote { index: u32 },
    /// Leaves a reward, a shop, a camp, a training or a puzzle as it is.
    Next,
    /// The unit leaves the army for good.
    Dismiss { unit: u32 },
    /// Throws a potion away, by its place among those carried.
    Discard { potion: u32 },
    /// Drinks a tonic (roadmap 63), by its place among the potions carried.
    Drink { potion: u32 },
    /// Puts a unit on a square of the two ranks; a unit standing there takes its square.
    Place { unit: u32, slot: u32 },
    /// Three units of the piece `piece` become one stronger unit, where the mode lets them.
    Merge { piece: String },
    /// A run that was won goes on without a last act.
    Continue,
    /// Raises the stake of the battle that waits, where the mode lets it: the enemy is drawn anew
    /// and stronger, and worth more.
    Raise,
    /// What follows is of roadmap 67. The shop shows other wares, for a price that rises.
    Restock,
    /// Sells a potion at a shop, by its place among those carried.
    Sell { potion: u32 },
    /// Passes the battle that waits by for the gift of its detour.
    Detour,
}

/// How a battle ended, as the host saw it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fought {
    Won,
    Lost,
    Drawn,
}

impl Fought {
    /// The same game, as the other side saw it end.
    pub fn reversed(self) -> Fought {
        match self {
            Fought::Won => Fought::Lost,
            Fought::Lost => Fought::Won,
            Fought::Drawn => Fought::Drawn,
        }
    }
}

/// What a run begins with.
#[derive(Debug, Clone, Copy)]
pub struct Start<'a> {
    pub mode: &'a str,
    pub warband: &'a str,
    pub seed: u32,
    /// How many curses it bears, in their order (roadmap 60).
    pub level: u8,
    /// The perks the player brings.
    pub perks: &'a [String],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub result: Fought,
    /// The pieces of the player left on the board, by their ids in the game.
    pub survivors: Vec<String>,
    /// Enemy pieces taken.
    pub taken: u32,
    /// Potions used, by their ids.
    pub used: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub mode: String,
    pub warband: String,
    pub seed: u32,
    /// The mode has a last act, and this run goes on past it (roadmap 55).
    #[serde(default)]
    pub endless: bool,
    /// Random draws made so far.
    step: u32,
    /// From 1.
    pub act: u8,
    /// Floors of the act entered so far.
    pub floor: u8,
    /// The step of that floor the run stands on.
    pub at: Option<u8>,
    /// The floors of the act, each with its steps.
    pub map: Vec<Vec<Node>>,
    pub roster: Vec<Unit>,
    next_unit: u32,
    pub relics: Vec<String>,
    pub potions: Vec<String>,
    pub gold: u32,
    pub lives: u8,
    pub max_lives: u8,
    pub stage: Stage,
    pub notes: Vec<Note>,
    pub stats: Stats,
    /// Events met so far, and the last enemy fought: neither comes twice in a row.
    seen: Vec<String>,
    last_foe: String,
    /// The level the run was begun at (roadmap 60): it bears that many curses, in their order.
    #[serde(default)]
    pub level: u8,
    /// The curses it bears: those of its level, then those its mode drew.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curses: Vec<String>,
    /// The perks the player brought.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub perks: Vec<String>,
    /// Percent the curses add to the score.
    #[serde(default)]
    pub heat: u32,
    /// The table of a league: the player first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<Standing>,
    /// What follows is of roadmap 67. The races and classes the leader joined, besides its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allies: Vec<String>,
    /// Things a shop gives for nothing, one for each.
    #[serde(default)]
    pub coupons: u8,
    /// Gold paid out after the next boss is beaten.
    #[serde(default)]
    pub pledged: u32,
    /// The act a relic last kept a battle lost from costing a life in; 0: none yet.
    #[serde(default)]
    pub(crate) stood: u8,
}

pub(crate) fn shuffle<T>(rng: &mut Rng, list: &mut [T]) {
    for last in (1..list.len()).rev() {
        list.swap(last, rng.index(last + 1));
    }
}

/// One of `open`, each given with its rarity: of the `rarity` wanted where there is one, else any.
pub(crate) fn one_of<'a, T>(
    rng: &mut Rng,
    rarity: Rarity,
    open: impl Iterator<Item = (Rarity, &'a T)>,
) -> Option<&'a T> {
    let open: Vec<(Rarity, &T)> = open.collect();
    let mut pool: Vec<&T> = open
        .iter()
        .filter(|(found, _)| *found == rarity)
        .map(|(_, entry)| *entry)
        .collect();
    if pool.is_empty() {
        pool = open.iter().map(|(_, entry)| *entry).collect();
    }
    (!pool.is_empty()).then(|| pool[rng.index(pool.len())])
}

/// Both names of a piece.
pub(crate) fn names(world: &World, id: &str) -> (String, String) {
    match world.piece(id) {
        Some(piece) if piece.name_en.is_empty() => (piece.name.clone(), piece.name.clone()),
        Some(piece) => (piece.name.clone(), piece.name_en.clone()),
        None => (id.to_string(), id.to_string()),
    }
}

/// How seldom a unit is offered, by what it costs.
pub fn unit_rarity(cost: u32) -> Rarity {
    match cost {
        0..=330 => Rarity::Common,
        331..=520 => Rarity::Uncommon,
        _ => Rarity::Rare,
    }
}

/// What a shop asks for `loot`, before any discount.
pub fn price_of(world: &World, loot: &Loot) -> u32 {
    let by_rarity = |rarity: Rarity, prices: [u32; 3]| match rarity {
        Rarity::Common => prices[0],
        Rarity::Uncommon => prices[1],
        Rarity::Rare | Rarity::Boss => prices[2],
    };
    match loot {
        Loot::Unit { piece } => (world.cost(piece) / 8).div_ceil(5).max(3) * 5,
        Loot::Relic { id } => by_rarity(
            world.data.relic(id).map_or(Rarity::Common, |relic| relic.rarity),
            [80, 120, 170],
        ),
        Loot::Potion { id } => by_rarity(
            world.data.potion(id).map_or(Rarity::Common, |potion| potion.rarity),
            [25, 40, 60],
        ),
        Loot::Gear { id } => by_rarity(
            world.data.gear(id).map_or(Rarity::Common, |gear| gear.rarity),
            [50, 75, 110],
        ),
        Loot::Mark { id } => by_rarity(
            world.data.mark(id).map_or(Rarity::Common, |mark| mark.rarity),
            [60, 90, 130],
        ),
        Loot::Medal { id } => by_rarity(
            world.data.medal(id).map_or(Rarity::Common, |medal| medal.rarity),
            [50, 80, 120],
        ),
        Loot::Gold { amount } => *amount,
        Loot::Life => 70,
    }
}

/// How strong an enemy of `kind` is on the `depth`-th floor of a run, in hundredths of a pawn.
fn strength(depth: u32, kind: NodeKind) -> u32 {
    let depth = depth.min(DEEPEST);
    let base = 900 + 160 * depth + DEEP_PACE * depth.saturating_sub(DEEP).pow(2);
    match kind {
        NodeKind::Elite => base * 125 / 100,
        NodeKind::Boss => base * 145 / 100,
        _ => base,
    }
}

impl Run {
    /// A new run of `mode` with the army `warband`, without curses or perks.
    pub fn begin(world: &World, mode: &str, warband: &str, seed: u32) -> Result<Run, String> {
        Run::start(
            world,
            &Start {
                mode,
                warband,
                seed,
                level: 0,
                perks: &[],
            },
        )
    }

    /// A new run.
    pub fn start(world: &World, start: &Start) -> Result<Run, String> {
        let (mode, warband, seed) = (start.mode, start.warband, start.seed);
        let rules = world.data.mode(mode).ok_or_else(|| format!("unknown mode '{mode}'"))?;
        let army = world
            .data
            .warbands_of(rules)
            .find(|entry| entry.id == warband)
            .ok_or_else(|| format!("the mode '{mode}' is not played with the army '{warband}'"))?;
        if rules.is_calendar() && (start.level > 0 || !start.perks.is_empty()) {
            return Err(format!(
                "the mode '{mode}' is the same run for everybody: it takes neither a level nor perks"
            ));
        }
        let level = usize::from(start.level);
        if level > world.data.curses.len() {
            return Err(format!(
                "there is no level {level}: the highest is {}",
                world.data.curses.len()
            ));
        }
        for (at, perk) in start.perks.iter().enumerate() {
            if world.data.perk(perk).is_none() {
                return Err(format!("unknown perk '{perk}'"));
            }
            if start.perks[..at].contains(perk) {
                return Err(format!("the perk '{perk}' is brought twice"));
            }
        }
        let mut run = Run {
            mode: mode.to_string(),
            warband: warband.to_string(),
            seed,
            endless: false,
            step: 0,
            act: 1,
            floor: 0,
            at: None,
            map: Vec::new(),
            roster: vec![Unit::new(0, &army.leader, LEADER_SLOT)],
            next_unit: 1,
            relics: Vec::new(),
            potions: army.potions.clone(),
            gold: rules.gold,
            lives: rules.lives,
            max_lives: rules.lives,
            stage: Stage::Path,
            notes: Vec::new(),
            stats: Stats::default(),
            seen: Vec::new(),
            last_foe: String::new(),
            level: start.level,
            curses: world.data.curses[..level]
                .iter()
                .map(|curse| curse.id.clone())
                .collect(),
            perks: start.perks.to_vec(),
            heat: 0,
            table: if rules.league {
                league::table(rules.rivals())
            } else {
                Vec::new()
            },
            allies: Vec::new(),
            coupons: 0,
            pledged: 0,
            stood: 0,
        };
        for unit in &army.units {
            run.enlist(world, unit)?;
        }
        for relic in &army.relics {
            run.gain_relic(world, relic);
        }
        run.potions.truncate(run.potion_slots(world));
        let mut rng = run.rng();
        run.map = map::draw(rules, &mut rng)?;
        if rules.draft > 0 {
            let mut groups = Vec::new();
            for _ in 0..rules.draft {
                let loot = run.pick_units(world, &mut rng, 3, 0);
                groups.push(Group { loot, taken: false });
            }
            run.stage = Stage::Reward { gold: 0, groups };
        }
        if rules.curses > 0 {
            let mut open: Vec<&str> = world
                .data
                .curses
                .iter()
                .map(|curse| curse.id.as_str())
                .filter(|id| !run.curses.iter().any(|borne| borne == id))
                .collect();
            shuffle(&mut rng, &mut open);
            let drawn = open.into_iter().take(usize::from(rules.curses));
            run.curses.extend(drawn.map(str::to_string));
        }
        let data = world.data;
        let curses = run.curses.iter().filter_map(|id| data.curse(id));
        run.heat = curses.clone().map(|curse| curse.heat).sum();
        let perks = run.perks.iter().filter_map(|id| data.perk(id));
        let brought: Vec<&RelicEffect> = curses
            .map(|curse| &curse.effect)
            .chain(perks.map(|perk| &perk.effect))
            .collect();
        for effect in brought {
            run.take_up(effect);
        }
        Ok(run)
    }

    /// The same run without a last act: it goes on until its last life is lost. A run of a mode
    /// that has no last act is one already, and a league ends with its last round.
    pub fn without_end(mut self, world: &World) -> Result<Run, String> {
        let rules = self.rules(world)?;
        if rules.league {
            return Err(format!(
                "the mode '{}' is a league: it ends with its last round",
                rules.id
            ));
        }
        self.endless = rules.acts != 0;
        Ok(self)
    }

    /// The act this run is won with; 0: none.
    pub(crate) fn last_act(&self, rules: &QuestModeDef) -> u8 {
        if self.endless { 0 } else { rules.acts }
    }

    /// Nothing comes after the act the run is in.
    fn is_last_act(&self, rules: &QuestModeDef) -> bool {
        let last = self.last_act(rules);
        last != 0 && self.act >= last
    }

    pub(crate) fn rng(&mut self) -> Rng {
        self.step = self.step.wrapping_add(1);
        Rng::new((u64::from(self.seed) << 32) | u64::from(self.step)).fork()
    }

    pub fn rules<'a>(&self, world: &World<'a>) -> Result<&'a QuestModeDef, String> {
        world
            .data
            .mode(&self.mode)
            .ok_or_else(|| format!("the mode '{}' of this run is gone", self.mode))
    }

    /// Everything that changes the rules of this run: its relics (what each does, what it costs and,
    /// for one that copies, what the first relic does that adds up), its curses and its perks.
    pub(crate) fn effects<'w>(&'w self, world: &'w World) -> impl Iterator<Item = &'w RelicEffect> {
        let data = world.data;
        let held = move || self.relics.iter().filter_map(move |id| data.relic(id));
        let copied = held().map(|relic| &relic.effect).find(|effect| effect.adds_up());
        let relics = held().flat_map(move |relic| {
            let copy = copied.filter(|_| relic.effect == RelicEffect::Copy);
            [Some(&relic.effect), relic.drawback.as_ref(), copy]
                .into_iter()
                .flatten()
        });
        let curses = self
            .curses
            .iter()
            .filter_map(|id| data.curse(id))
            .map(|curse| &curse.effect);
        let perks = self
            .perks
            .iter()
            .filter_map(|id| data.perk(id))
            .map(|perk| &perk.effect);
        relics.chain(curses).chain(perks)
    }

    /// Adds up what the relics, curses and perks of the run give, each asked by `of`.
    pub(crate) fn relic_sum(&self, world: &World, of: impl Fn(&RelicEffect) -> u32) -> u32 {
        self.effects(world).map(of).sum()
    }

    /// What `effect` changes at the moment the run gets it.
    fn take_up(&mut self, effect: &RelicEffect) {
        match effect {
            RelicEffect::MaxLives { lives } => {
                self.max_lives = self.max_lives.saturating_add(*lives);
                self.lives = self.lives.saturating_add(*lives);
            }
            RelicEffect::Frail { lives } => {
                self.max_lives = self.max_lives.saturating_sub(*lives).max(1);
                self.lives = self.lives.min(self.max_lives);
            }
            RelicEffect::StartGold { amount } => self.gold = self.gold.saturating_add(*amount),
            _ => {}
        }
    }

    /// The most units the army may have, its leader too.
    pub fn cap(&self, world: &World) -> usize {
        match self.rules(world).map(|rules| usize::from(rules.roster)) {
            Ok(0) | Err(_) => ROSTER,
            Ok(cap) => cap,
        }
    }

    /// What becomes of the units taken in a battle won: the rule of the mode, a step worse for
    /// each curse that says so.
    pub fn casualties_rule(&self, world: &World) -> Casualties {
        let rule = self.rules(world).map(|rules| rules.casualties).unwrap_or_default();
        let worse = self.relic_sum(world, |effect| u32::from(matches!(effect, RelicEffect::Grim)));
        match (rule, worse) {
            (rule, 0) => rule,
            (Casualties::None, 1) => Casualties::Wound,
            _ => Casualties::Death,
        }
    }

    /// A camp gives rest: no curse of the run forbids it.
    pub fn rests(&self, world: &World) -> bool {
        self.relic_sum(world, |effect| u32::from(matches!(effect, RelicEffect::NoRest))) == 0
    }

    /// The stake of the battle that waits may be raised.
    pub fn may_raise(&self, world: &World) -> bool {
        // A trial is not fought for spoils: there is nothing to raise.
        matches!(&self.stage, Stage::Battle(battle) if !battle.started && battle.stake < MAX_STAKE && battle.trial.is_none())
            && self.rules(world).is_ok_and(|rules| rules.stakes)
    }

    pub fn potion_slots(&self, world: &World) -> usize {
        POTION_SLOTS
            + self.relic_sum(world, |effect| match effect {
                RelicEffect::PotionSlots { slots } => u32::from(*slots),
                _ => 0,
            }) as usize
    }

    /// The wrong moves a puzzle of the way forgives.
    pub fn puzzle_tries(&self, world: &World) -> u8 {
        let more = self.relic_sum(world, |effect| match effect {
            RelicEffect::PuzzleTries { tries } => u32::from(*tries),
            _ => 0,
        });
        let tries = world.data.puzzles.as_ref().map_or(0, |rules| u32::from(rules.tries));
        u8::try_from(tries + more).unwrap_or(u8::MAX)
    }

    /// Moves that may be taken back in a battle: those the relics give and those of the medals of
    /// the units that fight, unless the enemy of the battle the run stands at forbids it.
    pub fn takebacks(&self, world: &World) -> u32 {
        let banned = |battle: &Battle| bans_of(world, self, battle).contains(&Ban::Takebacks);
        if self.battle().is_some_and(banned) {
            return 0;
        }
        let medals: u32 = self.medals(world).map(|medal| u32::from(medal.takebacks)).sum();
        medals
            + self.relic_sum(world, |effect| match effect {
                RelicEffect::Takebacks { moves } => u32::from(*moves),
                _ => 0,
            })
    }

    /// How many of what `count` names the run has.
    fn count(&self, world: &World, count: Count) -> u32 {
        let many = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        match count {
            Count::Bosses => self.stats.bosses,
            Count::Sides => self.stats.trials + self.stats.puzzles,
            Count::Relics => many(self.relics.len()),
            Count::Room => many(self.cap(world).saturating_sub(self.roster.len())),
            Count::Lost => self.stats.lost,
            Count::Detours => self.stats.detours,
            Count::Decorated => many(self.roster.iter().filter(|unit| unit.medal.is_some()).count()),
        }
    }

    /// What a shop asks of this run for `loot`: nothing while it holds a coupon.
    pub fn price(&self, world: &World, loot: &Loot) -> u32 {
        if self.coupons > 0 {
            return 0;
        }
        let off = self
            .relic_sum(world, |effect| match effect {
                RelicEffect::Discount { percent } => *percent,
                RelicEffect::Cheaper { loot: kind, percent } if loot.kind() == Some(*kind) => *percent,
                _ => 0,
            })
            .min(80);
        let dearer = self.relic_sum(world, |effect| match effect {
            RelicEffect::Dearer { percent } => *percent,
            _ => 0,
        });
        (price_of(world, loot) * (100 + dearer) / 100 * (100 - off)).div_ceil(100)
    }

    /// How many steps lie behind the one the run stands on, over all its acts.
    fn depth(&self) -> u32 {
        let floors = u32::try_from(self.map.len()).unwrap_or(u32::MAX);
        u32::from(self.act - 1) * floors + u32::from(self.floor.saturating_sub(1))
    }

    /// The kind of the step the run stands on.
    pub fn standing_on(&self) -> Option<NodeKind> {
        let floor = usize::from(self.floor).checked_sub(1)?;
        Some(self.map.get(floor)?.get(usize::from(self.at?))?.kind)
    }

    /// The steps of the next floor the run may take.
    pub fn reachable(&self) -> Vec<u8> {
        if self.stage != Stage::Path {
            return Vec::new();
        }
        let Some(next) = self.map.get(usize::from(self.floor)) else {
            return Vec::new();
        };
        match self.at {
            // The first floor of an act is entered anywhere.
            None => (0u8..).take(next.len()).collect(),
            Some(at) => usize::from(self.floor)
                .checked_sub(1)
                .and_then(|floor| self.map.get(floor)?.get(usize::from(at)))
                .map(|node| node.next.clone())
                .unwrap_or_default(),
        }
    }

    pub fn leader(&self, world: &World) -> Option<&Unit> {
        self.roster
            .iter()
            .find(|unit| world.piece(&unit.piece).is_some_and(|piece| piece.royal))
    }

    pub(crate) fn is_leader(&self, world: &World, unit: &Unit) -> bool {
        world.piece(&unit.piece).is_some_and(|piece| piece.royal)
    }

    /// The units that fight the next battle.
    pub fn fielded(&self) -> impl Iterator<Item = &Unit> {
        self.roster.iter().filter(|unit| !unit.wounded)
    }

    /// What the army costs, wounded units too.
    pub fn worth(&self, world: &World) -> u32 {
        self.roster.iter().map(|unit| world.cost(&unit.piece)).sum()
    }

    /// The first free square for `piece`: its own rank first, from the middle outwards.
    fn free_slot(&self, piece: &PieceDef) -> Option<u8> {
        let (first, then) = if is_front(piece) { (FRONT, BACK) } else { (BACK, FRONT) };
        first
            .into_iter()
            .chain(then)
            .find(|slot| self.roster.iter().all(|unit| unit.slot != *slot))
    }

    /// A unit of `piece` joins the army.
    fn enlist(&mut self, world: &World, piece: &str) -> Result<(), String> {
        let def = world.piece(piece).ok_or_else(|| format!("unknown piece '{piece}'"))?;
        let cap = self.cap(world);
        if self.roster.len() >= cap {
            return Err(format!("the army is full ({cap} units): dismiss a unit first"));
        }
        let slot = self
            .free_slot(def)
            .ok_or_else(|| "the army has no free square".to_string())?;
        self.roster.push(Unit::new(self.next_unit, piece, slot));
        self.next_unit += 1;
        Ok(())
    }

    fn gain_relic(&mut self, world: &World, id: &str) {
        if self.relics.iter().any(|held| held == id) {
            return;
        }
        if let Some(relic) = world.data.relic(id) {
            self.take_up(&relic.effect);
            if let Some(drawback) = &relic.drawback {
                self.take_up(drawback);
            }
        }
        self.relics.push(id.to_string());
    }

    pub(crate) fn note(&mut self, text: String, text_en: String) {
        self.notes.push(Note { text, text_en });
    }

    /// Gives `loot` to the run. `Err` leaves everything as it was.
    fn grant(&mut self, world: &World, loot: &Loot, unit: Option<u32>) -> Result<(), String> {
        match loot {
            Loot::Unit { piece } => self.enlist(world, piece),
            Loot::Relic { id } => {
                self.gain_relic(world, id);
                Ok(())
            }
            Loot::Potion { id } => {
                if self.potions.len() >= self.potion_slots(world) {
                    return Err("no room for another potion: throw one away first".to_string());
                }
                self.potions.push(id.clone());
                Ok(())
            }
            Loot::Gear { id } => {
                let unit = unit.ok_or_else(|| "name the unit that wears it".to_string())?;
                let gear = world.data.gear(id).ok_or_else(|| format!("unknown gear '{id}'"))?;
                let wearer = self
                    .roster
                    .iter_mut()
                    .find(|other| other.id == unit)
                    .ok_or_else(|| format!("there is no unit {unit}"))?;
                let piece = world
                    .piece(&wearer.piece)
                    .ok_or_else(|| format!("unknown piece '{}'", wearer.piece))?;
                if piece.royal {
                    return Err("the leader wears no gear".to_string());
                }
                if piece.traits.contains(&gear.emblem) {
                    return Err(format!("the {} is a {} already", piece.id, gear.emblem));
                }
                gear.worn_by(piece, &|id| world.piece(id))
                    .validate()
                    .map_err(|error| format!("the {} cannot wear that: {error}", piece.id))?;
                wearer.gear = Some(id.clone());
                Ok(())
            }
            Loot::Mark { id } => {
                let unit = unit.ok_or_else(|| "name the unit that bears it".to_string())?;
                let mark = world.data.mark(id).ok_or_else(|| format!("unknown mark '{id}'"))?;
                let bearer = self
                    .roster
                    .iter_mut()
                    .find(|other| other.id == unit)
                    .ok_or_else(|| format!("there is no unit {unit}"))?;
                let piece = world
                    .piece(&bearer.piece)
                    .ok_or_else(|| format!("unknown piece '{}'", bearer.piece))?;
                if !mark.suits(piece, world) {
                    return Err(format!("the {} gains nothing from that mark", piece.id));
                }
                bearer.mark = Some(id.clone());
                bearer.marked_for = 0;
                Ok(())
            }
            Loot::Medal { id } => self.decorate(world, id, unit),
            Loot::Gold { amount } => {
                self.gold = self.gold.saturating_add(*amount);
                Ok(())
            }
            Loot::Life => {
                if self.lives >= self.max_lives {
                    return Err("no life is missing".to_string());
                }
                self.lives += 1;
                Ok(())
            }
        }
    }

    /// The rarity of something offered: the further the run, the better; `lift` counts as so many
    /// acts more.
    pub(crate) fn roll_rarity(&self, rng: &mut Rng, lift: u8) -> Rarity {
        let [common, uncommon] = match self.act.saturating_add(lift) {
            0 | 1 => [70, 26],
            2 => [45, 40],
            3 => [25, 45],
            _ => [10, 45],
        };
        match rng.below(100) {
            roll if roll < common => Rarity::Common,
            roll if roll < common + uncommon => Rarity::Uncommon,
            _ => Rarity::Rare,
        }
    }

    /// The races and classes the army has two or more pieces of and tiers left to reach.
    fn begun_traits(&self, world: &World) -> Vec<String> {
        crate::battle::traits_of(world, self)
            .into_iter()
            .filter(|count| {
                let tiers = |def: &&TraitDef| usize::from(count.reached) < def.tiers.len();
                count.pieces.len() >= 2 && world.sources.traits.iter().filter(tiers).any(|def| def.id == count.id)
            })
            .map(|count| count.id)
            .collect()
    }

    /// `count` different units to choose from.
    pub(crate) fn pick_units(&self, world: &World, rng: &mut Rng, count: usize, lift: u8) -> Vec<Loot> {
        let mut chosen: Vec<&PieceDef> = Vec::new();
        let begun = self.begun_traits(world);
        let leaning = self
            .rules(world)
            .ok()
            .and_then(|rules| rules.leaning)
            .unwrap_or(LEANING);
        for _ in 0..count {
            let rarity = self.roll_rarity(rng, lift);
            let open = |piece: &&&PieceDef| !chosen.iter().any(|other| other.id == piece.id);
            let mut pool: Vec<&PieceDef> = world
                .pool()
                .iter()
                .filter(open)
                .filter(|piece| unit_rarity(piece_cost(piece)) == rarity)
                .copied()
                .collect();
            if pool.is_empty() {
                pool = world.pool().iter().filter(open).copied().collect();
            }
            // Now and then something that brings the army closer to a tier it has begun.
            if rng.below(100) < leaning {
                let brings = |piece: &&&PieceDef| {
                    !self.roster.iter().any(|unit| unit.piece == piece.id)
                        && piece.traits.iter().any(|id| begun.contains(id))
                };
                let closer: Vec<&PieceDef> = pool.iter().filter(brings).copied().collect();
                if !closer.is_empty() {
                    pool = closer;
                }
            }
            if pool.is_empty() {
                break;
            }
            chosen.push(pool[rng.index(pool.len())]);
        }
        chosen
            .into_iter()
            .map(|piece| Loot::Unit {
                piece: piece.id.clone(),
            })
            .collect()
    }

    /// `count` different relics the run does not have; gold where none is left. Bosses leave
    /// their own.
    pub(crate) fn pick_relics(&self, world: &World, rng: &mut Rng, count: usize, boss: bool) -> Vec<Loot> {
        let mut chosen: Vec<&str> = Vec::new();
        let mut loot = Vec::new();
        for _ in 0..count {
            let open: Vec<_> = world
                .data
                .relics
                .iter()
                .filter(|relic| !self.relics.contains(&relic.id) && !chosen.contains(&relic.id.as_str()))
                .collect();
            let wanted = if boss {
                Rarity::Boss
            } else {
                match rng.below(100) {
                    0..=54 => Rarity::Common,
                    55..=87 => Rarity::Uncommon,
                    _ => Rarity::Rare,
                }
            };
            let mut pool: Vec<_> = open.iter().filter(|relic| relic.rarity == wanted).collect();
            if pool.is_empty() {
                pool = open
                    .iter()
                    .filter(|relic| boss || relic.rarity != Rarity::Boss)
                    .collect();
            }
            if pool.is_empty() {
                // One purse stands for all the relics that are missing.
                let purse = Loot::Gold { amount: 60 };
                if !loot.contains(&purse) {
                    loot.push(purse);
                }
                continue;
            }
            let relic = pool[rng.index(pool.len())];
            chosen.push(&relic.id);
            loot.push(Loot::Relic { id: relic.id.clone() });
        }
        loot
    }

    fn pick_potion(&self, world: &World, rng: &mut Rng, taken: &[Loot]) -> Option<Loot> {
        let rarity = self.roll_rarity(rng, 0);
        let loot = |id: &String| Loot::Potion { id: id.clone() };
        let open = world
            .data
            .potions
            .iter()
            .filter(|potion| !taken.contains(&loot(&potion.id)));
        one_of(rng, rarity, open.map(|potion| (potion.rarity, potion))).map(|potion| loot(&potion.id))
    }

    fn pick_gear(&self, world: &World, rng: &mut Rng, taken: &[Loot]) -> Option<Loot> {
        let rarity = self.roll_rarity(rng, 0);
        let open = |id: &String| !taken.contains(&Loot::Gear { id: id.clone() });
        // There is an emblem for every race and class: they have a share of their own, or gear
        // would be little else. One of a race or class the army has begun comes before the others.
        if rng.below(100) < EMBLEMS {
            let mut pool: Vec<_> = world
                .data
                .gear
                .iter()
                .filter(|gear| !gear.emblem.is_empty() && open(&gear.id))
                .collect();
            let begun = self.begun_traits(world);
            if pool.iter().any(|gear| begun.contains(&gear.emblem)) {
                pool.retain(|gear| begun.contains(&gear.emblem));
            }
            if !pool.is_empty() {
                return Some(Loot::Gear {
                    id: pool[rng.index(pool.len())].id.clone(),
                });
            }
        }
        let mut pool: Vec<_> = world
            .data
            .gear
            .iter()
            .filter(|gear| gear.emblem.is_empty() && gear.rarity == rarity && open(&gear.id))
            .collect();
        if pool.is_empty() {
            pool = world.data.gear.iter().filter(|gear| open(&gear.id)).collect();
        }
        (!pool.is_empty()).then(|| Loot::Gear {
            id: pool[rng.index(pool.len())].id.clone(),
        })
    }

    fn pick_mark(&self, world: &World, rng: &mut Rng, taken: &[Loot]) -> Option<Loot> {
        let rarity = self.roll_rarity(rng, 0);
        let loot = |id: &String| Loot::Mark { id: id.clone() };
        let open = world.data.marks.iter().filter(|mark| !taken.contains(&loot(&mark.id)));
        one_of(rng, rarity, open.map(|mark| (mark.rarity, mark))).map(|mark| loot(&mark.id))
    }

    fn pick_medal(&self, world: &World, rng: &mut Rng, taken: &[Loot]) -> Option<Loot> {
        let rarity = self.roll_rarity(rng, 0);
        let loot = |id: &String| Loot::Medal { id: id.clone() };
        let open = world
            .data
            .medals
            .iter()
            .filter(|medal| !taken.contains(&loot(&medal.id)));
        one_of(rng, rarity, open.map(|medal| (medal.rarity, medal))).map(|medal| loot(&medal.id))
    }

    /// `count` things of `kind` to choose from.
    pub(crate) fn pick(&self, world: &World, rng: &mut Rng, kind: LootKind, count: usize, lift: u8) -> Vec<Loot> {
        let one_by_one = |rng: &mut Rng, next: &dyn Fn(&mut Rng, &[Loot]) -> Option<Loot>| {
            let mut loot = Vec::new();
            for _ in 0..count {
                let found = next(rng, &loot);
                loot.extend(found);
            }
            loot
        };
        match kind {
            LootKind::Unit => self.pick_units(world, rng, count, lift),
            LootKind::Relic => self.pick_relics(world, rng, count, false),
            LootKind::Potion => one_by_one(rng, &|rng, loot| self.pick_potion(world, rng, loot)),
            LootKind::Gear => one_by_one(rng, &|rng, loot| self.pick_gear(world, rng, loot)),
            LootKind::Mark => one_by_one(rng, &|rng, loot| self.pick_mark(world, rng, loot)),
            LootKind::Medal => one_by_one(rng, &|rng, loot| self.pick_medal(world, rng, loot)),
        }
    }

    /// Spoils of a battle: mostly units, now and then a potion or gear.
    pub(crate) fn pick_spoils(&self, world: &World, rng: &mut Rng, count: usize, lift: u8) -> Vec<Loot> {
        let mut loot: Vec<Loot> = Vec::new();
        for _ in 0..count {
            let next = match rng.below(100) {
                0..=54 => None,
                55..=79 => self.pick_potion(world, rng, &loot),
                _ => self.pick_gear(world, rng, &loot),
            };
            let next = next.or_else(|| {
                self.pick_units(world, rng, 4, lift)
                    .into_iter()
                    .find(|unit| !loot.contains(unit))
            });
            loot.extend(next);
        }
        loot
    }

    fn choices(&self, world: &World) -> usize {
        let more = self.relic_sum(world, |effect| u32::from(matches!(effect, RelicEffect::ExtraChoice)));
        let fewer = self.relic_sum(world, |effect| u32::from(matches!(effect, RelicEffect::FewerChoices)));
        (3 + more).saturating_sub(fewer).max(LEAST_CHOICES) as usize
    }

    /// The pieces `piece` may train into: up to three stronger ones, those of its family first.
    pub(crate) fn upgrades(&self, world: &World, rng: &mut Rng, piece: &str) -> Vec<String> {
        let mut found = self.stronger(world, piece);
        shuffle(rng, &mut found);
        let family = world.piece(piece).map(|own| own.family.as_str());
        found.sort_by_key(|other| Some(other.family.as_str()) != family);
        found.into_iter().take(3).map(|other| other.id.clone()).collect()
    }

    fn stronger<'a>(&self, world: &World<'a>, piece: &str) -> Vec<&'a PieceDef> {
        let cost = world.cost(piece);
        world
            .pool()
            .iter()
            .filter(|other| {
                let theirs = piece_cost(other);
                other.id != piece && !is_front(other) && theirs > cost + 40 && theirs <= cost + 300
            })
            .copied()
            .collect()
    }

    /// Whether the unit `unit` can train at a camp.
    pub fn can_train(&self, world: &World, unit: &Unit) -> bool {
        !self.is_leader(world, unit) && !self.stronger(world, &unit.piece).is_empty()
    }

    /// Plays `action`. `Err` leaves the run as it was.
    pub fn act(&mut self, world: &World, action: &Action) -> Result<(), String> {
        if *action == Action::Continue {
            let mut next = self.clone();
            next.notes.clear();
            next.go_on(world)?;
            *self = next;
            return Ok(());
        }
        if matches!(self.stage, Stage::Over { .. }) {
            return Err("the run is over".to_string());
        }
        if matches!(&self.stage, Stage::Battle(battle) if battle.started) {
            return Err("a battle is being fought: finish it first".to_string());
        }
        let mut next = self.clone();
        next.notes.clear();
        next.play(world, action)?;
        *self = next;
        Ok(())
    }

    fn play(&mut self, world: &World, action: &Action) -> Result<(), String> {
        match action {
            Action::Dismiss { unit } => {
                let at = self
                    .roster
                    .iter()
                    .position(|other| other.id == *unit)
                    .ok_or_else(|| format!("there is no unit {unit}"))?;
                if self.is_leader(world, &self.roster[at]) {
                    return Err("the leader does not leave its army".to_string());
                }
                if matches!(&self.stage, Stage::Upgrade { unit: training, .. } if training == unit) {
                    return Err("that unit is training".to_string());
                }
                self.roster.remove(at);
                Ok(())
            }
            Action::Discard { potion } => {
                let at = *potion as usize;
                if at >= self.potions.len() {
                    return Err(format!("there is no potion {potion}"));
                }
                self.potions.remove(at);
                Ok(())
            }
            Action::Drink { potion } => self.drink(world, *potion),
            Action::Place { unit, slot } => {
                let slot = u8::try_from(*slot)
                    .ok()
                    .filter(|slot| usize::from(*slot) < ROSTER)
                    .ok_or_else(|| format!("an army stands on the squares 0 to {}", ROSTER - 1))?;
                let from = self
                    .roster
                    .iter()
                    .find(|other| other.id == *unit)
                    .ok_or_else(|| format!("there is no unit {unit}"))?
                    .slot;
                for other in &mut self.roster {
                    if other.id == *unit {
                        other.slot = slot;
                    } else if other.slot == slot {
                        other.slot = from;
                    }
                }
                Ok(())
            }
            Action::Merge { piece } => self.merge(world, piece),
            Action::Raise => self.raise(world),
            // Played by `act`, which lets it through where the run is over.
            Action::Continue => self.go_on(world),
            Action::Go { node } => self.go(world, *node),
            Action::Take { group, index, unit } => {
                let Stage::Reward { groups, .. } = &self.stage else {
                    return Err("there is nothing to take".to_string());
                };
                let found = groups
                    .get(*group as usize)
                    .ok_or_else(|| format!("there is no group {group}"))?;
                if found.taken {
                    return Err("something of that group was taken already".to_string());
                }
                let loot = found
                    .loot
                    .get(*index as usize)
                    .ok_or_else(|| format!("that group has no choice {index}"))?
                    .clone();
                self.grant(world, &loot, *unit)?;
                if let Stage::Reward { groups, .. } = &mut self.stage {
                    groups[*group as usize].taken = true;
                    if groups.iter().all(|group| group.taken) {
                        self.onward(world)?;
                    }
                }
                Ok(())
            }
            Action::Restock => self.restock(world),
            Action::Sell { potion } => self.sell(world, *potion),
            Action::Detour => self.take_detour(world),
            Action::Buy { index, unit } => {
                let Stage::Shop { stock, .. } = &self.stage else {
                    return Err("there is no shop here".to_string());
                };
                let ware = stock
                    .get(*index as usize)
                    .ok_or_else(|| format!("the shop has no ware {index}"))?;
                if ware.sold {
                    return Err("that was sold already".to_string());
                }
                let loot = ware.loot.clone();
                let price = self.price(world, &loot);
                if self.gold < price {
                    return Err(format!("that costs {price} gold, and the run has {}", self.gold));
                }
                self.grant(world, &loot, *unit)?;
                self.gold -= price;
                // What cost nothing was paid for with a coupon.
                self.coupons = self.coupons.saturating_sub(1);
                if let Stage::Shop { stock, .. } = &mut self.stage {
                    // Lives are sold as long as one is missing.
                    stock[*index as usize].sold = loot != Loot::Life;
                }
                Ok(())
            }
            Action::Camp { option, unit } => self.camp(world, option, *unit),
            Action::Answer { option } => self.answer(world, *option),
            Action::Promote { index } => {
                let Stage::Upgrade { unit, options } = &self.stage else {
                    return Err("no unit is training".to_string());
                };
                let piece = options
                    .get(*index as usize)
                    .ok_or_else(|| format!("there is no choice {index}"))?
                    .clone();
                let unit = *unit;
                self.promote(world, unit, &piece);
                self.onward(world)
            }
            Action::Next => match self.stage {
                Stage::Reward { .. }
                | Stage::Shop { .. }
                | Stage::Camp
                | Stage::Upgrade { .. }
                | Stage::Puzzle { .. } => self.onward(world),
                _ => Err("there is nothing to leave here".to_string()),
            },
        }
    }

    /// Whether a run that was won may go on without a last act. A league ends with its last round.
    pub fn may_go_on(&self) -> bool {
        self.stage == Stage::Over { won: true } && !self.endless && self.table.is_empty()
    }

    /// The battle that waits is drawn anew for a higher stake.
    fn raise(&mut self, world: &World) -> Result<(), String> {
        if !self.may_raise(world) {
            return Err(format!(
                "a stake is raised before a battle, {MAX_STAKE} times at most, in a mode that has stakes"
            ));
        }
        let Stage::Battle(battle) = &self.stage else {
            return Err("no battle is waiting".to_string());
        };
        let (kind, foe, tries, stake) = (battle.kind, battle.foe.clone(), battle.tries, battle.stake);
        let detour = battle.detour.clone();
        let plan = Plan {
            kind,
            foe: Some(&foe),
            stake: stake + 1,
            trial: None,
        };
        let mut fresh = self.plan_battle(world, &plan)?;
        fresh.tries = tries;
        fresh.detour = detour;
        self.stage = Stage::Battle(Box::new(fresh));
        self.note(
            "Đã nâng cược: kẻ địch mạnh hơn, chiến lợi phẩm lớn hơn.".to_string(),
            "The stake is raised: a stronger enemy, and better spoils.".to_string(),
        );
        Ok(())
    }

    /// The last step is done. A run is won by getting there; a league by leading its table.
    fn end(&mut self) {
        let won = self.table.is_empty() || league::leads(&self.table);
        if !self.table.is_empty() {
            if won {
                self.note(
                    "Vô địch! Bạn đứng đầu bảng khi giải đấu khép lại.".to_string(),
                    "Champion! You lead the table as the league ends.".to_string(),
                );
            } else {
                self.note(
                    "Giải đấu khép lại: bạn không đứng đầu bảng.".to_string(),
                    "The league is over: you do not lead the table.".to_string(),
                );
            }
        }
        self.stage = Stage::Over { won };
    }

    /// The army of the player as an enemy fields it: the fit units on their squares, as the pieces
    /// they are without what they wear, around the leader of `foe`.
    fn shadow(&self, world: &World, foe: &FoeDef) -> Vec<Placed> {
        self.fielded()
            .map(|unit| Placed {
                slot: unit.slot,
                piece: if self.is_leader(world, unit) {
                    foe.leader.clone()
                } else {
                    unit.piece.clone()
                },
            })
            .collect()
    }

    /// The run was won and goes on: it has no last act any more, and what the last boss left behind
    /// is taken before the next act.
    fn go_on(&mut self, world: &World) -> Result<(), String> {
        if !self.may_go_on() {
            return Err("only a run that was won goes on, and only once".to_string());
        }
        self.endless = true;
        let mut rng = self.rng();
        let groups = self.boss_spoils(world, &mut rng);
        self.note(
            "Hành trình đi tiếp: không còn hồi cuối, đi tới khi hết mạng.".to_string(),
            "The run goes on: there is no last act any more, only the last life.".to_string(),
        );
        self.stage = Stage::Reward { gold: 0, groups };
        Ok(())
    }

    /// What a boss leaves behind: its relics, and units seldom met.
    fn boss_spoils(&self, world: &World, rng: &mut Rng) -> Vec<Group> {
        let count = self.choices(world);
        vec![
            Group {
                loot: self.pick_relics(world, rng, count, true),
                taken: false,
            },
            Group {
                loot: self.pick_units(world, rng, count, 2),
                taken: false,
            },
        ]
    }

    /// The pieces three units of `piece` may merge into: those of its race or class first.
    fn merged<'a>(&self, world: &World<'a>, piece: &str) -> Vec<&'a PieceDef> {
        let Some(own) = world.piece(piece) else {
            return Vec::new();
        };
        let cost = piece_cost(own);
        let (low, high) = (cost * MERGED_COST.0 / 100, cost * MERGED_COST.1 / 100);
        let mut found: Vec<&PieceDef> = world
            .pool()
            .iter()
            .filter(|other| other.id != piece && (low..=high).contains(&piece_cost(other)))
            .copied()
            .collect();
        let kin = |other: &&PieceDef| other.traits.iter().any(|id| own.traits.contains(id));
        if found.iter().any(kin) {
            found.retain(kin);
        }
        found
    }

    /// The pieces the army has enough units of to merge, where the mode lets it.
    pub fn mergeable(&self, world: &World) -> Vec<String> {
        if !self.rules(world).is_ok_and(|rules| rules.merge) {
            return Vec::new();
        }
        let mut pieces: Vec<String> = Vec::new();
        for unit in &self.roster {
            let copies = self.roster.iter().filter(|other| other.piece == unit.piece).count();
            if copies >= MERGE
                && !pieces.contains(&unit.piece)
                && !self.is_leader(world, unit)
                && !self.merged(world, &unit.piece).is_empty()
            {
                pieces.push(unit.piece.clone());
            }
        }
        pieces
    }

    /// Three units of `piece` become one stronger unit on the square of the first, which keeps what
    /// it wears where the new piece can wear it.
    fn merge(&mut self, world: &World, piece: &str) -> Result<(), String> {
        if !self.mergeable(world).iter().any(|id| id == piece) {
            return Err(format!("three units of '{piece}' cannot be merged here"));
        }
        if let Stage::Upgrade { unit, .. } = &self.stage
            && self
                .roster
                .iter()
                .any(|other| other.id == *unit && other.piece == piece)
        {
            return Err("one of those units is training".to_string());
        }
        let mut rng = self.rng();
        let options = self.merged(world, piece);
        let better = options[rng.index(options.len())];
        let merging: Vec<u32> = self
            .roster
            .iter()
            .filter(|unit| unit.piece == piece)
            .take(MERGE)
            .map(|unit| unit.id)
            .collect();
        self.roster.retain(|unit| !merging[1..].contains(&unit.id));
        let (old, old_en) = names(world, piece);
        let (new, new_en) = names(world, &better.id);
        if let Some(first) = self.roster.iter_mut().find(|unit| unit.id == merging[0]) {
            first.piece.clone_from(&better.id);
            first.wounded = false;
            let fits = |gear: &String| {
                world.data.gear(gear).is_some_and(|gear| {
                    !better.traits.contains(&gear.emblem)
                        && gear.worn_by(better, &|id| world.piece(id)).validate().is_ok()
                })
            };
            first.gear = first.gear.take().filter(fits);
        }
        self.note(
            format!("Ba {old} hợp thành một {new}."),
            format!("Three {old_en}s merge into a {new_en}."),
        );
        Ok(())
    }

    /// The unit `unit` becomes a `piece`, and tells so.
    pub(crate) fn promote(&mut self, world: &World, unit: u32, piece: &str) {
        let Some(found) = self.roster.iter_mut().find(|other| other.id == unit) else {
            return;
        };
        let (old, old_en) = names(world, &found.piece);
        let (new, new_en) = names(world, piece);
        found.piece = piece.to_string();
        self.note(
            format!("{old} đã luyện thành {new}."),
            format!("The {old_en} trained into a {new_en}."),
        );
    }

    /// The way goes on after a step is done: the next floor, the next act, or the end.
    pub(crate) fn onward(&mut self, world: &World) -> Result<(), String> {
        if usize::from(self.floor) < self.map.len() {
            self.stage = Stage::Path;
            return Ok(());
        }
        let rules = self.rules(world)?;
        if self.is_last_act(rules) {
            self.end();
            return Ok(());
        }
        if self.endless && self.act == rules.acts {
            self.note(
                "Đã qua hồi cuối của chế độ này: từ đây kẻ địch chỉ mạnh thêm.".to_string(),
                "The last act of this mode is behind you: from here on the enemies only grow stronger.".to_string(),
            );
        }
        self.act = self.act.saturating_add(1);
        self.floor = 0;
        self.at = None;
        let mut rng = self.rng();
        self.map = map::draw(rules, &mut rng)?;
        self.stage = Stage::Path;
        self.note(
            format!("Hồi {} bắt đầu.", self.act),
            format!("Act {} begins.", self.act),
        );
        Ok(())
    }

    fn go(&mut self, world: &World, node: u32) -> Result<(), String> {
        if self.stage != Stage::Path {
            return Err("finish what is here before going on".to_string());
        }
        let node = u8::try_from(node)
            .ok()
            .filter(|node| self.reachable().contains(node))
            .ok_or_else(|| format!("the way does not lead to the step {node}"))?;
        let step = self.map[usize::from(self.floor)][usize::from(node)].clone();
        self.at = Some(node);
        self.floor += 1;
        self.stats.steps += 1;
        let mut rng = self.rng();
        match step.kind {
            NodeKind::Battle | NodeKind::Elite | NodeKind::Boss => {
                let plan = Plan {
                    kind: step.kind,
                    foe: step.foe.as_deref(),
                    stake: 0,
                    trial: None,
                };
                let mut battle = self.plan_battle(world, &plan)?;
                // Drawn after the battle itself (roadmap 67), and only where the mode has detours:
                // the battles of the other modes are what they were.
                if step.kind == NodeKind::Battle {
                    battle.detour = detour::draw(world, self.rules(world)?, &mut rng);
                }
                self.last_foe = battle.foe.clone();
                self.stage = Stage::Battle(Box::new(battle));
            }
            NodeKind::Trial => {
                // Not every trial is for every mode: one that counts what the enemy loses is not
                // fought where pieces are hidden.
                let rules = self.rules(world)?;
                let trials: Vec<&TrialDef> = world
                    .data
                    .trials
                    .iter()
                    .filter(|trial| world.offers_trial(rules, trial))
                    .collect();
                if trials.is_empty() {
                    return Err("there is no trial to meet".to_string());
                }
                let plan = Plan {
                    kind: NodeKind::Battle,
                    foe: None,
                    stake: 0,
                    trial: Some(trials[rng.index(trials.len())]),
                };
                let battle = self.plan_battle(world, &plan)?;
                self.last_foe = battle.foe.clone();
                self.stage = Stage::Battle(Box::new(battle));
            }
            NodeKind::Puzzle => {
                let rules = world
                    .data
                    .puzzles
                    .as_ref()
                    .ok_or_else(|| "there is no puzzle to meet".to_string())?;
                self.stage = Stage::Puzzle {
                    variant: rules.variants[rng.index(rules.variants.len())].clone(),
                    rating: rules
                        .per_step
                        .saturating_mul(self.depth())
                        .saturating_add(rules.rating)
                        .min(rules.most),
                    seed: u32::try_from(rng.next_u64() >> 32).unwrap_or(0),
                    wrong: 0,
                };
            }
            NodeKind::Shop => {
                self.stage = Stage::Shop {
                    stock: self.stock(world, &mut rng),
                    restocks: 0,
                };
            }
            NodeKind::Camp => self.stage = Stage::Camp,
            NodeKind::Event => {
                let mut open: Vec<&str> = world
                    .data
                    .events
                    .iter()
                    .map(|event| event.id.as_str())
                    .filter(|id| !self.seen.iter().any(|seen| seen == id))
                    .collect();
                if open.is_empty() {
                    // Every event was met: they come round again.
                    self.seen.clear();
                    open = world.data.events.iter().map(|event| event.id.as_str()).collect();
                }
                let id = open[rng.index(open.len())].to_string();
                self.seen.push(id.clone());
                self.stage = Stage::Event { id };
            }
            NodeKind::Treasure => {
                let gold = 30 + rng.below(31);
                self.gold = self.gold.saturating_add(gold);
                self.stats.gold += gold;
                let count = self.choices(world) - 1;
                let loot = self.pick_relics(world, &mut rng, count, false);
                self.stage = Stage::Reward {
                    gold,
                    groups: vec![Group { loot, taken: false }],
                };
            }
        }
        Ok(())
    }

    fn camp(&mut self, world: &World, option: &str, unit: Option<u32>) -> Result<(), String> {
        if self.stage != Stage::Camp {
            return Err("there is no camp here".to_string());
        }
        let mut rng = self.rng();
        match option {
            "rest" => {
                if !self.rests(world) {
                    return Err("a curse of this run lets nobody rest".to_string());
                }
                let wounded = self.roster.iter().any(|unit| unit.wounded);
                if self.lives >= self.max_lives && !wounded {
                    return Err("nobody needs a rest".to_string());
                }
                self.lives = (self.lives + 1).min(self.max_lives);
                for unit in &mut self.roster {
                    unit.wounded = false;
                }
                self.note(
                    "Cả đội nghỉ ngơi: hồi một mạng, mọi quân bị thương khỏe lại.".to_string(),
                    "The army rests: a life comes back and the wounded are fit again.".to_string(),
                );
                self.onward(world)
            }
            "train" => {
                let unit = unit.ok_or_else(|| "name the unit that trains".to_string())?;
                let found = self
                    .roster
                    .iter()
                    .find(|other| other.id == unit)
                    .ok_or_else(|| format!("there is no unit {unit}"))?;
                if self.is_leader(world, found) {
                    return Err("the leader does not train".to_string());
                }
                let options = self.upgrades(world, &mut rng, &found.piece);
                if options.is_empty() {
                    return Err("that unit has nothing stronger to become".to_string());
                }
                self.stage = Stage::Upgrade { unit, options };
                Ok(())
            }
            "brew" => {
                let potion = self
                    .pick_potion(world, &mut rng, &[])
                    .ok_or_else(|| "there is nothing to brew".to_string())?;
                self.grant(world, &potion, None)?;
                if let Loot::Potion { id } = &potion
                    && let Some(def) = world.data.potion(id)
                {
                    self.note(
                        format!("Đã pha được: {}.", def.name),
                        format!("Brewed: {}.", def.name_en),
                    );
                }
                self.onward(world)
            }
            "muster" => {
                let recruits: Vec<&PieceDef> = world
                    .pool()
                    .iter()
                    .filter(|piece| is_front(piece) && piece_cost(piece) <= 130)
                    .copied()
                    .collect();
                if recruits.is_empty() {
                    return Err("nobody answers the call".to_string());
                }
                let piece = recruits[rng.index(recruits.len())];
                self.enlist(world, &piece.id)?;
                let (name, name_en) = names(world, &piece.id);
                self.note(
                    format!("{name} gia nhập đội quân."),
                    format!("A {name_en} joins the army."),
                );
                self.onward(world)
            }
            _ => Err(format!("a camp has no '{option}'")),
        }
    }

    fn answer(&mut self, world: &World, option: u32) -> Result<(), String> {
        let Stage::Event { id } = &self.stage else {
            return Err("nobody asked anything".to_string());
        };
        let event = world
            .data
            .event(id)
            .ok_or_else(|| format!("the event '{id}' is gone"))?;
        let chosen = event
            .options
            .get(option as usize)
            .ok_or_else(|| format!("there is no answer {option}"))?;
        if self.gold < chosen.gold {
            return Err(format!(
                "that costs {} gold, and the run has {}",
                chosen.gold, self.gold
            ));
        }
        self.gold -= chosen.gold;
        let groups = self.take_effects(world, &chosen.effects)?;
        if groups.is_empty() {
            self.onward(world)
        } else {
            self.stage = Stage::Reward { gold: 0, groups };
            Ok(())
        }
    }

    /// Drinks the tonic carried at `at` (roadmap 63): what it does happens at once.
    fn drink(&mut self, world: &World, at: u32) -> Result<(), String> {
        if matches!(self.stage, Stage::Upgrade { .. }) {
            return Err("a unit is training: say what it becomes first".to_string());
        }
        let tonic = self
            .potions
            .get(at as usize)
            .and_then(|id| world.data.potion(id))
            .ok_or_else(|| format!("there is no potion {at}"))?;
        if !tonic.is_tonic() {
            return Err(format!("'{}' is used in a battle", tonic.id));
        }
        if tonic.drink.iter().all(|effect| self.is_idle(world, effect)) {
            return Err(format!("'{}' would change nothing now", tonic.id));
        }
        self.potions.remove(at as usize);
        // A tonic has no loot, so nothing is left to choose.
        self.take_effects(world, &tonic.drink).map(|_| ())
    }

    /// Whether `effect` would change nothing as the run stands.
    fn is_idle(&self, world: &World, effect: &EventEffect) -> bool {
        match effect {
            EventEffect::Life { .. } => self.lives >= self.max_lives,
            EventEffect::Heal => self.roster.iter().all(|unit| !unit.wounded),
            EventEffect::Upgrade => !self.roster.iter().any(|unit| self.can_train(world, unit)),
            EventEffect::Ally => self.ally_of(world).is_none(),
            EventEffect::DoubleGold { .. } | EventEffect::Broke => self.gold == 0,
            EventEffect::Engrave => self.roster.iter().all(|unit| unit.mark.is_some()),
            EventEffect::Decorate => self
                .roster
                .iter()
                .all(|unit| unit.medal.is_some() || self.is_leader(world, unit)),
            EventEffect::Clone => self.dearest(world).is_none(),
            EventEffect::Gold { .. }
            | EventEffect::Hurt { .. }
            | EventEffect::Wound { .. }
            | EventEffect::Lose
            | EventEffect::Recruit { .. }
            | EventEffect::Loot { .. }
            | EventEffect::Coupon
            | EventEffect::Pledge { .. } => false,
        }
    }

    /// What the answer to an event, or a tonic, does, one effect after the other; the groups are
    /// what it leaves to choose from. `Err`: an effect cannot happen, and the caller undoes the rest.
    pub(crate) fn take_effects(&mut self, world: &World, effects: &[EventEffect]) -> Result<Vec<Group>, String> {
        let mut rng = self.rng();
        let mut groups: Vec<Group> = Vec::new();
        for effect in effects {
            match effect {
                EventEffect::Gold { amount } => self.earn(*amount),
                EventEffect::DoubleGold { most } => self.earn(self.gold.min(*most)),
                EventEffect::Broke => {
                    self.gold = 0;
                    self.note("Mất hết vàng.".to_string(), "All the gold is gone.".to_string());
                }
                EventEffect::Coupon => {
                    self.coupons = self.coupons.saturating_add(1);
                    self.note(
                        "Món mua kế tiếp ở cửa hàng không mất tiền.".to_string(),
                        "The next thing bought at a shop costs nothing.".to_string(),
                    );
                }
                EventEffect::Pledge { amount } => {
                    self.pledged = self.pledged.saturating_add(*amount);
                    self.note(
                        format!("Hạ trùm kế tiếp sẽ được trả {amount} vàng."),
                        format!("{amount} gold will be paid once the next boss is beaten."),
                    );
                }
                EventEffect::Ally => self.ally(world),
                EventEffect::Engrave => self.engrave(world, &mut rng),
                EventEffect::Decorate => self.award(world, &mut rng),
                EventEffect::Clone => self.clone_dearest(world)?,
                EventEffect::Life { amount } => {
                    let before = self.lives;
                    self.lives = self.lives.saturating_add(*amount).min(self.max_lives);
                    let gained = self.lives - before;
                    self.note(format!("Hồi {gained} mạng."), format!("{gained} life restored."));
                }
                EventEffect::Hurt { lives } => {
                    let lost = (*lives).min(self.lives.saturating_sub(1));
                    self.lives -= lost;
                    self.note(format!("Mất {lost} mạng."), format!("{lost} life lost."));
                }
                EventEffect::Wound { units } => self.wound(world, &mut rng, *units),
                EventEffect::Lose => self.lose_cheapest(world),
                EventEffect::Heal => {
                    for unit in &mut self.roster {
                        unit.wounded = false;
                    }
                    self.note(
                        "Mọi quân bị thương khỏe lại.".to_string(),
                        "The wounded are fit again.".to_string(),
                    );
                }
                EventEffect::Upgrade => {
                    let mut able: Vec<(u32, String)> = self
                        .roster
                        .iter()
                        .filter(|unit| self.can_train(world, unit))
                        .map(|unit| (unit.id, unit.piece.clone()))
                        .collect();
                    shuffle(&mut rng, &mut able);
                    if let Some((unit, piece)) = able.first()
                        && let Some(better) = self.upgrades(world, &mut rng, piece).first()
                    {
                        self.promote(world, *unit, better);
                    }
                }
                EventEffect::Recruit { lift } => self.recruit(world, &mut rng, *lift)?,
                EventEffect::Loot { loot, choices, rarity } => {
                    let lift = match rarity {
                        Some(Rarity::Rare | Rarity::Boss) => 2,
                        Some(Rarity::Uncommon) => 1,
                        _ => 0,
                    };
                    let loot = self.pick(world, &mut rng, *loot, usize::from(*choices).max(1), lift);
                    if !loot.is_empty() {
                        groups.push(Group { loot, taken: false });
                    }
                }
            }
        }
        Ok(groups)
    }

    /// Gold comes in, and is told.
    fn earn(&mut self, amount: u32) {
        self.gold = self.gold.saturating_add(amount);
        self.stats.gold += amount;
        self.note(format!("Nhận {amount} vàng."), format!("{amount} gold gained."));
    }

    /// The race or class the leader may join: the one the army has the most different pieces of,
    /// the first of them, that the leader is not one of yet.
    fn ally_of(&self, world: &World) -> Option<String> {
        let leader = self.leader(world).and_then(|unit| world.piece(&unit.piece))?;
        battle::traits_of(world, self)
            .into_iter()
            .filter(|count| !leader.traits.contains(&count.id) && !self.allies.contains(&count.id))
            .min_by_key(|count| std::cmp::Reverse(count.pieces.len()))
            .map(|count| count.id)
    }

    /// The leader joins that race or class for the rest of the run.
    fn ally(&mut self, world: &World) {
        let Some(id) = self.ally_of(world) else {
            return;
        };
        if let Some(def) = world.sources.traits.iter().find(|def| def.id == id) {
            self.note(
                format!("Thủ lĩnh kết minh với {}.", def.name),
                format!("The leader joins the {}.", def.name_en),
            );
        }
        self.allies.push(id);
    }

    /// A unit without a mark gets one the run draws for it, where a mark gives it anything.
    fn engrave(&mut self, world: &World, rng: &mut Rng) {
        let rarity = self.roll_rarity(rng, 0);
        let mut bare: Vec<usize> = (0..self.roster.len())
            .filter(|at| self.roster[*at].mark.is_none())
            .collect();
        shuffle(rng, &mut bare);
        for at in bare {
            let Some(piece) = world.piece(&self.roster[at].piece) else {
                continue;
            };
            let suiting = world.data.marks.iter().filter(|mark| mark.suits(piece, world));
            let Some(mark) = one_of(rng, rarity, suiting.map(|mark| (mark.rarity, mark))) else {
                continue;
            };
            self.roster[at].mark = Some(mark.id.clone());
            self.roster[at].marked_for = 0;
            let (name, name_en) = names(world, &piece.id);
            self.note(
                format!("{name} được khắc dấu ấn {}.", mark.name),
                format!("The {name_en} is engraved with the mark {}.", mark.name_en),
            );
            return;
        }
    }

    /// The dearest unit that is not the leader.
    fn dearest(&self, world: &World) -> Option<&Unit> {
        self.roster
            .iter()
            .filter(|unit| !self.is_leader(world, unit))
            .max_by_key(|unit| (world.cost(&unit.piece), std::cmp::Reverse(unit.id)))
    }

    /// Another unit of the piece of the dearest one joins the army, which must have room for it.
    fn clone_dearest(&mut self, world: &World) -> Result<(), String> {
        let piece = self
            .dearest(world)
            .map(|unit| unit.piece.clone())
            .ok_or_else(|| "the army has nobody but its leader".to_string())?;
        self.enlist(world, &piece)?;
        let (name, name_en) = names(world, &piece);
        self.note(
            format!("Một {name} nữa gia nhập đội quân."),
            format!("Another {name_en} joins the army."),
        );
        Ok(())
    }

    /// After a battle won: now and then a potion is found, where a relic says so and there is room.
    fn find_potion(&mut self, world: &World, rng: &mut Rng) {
        let chance = self.relic_sum(world, |effect| match effect {
            RelicEffect::FindPotion { percent } => *percent,
            _ => 0,
        });
        if chance == 0 || rng.below(100) >= chance || self.potions.len() >= self.potion_slots(world) {
            return;
        }
        if let Some(Loot::Potion { id }) = self.pick_potion(world, rng, &[])
            && let Some(potion) = world.data.potion(&id)
        {
            self.note(
                format!("Nhặt được: {}.", potion.name),
                format!("Found: {}.", potion.name_en),
            );
            self.potions.push(id);
        }
    }

    /// This many units, not the leader, sit out the next battle.
    fn wound(&mut self, world: &World, rng: &mut Rng, units: u8) {
        let mut fit: Vec<u32> = self
            .roster
            .iter()
            .filter(|unit| !unit.wounded && !self.is_leader(world, unit))
            .map(|unit| unit.id)
            .collect();
        shuffle(rng, &mut fit);
        for id in fit.into_iter().take(usize::from(units)) {
            if let Some(unit) = self.roster.iter_mut().find(|unit| unit.id == id) {
                unit.wounded = true;
                let (name, name_en) = names(world, &unit.piece);
                self.note(
                    format!("{name} bị thương, nghỉ trận tới."),
                    format!("The {name_en} is wounded and sits out the next battle."),
                );
            }
        }
    }

    /// The cheapest unit leaves for good.
    fn lose_cheapest(&mut self, world: &World) {
        let cheapest = self
            .roster
            .iter()
            .filter(|unit| !self.is_leader(world, unit))
            .min_by_key(|unit| (world.cost(&unit.piece), unit.id))
            .map(|unit| unit.id);
        if let Some(id) = cheapest
            && let Some(at) = self.roster.iter().position(|unit| unit.id == id)
        {
            let unit = self.roster.remove(at);
            let (name, name_en) = names(world, &unit.piece);
            self.note(
                format!("{name} rời đội quân."),
                format!("The {name_en} leaves the army."),
            );
        }
    }

    /// A unit the run draws joins the army, which must have room for it.
    fn recruit(&mut self, world: &World, rng: &mut Rng, lift: u8) -> Result<(), String> {
        let Some(Loot::Unit { piece }) = self.pick_units(world, rng, 1, lift).into_iter().next() else {
            return Err("there is nobody to join the army".to_string());
        };
        self.enlist(world, &piece)?;
        let (name, name_en) = names(world, &piece);
        self.note(
            format!("{name} gia nhập đội quân."),
            format!("A {name_en} joins the army."),
        );
        Ok(())
    }

    /// The fight of the step the run just took: who, where, and with what army. A trial is fought
    /// against an enemy of a plain battle, where two armies meet.
    fn plan_battle(&mut self, world: &World, plan: &Plan) -> Result<Battle, String> {
        let Plan {
            kind,
            foe: named,
            stake,
            trial,
        } = *plan;
        let rules = self.rules(world)?;
        let grounds_of = |foe: &FoeDef, twist: &str, act: u8| {
            let mut grounds = world.grounds_of(rules, Some(foe), twist, act);
            if let Some(trial) = trial {
                grounds.retain(|ground| ground.takes_trial(trial));
            }
            grounds
        };
        let mut rng = self.rng();
        let act = self.act.min(LAST_TOLD_ACT);
        let foe: &FoeDef = match named {
            Some(id) => world.data.foe(id).ok_or_else(|| format!("unknown foe '{id}'"))?,
            None => {
                let fits = |foe: &&FoeDef, here: bool| {
                    foe.kind == kind
                        && !foe.named
                        && (!here || foe.acts.is_empty() || foe.acts.contains(&act))
                        // A trial has an end of its own, and an army of its own to beat.
                        && (trial.is_none() || foe.fights_trials())
                        && !grounds_of(foe, "", u8::MAX).is_empty()
                };
                let mut met: Vec<&FoeDef> = world.data.foes.iter().filter(|foe| fits(foe, true)).collect();
                if met.is_empty() {
                    met = world.data.foes.iter().filter(|foe| fits(foe, false)).collect();
                }
                if met.len() > 1 {
                    met.retain(|foe| foe.id != self.last_foe);
                }
                if met.is_empty() {
                    return Err(format!("the mode '{}' has no enemy for this step", rules.id));
                }
                met[rng.index(met.len())]
            }
        };
        // An enemy without rules of its own fights under one the mode draws for the battle.
        let twists: Vec<&str> = rules
            .twists
            .iter()
            .map(String::as_str)
            .filter(|twist| foe.rules.is_empty() && !grounds_of(foe, twist, u8::MAX).is_empty())
            .collect();
        let twist = if twists.is_empty() {
            ""
        } else {
            twists[rng.index(twists.len())]
        };
        let mut grounds = grounds_of(foe, twist, self.act);
        if grounds.is_empty() {
            grounds = grounds_of(foe, twist, u8::MAX);
        }
        let total: u32 = grounds.iter().map(|ground| ground.def.weight).sum();
        let mut roll = rng.below(total);
        let ground = grounds
            .iter()
            .find(|ground| {
                let found = roll < ground.def.weight;
                roll = roll.saturating_sub(ground.def.weight);
                found
            })
            .or(grounds.first())
            .ok_or_else(|| format!("the foe '{}' has no ground to fight on", foe.id))?;

        let depth = self.depth();
        let weaker = self
            .relic_sum(world, |effect| match effect {
                RelicEffect::EnemyBudget { percent } => *percent,
                RelicEffect::WeakerPer { count, percent, most } => (percent * self.count(world, *count)).min(*most),
                _ => 0,
            })
            .min(60);
        let stronger = u32::from(stake) * STAKE_BUDGET
            + self.relic_sum(world, |effect| match effect {
                RelicEffect::EnemyStronger { percent } => *percent,
                _ => 0,
            });
        let budget = strength(depth, kind) * foe.budget / 100 * rules.strength / 100 * (100 - weaker) / 100
            * (100 + stronger)
            / 100
            * trial.map_or(100, |trial| trial.budget)
            / 100;
        // The bot thinks a level deeper every three floors, and one more for an elite or a boss.
        let deep = depth.saturating_sub(DEEP);
        let usual = i32::try_from((depth / 3).min(3) + deep / DEEP_LEVEL).unwrap_or(i32::MAX / 2)
            + i32::from(kind != NodeKind::Battle)
            + i32::from(rules.level);
        let lower = self.relic_sum(world, |effect| match effect {
            RelicEffect::EnemyLevel { levels } => u32::from(*levels),
            _ => 0,
        });
        let higher = self.relic_sum(world, |effect| match effect {
            RelicEffect::EnemySmarter { levels } => u32::from(*levels),
            _ => 0,
        });
        let level = (usual + i32::from(foe.level) + i32::try_from(higher).unwrap_or(0)
            - i32::try_from(lower).unwrap_or(0))
        .clamp(0, 5);
        let sabotage = self.relic_sum(world, |effect| match effect {
            RelicEffect::Sabotage { pieces } => u32::from(*pieces),
            _ => 0,
        });

        // Where three armies meet, the two enemies have less each.
        let rivals = usize::from(ground.players.saturating_sub(2));
        let budget = if rivals > 0 { budget * RIVAL_SHARE / 100 } else { budget };
        let horde = foe.ranks == 3 || rules.horde;
        let mut last = None;
        for attempt in 0..TRIES {
            let mut armies: Vec<Vec<Placed>> = Vec::with_capacity(rivals + 1);
            for _ in 0..=rivals {
                let usual = if horde { budget * HORDE_SHARE / 100 } else { budget };
                let mut enemy = if foe.mirror {
                    self.shadow(world, foe)
                } else {
                    let mut enemy = battle::draw_army(world, foe, usual, &mut rng);
                    let unspent = usual.saturating_sub(battle::worth(world, &enemy));
                    let purse = unspent * deep.min(OFFICERS_FULL) / OFFICERS_FULL;
                    if purse > 0 {
                        battle::hire_officers(world, foe, purse, &mut enemy, &mut rng);
                    }
                    enemy
                };
                // Where the usual places leave a leader open to the first move, others are tried.
                if attempt >= TRIES / 4 {
                    battle::scramble(&mut enemy, &mut rng);
                }
                for _ in 0..sabotage {
                    // The front piece furthest from the middle goes first.
                    if let Some(at) = FRONT
                        .iter()
                        .rev()
                        .find_map(|slot| enemy.iter().position(|placed| placed.slot == *slot))
                        && enemy.iter().filter(|placed| placed.slot >= WIDTH).count() > 1
                    {
                        enemy.remove(at);
                    }
                }
                // A horde always has a third rank; any enemy gets one far down a run without end,
                // once its two ranks hold all they can.
                let reserve = if foe.mirror {
                    0
                } else if horde {
                    budget * (100 - HORDE_SHARE) / 100
                } else {
                    let left = budget.saturating_sub(battle::worth(world, &enemy));
                    left * deep.saturating_sub(OFFICERS_FULL).min(THIRD_RANK_FULL) / THIRD_RANK_FULL
                };
                if reserve > 0 {
                    battle::deepen(world, foe, reserve, &mut enemy, &mut rng);
                }
                armies.push(enemy);
            }
            let enemy = armies.remove(0);
            // A hunt is after the dearest piece that is not the leader.
            let quarry = enemy
                .iter()
                .filter(|placed| placed.piece != foe.leader)
                .max_by_key(|placed| (world.cost(&placed.piece), std::cmp::Reverse(&placed.piece)))
                .map_or(String::new(), |placed| placed.piece.clone());
            let battle = Battle {
                kind,
                foe: foe.id.clone(),
                arena: ground.def.id.clone(),
                seed: u32::try_from(rng.next_u64() >> 32).unwrap_or(0),
                enemy,
                others: armies,
                level: u8::try_from(level).unwrap_or(0),
                tries: 0,
                survive: foe.survive,
                started: false,
                moves: Vec::new(),
                taken_back: 0,
                synergy: true,
                deadline: match trial {
                    Some(trial) => trial.turns.saturating_add(self.relic_sum(world, |effect| match effect {
                        RelicEffect::TrialTurns { turns } => *turns,
                        _ => 0,
                    })),
                    None if foe.survive == 0 => rules.deadline,
                    None => 0,
                },
                stake,
                twist: twist.to_string(),
                trial: trial.map(|trial| Trial {
                    id: trial.id.clone(),
                    quarry: if trial.goal == TrialGoal::Hunt {
                        quarry
                    } else {
                        String::new()
                    },
                    met: false,
                }),
                detour: None,
            };
            if battle::compose(world, self, &battle).is_ok() {
                return Ok(battle);
            }
            last = Some(battle);
        }
        // The army of the player leaves no way: the battle waits until its units stand elsewhere,
        // and says why when it is started.
        last.ok_or_else(|| format!("no battle against '{}' could be set up", foe.id))
    }

    /// Draws the enemy of the battle the run stands at anew, when its game cannot be set up: the
    /// army changed since, or where it stands. `Err` says what is wrong with the game.
    pub fn rearm(&mut self, world: &World) -> Result<(), String> {
        let Stage::Battle(battle) = &self.stage else {
            return Err("no battle is waiting".to_string());
        };
        if battle.started {
            return Err("the battle is being fought".to_string());
        }
        let (kind, foe, tries, stake) = (battle.kind, battle.foe.clone(), battle.tries, battle.stake);
        let detour = battle.detour.clone();
        let trial = battle.trial.as_ref().and_then(|trial| world.data.trial(&trial.id));
        let problem = match battle::compose(world, self, battle) {
            Ok(_) => return Ok(()),
            Err(problem) => problem,
        };
        let plan = Plan {
            kind,
            foe: Some(&foe),
            stake,
            trial,
        };
        let mut fresh = self.plan_battle(world, &plan)?;
        fresh.tries = tries;
        fresh.detour = detour;
        let fits = battle::compose(world, self, &fresh).is_ok();
        self.stage = Stage::Battle(Box::new(fresh));
        if fits { Ok(()) } else { Err(problem) }
    }

    /// Brings a run read from a file up to the data of today: what was a mark before roadmap 67 and
    /// is a medal since is borne as one.
    pub fn renew(&mut self, world: &World) {
        let data = world.data;
        let moved = |mark: &String| data.mark(mark).is_none() && data.medal(mark).is_some();
        for unit in &mut self.roster {
            if unit.medal.is_none() && unit.mark.as_ref().is_some_and(&moved) {
                unit.medal = unit.mark.take();
            }
        }
    }

    /// Whether this run, read from a file, can go on with `world`: everything it names is still
    /// there. A run written with other data files is not gone on with.
    pub fn check(&self, world: &World) -> Result<(), String> {
        self.rules(world)?;
        let data = world.data;
        let missing = |what: &str, id: &str| Err(format!("the run names the {what} '{id}', which is gone"));
        if data.warband(&self.warband).is_none() {
            return missing("warband", &self.warband);
        }
        if self.leader(world).is_none() {
            return Err("the run has no leader".to_string());
        }
        for unit in &self.roster {
            if world.piece(&unit.piece).is_none() {
                return missing("piece", &unit.piece);
            }
            if let Some(gear) = unit.gear.as_deref().filter(|gear| data.gear(gear).is_none()) {
                return missing("gear", gear);
            }
            if let Some(mark) = unit.mark.as_deref().filter(|mark| data.mark(mark).is_none()) {
                return missing("mark", mark);
            }
            if let Some(medal) = unit.medal.as_deref().filter(|medal| data.medal(medal).is_none()) {
                return missing("medal", medal);
            }
            if usize::from(unit.slot) >= ROSTER {
                return Err(format!("unit {} stands outside the army", unit.id));
            }
        }
        if let Some(relic) = self.relics.iter().find(|id| data.relic(id).is_none()) {
            return missing("relic", relic);
        }
        if let Some(potion) = self.potions.iter().find(|id| data.potion(id).is_none()) {
            return missing("potion", potion);
        }
        if let Some(curse) = self.curses.iter().find(|id| data.curse(id).is_none()) {
            return missing("curse", curse);
        }
        if let Some(perk) = self.perks.iter().find(|id| data.perk(id).is_none()) {
            return missing("perk", perk);
        }
        let rivals = self.table.iter().filter(|standing| !standing.foe.is_empty());
        if let Some(rival) = rivals.into_iter().find(|standing| data.foe(&standing.foe).is_none()) {
            return missing("foe", &rival.foe);
        }
        match &self.stage {
            Stage::Battle(battle) => {
                if data.foe(&battle.foe).is_none() {
                    return missing("foe", &battle.foe);
                }
                let Some(ground) = battle::ground_of(world, battle) else {
                    return missing("arena", &battle.arena);
                };
                if let Some(detour) = battle.detour.as_deref().filter(|id| data.detour(id).is_none()) {
                    return missing("detour", detour);
                }
                if let Some(trial) = &battle.trial {
                    let Some(def) = data.trial(&trial.id) else {
                        return missing("trial", &trial.id);
                    };
                    // A file written by hand: the goal would be judged where pieces are hidden.
                    if !ground.takes_trial(def) {
                        return Err(format!(
                            "the trial '{}' is not fought on the ground '{}'",
                            trial.id, battle.arena
                        ));
                    }
                }
                let placed = battle.enemy.iter().chain(battle.others.iter().flatten());
                if let Some(placed) = placed.into_iter().find(|placed| world.piece(&placed.piece).is_none()) {
                    return missing("piece", &placed.piece);
                }
            }
            Stage::Event { id } if data.event(id).is_none() => return missing("event", id),
            Stage::Puzzle { .. } if data.puzzles.is_none() => return missing("puzzles of", "the way"),
            _ => {}
        }
        Ok(())
    }

    /// Gives the run up: it is lost where it stands.
    pub fn abandon(&mut self) {
        if !matches!(self.stage, Stage::Over { .. }) {
            self.note("Bạn đã bỏ cuộc.".to_string(), "You gave the run up.".to_string());
            self.stage = Stage::Over { won: false };
        }
    }

    /// The battle the run stands at.
    pub fn battle(&self) -> Option<&Battle> {
        match &self.stage {
            Stage::Battle(battle) => Some(battle),
            _ => None,
        }
    }

    pub fn battle_mut(&mut self) -> Option<&mut Battle> {
        match &mut self.stage {
            Stage::Battle(battle) => Some(battle),
            _ => None,
        }
    }

    /// The battle is over: what the run gains or loses by it.
    pub fn finish_battle(&mut self, world: &World, report: &Report) -> Result<(), String> {
        let Stage::Battle(battle) = &self.stage else {
            return Err("no battle is being fought".to_string());
        };
        let battle = battle.clone();
        let rules = self.rules(world)?;
        let mut rng = self.rng();
        self.notes.clear();
        // Who fought, before anybody comes back.
        let fought: Vec<u32> = self.fielded().map(|unit| unit.id).collect();
        for unit in &mut self.roster {
            unit.wounded = false;
        }
        // A potion is used up whatever the battle came to; the ones a relic lends are not.
        for used in &report.used {
            if let Some(at) = self.potions.iter().position(|held| held == used) {
                self.potions.remove(at);
            }
        }
        if let Some(trial) = &battle.trial {
            return self.finish_trial(world, trial, report, &fought, &mut rng);
        }
        // Lasting long enough is what such a battle asks.
        let result = match report.result {
            Fought::Drawn if battle.survive > 0 => Fought::Won,
            // What is not won in time is lost.
            Fought::Drawn if battle.deadline > 0 => Fought::Lost,
            other => other,
        };
        let league = !self.table.is_empty();
        if league {
            league::play_round(world, &mut self.table, &battle.foe, result, &mut rng);
        }
        match result {
            // A round of a league costs no life and is not played again.
            Fought::Lost if league => {
                self.note(
                    "Thua vòng này: không có điểm, không có chiến lợi phẩm.".to_string(),
                    "This round is lost: no points, and no spoils.".to_string(),
                );
                self.onward(world)
            }
            Fought::Lost => {
                if !self.is_spared(world, &fought) {
                    self.lives = self.lives.saturating_sub(1);
                    if self.lives == 0 {
                        self.stage = Stage::Over { won: false };
                        self.note(
                            "Thủ lĩnh đã ngã xuống. Cuộc hành trình kết thúc.".to_string(),
                            "The leader has fallen. The run is over.".to_string(),
                        );
                        return Ok(());
                    }
                    self.note(
                        format!("Thua trận: mất một mạng, còn {}.", self.lives),
                        format!("Battle lost: a life is gone, {} left.", self.lives),
                    );
                }
                self.again(battle, &mut rng);
                Ok(())
            }
            Fought::Drawn if battle.kind == NodeKind::Boss && !league => {
                self.note(
                    "Bất phân thắng bại: trùm vẫn chặn đường.".to_string(),
                    "A draw: the boss still bars the way.".to_string(),
                );
                self.again(battle, &mut rng);
                Ok(())
            }
            Fought::Drawn => {
                self.note(
                    "Bất phân thắng bại: không có chiến lợi phẩm.".to_string(),
                    "A draw: there are no spoils.".to_string(),
                );
                self.onward(world)
            }
            Fought::Won => {
                let taken = self.casualties(world, &fought, &report.survivors);
                let flawless = taken.is_empty();
                let feats = self.feats_done(world, battle.kind, &fought, &taken);
                // A unit with a brittle mark is gone for good, whatever would bring it back: unless
                // the enemy forbade marks, and it fought without.
                let marks = !bans_of(world, self, &battle).contains(&Ban::Marks);
                let is_brittle = |unit: &Unit| {
                    let mark = unit.mark.as_deref().and_then(|id| world.data.mark(id));
                    marks && taken.contains(&unit.id) && mark.is_some_and(|mark| mark.brittle)
                };
                let before = self.roster.len();
                self.roster.retain(|unit| !is_brittle(unit));
                let broken = before - self.roster.len();
                if broken > 0 {
                    self.stats.lost += u32::try_from(broken).unwrap_or(0);
                    self.note(
                        format!("{broken} quân mang dấu ấn dễ vỡ đã mất hẳn."),
                        format!("{broken} unit(s) with a brittle mark are gone for good."),
                    );
                }
                // A lasting medal brings its unit back before anybody else is seen to.
                let mut fallen: Vec<u32> = taken
                    .iter()
                    .copied()
                    .filter(|id| self.roster.iter().any(|unit| unit.id == *id) && !self.is_lasting(world, *id))
                    .collect();
                let spared = self.relic_sum(world, |effect| match effect {
                    RelicEffect::Medic { units } => u32::from(*units),
                    _ => 0,
                }) as usize;
                // The dearest units are the ones the medic saves.
                fallen.sort_by_key(|id| {
                    let cost = self
                        .roster
                        .iter()
                        .find(|unit| unit.id == *id)
                        .map_or(0, |unit| world.cost(&unit.piece));
                    std::cmp::Reverse(cost)
                });
                let fallen: Vec<u32> = fallen.into_iter().skip(spared).collect();
                let casualties = self.casualties_rule(world);
                match casualties {
                    Casualties::None => {}
                    Casualties::Wound => {
                        for unit in &mut self.roster {
                            unit.wounded = fallen.contains(&unit.id);
                        }
                        if !fallen.is_empty() {
                            self.note(
                                format!("{} quân bị thương, nghỉ trận tới.", fallen.len()),
                                format!("{} unit(s) wounded: they sit out the next battle.", fallen.len()),
                            );
                        }
                    }
                    Casualties::Death => {
                        self.roster.retain(|unit| !fallen.contains(&unit.id));
                        if !fallen.is_empty() {
                            self.note(
                                format!("{} quân đã hy sinh.", fallen.len()),
                                format!("{} unit(s) fell for good.", fallen.len()),
                            );
                        }
                    }
                }
                if casualties != Casualties::None {
                    self.stats.lost += u32::try_from(fallen.len()).unwrap_or(0);
                }
                self.stats.battles += 1;
                match battle.kind {
                    NodeKind::Elite => self.stats.elites += 1,
                    NodeKind::Boss => self.stats.bosses += 1,
                    _ => {}
                }

                let base = match battle.kind {
                    NodeKind::Elite => 40 + rng.below(16),
                    NodeKind::Boss => 90 + rng.below(21),
                    _ => 20 + rng.below(11),
                };
                let mut gold = base;
                for effect in self.effects(world) {
                    gold += match effect {
                        RelicEffect::GoldPerWin { amount } => *amount,
                        RelicEffect::GoldPercent { percent } => base * percent / 100,
                        RelicEffect::Bounty { amount } => amount * report.taken,
                        RelicEffect::Flawless { amount } if flawless => *amount,
                        RelicEffect::Interest { percent, most } => (self.gold * percent / 100).min(*most),
                        RelicEffect::GoldPer { count, amount } => amount * self.count(world, *count),
                        _ => 0,
                    };
                }
                gold += self.medal_gold(world, &fought, report.taken);
                let poorer = self
                    .relic_sum(world, |effect| match effect {
                        RelicEffect::Poorer { percent } => *percent,
                        _ => 0,
                    })
                    .min(90);
                let gold = gold * (100 + u32::from(battle.stake) * STAKE_GOLD) / 100 * (100 - poorer) / 100;
                self.gold = self.gold.saturating_add(gold);
                self.stats.gold += gold;
                if battle.kind == NodeKind::Boss
                    && self.relic_sum(world, |effect| u32::from(matches!(effect, RelicEffect::BossHeal))) > 0
                    && self.lives < self.max_lives
                {
                    self.lives += 1;
                }
                if battle.kind == NodeKind::Boss && self.pledged > 0 {
                    let paid = std::mem::take(&mut self.pledged);
                    self.gold = self.gold.saturating_add(paid);
                    self.stats.gold += paid;
                    self.note(
                        format!("Lời hứa được trả: {paid} vàng."),
                        format!("The pledge is paid: {paid} gold."),
                    );
                }
                self.count_battle(world, &fought, &mut rng);

                let last_step = usize::from(self.floor) >= self.map.len();
                if last_step && self.is_last_act(rules) {
                    self.end();
                    if !league {
                        self.note(
                            "Chiến thắng! Cuộc hành trình đã hoàn thành.".to_string(),
                            "Victory! The run is complete.".to_string(),
                        );
                    }
                    return Ok(());
                }
                let count = self.choices(world);
                // A raised stake brings spoils met further on, and at its highest a relic more.
                let lift = battle.stake;
                let mut groups = match battle.kind {
                    NodeKind::Boss => self.boss_spoils(world, &mut rng),
                    NodeKind::Elite => vec![
                        Group {
                            loot: self.pick_spoils(world, &mut rng, count, 1 + lift),
                            taken: false,
                        },
                        Group {
                            loot: self.pick_relics(world, &mut rng, count - 1, false),
                            taken: false,
                        },
                    ],
                    _ => vec![Group {
                        loot: self.pick_spoils(world, &mut rng, count, lift),
                        taken: false,
                    }],
                };
                if battle.stake >= MAX_STAKE {
                    groups.push(Group {
                        loot: self.pick_relics(world, &mut rng, count - 1, false),
                        taken: false,
                    });
                }
                // An elite and a boss leave a mark for a unit besides (roadmap 63): drawn last, so
                // that the spoils of the runs begun before are what they were.
                if matches!(battle.kind, NodeKind::Elite | NodeKind::Boss) {
                    let mut loot = self.pick(world, &mut rng, LootKind::Mark, count - 1, 0);
                    // And a medal among them (roadmap 67), drawn after the marks for the same reason.
                    loot.extend(self.pick(world, &mut rng, LootKind::Medal, 1, 0));
                    if !loot.is_empty() {
                        groups.push(Group { loot, taken: false });
                    }
                }
                self.find_potion(world, &mut rng);
                groups.extend(self.reward_feats(world, &feats));
                self.stage = Stage::Reward { gold, groups };
                Ok(())
            }
        }
    }

    /// Tells the trial that is being fought what the enemy has lost so far, each piece by the id of
    /// its kind: whether its goal is met now, which ends the game. A goal that is about the end of
    /// the game is judged when it is over.
    pub fn judge_trial(&mut self, world: &World, taken: &[String]) -> bool {
        let Some(trial) = self.battle_mut().and_then(|battle| battle.trial.as_mut()) else {
            return false;
        };
        let Some(def) = world.data.trial(&trial.id) else {
            return false;
        };
        trial.met = match def.goal {
            TrialGoal::Take { count } => taken.len() >= count as usize,
            TrialGoal::Worth { value } => taken.iter().map(|id| world.cost(id)).sum::<u32>() >= value,
            TrialGoal::Hunt => taken.contains(&trial.quarry),
            TrialGoal::Hold { .. } | TrialGoal::Slay => false,
        };
        trial.met
    }

    /// A trial is over: gold and something to choose where its goal was met, nothing otherwise. It
    /// was an exercise: no life is lost, and the units that fell in it are back.
    fn finish_trial(
        &mut self,
        world: &World,
        trial: &Trial,
        report: &Report,
        fought: &[u32],
        rng: &mut Rng,
    ) -> Result<(), String> {
        let def = world
            .data
            .trial(&trial.id)
            .ok_or_else(|| format!("the trial '{}' is gone", trial.id))?;
        let met = match (def.goal, report.result) {
            (_, Fought::Lost) => false,
            // Holding out is judged at the end, by who is still standing.
            (TrialGoal::Hold { losses }, Fought::Won | Fought::Drawn) => {
                self.casualties(world, fought, &report.survivors).len() <= losses as usize
            }
            (TrialGoal::Take { .. } | TrialGoal::Worth { .. } | TrialGoal::Hunt | TrialGoal::Slay, Fought::Won) => true,
            (TrialGoal::Take { .. } | TrialGoal::Worth { .. } | TrialGoal::Hunt | TrialGoal::Slay, Fought::Drawn) => {
                trial.met
            }
        };
        if !met {
            self.note(
                format!("Thử thách \"{}\" không đạt: không có phần thưởng.", def.name),
                format!("The trial \"{}\" was not met: there is no reward.", def.name_en),
            );
            return self.onward(world);
        }
        self.stats.trials += 1;
        self.gold = self.gold.saturating_add(def.gold);
        self.stats.gold += def.gold;
        self.note(
            format!("Đạt thử thách \"{}\": nhận {} vàng.", def.name, def.gold),
            format!("The trial \"{}\" is met: {} gold.", def.name_en, def.gold),
        );
        self.side_reward(world, rng, def.gold, def.loot)
    }

    /// After a trial or a puzzle: something of `loot` to choose where there is any, else the way
    /// goes on.
    fn side_reward(&mut self, world: &World, rng: &mut Rng, gold: u32, loot: Option<LootKind>) -> Result<(), String> {
        let count = (self.choices(world) - 1).max(SIDE_CHOICES);
        let loot = loot.map_or(Vec::new(), |kind| self.pick(world, rng, kind, count, 0));
        if loot.is_empty() {
            return self.onward(world);
        }
        self.stage = Stage::Reward {
            gold,
            groups: vec![Group { loot, taken: false }],
        };
        Ok(())
    }

    /// The host tells how a move of the puzzle the run stands at went: the move that solves it
    /// (`solved`), or a wrong one. A right move that does not end the puzzle is not told.
    pub fn answer_puzzle(&mut self, world: &World, solved: bool) -> Result<(), String> {
        let Stage::Puzzle { wrong, .. } = &mut self.stage else {
            return Err("the run is not at a puzzle".to_string());
        };
        let rules = world
            .data
            .puzzles
            .as_ref()
            .ok_or_else(|| "the puzzles of the way are gone".to_string())?;
        self.notes.clear();
        if solved {
            let mut rng = self.rng();
            self.stats.puzzles += 1;
            self.gold = self.gold.saturating_add(rules.gold);
            self.stats.gold += rules.gold;
            self.note(
                format!("Giải xong cờ thế: nhận {} vàng.", rules.gold),
                format!("The puzzle is solved: {} gold.", rules.gold),
            );
            return self.side_reward(world, &mut rng, rules.gold, rules.loot);
        }
        *wrong = wrong.saturating_add(1);
        let wrong = *wrong;
        if wrong <= self.puzzle_tries(world) {
            return Ok(());
        }
        self.note(
            "Sai quá số nước cho phép: cờ thế khép lại, không có phần thưởng.".to_string(),
            "Too many wrong moves: the puzzle is closed, and there is no reward.".to_string(),
        );
        self.onward(world)
    }

    /// The same enemy waits for another try, with another seed for its bot and the map.
    fn again(&mut self, mut battle: Box<Battle>, rng: &mut Rng) {
        battle.tries = battle.tries.saturating_add(1);
        battle.seed = u32::try_from(rng.next_u64() >> 32).unwrap_or(0);
        battle.started = false;
        battle.moves.clear();
        battle.taken_back = 0;
        battle.synergy = true;
        self.stage = Stage::Battle(battle);
    }

    /// The units of `fought` that are not among `survivors`. A pawn that promoted is the piece it
    /// became; and whatever else of the player is left on the board (a unit that turned into
    /// something, a piece called or won over in the battle) stands in for a unit that is missing.
    fn casualties(&self, world: &World, fought: &[u32], survivors: &[String]) -> Vec<u32> {
        let mut left: Vec<&str> = survivors.iter().map(String::as_str).collect();
        let mut missing: Vec<&Unit> = Vec::new();
        for unit in self.roster.iter().filter(|unit| fought.contains(&unit.id)) {
            let id = fielded_id(world, self, unit);
            match left.iter().position(|other| *other == id) {
                Some(at) => {
                    left.swap_remove(at);
                }
                None if self.is_leader(world, unit) => {}
                None => missing.push(unit),
            }
        }
        missing
            .into_iter()
            .filter(|unit| {
                let Some(piece) = world.piece(&unit.piece) else {
                    return true;
                };
                match left
                    .iter()
                    .position(|other| piece.promotes_to.iter().any(|to| to == other))
                {
                    Some(at) => {
                        left.swap_remove(at);
                        false
                    }
                    None => left.pop().is_none(),
                }
            })
            .map(|unit| unit.id)
            .collect()
    }

    /// What the run is worth in the list of records.
    pub fn score(&self) -> u32 {
        let won = matches!(self.stage, Stage::Over { won: true });
        let points = self.table.first().map_or(0, Standing::points);
        let plain = self.stats.steps * 10
            + self.stats.battles * 20
            + self.stats.elites * 30
            + self.stats.bosses * 100
            + points * LEAGUE_POINT
            + (self.stats.trials + self.stats.puzzles) * SIDE_STEP_SCORE
            + u32::from(self.lives) * 25 * u32::from(won)
            + 300 * u32::from(won);
        plain * (100 + self.heat) / 100
    }

    /// The shards a run that is over leaves the player (roadmap 60), to buy perks with.
    pub fn shards(&self) -> u32 {
        match self.stage {
            Stage::Over { .. } => self.score() / SCORE_PER_SHARD,
            _ => 0,
        }
    }

    /// A word for where the run stands, for logs.
    pub fn stage_name(&self) -> &'static str {
        match self.stage {
            Stage::Path => "path",
            Stage::Battle(_) => "battle",
            Stage::Reward { .. } => "reward",
            Stage::Shop { .. } => "shop",
            Stage::Camp => "camp",
            Stage::Event { .. } => "event",
            Stage::Upgrade { .. } => "upgrade",
            Stage::Puzzle { .. } => "puzzle",
            Stage::Over { won: true } => "won",
            Stage::Over { won: false } => "lost",
        }
    }

    /// The layout of the mode, for callers that draw the map.
    pub fn layout(&self, world: &World) -> Layout {
        self.rules(world).map(|rules| rules.layout).unwrap_or_default()
    }
}
