//! A battle of a run as a game: the enemy's army, and the variant both armies meet in.

use chess_core::{
    ArmySlot, Choices, Color, GameState, Ground, ItemDef, MAX_SATCHEL, PieceDef, Rng, Sources, Square, TraitCount,
    Variant, add_items, add_synergy_to, check_start, compose_with, copy_limit, count_traits, piece_cost,
};

use crate::data::{Ban, FoeDef, PotionDef, RelicEffect};
use crate::outfit::{bans_now, bans_of, fielded};
use crate::run::{BACK, Battle, FRONT, LEADER_SLOT, Placed, Run, WIDTH};
use crate::world::{Ground as Field, World, added_rules, is_front};

/// In percent of the dearest piece a purse buys: what counts as one of the dearest too.
const NEAR_DEAREST: u32 = 75;
/// What a piece behind the front costs on average: a purse buys one for each.
const OFFICER_COST: u32 = 450;

/// The square of a place in an army on `field`, from White's side.
pub fn square_on(field: &Field, slot: u8) -> Square {
    Square::new(field.offset + slot % WIDTH, slot / WIDTH)
}

/// The ground `battle` is fought on, under the rules its enemy brings or its mode drew for it.
pub fn ground_of<'w, 'a>(world: &'w World<'a>, battle: &Battle) -> Option<&'w Field<'a>> {
    let foe = world.data.foe(&battle.foe)?;
    world.ground_under(&battle.arena, added_rules(foe, &battle.twist))
}

/// The game of a battle, ready to be played.
#[derive(Debug, Clone)]
pub struct Composed {
    pub variant: Variant,
    pub start: GameState,
    /// The bot that plays the enemy, and its level (0 where it has none).
    pub bot: &'static str,
    pub level: u32,
    /// The potions the player has in this battle: those carried, then those a relic lends. They
    /// are in White's satchel in `start`.
    pub satchel: Vec<String>,
    /// The potions carried that are of no use on this ground and stay in the pack.
    pub left: Vec<String>,
    /// How many bots the player meets.
    pub enemies: usize,
    /// The potions the enemy has (roadmap 57), in Black's satchel in `start`: its bot is one that
    /// uses them.
    pub enemy_satchel: Vec<String>,
    /// A bot plays for the player too (roadmap 60): the same one as the enemy's.
    pub auto: bool,
}

/// The pieces of `pool` that cost from `low` to `high` and that `army` may have one more of.
fn within<'a>(pool: &[&'a PieceDef], army: &[Placed], low: u32, high: u32) -> Vec<&'a PieceDef> {
    let copies = |id: &str| army.iter().filter(|placed| placed.piece == id).count();
    pool.iter()
        .filter(|piece| {
            let cost = piece_cost(piece);
            (low..=high).contains(&cost) && copy_limit(cost).is_none_or(|limit| copies(&piece.id) < limit)
        })
        .copied()
        .collect()
}

/// Like [`within`] from 0 to `high`, but only the dearest of them: what a purse buys that holds
/// more than any piece costs.
fn dearest<'a>(pool: &[&'a PieceDef], army: &[Placed], high: u32) -> Vec<&'a PieceDef> {
    let mut open = within(pool, army, 0, high);
    let most = open.iter().map(|piece| piece_cost(piece)).max().unwrap_or(0);
    open.retain(|piece| piece_cost(piece) * 100 >= most * NEAR_DEAREST);
    open
}

/// How many pieces a rank of `squares` squares gets for `purse`: one for each [`OFFICER_COST`], and
/// one at least where there is a square.
fn officers_for(purse: u32, squares: usize) -> usize {
    usize::try_from((purse + OFFICER_COST / 2) / OFFICER_COST)
        .unwrap_or(usize::MAX)
        .max(1)
        .min(squares)
}

/// What `army` costs.
pub fn worth(world: &World, army: &[Placed]) -> u32 {
    army.iter().map(|placed| world.cost(&placed.piece)).sum()
}

