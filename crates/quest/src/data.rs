//! The files of `data/quest/`: the modes of play, the armies a run starts with, relics, potions,
//! gear, events, enemies and the grounds they are fought on. Everything a run offers is declared
//! here; the code only knows the kinds of effects.

use serde::{Deserialize, Serialize};

use chess_core::{Boon, Ground, ItemDef, ItemEffect, LEAST_HASTE, PieceDef, TileDef};

use crate::detour::DetourDef;
use crate::medal::MedalDef;

/// How seldom something is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestRarity"))]
pub enum Rarity {
    #[default]
    Common,
    Uncommon,
    Rare,
    /// Only bosses leave it behind.
    Boss,
}

/// What waits on a step of the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestNodeKind"))]
pub enum NodeKind {
    Battle,
    Elite,
    Boss,
    Shop,
    Camp,
    Event,
    Treasure,
    /// A short battle with a goal of its own (roadmap 63).
    Trial,
    /// A puzzle to solve.
    Puzzle,
}

impl NodeKind {
    pub fn is_fight(self) -> bool {
        matches!(self, NodeKind::Battle | NodeKind::Elite | NodeKind::Boss)
    }

    fn parse(word: &str) -> Option<NodeKind> {
        Some(match word {
            "battle" => NodeKind::Battle,
            "elite" => NodeKind::Elite,
            "boss" => NodeKind::Boss,
            "shop" => NodeKind::Shop,
            "camp" => NodeKind::Camp,
            "event" => NodeKind::Event,
            "treasure" => NodeKind::Treasure,
            "trial" => NodeKind::Trial,
            "puzzle" => NodeKind::Puzzle,
            _ => return None,
        })
    }
}

/// The shape of the way through an act.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestLayout"))]
pub enum Layout {
    /// Several steps on each floor, joined to those of the next: the player chooses a way.
    #[default]
    Branch,
    /// One step after the other, as `pattern` lists them.
    Line,
}

/// What becomes of the units taken in a battle that was won.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestCasualties"))]
pub enum Casualties {
    /// They are back for the next battle.
    #[default]
    None,
    /// They sit out the next battle.
    Wound,
    /// They are gone.
    Death,
}

fn hundred() -> u32 {
    100
}

/// Of the steps of a branching act, the most that trials and puzzles take together, in percent:
/// they come out of the share of the plain battles.
pub const MOST_SIDE_STEPS: u32 = 40;

/// One step of a `pattern`: what it is, and the enemy when the file names one (`boss:emperor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub kind: NodeKind,
    pub foe: Option<String>,
}

/// What a player must have done before a mode or an army is offered (roadmap 57). The records are
/// kept by the interface, which is what locks: the host starts any run it is asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestUnlock"))]
pub enum Unlock {
    /// Runs won; in `mode` when it names one, else in any.
    Wins {
        count: u32,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        #[cfg_attr(feature = "ts", ts(as = "Option<String>", optional))]
        mode: String,
    },
    /// Bosses beaten, over all runs.
    Bosses { count: u32 },
    /// Steps taken in one run.
    Steps { count: u32 },
}

/// A way of playing a run.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestModeDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    /// Place in the list.
    #[serde(default)]
    pub order: u8,
    /// How many acts the run has; 0: it goes on until the last life is lost.
    pub acts: u8,
    #[serde(default)]
    pub layout: Layout,
    /// With `layout = "branch"`: the floors of an act before its boss.
    #[serde(default)]
    pub floors: u8,
    /// With `layout = "line"`: the steps of an act in order, `battle`, `elite`, `boss`, `shop`,
    /// `camp`, `event`, `treasure`, `trial`, `puzzle`; a fight may name its enemy, as `boss:emperor`.
    #[serde(default)]
    pub pattern: Vec<String>,
    pub lives: u8,
    #[serde(default)]
    pub casualties: Casualties,
    /// Gold at the start.
    #[serde(default)]
    pub gold: u32,
    /// The armies a run of this mode may start with; empty: all of them.
    #[serde(default)]
    pub warbands: Vec<String>,
    /// The grounds its battles are fought on; empty: all of them.
    #[serde(default)]
    pub arenas: Vec<String>,
    /// Rounds of choosing one unit out of three before the first step.
    #[serde(default)]
    pub draft: u8,
    /// The seed is the day: everybody plays the same run.
    #[serde(default)]
    pub daily: bool,
    /// Percent of the usual strength of the enemies.
    #[serde(default = "hundred")]
    pub strength: u32,
    /// Levels the bots of the enemies think above the usual ones.
    #[serde(default)]
    pub level: u8,
    /// How often, in percent, a unit offered is one of a race or class the army has begun; none:
    /// the usual share.
    #[serde(default)]
    pub leaning: Option<u32>,
    /// Three units of a kind may be merged into a stronger one.
    #[serde(default)]
    pub merge: bool,
    #[serde(default)]
    pub unlock: Option<Unlock>,
    /// The turns of each side a battle must be won in (roadmap 60): one that lasts longer, or is
    /// drawn, is lost. 0: battles have no end but their own.
    #[serde(default)]
    pub deadline: u32,
    /// Every enemy stands on three ranks, like one with `ranks = 3`.
    #[serde(default)]
    pub horde: bool,
    /// The most units of the army, its leader too; 0: as many as two ranks hold.
    #[serde(default)]
    pub roster: u8,
    /// A bot plays the battles for the player, who musters the army and lines it up.
    #[serde(default)]
    pub auto: bool,
    /// Rules of the game (ids of `data/modes`): each battle against an enemy that has none of its
    /// own is fought under one of them, drawn for it.
    #[serde(default)]
    pub twists: Vec<String>,
    /// The fights of `pattern` are the rounds of a league against the enemies they name: a win is
    /// 3 points, a draw 1; no life is lost, and the run is won by whoever leads the table at the end.
    #[serde(default)]
    pub league: bool,
    /// Before a battle the player may raise the stake: a stronger enemy for better spoils.
    #[serde(default)]
    pub stakes: bool,
    /// The seed is the week: everybody plays the same run.
    #[serde(default)]
    pub weekly: bool,
    /// Curses drawn from the seed when the run begins.
    #[serde(default)]
    pub curses: u8,
    /// With `layout = "branch"`: of the steps between the first floor and the last, the percent
    /// that are trials (roadmap 63). They take the place of plain battles. 0: none.
    #[serde(default)]
    pub trials: u32,
    /// The same for puzzles.
    #[serde(default)]
    pub puzzles: u32,
    /// How often, in percent, a plain battle of the way may be passed by for the gift of a detour
    /// (roadmap 67). 0: never.
    #[serde(default)]
    pub detours: u32,
}

impl QuestModeDef {
    /// The seed is a date: everybody plays the same run, so nothing a player brings changes it.
    pub fn is_calendar(&self) -> bool {
        self.daily || self.weekly
    }

