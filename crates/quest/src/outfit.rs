//! What a unit is in a battle (roadmap 63): its piece with what it wears, the mark it bears and
//! what the relics and the allies of the run give it. Such a piece is a kind of its own in the game,
//! and its id says what made it, so that the run knows its units again among the pieces a battle
//! leaves. The enemy of a battle may forbid some of it (roadmap 67).

use chess_core::{Boon, Ground, MADE_SEPARATOR, PieceDef, TraitAxis};

use crate::data::{Ban, MarkDef, RelicEffect, Who, Wild};
use crate::run::{Battle, Run, Unit};
use crate::world::{World, is_front};

/// Ends the id of a piece the relics or the allies of a run changed. No gear and no mark has this
/// id (`QuestData::validate`), so none is mistaken for it.
pub(crate) const BLESSED: &str = "blessed";

/// `piece` is of the race or class `kin` too.
pub(crate) fn join(piece: &mut PieceDef, kin: &str) {
    if !piece.traits.iter().any(|id| id == kin) {
        piece.traits.push(kin.to_string());
    }
}

impl Who {
    /// Whether `unit` of `run`, a `piece`, is one of them. Twins and loners are told by the whole
    /// army, fit or not: who fought must not change what a unit was in the battle.
    fn takes(self, run: &Run, unit: &Unit, piece: &PieceDef) -> bool {
        let is_twin = || {
            run.roster
                .iter()
                .any(|other| other.id != unit.id && other.piece == unit.piece)
        };
        match self {
            Who::Army => true,
            Who::Leader => piece.royal,
            Who::Soldiers => !piece.royal && is_front(piece),
            Who::Officers => !piece.royal && !is_front(piece),
            Who::Twins => is_twin(),
            Who::Loners => !piece.royal && !is_twin(),
        }
    }
}

impl Wild {
    /// `piece` counts as one of every race, or of every class, there is.
    fn given_to(self, piece: &mut PieceDef, world: &World) {
        let axis = match self {
            Wild::Races => TraitAxis::Race,
            Wild::Classes => TraitAxis::Class,
        };
        for def in world.sources.traits.iter().filter(|def| def.axis == axis) {
            join(piece, &def.id);
        }
    }
}

impl MarkDef {
    /// `piece` bearing this.
    pub fn borne_by(&self, piece: &PieceDef, world: &World) -> PieceDef {
        let mut marked = self.boon.given_to(piece, Ground::Square, |id| world.piece(id));
        if let Some(wild) = self.wild {
            wild.given_to(&mut marked, world);
        }
        marked.id = format!("{}{MADE_SEPARATOR}{}", piece.id, self.id);
        marked.name = format!("{} ({})", piece.name, self.name);
        let english = if piece.name_en.is_empty() {
            &piece.name
        } else {
            &piece.name_en
        };
        marked.name_en = format!("{english} ({})", self.name_en);
        marked
    }

    /// Whether it gives a unit of `piece` anything: more races or classes, or something of its boon
    /// that fits the piece. A mark that does not is not engraved.
    pub(crate) fn suits(&self, piece: &PieceDef, world: &World) -> bool {
        let worth_alone = Boon {
            value: self.boon.value,
            ..Boon::default()
        };
        let given = |boon: &Boon| boon.given_to(piece, Ground::Square, |id| world.piece(id));
        self.wild.is_some() || given(&self.boon) != given(&worth_alone)
    }
}

/// What the enemy of `battle` forbids the player: nothing, where a relic of the run unbinds it.
pub(crate) fn bans_of<'a>(world: &World<'a>, run: &Run, battle: &Battle) -> &'a [Ban] {
    let unbound = run.effects(world).any(|effect| matches!(effect, RelicEffect::Unbound));
    match world.data.foe(&battle.foe) {
        Some(foe) if !unbound => &foe.bans,
        _ => &[],
    }
}

/// What is forbidden in the battle `run` is at; nothing outside one.
pub(crate) fn bans_now<'a>(world: &World<'a>, run: &Run) -> &'a [Ban] {
    run.battle().map_or(&[], |battle| bans_of(world, run, battle))
}

/// The piece `unit` is in a battle of `run` whose enemy forbids `bans`: its own, or one made for
/// the run.
pub fn fielded(world: &World, run: &Run, unit: &Unit, bans: &[Ban]) -> Result<PieceDef, String> {
    let find = |id: &str| world.piece(id);
    let piece = find(&unit.piece).ok_or_else(|| format!("unknown piece '{}'", unit.piece))?;
    let mut made = piece.clone();
    if let Some(id) = unit.gear.as_ref().filter(|_| !bans.contains(&Ban::Gear)) {
        let gear = world.data.gear(id).ok_or_else(|| format!("unknown gear '{id}'"))?;
        made = gear.worn_by(piece, &find);
    }
    if let Some(id) = unit.mark.as_ref().filter(|_| !bans.contains(&Ban::Marks)) {
        let mark = world.data.mark(id).ok_or_else(|| format!("unknown mark '{id}'"))?;
        made = mark.borne_by(&made, world);
    }
    // The allies of the leader are no relic: no enemy forbids them.
    let mut blessed = piece.royal && !run.allies.is_empty();
    if blessed {
        for kin in &run.allies {
            join(&mut made, kin);
        }
    }
    let relics = run.effects(world).filter(|_| !bans.contains(&Ban::Blessings));
    for effect in relics {
        match effect {
            RelicEffect::Boon { to, kin, few, boon }
                if to.takes(run, unit, piece)
                    && (kin.is_empty() || made.traits.contains(kin))
                    && (*few == 0 || run.roster.len() <= usize::from(*few)) =>
            {
                made = boon.given_to(&made, Ground::Square, find);
                blessed = true;
            }
            RelicEffect::Kin { to, wild } if to.takes(run, unit, piece) => {
                wild.given_to(&mut made, world);
                blessed = true;
            }
            _ => {}
        }
    }
    if blessed {
        made.id = format!("{}{MADE_SEPARATOR}{BLESSED}", made.id);
    }
    Ok(made)
}

/// The id of that piece in the battle `run` is in, or would be in against an enemy that forbids
/// nothing: what the run knows `unit` by among the pieces a battle leaves.
pub fn fielded_id(world: &World, run: &Run, unit: &Unit) -> String {
    fielded(world, run, unit, bans_now(world, run)).map_or_else(|_| unit.piece.clone(), |piece| piece.id)
}
