//! Medals (roadmap 67): what a unit brings the run from the battles it fights in. A unit bears one,
//! beside what it wears and the mark on it. A medal changes nothing on the board, so the piece its
//! unit is in a battle (`outfit.rs`) does not know of it.

use chess_core::Rng;
use serde::Deserialize;

use crate::data::{EventEffect, MarkDef, NodeKind, Rarity, RelicEffect};
use crate::run::{Group, Run, Unit, names, one_of, shuffle};
use crate::world::World;

/// When the feat of a medal is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feat {
    /// Its unit was taken in a battle won.
    Falls,
    /// A battle was won without a unit taken.
    Flawless,
    /// An elite or a boss was beaten.
    Triumph,
    /// A boss was beaten.
    Boss,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatDef {
    pub when: Feat,
    /// What happens then, as after an answer to an event.
    pub effects: Vec<EventEffect>,
    /// The medal is gone once it happened.
    #[serde(default)]
    pub spent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MedalDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub rarity: Rarity,
    /// Gold after every battle won the unit fought in.
    #[serde(default)]
    pub gold: u32,
    /// Added to that gold for every such battle before.
    #[serde(default)]
    pub grows: u32,
    /// Taken in a battle won, the unit is back at once, whatever the mode does with the others.
    #[serde(default)]
    pub lasting: bool,
    /// Gold for every enemy piece taken in a battle won the unit fought in.
    #[serde(default)]
    pub bounty: u32,
    /// Moves that may be taken back in a battle the unit fights in.
    #[serde(default)]
    pub takebacks: u8,
    /// A piece of this kind fights beside the unit, where a square is free; empty: none.
    #[serde(default)]
    pub escort: String,
    /// The battles the unit fights in start with this potion, besides those carried; empty: none.
    #[serde(default)]
    pub lends: String,
    /// A battle lost that the unit fought in costs no life, once: the medal is gone for it.
    #[serde(default)]
    pub saves: bool,
    /// After this many battles won the unit trains into a stronger piece, and the medal is gone.
    /// 0: never.
    #[serde(default)]
    pub trains_after: u8,
    #[serde(default)]
    pub feat: Option<FeatDef>,
}

impl MedalDef {
    /// Whether it does anything at all.
    pub(crate) fn is_idle(&self) -> bool {
        self.gold == 0
            && !self.lasting
            && self.bounty == 0
            && self.takebacks == 0
            && self.escort.is_empty()
            && self.lends.is_empty()
            && !self.saves
            && self.trains_after == 0
            && self.feat.is_none()
    }
}

impl Feat {
    /// Whether a unit did it in a battle won against an enemy of `kind`, `fell` saying whether the
    /// unit was taken and `flawless` whether nobody was.
    fn is_done(self, kind: NodeKind, fell: bool, flawless: bool) -> bool {
        match self {
            Feat::Falls => fell,
            Feat::Flawless => flawless,
            Feat::Triumph => matches!(kind, NodeKind::Elite | NodeKind::Boss),
            Feat::Boss => kind == NodeKind::Boss,
        }
    }
}