    /// Whether battles of this mode are fought on `arena`: one it names, or, where it names none,
    /// any that is not kept for those that do.
    pub fn fights_on(&self, arena: &ArenaDef) -> bool {
        if self.arenas.is_empty() {
            !arena.named
        } else {
            self.arenas.contains(&arena.id)
        }
    }

    /// The enemies the fights of `pattern` name, each once, in the order they are met.
    pub fn rivals(&self) -> Vec<String> {
        let mut rivals: Vec<String> = Vec::new();
        for foe in self.steps().unwrap_or_default().into_iter().filter_map(|step| step.foe) {
            if !rivals.contains(&foe) {
                rivals.push(foe);
            }
        }
        rivals
    }

    /// Whether a run of this mode may meet a trial.
    pub fn has_trials(&self) -> bool {
        self.trials > 0 || self.lines_up(NodeKind::Trial)
    }

    /// Whether a run of this mode may meet a puzzle.
    pub fn has_puzzles(&self) -> bool {
        self.puzzles > 0 || self.lines_up(NodeKind::Puzzle)
    }

    fn lines_up(&self, kind: NodeKind) -> bool {
        self.steps()
            .is_ok_and(|steps| steps.iter().any(|step| step.kind == kind))
    }

    /// The steps of `pattern`. `Err` names the first entry that is not one.
    pub fn steps(&self) -> Result<Vec<Step>, String> {
        self.pattern
            .iter()
            .map(|entry| {
                let (word, foe) = match entry.split_once(':') {
                    Some((word, foe)) => (word, Some(foe.to_string())),
                    None => (entry.as_str(), None),
                };
                let kind = NodeKind::parse(word).ok_or_else(|| format!("'{entry}' is not a step of a run"))?;
                if foe.is_some() && !kind.is_fight() {
                    return Err(format!("'{entry}': only a fight names an enemy"));
                }
                Ok(Step { kind, foe })
            })
            .collect()
    }
}

/// An army a run starts with.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarbandDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    /// The royal piece: the run is its story.
    pub leader: String,
    /// The other units, strongest first where it matters.
    pub units: Vec<String>,
    #[serde(default)]
    pub relics: Vec<String>,
    #[serde(default)]
    pub potions: Vec<String>,
    /// Offered only by a mode that names it.
    #[serde(default)]
    pub named: bool,
    #[serde(default)]
    pub unlock: Option<Unlock>,
}

/// Whose pieces, in the army of the player, the boon of a relic is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    /// Every piece, the leader too.
    #[default]
    Army,
    Leader,
    /// The pieces of the front rank, by their kind: pawns and what is as cheap.
    Soldiers,
    /// Every other piece but the leader.
    Officers,
    /// The units of a piece the army has another unit of (roadmap 67).
    Twins,
    /// The units, the leader aside, of a piece the army has no other unit of.
    Loners,
}

/// What a wild unit counts as, besides what its piece is (roadmap 67).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wild {
    /// One of every race.
    Races,
    /// One of every class.
    Classes,
}

/// Something of a run a relic counts (roadmap 67).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Count {
    /// Bosses beaten.
    Bosses,
    /// Trials met and puzzles solved.
    Sides,
    /// Relics held.
    Relics,
    /// Units the army has room for.
    Room,
    /// Units wounded or lost in battles won.
    Lost,
    /// Detours taken.
    Detours,
    /// Units that bear a medal.
    Decorated,
}

/// What an enemy forbids the player in a battle against it (roadmap 67). It is known before the
/// battle, and the enemy is not bound by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestBan"))]
pub enum Ban {
    /// No potion is taken into the battle; they stay with the run.
    Potions,
    /// The units fight without what they wear.
    Gear,
    /// The units fight without their marks.
    Marks,
    /// The relics of the run change no piece.
    Blessings,
    /// The races and classes of the player's army reach no tier.
    Tiers,
    /// No move is taken back.
    Takebacks,
}

/// What a relic does for as long as the run lasts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RelicEffect {
    /// More gold after every battle won.
    GoldPerWin { amount: u32 },
    /// Percent more gold from battles.
    GoldPercent { percent: u32 },
    /// After a battle won, this percent of the gold held is added, at most `most`.
    Interest { percent: u32, most: u32 },
    /// Percent off every price.
    Discount { percent: u32 },
    /// One more thing to choose from in every reward.
    ExtraChoice,
    /// Room for more potions.
    PotionSlots { slots: u8 },
    /// More lives, and as many given back at once.
    MaxLives { lives: u8 },
    /// A life comes back after every boss.
    BossHeal,
    /// A piece of this kind fights in every battle, where a square is free.
    Reinforce { piece: String },
    /// Every battle starts with this potion, besides those carried.
    BattlePotion { item: String },
    /// Enemies come with this percent less.
    EnemyBudget { percent: u32 },
    /// The enemy thinks this many levels lower.
    EnemyLevel { levels: u8 },
    /// The enemy starts without this many of its front pieces.
    Sabotage { pieces: u8 },
    /// Moves that may be taken back in each battle.
    Takebacks { moves: u8 },
    /// After each battle this many of the units lost are back at once.
    Medic { units: u8 },
    /// Gold for every enemy piece taken in a battle won.
    Bounty { amount: u32 },
    /// Gold for a battle won without losing a unit.
    Flawless { amount: u32 },
    /// Enemies come with this percent more (roadmap 60: what follows is what curses do, and gifts).
    EnemyStronger { percent: u32 },
    /// The enemy thinks this many levels higher.
    EnemySmarter { levels: u8 },
    /// Percent added to every price.
    Dearer { percent: u32 },
    /// Percent less gold from battles.
    Poorer { percent: u32 },
    /// One thing less to choose from in every reward.
    FewerChoices,
    /// Fewer lives from the start; one is always left.
    Frail { lives: u8 },
    /// The units taken in a battle won fare one step worse: they sit out a battle where they would
    /// be back at once, and are gone where they would sit out.
    Grim,
    /// A camp gives no rest.
    NoRest,
    /// More gold at the start.
    StartGold { amount: u32 },
    /// The pieces `to` names, those of the race or class `kin` when one is named, are stronger in
    /// every battle (roadmap 63). What of the boon does not fit a piece is left out for it.
    Boon {
        #[serde(default)]
        to: Who,
        #[serde(default)]
        kin: String,
        /// Only while the army has at most this many units, its leader too (roadmap 67); 0: always.
        #[serde(default)]
        few: u8,
        boon: Box<Boon>,
    },
    /// A shop shows this many wares more.
    ShopWares { count: u8 },
    /// A trial lasts this many turns longer.
    TrialTurns { turns: u32 },
    /// This many more wrong moves before a puzzle of the way closes.
    PuzzleTries { tries: u8 },
    /// Percent more gold from the medals of the units.
    MedalGold { percent: u32 },
    /// What follows is of roadmap 67. After every battle won, gold for each of what `count` counts.
    GoldPer { count: Count, amount: u32 },
    /// Enemies come with `percent` less for each of what `count` counts, `most` percent at most.
    WeakerPer { count: Count, percent: u32, most: u32 },
    /// It does again what the first relic of the run does that adds up (`adds_up`).
    Copy,
    /// What an enemy forbids does not bind this run.
    Unbound,
    /// The first battle lost in each act costs no life.
    LastStand,
    /// Percent off the price of one kind of ware.
    Cheaper { loot: LootKind, percent: u32 },
    /// A shop shows other wares this many times for nothing.
    Restocks { free: u8 },
    /// The pieces `to` names count as one of every race, or of every class.
    Kin {
        #[serde(default)]
        to: Who,
        wild: Wild,
    },
    /// How often, in percent, a potion is found after a battle won.
    FindPotion { percent: u32 },
}

