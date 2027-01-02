//! What the interface is told about a run, and the lists it draws the run with.
//!
//! A [`QuestView`] leaves out what the player is not to know: the seed's draws to come and where
//! the enemy's pieces stand before the battle.

use serde::{Deserialize, Serialize};

use chess_core::{Ground, PieceDef, TraitCount, TraitInfo, piece_cost};

use crate::battle::{enemy_traits, ground_of, traits_of};
use crate::data::{Ban, Casualties, Goal, Layout, NodeKind, Rarity, TrialGoal, Unlock};
use crate::league;
use crate::outfit::bans_of;
use crate::run::{Group, Node, Note, Run, Stage, Stats, Ware, unit_rarity};
use crate::shop::sale_price;
use crate::world::{World, is_front};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestUnit"))]
pub struct UnitView {
    pub id: u32,
    pub piece: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub gear: Option<String>,
    /// The mark engraved on it (roadmap 63).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub mark: Option<String>,
    pub slot: u8,
    pub wounded: bool,
    pub leader: bool,
    /// It has something stronger to become at a camp.
    pub trains: bool,
    /// The medal it bears (roadmap 67).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub medal: Option<String>,
    /// Battles to win until its mark fades; 0: the mark stays.
    pub fades_in: u8,
    /// Battles to win until its medal trains it; 0: its medal does not.
    pub trains_in: u8,
}