impl Run {
    fn medal<'w>(world: &World<'w>, unit: &Unit) -> Option<&'w MedalDef> {
        world.data.medal(unit.medal.as_deref()?)
    }

    /// The medals of the units that fight the next battle.
    pub(crate) fn medals<'w>(&self, world: &World<'w>) -> impl Iterator<Item = &'w MedalDef> {
        let data = world.data;
        self.fielded()
            .filter_map(move |unit| data.medal(unit.medal.as_deref()?))
    }

    /// Whether `unit` may bear `medal`: the leader bears none, and one that trains its unit is for a
    /// unit with something stronger to become.
    pub fn takes_medal(&self, world: &World, unit: &Unit, medal: &MedalDef) -> bool {
        !self.is_leader(world, unit) && (medal.trains_after == 0 || self.can_train(world, unit))
    }

    /// The unit `unit` is given the medal `id`, in place of the one it bore.
    pub(crate) fn decorate(&mut self, world: &World, id: &str, unit: Option<u32>) -> Result<(), String> {
        let unit = unit.ok_or_else(|| "name the unit that bears it".to_string())?;
        let medal = world.data.medal(id).ok_or_else(|| format!("unknown medal '{id}'"))?;
        let at = self
            .roster
            .iter()
            .position(|other| other.id == unit)
            .ok_or_else(|| format!("there is no unit {unit}"))?;
        if !self.takes_medal(world, &self.roster[at], medal) {
            return Err(format!("the {} gains nothing from that medal", self.roster[at].piece));
        }
        self.roster[at].medal = Some(id.to_string());
        self.roster[at].decorated_for = 0;
        Ok(())
    }

    /// The gold the medals of the units `fought` bring after a battle won in which `taken` enemy
    /// pieces fell.
    pub(crate) fn medal_gold(&self, world: &World, fought: &[u32], taken: u32) -> u32 {
        let plain: u32 = self
            .roster
            .iter()
            .filter(|unit| fought.contains(&unit.id))
            .filter_map(|unit| {
                let medal = Run::medal(world, unit)?;
                Some(medal.gold + medal.grows * unit.decorated_for + medal.bounty * taken)
            })
            .sum();
        let richer = self.relic_sum(world, |effect| match effect {
            RelicEffect::MedalGold { percent } => *percent,
            _ => 0,
        });
        plain * (100 + richer) / 100
    }

    /// Whether a medal brings the unit `unit` back at once when it is taken in a battle won.
    pub(crate) fn is_lasting(&self, world: &World, unit: u32) -> bool {
        self.roster
            .iter()
            .find(|other| other.id == unit)
            .and_then(|unit| Run::medal(world, unit))
            .is_some_and(|medal| medal.lasting)
    }

    /// The feats done in a battle won against an enemy of `kind`: the unit and its medal, for the
    /// units `fought`, of which `fallen` were taken.
    pub(crate) fn feats_done<'w>(
        &self,
        world: &World<'w>,
        kind: NodeKind,
        fought: &[u32],
        fallen: &[u32],
    ) -> Vec<(u32, &'w MedalDef)> {
        self.roster
            .iter()
            .filter(|unit| fought.contains(&unit.id))
            .filter_map(|unit| {
                let medal = Run::medal(world, unit)?;
                let done = medal
                    .feat
                    .as_ref()?
                    .when
                    .is_done(kind, fallen.contains(&unit.id), fallen.is_empty());
                done.then_some((unit.id, medal))
            })
            .collect()
    }

    /// What the feats `done` are worth: what they leave to choose from. A feat whose effects cannot
    /// happen (no room for a recruit) leaves the run as it was.
    pub(crate) fn reward_feats(&mut self, world: &World, done: &[(u32, &MedalDef)]) -> Vec<Group> {
        let mut groups = Vec::new();
        for (unit, medal) in done {
            let Some(feat) = &medal.feat else {
                continue;
            };
            let mut next = self.clone();
            next.note(
                format!("Huân chương {} lập công.", medal.name),
                format!("The medal {} did its feat.", medal.name_en),
            );
            let Ok(won) = next.take_effects(world, &feat.effects) else {
                continue;
            };
            *self = next;
            groups.extend(won);
            if feat.spent
                && let Some(bearer) = self.roster.iter_mut().find(|other| other.id == *unit)
            {
                bearer.medal = None;
            }
        }
        groups
    }

    /// A battle was won: the marks that fade and the medals of the units `fought` count it. A mark
    /// fades once it has seen its battles; a unit whose medal trains it becomes a stronger piece.
    pub(crate) fn count_battle(&mut self, world: &World, fought: &[u32], rng: &mut Rng) {
        let mut faded: Vec<&MarkDef> = Vec::new();
        let mut trained: Vec<(u32, String)> = Vec::new();
        for unit in self.roster.iter_mut().filter(|unit| fought.contains(&unit.id)) {
            if let Some(mark) = unit.mark.as_deref().and_then(|id| world.data.mark(id))
                && mark.fades > 0
            {
                unit.marked_for += 1;
                if unit.marked_for >= u32::from(mark.fades) {
                    unit.mark = None;
                    faded.push(mark);
                }
            }
            if let Some(medal) = Run::medal(world, unit) {
                unit.decorated_for += 1;
                if medal.trains_after > 0 && unit.decorated_for >= u32::from(medal.trains_after) {
                    trained.push((unit.id, unit.piece.clone()));
                }
            }
        }
        for mark in faded {
            self.note(
                format!("Dấu ấn {} đã phai.", mark.name),
                format!("The mark {} has faded.", mark.name_en),
            );
        }
        for (unit, piece) in trained {
            // A unit that has nothing stronger to become keeps its medal.
            let Some(better) = self.upgrades(world, rng, &piece).into_iter().next() else {
                continue;
            };
            self.promote(world, unit, &better);
            if let Some(bearer) = self.roster.iter_mut().find(|other| other.id == unit) {
                bearer.medal = None;
            }
        }
    }

    /// Whether the battle just lost costs no life: a relic stands in once an act, then the medal of
    /// a unit that fought, which is gone for it.
    pub(crate) fn is_spared(&mut self, world: &World, fought: &[u32]) -> bool {
        let stands = self
            .effects(world)
            .any(|effect| matches!(effect, RelicEffect::LastStand));
        if stands && self.stood != self.act {
            self.stood = self.act;
            self.note(
                "Thua trận, nhưng di vật giữ lại một mạng trong hồi này.".to_string(),
                "Battle lost, but a relic keeps the life this act.".to_string(),
            );
            return true;
        }
        let saver = self
            .roster
            .iter()
            .filter(|unit| fought.contains(&unit.id))
            .find_map(|unit| Some((unit.id, Run::medal(world, unit).filter(|medal| medal.saves)?)));
        let Some((unit, medal)) = saver else {
            return false;
        };
        if let Some(bearer) = self.roster.iter_mut().find(|other| other.id == unit) {
            bearer.medal = None;
        }
        self.note(
            format!("Thua trận, nhưng huân chương {} giữ lại một mạng.", medal.name),
            format!("Battle lost, but the medal {} keeps the life.", medal.name_en),
        );
        true
    }

    /// A unit that bears no medal and may bear one gets one the run draws for it.
    pub(crate) fn award(&mut self, world: &World, rng: &mut Rng) {
        let rarity = self.roll_rarity(rng, 0);
        let mut bare: Vec<usize> = (0..self.roster.len())
            .filter(|at| self.roster[*at].medal.is_none() && !self.is_leader(world, &self.roster[*at]))
            .collect();
        shuffle(rng, &mut bare);
        for at in bare {
            let fitting = world
                .data
                .medals
                .iter()
                .filter(|medal| self.takes_medal(world, &self.roster[at], medal));
            let Some(medal) = one_of(rng, rarity, fitting.map(|medal| (medal.rarity, medal))) else {
                continue;
            };
            let (name, name_en) = names(world, &self.roster[at].piece);
            self.roster[at].medal = Some(medal.id.clone());
            self.roster[at].decorated_for = 0;
            self.note(
                format!("{name} nhận huân chương {}.", medal.name),
                format!("The {name_en} is given the medal {}.", medal.name_en),
            );
            return;
        }
    }
}