impl RelicEffect {
    /// Whether a run that has it twice has more than one that has it once: what a relic that
    /// copies goes by. A gift at the moment the relic is gained (`Run::take_up`) does not, nor
    /// what either holds or does not.
    pub(crate) fn adds_up(&self) -> bool {
        match self {
            RelicEffect::GoldPerWin { .. }
            | RelicEffect::GoldPercent { .. }
            | RelicEffect::Interest { .. }
            | RelicEffect::Discount { .. }
            | RelicEffect::ExtraChoice
            | RelicEffect::PotionSlots { .. }
            | RelicEffect::Reinforce { .. }
            | RelicEffect::BattlePotion { .. }
            | RelicEffect::EnemyBudget { .. }
            | RelicEffect::EnemyLevel { .. }
            | RelicEffect::Sabotage { .. }
            | RelicEffect::Takebacks { .. }
            | RelicEffect::Medic { .. }
            | RelicEffect::Bounty { .. }
            | RelicEffect::Flawless { .. }
            | RelicEffect::EnemyStronger { .. }
            | RelicEffect::EnemySmarter { .. }
            | RelicEffect::Dearer { .. }
            | RelicEffect::Poorer { .. }
            | RelicEffect::FewerChoices
            | RelicEffect::ShopWares { .. }
            | RelicEffect::TrialTurns { .. }
            | RelicEffect::PuzzleTries { .. }
            | RelicEffect::MedalGold { .. }
            | RelicEffect::GoldPer { .. }
            | RelicEffect::WeakerPer { .. }
            | RelicEffect::Cheaper { .. }
            | RelicEffect::Restocks { .. }
            | RelicEffect::FindPotion { .. } => true,
            RelicEffect::MaxLives { .. }
            | RelicEffect::Frail { .. }
            | RelicEffect::StartGold { .. }
            | RelicEffect::BossHeal
            | RelicEffect::Grim
            | RelicEffect::NoRest
            | RelicEffect::Boon { .. }
            | RelicEffect::Kin { .. }
            | RelicEffect::Copy
            | RelicEffect::Unbound
            | RelicEffect::LastStand => false,
        }
    }
}

/// Something that makes a run harder for a better score (roadmap 60). The level of a run is how
/// many of them it bears, in their order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurseDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    /// Place among the curses: level `n` bears the first `n`.
    pub order: u8,
    /// Percent it adds to the score of the run.
    pub heat: u32,
    pub effect: RelicEffect,
}

/// Something bought once with the shards runs leave behind, and brought to every run after.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerkDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub order: u8,
    /// Shards it costs.
    pub cost: u32,
    pub effect: RelicEffect,
}

/// What a mission asks of the runs that ended on one day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestGoal"))]
pub enum Goal {
    /// Fights won, of every kind.
    Battles {
        count: u32,
    },
    Elites {
        count: u32,
    },
    Bosses {
        count: u32,
    },
    /// Steps taken.
    Steps {
        count: u32,
    },
    /// Runs ended, however.
    Runs {
        count: u32,
    },
    /// Runs won.
    Wins {
        count: u32,
    },
    /// The score of one run.
    Score {
        count: u32,
    },
}

impl Goal {
    fn count(self) -> u32 {
        match self {
            Goal::Battles { count }
            | Goal::Elites { count }
            | Goal::Bosses { count }
            | Goal::Steps { count }
            | Goal::Runs { count }
            | Goal::Wins { count }
            | Goal::Score { count } => count,
        }
    }
}

/// Something to do in a day for a few shards. The interface chooses the missions of the day and
/// counts them: the records of a player are kept there.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissionDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    pub goal: Goal,
    pub shards: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelicDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub rarity: Rarity,
    pub effect: RelicEffect,
    /// What it costs to hold it (roadmap 67): a second effect, one of those curses have.
    #[serde(default)]
    pub drawback: Option<RelicEffect>,
}

/// Something one unit wears: the unit is its piece with these changes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub rarity: Rarity,
    /// Added to how far the piece sees around itself under fog.
    #[serde(default)]
    pub sight: u8,
    /// Added to the distance at which it notices pieces in ambush.
    #[serde(default)]
    pub detect: u8,
    #[serde(default)]
    pub bomb_proof: bool,
    #[serde(default)]
    pub warded: bool,
    #[serde(default)]
    pub kills_captor: bool,
    /// The piece blows up when it dies, this many king steps wide.
    #[serde(default)]
    pub explodes: u8,
    #[serde(default)]
    pub respawns: bool,
    #[serde(default)]
    pub moves_again: bool,
    /// The piece also moves like this one.
    #[serde(default)]
    pub moves_of: String,
    /// Tags it gains (`flying` crosses rocks).
    #[serde(default)]
    pub tags: Vec<String>,
    /// The race or class it makes the piece one of, besides its own (roadmap 52); empty: none.
    #[serde(default)]
    pub emblem: String,
    /// What the gear adds to the worth of the piece, in hundredths of a pawn.
    #[serde(default)]
    pub value: u32,
    /// What it gives besides (roadmap 63): rules of its own, and the skills the fields above do not
    /// name. What of it does not fit the piece is left out.
    #[serde(default)]
    pub boon: Boon,
}

/// Something engraved on one unit for good (roadmap 63): a unit bears one mark, beside what it
/// wears, and a new one takes the place of the old. A mark says what the unit is in a battle; what
/// its battles bring the run is a medal's to say (`medal.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub rarity: Rarity,
    /// What the unit gains in every battle; what of it does not fit the piece is left out.
    #[serde(default)]
    pub boon: Boon,
    /// The unit counts as one of every race, or of every class (roadmap 67).
    #[serde(default)]
    pub wild: Option<Wild>,
    /// Taken in a battle won, the unit is gone for good, whatever would bring it back.
    #[serde(default)]
    pub brittle: bool,
    /// The mark is gone after this many battles won that the unit fought in; 0: it stays.
    #[serde(default)]
    pub fades: u8,
}

