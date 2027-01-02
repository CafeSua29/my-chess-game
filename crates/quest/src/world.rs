//! What a run is played with: the files of `data/quest/` and the catalog of the game they refer
//! to. The host builds a [`World`] from its catalog; nothing here reads a file.

use chess_core::{BoardDef, BoardShape, ItemEffect, ModeDef, PieceDef, Sources, piece_cost, placeable};

use crate::data::{ArenaDef, FoeDef, NodeKind, QuestData, QuestModeDef, RelicEffect, TrialDef};

/// The most a piece that stands in the front rank by itself costs: the pawns and their like.
pub const FRONT_UNIT_COST: u32 = 160;

/// Families of pieces made for boards a run is not fought on, or for a game of their own.
const OTHER_BOARDS: [&str; 4] = ["hex", "banqi", "commander", "circular"];

/// A ground with the mode and board of the game it names.
#[derive(Debug, Clone)]
pub struct Ground<'a> {
    pub def: &'a ArenaDef,
    pub mode: ModeDef,
    pub board: &'a BoardDef,
    /// The rules a battle adds to those of the ground: those of its enemy ([`FoeDef::rules`]) or
    /// the ones its mode drew for it ([`QuestModeDef::twists`]); empty: the ground as it is.
    pub rules: String,
    /// The file the armies start from: they stand in the middle of a side wider than they are.
    pub offset: u8,
    /// How many armies meet here: the player's and one enemy, or two that fight each other too.
    pub players: u8,
}

impl Ground<'_> {
    /// Something may be hidden from a player here: fog, or pieces in ambush.
    pub fn hides(&self) -> bool {
        self.mode.fog || self.mode.ambush > 0
    }

    /// Whether `trial` may be fought here: by two armies, and with nothing hidden where its goal is
    /// met by what the enemy loses (see [`TrialGoal::is_judged_in_play`]).
    pub fn takes_trial(&self, trial: &TrialDef) -> bool {
        self.players == 2 && !(trial.goal.is_judged_in_play() && self.hides())
    }
}