/// An army for `foe` worth about `budget`: its leader in the middle of the back rank, its guards
/// and drawn pieces around it, the cheap ones in front.
pub fn draw_army(world: &World, foe: &FoeDef, budget: u32, rng: &mut Rng) -> Vec<Placed> {
    let (back_pool, front_pool) = world.ranks_of(foe);
    let mut army = vec![Placed {
        slot: LEADER_SLOT,
        piece: foe.leader.clone(),
    }];
    let mut back = BACK.into_iter().filter(|slot| *slot != LEADER_SLOT);
    let mut spent = 0u32;
    for guard in &foe.guards {
        if let Some(slot) = back.next() {
            spent += world.cost(guard);
            army.push(Placed {
                slot,
                piece: guard.clone(),
            });
        }
    }
    let open: Vec<u8> = back.collect();
    let mut left = (budget * 65 / 100).saturating_sub(spent);
    let wanted = officers_for(left, open.len());
    for (at, &slot) in open.iter().take(wanted).enumerate() {
        let remaining = u32::try_from(wanted - at).unwrap_or(1);
        let share = left / remaining;
        let high = if remaining == 1 { left } else { share * 7 / 4 };
        let mut pool = within(&back_pool, &army, share / 2, high);
        if pool.is_empty() {
            pool = dearest(&back_pool, &army, high);
        }
        // An army is never without a piece behind its front.
        if pool.is_empty() && at == 0 {
            pool.extend(back_pool.iter().min_by_key(|piece| (piece_cost(piece), &piece.id)));
        }
        let Some(piece) = (!pool.is_empty()).then(|| pool[rng.index(pool.len())]) else {
            break;
        };
        left = left.saturating_sub(piece_cost(piece));
        army.push(Placed {
            slot,
            piece: piece.id.clone(),
        });
    }

    let mut left = budget.saturating_sub(worth(world, &army));
    for (at, slot) in FRONT.into_iter().enumerate() {
        let mut pool: Vec<&PieceDef> = front_pool
            .iter()
            .filter(|piece| piece_cost(piece) <= left)
            .copied()
            .collect();
        // Two pieces stand in front whatever they cost.
        if pool.is_empty() && at < 2 {
            pool.extend(front_pool.iter().min_by_key(|piece| (piece_cost(piece), &piece.id)));
        }
        let Some(piece) = (!pool.is_empty()).then(|| pool[rng.index(pool.len())]) else {
            break;
        };
        left = left.saturating_sub(piece_cost(piece));
        army.push(Placed {
            slot,
            piece: piece.id.clone(),
        });
    }
    army
}

/// Spends `purse` on stronger pieces for `army`: first in place of the soldiers in front, then of
/// those behind them. The ones `foe` draws from come first, then any that can be hired; its leader
/// and its guards stay.
pub fn hire_officers(world: &World, foe: &FoeDef, purse: u32, army: &mut [Placed], rng: &mut Rng) {
    let (own, _) = world.ranks_of(foe);
    let hired: Vec<&PieceDef> = world.pool().iter().filter(|piece| !is_front(piece)).copied().collect();
    let mut left = purse;
    for in_front in [true, false] {
        let posts: Vec<usize> = (0..army.len())
            .filter(|at| {
                let placed = &army[*at];
                (placed.slot >= WIDTH) == in_front && placed.piece != foe.leader && !foe.guards.contains(&placed.piece)
            })
            .collect();
        for (done, &at) in posts.iter().enumerate() {
            let share = left / u32::try_from(posts.len() - done).unwrap_or(1);
            let held = world.cost(&army[at].piece);
            let (low, high) = (held + share / 2, held + left.min(share * 7 / 4));
            let mut pool = within(&own, army, low, high);
            if pool.is_empty() {
                pool = within(&hired, army, low, high);
            }
            if pool.is_empty() {
                pool = dearest(&hired, army, high);
            }
            pool.retain(|piece| piece_cost(piece) > held);
            if pool.is_empty() {
                continue;
            }
            let officer = pool[rng.index(pool.len())];
            left -= piece_cost(officer) - held;
            army[at].piece.clone_from(&officer.id);
        }
    }
}

/// Puts the pieces of `army` on other squares of their ranks: the leader need not stand in the
/// middle, nor the front before it.
pub fn scramble(army: &mut [Placed], rng: &mut Rng) {
    for rank in [BACK, FRONT] {
        let mut squares = rank;
        for last in (1..squares.len()).rev() {
            squares.swap(last, rng.index(last + 1));
        }
        let mut free = squares.into_iter();
        for placed in army.iter_mut().filter(|placed| rank.contains(&placed.slot)) {
            if let Some(slot) = free.next() {
                placed.slot = slot;
            }
        }
    }
}