/// The id of the piece a unit is in a battle: its own, or one made for what it wears.
pub fn geared_id(piece: &str, gear: Option<&str>) -> String {
    match gear {
        Some(gear) => format!("{piece}__{gear}"),
        None => piece.to_string(),
    }
}

impl GearDef {
    /// `piece` wearing this. `find` gives the piece of an id.
    pub fn worn_by<'a>(&self, piece: &PieceDef, find: &dyn Fn(&str) -> Option<&'a PieceDef>) -> PieceDef {
        let lender = find(&self.moves_of);
        let mut worn = self.boon.given_to(piece, Ground::Square, find);
        worn.id = geared_id(&piece.id, Some(&self.id));
        worn.name = format!("{} ({})", piece.name, self.name);
        let english = if piece.name_en.is_empty() {
            &piece.name
        } else {
            &piece.name_en
        };
        worn.name_en = format!("{english} ({})", self.name_en);
        worn.sight = worn.sight.saturating_add(self.sight);
        worn.detect = worn.detect.saturating_add(self.detect);
        worn.bomb_proof |= self.bomb_proof;
        worn.warded |= self.warded;
        worn.kills_captor |= self.kills_captor;
        worn.explodes = worn.explodes.max(self.explodes);
        worn.respawns |= self.respawns;
        worn.moves_again |= self.moves_again;
        for tag in &self.tags {
            if !worn.tags.contains(tag) {
                worn.tags.push(tag.clone());
            }
        }
        if let Some(lender) = lender {
            for rule in &lender.moves {
                if !worn.moves.contains(rule) {
                    worn.moves.push(rule.clone());
                }
            }
        }
        if !self.emblem.is_empty() {
            crate::outfit::join(&mut worn, &self.emblem);
        }
        worn.value = worn.value.saturating_add(self.value);
        if worn.cost > 0 {
            worn.cost = worn.cost.saturating_add(self.value);
        }
        worn
    }
}

/// Something used once: in a battle, as the whole turn (`effect`), or on the way between two
/// battles, where it works at once (`drink`, a tonic, roadmap 63). A potion is one of the two.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotionDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub rarity: Rarity,
    #[serde(default)]
    pub effect: Option<ItemEffect>,
    /// What drinking it does. It asks for no choice: there is no `loot` among them.
    #[serde(default)]
    pub drink: Vec<EventEffect>,
}

impl PotionDef {
    /// The item of the game this potion is in a battle; a tonic is none.
    pub fn item(&self) -> Option<ItemDef> {
        Some(ItemDef {
            id: self.id.clone(),
            name: self.name.clone(),
            name_en: self.name_en.clone(),
            description: self.description.clone(),
            description_en: self.description_en.clone(),
            icon: self.icon.clone(),
            effect: self.effect.clone()?,
        })
    }

    /// Whether it is drunk on the way, and not taken into battle.
    pub fn is_tonic(&self) -> bool {
        self.effect.is_none()
    }
}

/// What a reward is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LootKind {
    Unit,
    Relic,
    Potion,
    Gear,
    /// A mark for a unit (roadmap 63).
    Mark,
    /// A medal for a unit (roadmap 67).
    Medal,
}

/// What an answer to an event does.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EventEffect {
    Gold {
        amount: u32,
    },
    /// Lives given back, up to the most the run has.
    Life {
        amount: u8,
    },
    /// Lives lost; the last one is never taken by an event.
    Hurt {
        lives: u8,
    },
    /// This many units, not the leader, sit out the next battle.
    Wound {
        units: u8,
    },
    /// The cheapest unit leaves for good.
    Lose,
    /// Every wounded unit is fit again.
    Heal,
    /// A unit becomes a stronger piece.
    Upgrade,
    /// A unit the run draws joins the army, which must have room for it (roadmap 63); `lift` counts
    /// as so many acts more when its rarity is rolled.
    Recruit {
        #[serde(default)]
        lift: u8,
    },
    /// One thing to choose out of `choices`.
    Loot {
        loot: LootKind,
        choices: u8,
        #[serde(default)]
        rarity: Option<Rarity>,
    },
    /// What follows is of roadmap 67. The leader becomes one of the race or class the army has the
    /// most different pieces of, for the rest of the run.
    Ally,
    /// As much gold as the run holds is added, `most` at most.
    DoubleGold {
        most: u32,
    },
    /// The next thing bought at a shop costs nothing.
    Coupon,
    /// Gold paid out after the next boss is beaten.
    Pledge {
        amount: u32,
    },
    /// A unit without a mark gets one the run draws for it.
    Engrave,
    /// A unit without a medal gets one the run draws for it.
    Decorate,
    /// The dearest unit that is not the leader is joined by another of its piece, which wears and
    /// bears nothing; the army must have room for it.
    Clone,
    /// All the gold of the run is gone.
    Broke,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventOption {
    pub label: String,
    pub label_en: String,
    /// Gold the answer costs.
    #[serde(default)]
    pub gold: u32,
    #[serde(default)]
    pub effects: Vec<EventEffect>,
}

/// Something met on the way that is not a fight: a text and the answers to it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub text: String,
    pub text_en: String,
    #[serde(default)]
    pub icon: String,
    pub options: Vec<EventOption>,
}

/// An enemy: who leads it and what its army is drawn from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoeDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    /// `battle`, `elite` or `boss`.
    pub kind: NodeKind,
    /// The acts it is met in; empty: all of them.
    #[serde(default)]
    pub acts: Vec<u8>,
    /// Its royal piece.
    pub leader: String,
    /// The families its pieces are drawn from.
    #[serde(default)]
    pub families: Vec<String>,
    /// Pieces drawn besides those of the families.
    #[serde(default)]
    pub pieces: Vec<String>,
    /// The pieces of its front rank; empty: the cheap ones it draws.
    #[serde(default)]
    pub front: Vec<String>,
    /// Pieces it always has, on its back rank.
    #[serde(default)]
    pub guards: Vec<String>,
    /// Percent of the strength an enemy of its kind has on that floor.
    #[serde(default = "hundred")]
    pub budget: u32,
    /// Levels its bot thinks above (or below) the usual one of the floor.
    #[serde(default)]
    pub level: i8,
    /// The grounds it fights on; empty: any of the mode.
    #[serde(default)]
    pub arenas: Vec<String>,
    /// The battle is won by lasting this many turns of both sides; 0: by taking its leader.
    #[serde(default)]
    pub survive: u32,
    /// Met only where a mode names it.
    #[serde(default)]
    pub named: bool,
    /// The potions it carries into every battle (roadmap 57), used by its bot as it sees fit.
    #[serde(default)]
    pub potions: Vec<String>,
    /// Rules of its own, as a game names them (`circe`, `forced`): they are added to those of the
    /// ground, and it fights only on the grounds they go with.
    #[serde(default)]
    pub rules: String,
    /// The ranks its army stands on: 2, or 3 for a horde; 0: 2.
    #[serde(default)]
    pub ranks: u8,
    /// Its army is that of the player (roadmap 60): the same pieces on the same squares, without
    /// what they wear, around its own leader.
    #[serde(default)]
    pub mirror: bool,
    /// What it forbids the player in a battle against it (roadmap 67).
    #[serde(default)]
    pub bans: Vec<Ban>,
}