/// How many of `all` battles are still to come after `done`.
fn to_come(all: u8, done: u32) -> u8 {
    u8::try_from(u32::from(all).saturating_sub(done)).unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestStage"))]
pub enum StageView {
    Path,
    Battle {
        kind: NodeKind,
        foe: String,
        arena: String,
        /// 0: the weakest bot.
        level: u8,
        tries: u8,
        survive: u32,
        /// The game is being played: `QuestFight` goes on with it.
        started: bool,
        /// How many more moves a relic lets the player take back in this battle.
        takebacks: u8,
        /// The kinds of pieces the enemy brings, strongest first; neither how many nor where.
        enemy: Vec<String>,
        /// The races and classes they add up to (roadmap 52), those of the highest tiers first.
        enemy_traits: Vec<TraitCount>,
        /// The potions the enemy carries (roadmap 57); when it uses them is its own business.
        enemy_potions: Vec<String>,
        /// How many armies meet: 2, or 3 where two enemies fight each other too.
        sides: u8,
        /// Turns to win in (roadmap 60); 0: as many as it takes.
        deadline: u32,
        /// How many times the stake was raised.
        stake: u8,
        /// It may be raised once more.
        raises: bool,
        /// The rules the mode drew for this battle, one id of `QuestCodex::twists`; empty: none.
        twist: String,
        /// The trial this battle is (roadmap 63), one id of `QuestCodex::trials`; none: a fight.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        trial: Option<String>,
        /// The piece a hunt is after: one of `enemy`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        quarry: Option<String>,
    },
    Reward {
        gold: u32,
        groups: Vec<Group>,
    },
    /// The prices are those this run pays.
    Shop {
        stock: Vec<Ware>,
        /// What showing other wares costs by now (roadmap 67).
        restock: u32,
        /// What the shop gives for each potion carried, in their order.
        sells: Vec<u32>,
    },
    Camp {
        rest: bool,
        brew: bool,
        muster: bool,
    },
    Event {
        id: String,
        /// For each answer: the run can pay for it.
        affordable: Vec<bool>,
    },
    Upgrade {
        unit: u32,
        options: Vec<String>,
    },
    /// A puzzle waits (roadmap 63): `QuestPuzzle` puts it on the board.
    Puzzle {
        /// The variant it is of.
        variant: String,
        rating: u32,
        /// Wrong moves so far, and how many it forgives.
        wrong: u8,
        tries: u8,
        /// Gold for solving it.
        gold: u32,
    },
    Over {
        won: bool,
        /// The run may go on without a last act (`Continue`).
        continues: bool,
    },
}

/// One line of the table of a league (roadmap 60).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestStanding"))]
pub struct StandingView {
    /// The enemy; empty: the player.
    pub foe: String,
    pub won: u8,
    pub drawn: u8,
    pub lost: u8,
    pub points: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct QuestView {
    pub mode: String,
    pub warband: String,
    pub seed: u32,
    /// The run goes on past the last act of its mode (roadmap 55).
    pub endless: bool,
    pub act: u8,
    /// 0: the run has no last act.
    pub acts: u8,
    pub floor: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub at: Option<u8>,
    pub layout: Layout,
    pub map: Vec<Vec<Node>>,
    /// The steps of the next floor that may be taken now.
    pub reachable: Vec<u8>,
    pub roster: Vec<UnitView>,
    pub relics: Vec<String>,
    pub potions: Vec<String>,
    pub potion_slots: u8,
    pub gold: u32,
    pub lives: u8,
    pub max_lives: u8,
    pub casualties: Casualties,
    /// What the army costs, in hundredths of a pawn.
    pub worth: u32,
    /// The races and classes the fit units add up to (roadmap 52), those of the highest tiers first.
    pub traits: Vec<TraitCount>,
    /// The pieces three units of which may be merged now (roadmap 57).
    pub merges: Vec<String>,
    pub stage: StageView,
    pub notes: Vec<Note>,
    pub stats: Stats,
    pub score: u32,
    /// What follows is of roadmap 60. The level the run was begun at: how many curses it chose.
    pub level: u8,
    /// The curses it bears, chosen or drawn.
    pub curses: Vec<String>,
    pub perks: Vec<String>,
    /// Percent the curses add to the score.
    pub heat: u32,
    /// The shards the run is worth as it stands.
    pub shards: u32,
    /// The table of a league, the leader first: the player is the line without an enemy. Empty
    /// in every other mode.
    pub table: Vec<StandingView>,
    /// The most units the army may have, its leader too.
    pub roster_cap: u8,
    /// A bot plays the battles for the player.
    pub auto: bool,
    /// What follows is of roadmap 67. The races and classes the leader joined, besides its own.
    pub allies: Vec<String>,
    /// How many things a shop gives for nothing.
    pub coupons: u8,
    /// Gold paid out once the next boss is beaten.
    pub pledged: u32,
    /// What the enemy of the battle the run stands before forbids the player; empty elsewhere.
    pub bans: Vec<Ban>,
    /// The way round that battle, one id of `QuestCodex::detours`; none: it is to be fought.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub detour: Option<String>,
}

impl Run {
    pub fn view(&self, world: &World) -> QuestView {
        let rules = self.rules(world).ok();
        let stage = match &self.stage {
            Stage::Path => StageView::Path,
            Stage::Battle(battle) => {
                let foe = world.data.foe(&battle.foe);
                let ground = ground_of(world, battle);
                let mut enemy: Vec<&str> = Vec::new();
                for placed in battle.enemy.iter().chain(battle.others.iter().flatten()) {
                    if !enemy.contains(&placed.piece.as_str()) {
                        enemy.push(&placed.piece);
                    }
                }
                enemy.sort_by_key(|id| (std::cmp::Reverse(world.cost(id)), *id));
                // The leader costs nothing and comes first all the same.
                enemy.sort_by_key(|id| !world.piece(id).is_some_and(|piece| piece.royal));
                StageView::Battle {
                    kind: battle.kind,
                    foe: battle.foe.clone(),
                    arena: battle.arena.clone(),
                    level: battle.level,
                    tries: battle.tries,
                    survive: battle.survive,
                    started: battle.started,
                    takebacks: u8::try_from(self.takebacks(world).saturating_sub(u32::from(battle.taken_back)))
                        .unwrap_or(u8::MAX),
                    enemy: enemy.into_iter().map(str::to_string).collect(),
                    enemy_traits: if battle.synergy {
                        enemy_traits(world, battle)
                    } else {
                        Vec::new()
                    },
                    enemy_potions: match (foe, ground) {
                        (Some(foe), Some(ground)) if ground.players == 2 => foe
                            .potions
                            .iter()
                            .filter(|id| world.works_on(ground, id))
                            .cloned()
                            .collect(),
                        _ => Vec::new(),
                    },
                    sides: ground.map_or(2, |ground| ground.players),
                    deadline: battle.deadline,
                    stake: battle.stake,
                    raises: self.may_raise(world),
                    twist: battle.twist.clone(),
                    trial: battle.trial.as_ref().map(|trial| trial.id.clone()),
                    quarry: battle
                        .trial
                        .as_ref()
                        .map(|trial| trial.quarry.clone())
                        .filter(|quarry| !quarry.is_empty()),
                }
            }
            Stage::Reward { gold, groups } => StageView::Reward {
                gold: *gold,
                groups: groups.clone(),
            },
            Stage::Shop { stock, .. } => StageView::Shop {
                stock: stock
                    .iter()
                    .map(|ware| Ware {
                        price: self.price(world, &ware.loot),
                        ..ware.clone()
                    })
                    .collect(),
                restock: self.restock_price(world).unwrap_or(0),
                sells: self.potions.iter().map(|id| sale_price(world, id)).collect(),
            },
            Stage::Camp => StageView::Camp {
                rest: self.rests(world) && (self.lives < self.max_lives || self.roster.iter().any(|unit| unit.wounded)),
                brew: self.potions.len() < self.potion_slots(world),
                muster: self.roster.len() < self.cap(world),
            },
            Stage::Event { id } => StageView::Event {
                id: id.clone(),
                affordable: world
                    .data
                    .event(id)
                    .map(|event| event.options.iter().map(|option| self.gold >= option.gold).collect())
                    .unwrap_or_default(),
            },
            Stage::Upgrade { unit, options } => StageView::Upgrade {
                unit: *unit,
                options: options.clone(),
            },
            Stage::Puzzle {
                variant, rating, wrong, ..
            } => {
                let rules = world.data.puzzles.as_ref();
                StageView::Puzzle {
                    variant: variant.clone(),
                    rating: *rating,
                    wrong: *wrong,
                    tries: self.puzzle_tries(world),
                    gold: rules.map_or(0, |rules| rules.gold),
                }
            }
            Stage::Over { won } => StageView::Over {
                won: *won,
                continues: self.may_go_on(),
            },
        };
        QuestView {
            mode: self.mode.clone(),
            warband: self.warband.clone(),
            seed: self.seed,
            endless: self.endless,
            act: self.act,
            acts: rules.map_or(0, |rules| self.last_act(rules)),
            floor: self.floor,
            at: self.at,
            layout: rules.map(|rules| rules.layout).unwrap_or_default(),
            map: self.map.clone(),
            reachable: self.reachable(),
            roster: self
                .roster
                .iter()
                .map(|unit| {
                    let mark = unit.mark.as_deref().and_then(|id| world.data.mark(id));
                    let medal = unit.medal.as_deref().and_then(|id| world.data.medal(id));
                    UnitView {
                        id: unit.id,
                        piece: unit.piece.clone(),
                        gear: unit.gear.clone(),
                        mark: unit.mark.clone(),
                        slot: unit.slot,
                        wounded: unit.wounded,
                        leader: world.piece(&unit.piece).is_some_and(|piece| piece.royal),
                        trains: self.can_train(world, unit),
                        medal: unit.medal.clone(),
                        fades_in: mark.map_or(0, |mark| to_come(mark.fades, unit.marked_for)),
                        trains_in: medal.map_or(0, |medal| to_come(medal.trains_after, unit.decorated_for)),
                    }
                })
                .collect(),
            relics: self.relics.clone(),
            potions: self.potions.clone(),
            potion_slots: u8::try_from(self.potion_slots(world)).unwrap_or(u8::MAX),
            gold: self.gold,
            lives: self.lives,
            max_lives: self.max_lives,
            casualties: self.casualties_rule(world),
            worth: self.worth(world),
            traits: traits_of(world, self),
            merges: if matches!(&self.stage, Stage::Battle(battle) if battle.started) {
                Vec::new()
            } else {
                self.mergeable(world)
            },
            stage,
            notes: self.notes.clone(),
            stats: self.stats,
            score: self.score(),
            level: self.level,
            curses: self.curses.clone(),
            perks: self.perks.clone(),
            heat: self.heat,
            shards: self.shards(),
            table: league::ranked(&self.table)
                .into_iter()
                .map(|standing| StandingView {
                    foe: standing.foe.clone(),
                    won: standing.won,
                    drawn: standing.drawn,
                    lost: standing.lost,
                    points: standing.points(),
                })
                .collect(),
            roster_cap: u8::try_from(self.cap(world)).unwrap_or(u8::MAX),
            auto: rules.is_some_and(|rules| rules.auto),
            allies: self.allies.clone(),
            coupons: self.coupons,
            pledged: self.pledged,
            bans: self
                .battle()
                .map_or_else(Vec::new, |battle| bans_of(world, self, battle).to_vec()),
            detour: self.detour().map(str::to_string),
        }
    }
}

/// A name and a few words about something of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct QuestEntry {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    pub icon: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub rarity: Option<Rarity>,
    /// For gear that is an emblem (roadmap 52): the race or class it makes its wearer one of.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<String>", optional))]
    pub emblem: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct QuestModeInfo {
    pub entry: QuestEntry,
    pub acts: u8,
    pub layout: Layout,
    pub lives: u8,
    pub casualties: Casualties,
    pub daily: bool,
    pub draft: u8,
    /// Three units of a kind may be merged (roadmap 57).
    pub merge: bool,
    /// What follows is of roadmap 60. Turns a battle is to be won in; 0: as many as it takes.
    pub deadline: u32,
    /// Every enemy brings three ranks.
    pub horde: bool,
    /// The most units an army may have, its leader too; 0: as many as stand on two ranks.
    pub roster: u8,
    /// A bot plays the battles for the player.
    pub auto: bool,
    /// The rules a battle may be fought under, ids of `QuestCodex::twists`.
    pub twists: Vec<String>,
    pub league: bool,
    /// The stake of a battle may be raised.
    pub stakes: bool,
    pub weekly: bool,
    /// The curses drawn from the seed.
    pub curses: u8,
    /// A level is chosen and perks are brought: not in the modes of the calendar.
    pub levels: bool,
    /// The armies it may be started with.
    pub warbands: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub unlock: Option<Unlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestWarband"))]
pub struct WarbandInfo {
    pub entry: QuestEntry,
    pub leader: String,
    pub units: Vec<String>,
    pub relics: Vec<String>,
    pub potions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub unlock: Option<Unlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestAnswer"))]
pub struct EventAnswer {
    pub label: String,
    pub label_en: String,
    pub gold: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestEvent"))]
pub struct EventInfo {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub text: String,
    pub text_en: String,
    pub icon: String,
    pub options: Vec<EventAnswer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestFoe"))]
pub struct FoeInfo {
    pub entry: QuestEntry,
    pub kind: NodeKind,
    pub leader: String,
    /// The potions it carries (roadmap 57).
    pub potions: Vec<String>,
    /// The ranks its army stands on.
    pub ranks: u8,
    /// The rules it brings to every ground it fights on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub rules: Option<QuestRules>,
    /// What it forbids the player in a battle against it (roadmap 67).
    pub bans: Vec<Ban>,
}

/// The rules an enemy brings, as the game names them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct QuestRules {
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestArena"))]
pub struct ArenaInfo {
    pub entry: QuestEntry,
    pub fog: bool,
    pub ambush: bool,
    /// Files and ranks of its board.
    pub width: u8,
    pub height: u8,
    /// How many armies meet there.
    pub players: u8,
}

/// A piece as a run shows it outside a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestPiece"))]
pub struct UnitInfo {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub symbol: String,
    pub glyph: String,
    pub icon: String,
    pub family: String,
    /// In hundredths of a pawn.
    pub cost: u32,
    pub rarity: Rarity,
    pub royal: bool,
    /// It belongs in the front rank.
    pub front: bool,
    /// Its race and its class.
    pub traits: Vec<String>,
}

/// A curse of a run (roadmap 60).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestCurse"))]
pub struct CurseInfo {
    pub entry: QuestEntry,
    /// Percent it adds to the score.
    pub heat: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestPerk"))]
pub struct PerkInfo {
    pub entry: QuestEntry,
    /// Shards it costs.
    pub cost: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestMission"))]
pub struct MissionInfo {
    pub entry: QuestEntry,
    pub goal: Goal,
    pub shards: u32,
}

/// A trial (roadmap 63): what it asks for, in how many turns, and the gold it is worth.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestTrial"))]
pub struct TrialInfo {
    pub entry: QuestEntry,
    pub goal: TrialGoal,
    pub turns: u32,
    pub gold: u32,
}

/// Everything the interface names in a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct QuestCodex {
    pub modes: Vec<QuestModeInfo>,
    pub warbands: Vec<WarbandInfo>,
    pub relics: Vec<QuestEntry>,
    pub potions: Vec<QuestEntry>,
    /// The potions that are drunk on the way and not used in a battle (roadmap 63), by their id.
    pub tonics: Vec<String>,
    pub gear: Vec<QuestEntry>,
    /// The marks units bear (roadmap 63).
    pub marks: Vec<QuestEntry>,
    pub events: Vec<EventInfo>,
    pub foes: Vec<FoeInfo>,
    pub arenas: Vec<ArenaInfo>,
    /// Every piece a run may bring or meet.
    pub pieces: Vec<UnitInfo>,
    /// The races, then the classes.
    pub traits: Vec<TraitInfo>,
    /// The curses, in the order levels take them up (roadmap 60).
    pub curses: Vec<CurseInfo>,
    pub perks: Vec<PerkInfo>,
    pub missions: Vec<MissionInfo>,
    /// The rules modes draw for their battles, as the game names them.
    pub twists: Vec<QuestEntry>,
    /// The trials of the way (roadmap 63).
    pub trials: Vec<TrialInfo>,
    /// The medals units bear (roadmap 67).
    pub medals: Vec<QuestEntry>,
    /// The ways round a battle.
    pub detours: Vec<QuestEntry>,
}

fn entry(
    id: &str,
    [name, name_en]: [&str; 2],
    [description, description_en]: [&str; 2],
    icon: &str,
    rarity: Option<Rarity>,
) -> QuestEntry {
    QuestEntry {
        id: id.to_string(),
        name: name.to_string(),
        name_en: name_en.to_string(),
        description: description.to_string(),
        description_en: description_en.to_string(),
        icon: icon.to_string(),
        rarity,
        emblem: String::new(),
    }
}

fn unit_info(piece: &PieceDef) -> UnitInfo {
    let cost = piece_cost(piece);
    UnitInfo {
        id: piece.id.clone(),
        name: piece.name.clone(),
        name_en: if piece.name_en.is_empty() {
            piece.name.clone()
        } else {
            piece.name_en.clone()
        },
        symbol: piece.symbol.clone(),
        glyph: piece.glyph.clone(),
        icon: piece.icon.clone(),
        family: piece.family.clone(),
        cost,
        rarity: unit_rarity(cost),
        royal: piece.royal,
        front: is_front(piece),
        traits: piece.traits.clone(),
    }
}

impl World<'_> {
    /// The rules modes draw for their battles, each once.
    fn twists(&self) -> Vec<QuestEntry> {
        let mut twists: Vec<QuestEntry> = Vec::new();
        for id in self.data.modes.iter().flat_map(|mode| &mode.twists) {
            if !twists.iter().any(|known| known.id == *id)
                && let Some(mode) = self.rules_named(id)
            {
                twists.push(entry(
                    id,
                    [&mode.name, &mode.name_en],
                    [&mode.description, &mode.description_en],
                    "",
                    None,
                ));
            }
        }
        twists
    }

    pub fn codex(&self) -> QuestCodex {
        let data = self.data;
        let mut pieces: Vec<UnitInfo> = self.pool().iter().map(|piece| unit_info(piece)).collect();
        let leaders = data
            .warbands
            .iter()
            .map(|warband| &warband.leader)
            .chain(data.foes.iter().map(|foe| &foe.leader));
        for id in leaders {
            if let Some(piece) = self.piece(id)
                && !pieces.iter().any(|known| known.id == *id)
            {
                pieces.push(unit_info(piece));
            }
        }
        QuestCodex {
            modes: data
                .modes
                .iter()
                .map(|mode| QuestModeInfo {
                    entry: entry(
                        &mode.id,
                        [&mode.name, &mode.name_en],
                        [&mode.description, &mode.description_en],
                        &mode.icon,
                        None,
                    ),
                    acts: mode.acts,
                    layout: mode.layout,
                    lives: mode.lives,
                    casualties: mode.casualties,
                    daily: mode.daily,
                    draft: mode.draft,
                    merge: mode.merge,
                    deadline: mode.deadline,
                    horde: mode.horde,
                    roster: mode.roster,
                    auto: mode.auto,
                    twists: mode.twists.clone(),
                    league: mode.league,
                    stakes: mode.stakes,
                    weekly: mode.weekly,
                    curses: mode.curses,
                    levels: !mode.is_calendar(),
                    warbands: data.warbands_of(mode).map(|warband| warband.id.clone()).collect(),
                    unlock: mode.unlock.clone(),
                })
                .collect(),
            warbands: data
                .warbands
                .iter()
                .map(|warband| WarbandInfo {
                    entry: entry(
                        &warband.id,
                        [&warband.name, &warband.name_en],
                        [&warband.description, &warband.description_en],
                        &warband.icon,
                        None,
                    ),
                    leader: warband.leader.clone(),
                    units: warband.units.clone(),
                    relics: warband.relics.clone(),
                    potions: warband.potions.clone(),
                    unlock: warband.unlock.clone(),
                })
                .collect(),
            relics: data
                .relics
                .iter()
                .map(|relic| {
                    entry(
                        &relic.id,
                        [&relic.name, &relic.name_en],
                        [&relic.description, &relic.description_en],
                        &relic.icon,
                        Some(relic.rarity),
                    )
                })
                .collect(),
            potions: data
                .potions
                .iter()
                .map(|potion| {
                    entry(
                        &potion.id,
                        [&potion.name, &potion.name_en],
                        [&potion.description, &potion.description_en],
                        &potion.icon,
                        Some(potion.rarity),
                    )
                })
                .collect(),
            tonics: data
                .potions
                .iter()
                .filter(|potion| potion.is_tonic())
                .map(|potion| potion.id.clone())
                .collect(),
            gear: data
                .gear
                .iter()
                .map(|gear| QuestEntry {
                    emblem: gear.emblem.clone(),
                    ..entry(
                        &gear.id,
                        [&gear.name, &gear.name_en],
                        [&gear.description, &gear.description_en],
                        &gear.icon,
                        Some(gear.rarity),
                    )
                })
                .collect(),
            marks: data
                .marks
                .iter()
                .map(|mark| {
                    entry(
                        &mark.id,
                        [&mark.name, &mark.name_en],
                        [&mark.description, &mark.description_en],
                        &mark.icon,
                        Some(mark.rarity),
                    )
                })
                .collect(),
            events: data
                .events
                .iter()
                .map(|event| EventInfo {
                    id: event.id.clone(),
                    name: event.name.clone(),
                    name_en: event.name_en.clone(),
                    text: event.text.clone(),
                    text_en: event.text_en.clone(),
                    icon: event.icon.clone(),
                    options: event
                        .options
                        .iter()
                        .map(|option| EventAnswer {
                            label: option.label.clone(),
                            label_en: option.label_en.clone(),
                            gold: option.gold,
                        })
                        .collect(),
                })
                .collect(),
            foes: data
                .foes
                .iter()
                .map(|foe| FoeInfo {
                    entry: entry(
                        &foe.id,
                        [&foe.name, &foe.name_en],
                        [&foe.description, &foe.description_en],
                        &foe.icon,
                        None,
                    ),
                    kind: foe.kind,
                    leader: foe.leader.clone(),
                    potions: foe.potions.clone(),
                    ranks: foe.ranks.max(2),
                    rules: self.rules_of(foe).map(|mode| QuestRules {
                        name: mode.name.clone(),
                        name_en: mode.name_en.clone(),
                        description: mode.description.clone(),
                        description_en: mode.description_en.clone(),
                    }),
                    bans: foe.bans.clone(),
                })
                .collect(),
            arenas: self
                .grounds()
                .iter()
                .filter(|ground| ground.rules.is_empty())
                .map(|ground| ArenaInfo {
                    entry: entry(
                        &ground.def.id,
                        [&ground.def.name, &ground.def.name_en],
                        [&ground.def.description, &ground.def.description_en],
                        &ground.def.icon,
                        None,
                    ),
                    fog: ground.mode.fog,
                    ambush: ground.mode.ambush > 0,
                    width: ground.board.width,
                    height: ground.board.height,
                    players: ground.players,
                })
                .collect(),
            pieces,
            traits: self
                .sources
                .traits
                .iter()
                .map(|def| def.info_on(Ground::Square))
                .collect(),
            curses: data
                .curses
                .iter()
                .map(|curse| CurseInfo {
                    entry: entry(
                        &curse.id,
                        [&curse.name, &curse.name_en],
                        [&curse.description, &curse.description_en],
                        &curse.icon,
                        None,
                    ),
                    heat: curse.heat,
                })
                .collect(),
            perks: data
                .perks
                .iter()
                .map(|perk| PerkInfo {
                    entry: entry(
                        &perk.id,
                        [&perk.name, &perk.name_en],
                        [&perk.description, &perk.description_en],
                        &perk.icon,
                        None,
                    ),
                    cost: perk.cost,
                })
                .collect(),
            missions: data
                .missions
                .iter()
                .map(|mission| MissionInfo {
                    entry: entry(
                        &mission.id,
                        [&mission.name, &mission.name_en],
                        [&mission.description, &mission.description_en],
                        &mission.icon,
                        None,
                    ),
                    goal: mission.goal,
                    shards: mission.shards,
                })
                .collect(),
            twists: self.twists(),
            trials: data
                .trials
                .iter()
                .map(|trial| TrialInfo {
                    entry: entry(
                        &trial.id,
                        [&trial.name, &trial.name_en],
                        [&trial.description, &trial.description_en],
                        &trial.icon,
                        None,
                    ),
                    goal: trial.goal,
                    turns: trial.turns,
                    gold: trial.gold,
                })
                .collect(),
            medals: data
                .medals
                .iter()
                .map(|medal| {
                    entry(
                        &medal.id,
                        [&medal.name, &medal.name_en],
                        [&medal.description, &medal.description_en],
                        &medal.icon,
                        Some(medal.rarity),
                    )
                })
                .collect(),
            detours: data
                .detours
                .iter()
                .map(|detour| {
                    entry(
                        &detour.id,
                        [&detour.name, &detour.name_en],
                        [&detour.description, &detour.description_en],
                        &detour.icon,
                        None,
                    )
                })
                .collect(),
        }
    }
}