/// Gives `army` a third rank: its front moves there, and `purse` is spent on pieces for the rank it
/// leaves, from the middle outwards. With nothing bought the army stays as it was.
pub fn deepen(world: &World, foe: &FoeDef, purse: u32, army: &mut Vec<Placed>, rng: &mut Rng) {
    let (back_pool, _) = world.ranks_of(foe);
    let mut bought: Vec<Placed> = Vec::new();
    let mut left = purse;
    let wanted = officers_for(purse, FRONT.len());
    for (at, slot) in FRONT.into_iter().take(wanted).enumerate() {
        let remaining = u32::try_from(wanted - at).unwrap_or(1);
        let share = left / remaining;
        let high = if remaining == 1 { left } else { share * 7 / 4 };
        let ranked: Vec<Placed> = army.iter().chain(&bought).cloned().collect();
        let mut pool = within(&back_pool, &ranked, share / 2, high);
        if pool.is_empty() {
            pool = dearest(&back_pool, &ranked, high);
        }
        let Some(piece) = (!pool.is_empty()).then(|| pool[rng.index(pool.len())]) else {
            break;
        };
        left = left.saturating_sub(piece_cost(piece));
        bought.push(Placed {
            slot,
            piece: piece.id.clone(),
        });
    }
    if bought.is_empty() {
        return;
    }
    for placed in army.iter_mut().filter(|placed| placed.slot >= WIDTH) {
        placed.slot += WIDTH;
    }
    army.extend(bought);
}

/// The army of the player as it takes the field against an enemy that forbids `bans`: the fit units,
/// then what relics and medals send along; and the pieces made for what the units wear, bear and are
/// given (`outfit.rs`).
fn field(world: &World, run: &Run, offset: u8, bans: &[Ban]) -> Result<(Vec<ArmySlot>, Vec<PieceDef>), String> {
    let square_of = |slot: u8| Square::new(offset + slot % WIDTH, slot / WIDTH);
    let mut made: Vec<PieceDef> = Vec::new();
    let mut mine: Vec<ArmySlot> = Vec::new();
    for unit in run.fielded() {
        let piece = fielded(world, run, unit, bans)?;
        mine.push(ArmySlot {
            square: square_of(unit.slot),
            piece: piece.id.clone(),
        });
        if piece.id != unit.piece && !made.iter().any(|other| other.id == piece.id) {
            made.push(piece);
        }
    }
    let sent = run.effects(world).filter_map(|effect| match effect {
        RelicEffect::Reinforce { piece } => Some(piece),
        _ => None,
    });
    let escorts = run.medals(world).map(|medal| &medal.escort);
    for piece in sent.chain(escorts).filter(|piece| !piece.is_empty()) {
        let free = FRONT
            .into_iter()
            .chain(BACK)
            .map(square_of)
            .find(|square| mine.iter().all(|slot| slot.square != *square));
        if let Some(square) = free {
            mine.push(ArmySlot {
                square,
                piece: piece.clone(),
            });
        }
    }
    Ok((mine, made))
}

/// The races and classes the army of `run` adds up to as it stands (roadmap 52): in the battle it
/// is at, without what the enemy forbids.
pub fn traits_of(world: &World, run: &Run) -> Vec<TraitCount> {
    let Ok((mine, made)) = field(world, run, 0, bans_now(world, run)) else {
        return Vec::new();
    };
    let pieces = mine.iter().filter_map(|slot| {
        made.iter()
            .find(|piece| piece.id == slot.piece)
            .or_else(|| world.piece(&slot.piece))
    });
    count_traits(world.sources.traits, Ground::Square, pieces)
}

/// Those of the first enemy of `battle`. They follow from the kinds of its pieces, which are no
/// secret.
pub fn enemy_traits(world: &World, battle: &Battle) -> Vec<TraitCount> {
    let pieces = battle.enemy.iter().filter_map(|placed| world.piece(&placed.piece));
    count_traits(world.sources.traits, Ground::Square, pieces)
}