impl FoeDef {
    /// A trial has an end of its own and an army of its own to beat: it is not fought against an
    /// enemy that is outlasted, or one that mirrors the player.
    pub fn fights_trials(&self) -> bool {
        self.survive == 0 && !self.mirror
    }
}

/// What a trial asks for (roadmap 63). Taking the leader of the enemy meets every one of them but
/// `Hold`, which counts the units lost whichever way the game ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "QuestTrialGoal"))]
pub enum TrialGoal {
    /// This many enemy pieces are taken.
    Take { count: u32 },
    /// The enemy pieces taken cost this much together, in hundredths of a pawn.
    Worth { value: u32 },
    /// The dearest piece of the enemy that is not its leader is taken.
    Hunt,
    /// The turns run out with no more than this many units lost.
    Hold { losses: u32 },
    /// Nothing less than the leader of the enemy.
    Slay,
}

impl TrialGoal {
    /// Whether the goal is met while the game goes on, by what the enemy has lost. The game ends
    /// the moment it is, and a game that ends, or does not, tells of every piece that fell: such
    /// a goal is for a ground that hides nothing.
    pub fn is_judged_in_play(&self) -> bool {
        match self {
            TrialGoal::Take { .. } | TrialGoal::Worth { .. } | TrialGoal::Hunt => true,
            TrialGoal::Hold { .. } | TrialGoal::Slay => false,
        }
    }
}

/// A short battle with a goal of its own and a limit of turns. It costs neither a life nor a unit,
/// and is not fought again.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrialDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    pub goal: TrialGoal,
    /// The turns of each side it lasts.
    pub turns: u32,
    /// Percent of the strength an enemy of a plain battle has on that floor.
    #[serde(default = "hundred")]
    pub budget: u32,
    /// Gold for meeting the goal.
    pub gold: u32,
    /// What is offered besides, one thing to choose; none: the gold alone.
    #[serde(default)]
    pub loot: Option<LootKind>,
}

/// The puzzles of the way (roadmap 63): which are drawn, how hard they are, and what solving one
/// is worth. The host has the puzzles; a run only says what it asks for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PuzzleRules {
    /// The variants whose puzzles are drawn.
    pub variants: Vec<String>,
    /// The rating asked for on the first step of a run, what every further step adds, and the most.
    pub rating: u32,
    pub per_step: u32,
    pub most: u32,
    /// Wrong moves a puzzle forgives: the next one fails it.
    pub tries: u8,
    /// Gold for solving one.
    pub gold: u32,
    /// What is offered besides, one thing to choose; none: the gold alone.
    #[serde(default)]
    pub loot: Option<LootKind>,
}

/// A ground battles are fought on: a mode of the game on a board.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    /// The rules, as a game names them: `fog`, `terrain+objects`...
    pub mode: String,
    pub board: String,
    /// The first act it is drawn in.
    #[serde(default)]
    pub from_act: u8,
    /// How often it is drawn, against the others.
    #[serde(default = "ten")]
    pub weight: u32,
    /// Fought on only where a mode or an enemy names it.
    #[serde(default)]
    pub named: bool,
}

fn ten() -> u32 {
    10
}

/// One file of `data/quest/`: any of the lists.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestFile {
    #[serde(default)]
    mode: Vec<QuestModeDef>,
    #[serde(default)]
    warband: Vec<WarbandDef>,
    #[serde(default)]
    relic: Vec<RelicDef>,
    #[serde(default)]
    potion: Vec<PotionDef>,
    #[serde(default)]
    gear: Vec<GearDef>,
    #[serde(default)]
    mark: Vec<MarkDef>,
    #[serde(default)]
    event: Vec<EventDef>,
    #[serde(default)]
    foe: Vec<FoeDef>,
    #[serde(default)]
    arena: Vec<ArenaDef>,
    #[serde(default)]
    curse: Vec<CurseDef>,
    #[serde(default)]
    perk: Vec<PerkDef>,
    #[serde(default)]
    mission: Vec<MissionDef>,
    #[serde(default)]
    trial: Vec<TrialDef>,
    #[serde(default)]
    puzzles: Option<PuzzleRules>,
    #[serde(default)]
    medal: Vec<MedalDef>,
    #[serde(default)]
    detour: Vec<DetourDef>,
}

/// Everything `data/quest/` declares.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestData {
    pub modes: Vec<QuestModeDef>,
    pub warbands: Vec<WarbandDef>,
    pub relics: Vec<RelicDef>,
    pub potions: Vec<PotionDef>,
    pub gear: Vec<GearDef>,
    pub marks: Vec<MarkDef>,
    pub events: Vec<EventDef>,
    pub foes: Vec<FoeDef>,
    pub arenas: Vec<ArenaDef>,
    /// In their order.
    pub curses: Vec<CurseDef>,
    pub perks: Vec<PerkDef>,
    pub missions: Vec<MissionDef>,
    pub trials: Vec<TrialDef>,
    /// None: no run has a puzzle on its way.
    pub puzzles: Option<PuzzleRules>,
    pub medals: Vec<MedalDef>,
    pub detours: Vec<DetourDef>,
}

fn find<'a, T>(list: &'a [T], id: &str, of: impl Fn(&T) -> &str) -> Option<&'a T> {
    list.iter().find(|entry| of(entry) == id)
}

impl QuestData {
    /// Reads the files, each given with its name for the messages, and checks them against the
    /// pieces and tiles of the game.
    pub fn from_toml(files: &[(&str, &str)], pieces: &[PieceDef], tiles: &[TileDef]) -> Result<QuestData, String> {
        let mut data = QuestData::default();
        for (name, text) in files {
            let file: QuestFile = toml::from_str(text).map_err(|error| format!("{name}: {error}"))?;
            data.modes.extend(file.mode);
            data.warbands.extend(file.warband);
            data.relics.extend(file.relic);
            data.potions.extend(file.potion);
            data.gear.extend(file.gear);
            data.marks.extend(file.mark);
            data.events.extend(file.event);
            data.foes.extend(file.foe);
            data.arenas.extend(file.arena);
            data.curses.extend(file.curse);
            data.perks.extend(file.perk);
            data.missions.extend(file.mission);
            data.trials.extend(file.trial);
            data.medals.extend(file.medal);
            data.detours.extend(file.detour);
            if let Some(puzzles) = file.puzzles {
                if data.puzzles.is_some() {
                    return Err(format!("{name}: [puzzles] is declared twice"));
                }
                data.puzzles = Some(puzzles);
            }
        }
        data.modes.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        data.curses.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        data.perks.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        data.validate(pieces, tiles)?;
        Ok(data)
    }

