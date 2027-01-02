//! Detours (roadmap 67): a plain battle the way leads to may be passed by for a gift named
//! beforehand. Who takes it gets neither the gold nor the spoils of the battle.

use chess_core::Rng;
use serde::Deserialize;

use crate::data::{EventEffect, QuestModeDef};
use crate::run::{Run, Stage};
use crate::world::World;

/// A way round a battle, and what is found on it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetourDef {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub icon: String,
    /// What taking it does, as after an answer to an event.
    pub effects: Vec<EventEffect>,
}

/// The detour a plain battle of a run of `rules` has, as often as the mode says.
pub(crate) fn draw(world: &World, rules: &QuestModeDef, rng: &mut Rng) -> Option<String> {
    let detours = &world.data.detours;
    (rules.detours > 0 && rng.below(100) < rules.detours).then(|| detours[rng.index(detours.len())].id.clone())
}

impl Run {
    /// The detour round the battle that waits: there is one until the battle was fought once.
    pub fn detour(&self) -> Option<&str> {
        match &self.stage {
            Stage::Battle(battle) if !battle.started && battle.tries == 0 => battle.detour.as_deref(),
            _ => None,
        }
    }

    /// The battle that waits is passed by for what its detour gives.
    pub(crate) fn take_detour(&mut self, world: &World) -> Result<(), String> {
        let id = self
            .detour()
            .ok_or_else(|| "no way leads round this battle".to_string())?;
        let detour = world
            .data
            .detour(id)
            .ok_or_else(|| format!("the detour '{id}' is gone"))?;
        self.note(
            format!("Đi lối vòng: {}.", detour.name),
            format!("The detour is taken: {}.", detour.name_en),
        );
        self.stats.detours += 1;
        let groups = self.take_effects(world, &detour.effects)?;
        if groups.is_empty() {
            self.onward(world)
        } else {
            self.stage = Stage::Reward { gold: 0, groups };
            Ok(())
        }
    }
}