/// The game of `battle`: the ground's mode and board with both armies, won by taking the leader.
pub fn compose(world: &World, run: &Run, battle: &Battle) -> Result<Composed, String> {
    let foe = world
        .data
        .foe(&battle.foe)
        .ok_or_else(|| format!("unknown foe '{}'", battle.foe))?;
    let ground = ground_of(world, battle)
        .ok_or_else(|| format!("the foe '{}' does not fight on the arena '{}'", foe.id, battle.arena))?;

    // A unit that wears something is a piece of its own, made for this game.
    let bans = bans_of(world, run, battle);
    let (mine, made) = field(world, run, ground.offset, bans)?;
    let mut pieces: Vec<PieceDef> = world.sources.pieces.to_vec();
    pieces.extend(made);
    let mut satchel = run.potions.clone();
    for effect in run.effects(world) {
        if let RelicEffect::BattlePotion { item } = effect {
            satchel.push(item.clone());
        }
    }
    let lent = run.medals(world).map(|medal| &medal.lends);
    satchel.extend(lent.filter(|item| !item.is_empty()).cloned());
    let placed = |army: &Vec<Placed>| -> Vec<ArmySlot> {
        army.iter()
            .map(|placed| ArmySlot {
                square: square_on(ground, placed.slot),
                piece: placed.piece.clone(),
            })
            .collect()
    };
    let enemies = usize::from(ground.players) - 1;
    if battle.others.len() + 1 != enemies {
        return Err(format!(
            "the arena '{}' is fought on by {enemies} enemies, the battle has {}",
            ground.def.id,
            battle.others.len() + 1
        ));
    }
    let mut armies = vec![mine, placed(&battle.enemy)];
    armies.extend(battle.others.iter().map(placed));

    let sources = Sources {
        pieces: &pieces,
        ..world.sources
    };
    let choices = Choices {
        armies,
        ..Choices::default()
    };
    let seed = u64::from(battle.seed);
    let mut def =
        compose_with(&ground.mode, ground.board, &sources, seed, &choices).map_err(|error| error.to_string())?;
    def.name = format!("{} - {}", foe.name, ground.def.name);
    def.name_en = format!("{} - {}", foe.name_en, ground.def.name_en);
    def.description = format!("{} {}", foe.description, ground.def.description);
    def.description_en = format!("{} {}", foe.description_en, ground.def.description_en);
    // Both ends are the game running out of turns: what that means is the run's to say.
    let turns = if battle.survive > 0 {
        battle.survive
    } else {
        battle.deadline
    };
    if turns > 0 {
        def.max_plies = turns.saturating_mul(u32::from(ground.players));
    }
    // The potions are the items of the game. One the ground has no use for stays in the pack, and
    // so do all of them where three armies meet (an item is used on the one enemy there is) and
    // where the enemy forbids them.
    let duel = ground.players == 2;
    let carried = duel && !bans.contains(&Ban::Potions);
    let (mut satchel, left): (Vec<String>, Vec<String>) = satchel
        .into_iter()
        .partition(|id| carried && world.works_on(ground, id));
    satchel.truncate(MAX_SATCHEL);
    let mut enemy_satchel: Vec<String> = foe
        .potions
        .iter()
        .filter(|id| duel && world.works_on(ground, id))
        .cloned()
        .collect();
    enemy_satchel.truncate(MAX_SATCHEL);
    let mut items: Vec<ItemDef> = Vec::new();
    for id in satchel.iter().chain(&enemy_satchel) {
        if !items.iter().any(|item| item.id == *id) {
            // What `works_on` let into a satchel is an item of the game.
            items.extend(world.data.potion(id).and_then(PotionDef::item));
        }
    }
    add_items(&mut def, &items, &sources).map_err(|error| error.to_string())?;
    if battle.synergy && !sources.traits.is_empty() {
        // The player moves first: an enemy that forbids tiers keeps its own.
        let counted = |army: usize| army != 0 || !bans.contains(&Ban::Tiers);
        add_synergy_to(&mut def, &sources, counted).map_err(|error| error.to_string())?;
    }
    let variant = Variant::build(&def, &pieces, world.sources.tiles).map_err(|error| error.to_string())?;
    let mut start = GameState::dealt(&variant, seed);
    for (color, potions) in [(Color::White, &satchel), (Color::Black, &enemy_satchel)] {
        if !potions.is_empty() {
            start
                .equip(&variant, color, potions)
                .map_err(|error| error.to_string())?;
        }
    }
    check_start(&variant, &start, true).map_err(|error| error.to_string())?;
    Ok(Composed {
        variant,
        start,
        bot: if battle.level == 0 { "greedy" } else { "alphabeta" },
        level: u32::from(battle.level),
        satchel,
        left,
        enemies,
        enemy_satchel,
        auto: run.rules(world)?.auto,
    })
}