    pub fn mode(&self, id: &str) -> Option<&QuestModeDef> {
        find(&self.modes, id, |entry| &entry.id)
    }

    pub fn warband(&self, id: &str) -> Option<&WarbandDef> {
        find(&self.warbands, id, |entry| &entry.id)
    }

    pub fn relic(&self, id: &str) -> Option<&RelicDef> {
        find(&self.relics, id, |entry| &entry.id)
    }

    pub fn potion(&self, id: &str) -> Option<&PotionDef> {
        find(&self.potions, id, |entry| &entry.id)
    }

    pub fn gear(&self, id: &str) -> Option<&GearDef> {
        find(&self.gear, id, |entry| &entry.id)
    }

    pub fn mark(&self, id: &str) -> Option<&MarkDef> {
        find(&self.marks, id, |entry| &entry.id)
    }

    pub fn event(&self, id: &str) -> Option<&EventDef> {
        find(&self.events, id, |entry| &entry.id)
    }

    pub fn foe(&self, id: &str) -> Option<&FoeDef> {
        find(&self.foes, id, |entry| &entry.id)
    }

    pub fn arena(&self, id: &str) -> Option<&ArenaDef> {
        find(&self.arenas, id, |entry| &entry.id)
    }

    pub fn curse(&self, id: &str) -> Option<&CurseDef> {
        find(&self.curses, id, |entry| &entry.id)
    }

    pub fn perk(&self, id: &str) -> Option<&PerkDef> {
        find(&self.perks, id, |entry| &entry.id)
    }

    pub fn trial(&self, id: &str) -> Option<&TrialDef> {
        find(&self.trials, id, |entry| &entry.id)
    }

    pub fn medal(&self, id: &str) -> Option<&MedalDef> {
        find(&self.medals, id, |entry| &entry.id)
    }

    pub fn detour(&self, id: &str) -> Option<&DetourDef> {
        find(&self.detours, id, |entry| &entry.id)
    }

    /// The warbands a run of `mode` may start with.
    pub fn warbands_of<'a>(&'a self, mode: &'a QuestModeDef) -> impl Iterator<Item = &'a WarbandDef> {
        self.warbands.iter().filter(|warband| {
            if mode.warbands.is_empty() {
                !warband.named
            } else {
                mode.warbands.contains(&warband.id)
            }
        })
    }

    /// Checks every id and every reference. The message names the first thing that is wrong.
    pub fn validate(&self, pieces: &[PieceDef], tiles: &[TileDef]) -> Result<(), String> {
        fn unique<'a>(what: &str, ids: impl Iterator<Item = &'a str>) -> Result<(), String> {
            let mut seen: Vec<&str> = Vec::new();
            for id in ids {
                let plain = !id.is_empty()
                    && id
                        .chars()
                        .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_');
                if !plain {
                    return Err(format!("{what} '{id}': an id is made of a-z, 0-9 and _"));
                }
                if seen.contains(&id) {
                    return Err(format!("{what} '{id}' is declared twice"));
                }
                seen.push(id);
            }
            Ok(())
        }
        unique("mode", self.modes.iter().map(|entry| entry.id.as_str()))?;
        unique("warband", self.warbands.iter().map(|entry| entry.id.as_str()))?;
        unique("relic", self.relics.iter().map(|entry| entry.id.as_str()))?;
        unique("potion", self.potions.iter().map(|entry| entry.id.as_str()))?;
        unique("gear", self.gear.iter().map(|entry| entry.id.as_str()))?;
        unique("event", self.events.iter().map(|entry| entry.id.as_str()))?;
        unique("foe", self.foes.iter().map(|entry| entry.id.as_str()))?;
        unique("arena", self.arenas.iter().map(|entry| entry.id.as_str()))?;
        unique("curse", self.curses.iter().map(|entry| entry.id.as_str()))?;
        unique("perk", self.perks.iter().map(|entry| entry.id.as_str()))?;
        unique("mission", self.missions.iter().map(|entry| entry.id.as_str()))?;
        unique("trial", self.trials.iter().map(|entry| entry.id.as_str()))?;
        unique("medal", self.medals.iter().map(|entry| entry.id.as_str()))?;
        unique("detour", self.detours.iter().map(|entry| entry.id.as_str()))?;
        // The id of a unit's piece in a battle names its gear and its mark (`outfit.rs`).
        let worn = || {
            let gear = self.gear.iter().map(|entry| entry.id.as_str());
            gear.chain(self.marks.iter().map(|entry| entry.id.as_str()))
        };
        unique("gear or mark", worn())?;
        if worn().any(|id| id == crate::outfit::BLESSED) {
            return Err(format!(
                "no gear and no mark is called '{}': that names the pieces a relic changes",
                crate::outfit::BLESSED
            ));
        }

        let piece = |owner: &str, id: &str| {
            pieces
                .iter()
                .find(|piece| piece.id == id)
                .ok_or_else(|| format!("{owner}: unknown piece '{id}'"))
        };
        let royal = |owner: &str, id: &str| match piece(owner, id) {
            Ok(found) if found.royal => Ok(()),
            Ok(_) => Err(format!("{owner}: the leader '{id}' is not a royal piece")),
            Err(error) => Err(error),
        };
        let soldier = |owner: &str, id: &str| match piece(owner, id) {
            Ok(found) if !found.royal => Ok(()),
            Ok(_) => Err(format!("{owner}: '{id}' is a royal piece, and an army has one leader")),
            Err(error) => Err(error),
        };
        // A battle of a run is fought on squares.
        let sound = |owner: &str, boon: &Boon| {
            boon.check_alone(Ground::Square, &|id| pieces.iter().find(|piece| piece.id == id))
                .map_err(|error| format!("{owner}: {error}"))
        };