/// The file an army of [`crate::run::WIDTH`] files starts from on `board`, where it has room for one:
/// a board of squares for two, or a cross for three.
fn offset_on(board: &BoardDef) -> Option<u8> {
    let width = crate::run::WIDTH;
    if !board.base.is_empty() {
        return None;
    }
    match (board.shape, board.player_count()) {
        (BoardShape::Rectangle, 2) => Some(board.width.checked_sub(width)? / 2),
        (BoardShape::Cross, 3) => (board.width.checked_sub(board.corner * 2)? >= width)
            .then(|| board.corner + (board.width - board.corner * 2 - width) / 2),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub struct World<'a> {
    pub data: &'a QuestData,
    pub sources: Sources<'a>,
    grounds: Vec<Ground<'a>>,
    /// The rules of the game, for the name of those an enemy brings ([`FoeDef::rules`]).
    modes: &'a [ModeDef],
    /// The pieces a run may bring: every piece that is not royal and may stand on every ground.
    pool: Vec<&'a PieceDef>,
}

/// The rules a battle against `foe` adds to those of its ground: the enemy's own come before the
/// ones drawn for the battle.
pub fn added_rules<'r>(foe: &'r FoeDef, twist: &'r str) -> &'r str {
    if foe.rules.is_empty() { twist } else { &foe.rules }
}

/// Whether `piece` belongs in the front rank: it promotes like a pawn, or is as cheap as one.
pub fn is_front(piece: &PieceDef) -> bool {
    !piece.promotes_to.is_empty() || piece_cost(piece) <= FRONT_UNIT_COST
}

impl<'a> World<'a> {
    /// `mode_of` reads the rules a ground names (`fog+terrain`) as the catalog does; `modes` are
    /// the rules it puts together.
    pub fn new(
        data: &'a QuestData,
        sources: Sources<'a>,
        boards: &'a [BoardDef],
        modes: &'a [ModeDef],
        mode_of: &dyn Fn(&str) -> Result<ModeDef, String>,
    ) -> Result<World<'a>, String> {
        let mut grounds = Vec::with_capacity(data.arenas.len());
        // The rules enemies bring, each once; the ground as it is comes first.
        let mut brought: Vec<&str> = vec![""];
        let twists = data.modes.iter().flat_map(|mode| &mode.twists);
        for rules in data.foes.iter().map(|foe| &foe.rules).chain(twists) {
            if !brought.contains(&rules.as_str()) {
                brought.push(rules);
            }
        }
        for rules in brought {
            for def in &data.arenas {
                let fail = |message: String| format!("arena '{}': {message}", def.id);
                let board = boards
                    .iter()
                    .find(|board| board.id == def.board)
                    .ok_or_else(|| fail(format!("unknown board '{}'", def.board)))?;
                let offset = offset_on(board).ok_or_else(|| {
                    fail(format!(
                        "the board '{}' has no side of {} files for two players, or three on a cross",
                        board.id,
                        crate::run::WIDTH
                    ))
                })?;
                let mut mode = if rules.is_empty() {
                    mode_of(&def.mode).map_err(fail)?
                } else {
                    // Rules that do not go with those of a ground are not fought under there.
                    let Ok(mode) = mode_of(&format!("{}+{rules}", def.mode)) else {
                        continue;
                    };
                    if mode.supports(board).is_err() {
                        continue;
                    }
                    mode
                };
                // A leader is taken, not mated: every piece and every potion works under that rule.
                mode.win = "capture_royal".to_string();
                grounds.push(Ground {
                    def,
                    mode,
                    board,
                    rules: rules.to_string(),
                    offset,
                    players: board.player_count(),
                });
            }
        }
        // A unit fights wherever the way leads: only pieces every ground takes are brought.
        let mut everywhere: Option<Vec<&'a PieceDef>> = None;
        for ground in &grounds {
            let here = placeable(&ground.mode, ground.board, &sources)
                .map_err(|error| format!("arena '{}': {error}", ground.def.id))?;
            everywhere = Some(match everywhere {
                None => here,
                Some(known) => known
                    .into_iter()
                    .filter(|piece| here.iter().any(|other| other.id == piece.id))
                    .collect(),
            });
        }
        let everywhere = everywhere.unwrap_or_default();
        let fits = |id: &str| everywhere.iter().any(|piece| piece.id == id);
        let pool: Vec<&PieceDef> = everywhere
            .iter()
            .copied()
            .filter(|piece| {
                !piece.royal
                    && !piece.immobile
                    && !piece.moves.is_empty()
                    && piece.combined_arms().is_none()
                    && !OTHER_BOARDS.iter().any(|family| piece.family.starts_with(family))
            })
            .collect();
        // The player is told the rules an enemy brings by their own name: one rule, not a mix.
        let known = |rules: &str| modes.iter().any(|mode| mode.id == rules);
        if let Some(foe) = data.foes.iter().find(|foe| !foe.rules.is_empty() && !known(&foe.rules)) {
            return Err(format!(
                "foe '{}': its rules '{}' are no rule of the game (one id of data/modes)",
                foe.id, foe.rules
            ));
        }
        for mode in &data.modes {
            if let Some(twist) = mode.twists.iter().find(|twist| !known(twist)) {
                return Err(format!(
                    "mode '{}': its twist '{twist}' is no rule of the game (one id of data/modes)",
                    mode.id
                ));
            }
        }
        let world = World {
            data,
            sources,
            grounds,
            modes,
            pool,
        };
        let recruit = |owner: String, id: &str| {
            if world.pool.iter().any(|piece| piece.id == id) {
                Ok(())
            } else {
                Err(format!("{owner}: the piece '{id}' cannot fight on every ground"))
            }
        };
        let lead = |owner: String, id: &str| {
            if fits(id) {
                Ok(())
            } else {
                Err(format!("{owner}: the leader '{id}' cannot stand on every ground"))
            }
        };
        for warband in &data.warbands {
            lead(format!("warband '{}'", warband.id), &warband.leader)?;
            for unit in &warband.units {
                recruit(format!("warband '{}'", warband.id), unit)?;
            }
        }
        for foe in &data.foes {
            lead(format!("foe '{}'", foe.id), &foe.leader)?;
            for id in foe.pieces.iter().chain(&foe.front).chain(&foe.guards) {
                recruit(format!("foe '{}'", foe.id), id)?;
            }
            let (back, front) = world.ranks_of(foe);
            if !foe.mirror && (back.is_empty() || front.is_empty()) {
                return Err(format!("foe '{}': nothing to draw its army from", foe.id));
            }
            if !world.grounds.iter().any(|ground| world.takes(ground, foe, "")) {
                return Err(format!(
                    "foe '{}': its rules '{}' go with none of its grounds",
                    foe.id, foe.rules
                ));
            }
        }
        for gear in data.gear.iter().filter(|gear| !gear.emblem.is_empty()) {
            if !world.sources.traits.iter().any(|def| def.id == gear.emblem) {
                return Err(format!("gear '{}': '{}' is no race or class", gear.id, gear.emblem));
            }
        }
        for medal in data.medals.iter().filter(|medal| !medal.escort.is_empty()) {
            recruit(format!("medal '{}'", medal.id), &medal.escort)?;
        }
        let relics = data.relics.iter().map(|relic| (&relic.id, &relic.effect));
        let drawbacks = data
            .relics
            .iter()
            .filter_map(|relic| Some((&relic.id, relic.drawback.as_ref()?)));
        let curses = data.curses.iter().map(|curse| (&curse.id, &curse.effect));
        let perks = data.perks.iter().map(|perk| (&perk.id, &perk.effect));
        for (id, effect) in relics.chain(drawbacks).chain(curses).chain(perks) {
            match effect {
                RelicEffect::Reinforce { piece } => recruit(format!("'{id}'"), piece)?,
                RelicEffect::Boon { kin, .. }
                    if !kin.is_empty() && !world.sources.traits.iter().any(|def| def.id == *kin) =>
                {
                    return Err(format!("'{id}': '{kin}' is no race or class"));
                }
                _ => {}
            }
        }
        for mode in &data.modes {
            let grounds = world.grounds_of(mode, None, "", u8::MAX);
            if grounds.is_empty() {
                return Err(format!("mode '{}': no ground to fight on", mode.id));
            }
            if mode.has_trials() && !data.trials.iter().any(|trial| world.offers_trial(mode, trial)) {
                return Err(format!(
                    "mode '{}': a trial is fought by two armies, and one that counts what the enemy loses where \
                     nothing is hidden: none of its trials has an enemy and a ground",
                    mode.id
                ));
            }
            let fought = |twist: &&String| {
                world
                    .grounds
                    .iter()
                    .any(|ground| ground.rules == **twist && mode.fights_on(ground.def))
            };
            if let Some(twist) = mode.twists.iter().find(|twist| !fought(twist)) {
                return Err(format!(
                    "mode '{}': its twist '{twist}' goes with none of its grounds",
                    mode.id
                ));
            }
        }
        Ok(world)
    }

    pub fn pool(&self) -> &[&'a PieceDef] {
        &self.pool
    }

    pub fn grounds(&self) -> &[Ground<'a>] {
        &self.grounds
    }

    /// The ground `id` as `foe` fights on it: with the rules it brings.
    pub fn ground(&self, id: &str, foe: &FoeDef) -> Option<&Ground<'a>> {
        self.ground_under(id, &foe.rules)
    }

    /// Whether a run of `mode` has an enemy and a ground for `trial`.
    pub fn offers_trial(&self, mode: &QuestModeDef, trial: &TrialDef) -> bool {
        self.data.foes.iter().any(|foe| {
            foe.kind == NodeKind::Battle
                && !foe.named
                && foe.fights_trials()
                && self
                    .grounds_of(mode, Some(foe), "", u8::MAX)
                    .iter()
                    .any(|ground| ground.takes_trial(trial))
        })
    }

    /// The ground `id` with `rules` added to its own; empty: as it is.
    pub fn ground_under(&self, id: &str, rules: &str) -> Option<&Ground<'a>> {
        self.grounds
            .iter()
            .find(|ground| ground.def.id == id && ground.rules == rules)
    }

    /// Whether `foe` fights on `ground`: one of its grounds, under its rules or, where it has none,
    /// under `twist`. A battle won by lasting is fought against one enemy.
    fn takes(&self, ground: &Ground, foe: &FoeDef, twist: &str) -> bool {
        ground.rules == added_rules(foe, twist)
            && (foe.arenas.is_empty() || foe.arenas.contains(&ground.def.id))
            && (foe.survive == 0 || ground.players == 2)
    }

    /// The rules `foe` brings, for their name and what they say.
    pub fn rules_of(&self, foe: &FoeDef) -> Option<&ModeDef> {
        self.rules_named(&foe.rules)
    }

    /// The rules of the game a battle adds to its ground, by their id.
    pub fn rules_named(&self, id: &str) -> Option<&ModeDef> {
        self.modes.iter().find(|mode| mode.id == id)
    }

    /// Whether the potion `id` does anything in a battle on `ground`: a tonic is drunk on the way,
    /// and a tile that conceals pieces needs fog.
    pub fn works_on(&self, ground: &Ground, id: &str) -> bool {
        match self.data.potion(id).and_then(|potion| potion.effect.as_ref()) {
            Some(ItemEffect::Tile { tile }) => self
                .sources
                .tiles
                .iter()
                .find(|other| other.id == *tile)
                .is_some_and(|tile| ground.mode.fog || !tile.conceals),
            Some(
                ItemEffect::Summon { .. }
                | ItemEffect::Strike { .. }
                | ItemEffect::Charm { .. }
                | ItemEffect::Transform { .. }
                | ItemEffect::Haste { .. }
                | ItemEffect::Blast { .. }
                | ItemEffect::Hex { .. }
                | ItemEffect::Swap,
            ) => true,
            None => false,
        }
    }

    /// A piece of the catalog, royal ones too.
    pub fn piece(&self, id: &str) -> Option<&'a PieceDef> {
        self.sources.pieces.iter().find(|piece| piece.id == id)
    }

    /// What a unit of `piece` costs; 0 for a piece the catalog no longer has.
    pub fn cost(&self, id: &str) -> u32 {
        self.piece(id).map_or(0, piece_cost)
    }

    /// The grounds a battle of `mode` against `foe` may be fought on in `act`, with the rules
    /// `twist` where the enemy has none of its own.
    pub fn grounds_of(&self, mode: &QuestModeDef, foe: Option<&FoeDef>, twist: &str, act: u8) -> Vec<&Ground<'a>> {
        self.grounds
            .iter()
            .filter(|ground| {
                // An enemy that names a ground fights there whatever the mode says of it.
                let named = foe.is_some_and(|foe| foe.arenas.contains(&ground.def.id));
                (mode.fights_on(ground.def) || (named && mode.arenas.is_empty()))
                    && match foe {
                        Some(foe) => self.takes(ground, foe, twist),
                        None => ground.rules == twist,
                    }
                    && ground.def.from_act <= act
            })
            .collect()
    }

    /// The pieces `foe` draws for its back rank and for its front rank.
    pub fn ranks_of(&self, foe: &FoeDef) -> (Vec<&'a PieceDef>, Vec<&'a PieceDef>) {
        let own = |piece: &&&PieceDef| foe.families.contains(&piece.family) || foe.pieces.contains(&piece.id);
        let back: Vec<&PieceDef> = self
            .pool
            .iter()
            .filter(own)
            .filter(|piece| !is_front(piece))
            .copied()
            .collect();
        let front: Vec<&PieceDef> = if foe.front.is_empty() {
            self.pool
                .iter()
                .filter(own)
                .filter(|piece| is_front(piece))
                .copied()
                .collect()
        } else {
            self.pool
                .iter()
                .filter(|piece| foe.front.contains(&piece.id))
                .copied()
                .collect()
        };
        (back, front)
    }
}