        for potion in &self.potions {
            let owner = format!("potion '{}'", potion.id);
            if potion.effect.is_some() != potion.drink.is_empty() {
                return Err(format!(
                    "{owner}: it is used in a battle (`effect`) or drunk on the way (`drink`), one of the two"
                ));
            }
            if potion
                .drink
                .iter()
                .any(|effect| matches!(effect, EventEffect::Loot { .. }))
            {
                return Err(format!(
                    "{owner}: what is drunk works at once, and `loot` asks for a choice"
                ));
            }
            match &potion.effect {
                Some(
                    ItemEffect::Summon { piece: id }
                    | ItemEffect::Transform { piece: id, .. }
                    | ItemEffect::Hex { piece: id, .. },
                ) => soldier(&owner, id)?,
                Some(ItemEffect::Tile { tile }) => {
                    if !tiles.iter().any(|known| known.id == *tile) {
                        return Err(format!("{owner}: unknown tile '{tile}'"));
                    }
                }
                Some(ItemEffect::Haste { moves }) if *moves < LEAST_HASTE => {
                    return Err(format!(
                        "{owner}: a turn has one move anyway, `moves` is {LEAST_HASTE} or more"
                    ));
                }
                Some(
                    ItemEffect::Strike { .. }
                    | ItemEffect::Charm { .. }
                    | ItemEffect::Haste { .. }
                    | ItemEffect::Blast { .. }
                    | ItemEffect::Swap,
                )
                | None => {}
            }
        }
        // A potion that starts a battle in the satchel is one that is used there.
        let lent = |owner: &str, item: &str| match self.potion(item) {
            None => Err(format!("{owner}: unknown potion '{item}'")),
            Some(potion) if potion.is_tonic() => {
                Err(format!("{owner}: '{item}' is drunk on the way, not used in a battle"))
            }
            Some(_) => Ok(()),
        };
        // The effect of a relic, then what is an effect besides: the price of a relic, a curse, a perk.
        let relics = self
            .relics
            .iter()
            .map(|relic| (format!("relic '{}'", relic.id), &relic.effect, true));
        let drawbacks = self
            .relics
            .iter()
            .filter_map(|relic| Some((format!("relic '{}'", relic.id), relic.drawback.as_ref()?, false)));
        let curses = self
            .curses
            .iter()
            .map(|curse| (format!("curse '{}'", curse.id), &curse.effect, false));
        let perks = self
            .perks
            .iter()
            .map(|perk| (format!("perk '{}'", perk.id), &perk.effect, false));
        for (owner, effect, of_relic) in relics.chain(drawbacks).chain(curses).chain(perks) {
            match effect {
                RelicEffect::Reinforce { piece: id } => soldier(&owner, id)?,
                RelicEffect::Boon { boon, .. } => sound(&owner, boon)?,
                RelicEffect::BattlePotion { item } => lent(&owner, item)?,
                RelicEffect::Discount { percent }
                | RelicEffect::EnemyBudget { percent }
                | RelicEffect::Poorer { percent }
                | RelicEffect::Cheaper { percent, .. }
                | RelicEffect::WeakerPer { most: percent, .. }
                    if *percent >= 100 =>
                {
                    return Err(format!("{owner}: {percent} percent leaves nothing"));
                }
                RelicEffect::Copy if !of_relic => {
                    return Err(format!("{owner}: only the effect of a relic copies another relic"));
                }
                _ => {}
            }
        }
        if let Some(mission) = self.missions.iter().find(|mission| mission.goal.count() == 0) {
            return Err(format!(
                "mission '{}': a goal of 0 is met before anything is done",
                mission.id
            ));
        }
        for trial in &self.trials {
            let owner = format!("trial '{}'", trial.id);
            if trial.turns == 0 || trial.budget == 0 {
                return Err(format!("{owner}: it lasts some turns against some enemy"));
            }
            if matches!(trial.goal, TrialGoal::Take { count: 0 } | TrialGoal::Worth { value: 0 }) {
                return Err(format!("{owner}: a goal of 0 is met before anything is done"));
            }
        }
        if let Some(puzzles) = &self.puzzles {
            if puzzles.variants.is_empty() {
                return Err("[puzzles]: it names no variant to draw puzzles of".to_string());
            }
            if puzzles.rating > puzzles.most {
                return Err("[puzzles]: the first rating is above the most".to_string());
            }
        }
        for gear in &self.gear {
            let owner = format!("gear '{}'", gear.id);
            if !gear.moves_of.is_empty() {
                soldier(&owner, &gear.moves_of)?;
            }
            if gear.boon != Boon::default() {
                sound(&owner, &gear.boon)?;
            }
        }
        for mark in &self.marks {
            let owner = format!("mark '{}'", mark.id);
            if mark.boon != Boon::default() {
                sound(&owner, &mark.boon)?;
            } else if mark.wild.is_none() {
                return Err(format!("{owner}: it changes nothing"));
            }
        }
        for medal in &self.medals {
            let owner = format!("medal '{}'", medal.id);
            if medal.is_idle() {
                return Err(format!("{owner}: it changes nothing"));
            }
            if !medal.escort.is_empty() {
                soldier(&owner, &medal.escort)?;
            }
            if !medal.lends.is_empty() {
                lent(&owner, &medal.lends)?;
            }
            if medal.feat.as_ref().is_some_and(|feat| feat.effects.is_empty()) {
                return Err(format!("{owner}: its feat is worth nothing"));
            }
        }
        if let Some(detour) = self.detours.iter().find(|detour| detour.effects.is_empty()) {
            return Err(format!("detour '{}': nothing is found on it", detour.id));
        }

        for warband in &self.warbands {
            let owner = format!("warband '{}'", warband.id);
            royal(&owner, &warband.leader)?;
            for unit in &warband.units {
                soldier(&owner, unit)?;
            }
            if warband.units.len() >= crate::run::ROSTER {
                return Err(format!("{owner}: an army has at most {} units", crate::run::ROSTER));
            }
            for relic in &warband.relics {
                if self.relic(relic).is_none() {
                    return Err(format!("{owner}: unknown relic '{relic}'"));
                }
            }
            for potion in &warband.potions {
                if self.potion(potion).is_none() {
                    return Err(format!("{owner}: unknown potion '{potion}'"));
                }
            }
        }
        for event in &self.events {
            if event.options.is_empty() {
                return Err(format!("event '{}' has no answer", event.id));
            }
            // An answer that costs nothing lets everybody walk on.
            if event.options.iter().all(|option| option.gold > 0) {
                return Err(format!("event '{}': one answer must be free", event.id));
            }
        }
        for arena in &self.arenas {
            if arena.weight == 0 {
                return Err(format!("arena '{}': a weight of 0 is never drawn", arena.id));
            }
        }
        for foe in &self.foes {
            let owner = format!("foe '{}'", foe.id);
            if !foe.kind.is_fight() {
                return Err(format!("{owner}: its kind is battle, elite or boss"));
            }
            royal(&owner, &foe.leader)?;
            for id in foe.pieces.iter().chain(&foe.front).chain(&foe.guards) {
                soldier(&owner, id)?;
            }
            if foe.mirror != (foe.families.is_empty() && foe.pieces.is_empty()) {
                return Err(format!(
                    "{owner}: it draws its pieces from families or a list of pieces, or mirrors the player's and draws none"
                ));
            }
            if foe.budget == 0 {
                return Err(format!("{owner}: a budget of 0 is no army"));
            }
            for arena in &foe.arenas {
                if self.arena(arena).is_none() {
                    return Err(format!("{owner}: unknown arena '{arena}'"));
                }
            }
            for id in &foe.potions {
                let potion = self
                    .potion(id)
                    .ok_or_else(|| format!("{owner}: unknown potion '{id}'"))?;
                if matches!(
                    potion.effect,
                    None | Some(ItemEffect::Tile { .. } | ItemEffect::Haste { .. } | ItemEffect::Swap)
                ) {
                    return Err(format!(
                        "{owner}: no bot knows how to use '{id}', so it is not for an enemy"
                    ));
                }
            }
            if !matches!(foe.ranks, 0 | 2 | 3) {
                return Err(format!("{owner}: an army stands on 2 or 3 ranks, not {}", foe.ranks));
            }
        }
        let unlock = |owner: &str, unlock: &Option<Unlock>| match unlock {
            Some(Unlock::Wins { mode, .. }) if !mode.is_empty() && self.mode(mode).is_none() => {
                Err(format!("{owner}: it unlocks with the unknown mode '{mode}'"))
            }
            Some(Unlock::Wins { count: 0, .. } | Unlock::Bosses { count: 0 } | Unlock::Steps { count: 0 }) => {
                Err(format!("{owner}: what unlocks with nothing done is not locked"))
            }
            _ => Ok(()),
        };
        for warband in &self.warbands {
            unlock(&format!("warband '{}'", warband.id), &warband.unlock)?;
        }
        for mode in &self.modes {
            unlock(&format!("mode '{}'", mode.id), &mode.unlock)?;
            if mode.leaning.is_some_and(|percent| percent > 100) {
                return Err(format!("mode '{}': leaning is a percentage", mode.id));
            }
        }
        for mode in &self.modes {
            let owner = format!("mode '{}'", mode.id);
            if mode.daily && mode.weekly {
                return Err(format!("{owner}: its seed is the day or the week, not both"));
            }
            if usize::from(mode.curses) > self.curses.len() {
                return Err(format!("{owner}: there are not {} curses to draw", mode.curses));
            }
            if mode.roster != 0 && !(2..=crate::run::ROSTER).contains(&usize::from(mode.roster)) {
                return Err(format!(
                    "{owner}: an army has from 2 to {} units, not {}",
                    crate::run::ROSTER,
                    mode.roster
                ));
            }
            if let Some(warband) = self
                .warbands_of(mode)
                .find(|warband| mode.roster != 0 && warband.units.len() >= usize::from(mode.roster))
            {
                return Err(format!(
                    "{owner}: the warband '{}' has more than its {} units",
                    warband.id, mode.roster
                ));
            }
            if mode.layout == Layout::Line && mode.trials + mode.puzzles > 0 {
                return Err(format!(
                    "{owner}: a line names its trials and puzzles in its pattern, a share of them is for branches"
                ));
            }
            if mode.trials + mode.puzzles > MOST_SIDE_STEPS {
                return Err(format!(
                    "{owner}: trials and puzzles take the place of battles, {MOST_SIDE_STEPS} percent of the steps at most"
                ));
            }
            if mode.has_trials() && self.trials.is_empty() {
                return Err(format!("{owner}: it has trials on its way, and there is no [[trial]]"));
            }
            if mode.has_puzzles() && self.puzzles.is_none() {
                return Err(format!("{owner}: it has puzzles on its way, and there is no [puzzles]"));
            }
            if mode.detours > 100 {
                return Err(format!("{owner}: detours is a percentage"));
            }
            if mode.detours > 0 && self.detours.is_empty() {
                return Err(format!("{owner}: its battles have detours, and there is no [[detour]]"));
            }
            if mode.detours > 0 && mode.league {
                return Err(format!("{owner}: a round of a league is played, not passed by"));
            }
            if mode.has_trials() && (mode.league || mode.auto) {
                return Err(format!(
                    "{owner}: a trial is played by the player and is no round of a league"
                ));
            }
            if mode.league {
                let steps = mode.steps().map_err(|error| format!("{owner}: {error}"))?;
                let unnamed = steps.iter().any(|step| step.kind.is_fight() && step.foe.is_none());
                // With the player the table has an even number of places: nobody sits a round out.
                if mode.layout != Layout::Line || mode.acts != 1 || unnamed || mode.rivals().len() % 2 == 0 {
                    return Err(format!(
                        "{owner}: a league is one act in a line whose fights name an odd number of rivals"
                    ));
                }
            }
        }
        // Somebody who never played has something to start with.
        let open = |mode: &&QuestModeDef| {
            mode.unlock.is_none() && self.warbands_of(mode).any(|warband| warband.unlock.is_none())
        };
        if !self.modes.iter().any(|mode| open(&mode)) {
            return Err("no mode is open from the start with an army that is".to_string());
        }
        for mode in &self.modes {
            let owner = format!("mode '{}'", mode.id);
            if mode.lives == 0 {
                return Err(format!("{owner}: a run starts with a life"));
            }
            match mode.layout {
                Layout::Branch if mode.floors < 3 => {
                    return Err(format!("{owner}: a branching act has at least 3 floors"));
                }
                Layout::Line if mode.pattern.is_empty() => {
                    return Err(format!("{owner}: a line needs its pattern"));
                }
                _ => {}
            }
            let steps = mode.steps().map_err(|error| format!("{owner}: {error}"))?;
            if mode.layout == Layout::Line && !steps.iter().any(|step| step.kind.is_fight()) {
                return Err(format!("{owner}: its pattern has no fight"));
            }
            for step in &steps {
                if let Some(foe) = &step.foe {
                    let known = self.foe(foe).ok_or_else(|| format!("{owner}: unknown foe '{foe}'"))?;
                    if known.kind != step.kind {
                        return Err(format!("{owner}: '{foe}' is not of the kind its step says"));
                    }
                }
            }
            for warband in &mode.warbands {
                if self.warband(warband).is_none() {
                    return Err(format!("{owner}: unknown warband '{warband}'"));
                }
            }
            for arena in &mode.arenas {
                if self.arena(arena).is_none() {
                    return Err(format!("{owner}: unknown arena '{arena}'"));
                }
            }
            if self.warbands_of(mode).next().is_none() {
                return Err(format!("{owner}: no army to start with"));
            }
        }
        for (what, empty) in [
            ("mode", self.modes.is_empty()),
            ("warband", self.warbands.is_empty()),
            ("arena", self.arenas.is_empty()),
            ("event", self.events.is_empty()),
            ("potion", self.potions.is_empty()),
            ("gear", self.gear.is_empty()),
        ] {
            if empty {
                return Err(format!("there is no {what}"));
            }
        }
        for kind in [NodeKind::Battle, NodeKind::Elite, NodeKind::Boss] {
            if !self
                .foes
                .iter()
                .any(|foe| foe.kind == kind && foe.acts.is_empty() && foe.arenas.is_empty() && !foe.named)
            {
                return Err(format!("no foe of the kind {kind:?} is met in every act"));
            }
        }
        for rarity in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Boss] {
            if !self.relics.iter().any(|relic| relic.rarity == rarity) {
                return Err(format!("there is no relic of the rarity {rarity:?}"));
            }
        }
        Ok(())
    }
}
