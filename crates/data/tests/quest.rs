//! Whole runs of every mode, played with random choices against the real catalog.

use chess_core::{Color, Rng};
use chess_data::Catalog;
use chess_quest::{Action, DEEP, Fought, Loot, NodeKind, ROSTER, Report, Run, Stage, World, compose};

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

fn check(run: &Run, world: &World) {
    assert!(run.roster.len() <= run.cap(world) && run.cap(world) <= ROSTER);
    for (at, unit) in run.roster.iter().enumerate() {
        assert!(usize::from(unit.slot) < ROSTER);
        assert!(
            run.roster[..at]
                .iter()
                .all(|other| other.slot != unit.slot && other.id != unit.id)
        );
    }
    assert!(run.leader(world).is_some(), "a run always has its leader");
    assert!(run.potions.len() <= run.potion_slots(world));
    assert!(run.lives <= run.max_lives);
    let view = run.view(world);
    assert_eq!(view.roster.len(), run.roster.len());
}

/// Plays `run` to its end, or for `most` actions. Returns the battles fought.
fn play(world: &World, run: &mut Run, rng: &mut Rng, most: usize, win: u32) -> u32 {
    let mut battles = 0;
    for _ in 0..most {
        check(run, world);
        let action = match run.stage.clone() {
            Stage::Over { .. } => break,
            Stage::Path => {
                let open = run.reachable();
                assert!(!open.is_empty(), "the way goes on");
                Action::Go {
                    node: u32::from(open[rng.index(open.len())]),
                }
            }
            Stage::Battle(_) if run.may_raise(world) && rng.below(3) == 0 => Action::Raise,
            Stage::Battle(battle) => {
                // A line-up that takes a leader with the first move is refused: the units move.
                let mut composed = compose(world, run, &battle);
                for _ in 0..40 {
                    if composed.is_ok() {
                        break;
                    }
                    if run.rearm(world).is_err() {
                        let unit = run.roster[rng.index(run.roster.len())].id;
                        run.act(
                            world,
                            &Action::Place {
                                unit,
                                slot: rng.below(16),
                            },
                        )
                        .expect("a unit moves");
                    }
                    let battle = run.battle().expect("the battle waits").clone();
                    composed = compose(world, run, &battle);
                }
                let composed = composed.expect("the battle of a run composes");
                battles += 1;
                let mut mine: Vec<String> = composed
                    .start
                    .board
                    .pieces()
                    .filter(|(_, piece)| piece.color == Color::White)
                    .map(|(_, piece)| composed.variant.kind(piece.kind).source_id().to_string())
                    .collect();
                assert!(
                    mine.len() >= run.fielded().count(),
                    "every fit unit stands on the board"
                );
                // A few of them fall.
                for _ in 0..rng.below(3) {
                    if mine.len() > 1 {
                        mine.swap_remove(rng.index(mine.len()));
                    }
                }
                let result = match rng.below(100) {
                    roll if roll < win => Fought::Won,
                    roll if roll < win + 5 => Fought::Drawn,
                    _ => Fought::Lost,
                };
                let used = run.potions.first().cloned().into_iter().collect();
                if let Some(battle) = run.battle_mut() {
                    battle.started = true;
                }
                run.finish_battle(
                    world,
                    &Report {
                        result,
                        survivors: mine,
                        taken: rng.below(8),
                        used,
                    },
                )
                .expect("a battle ends");
                continue;
            }
            Stage::Reward { groups, .. } => {
                let open: Vec<usize> = (0..groups.len()).filter(|at| !groups[*at].taken).collect();
                if open.is_empty() || rng.below(6) == 0 {
                    Action::Next
                } else {
                    let group = open[rng.index(open.len())];
                    let index = rng.index(groups[group].loot.len());
                    let unit = run.roster[rng.index(run.roster.len())].id;
                    Action::Take {
                        group: group as u32,
                        index: index as u32,
                        unit: Some(unit),
                    }
                }
            }
            Stage::Shop { stock, .. } => {
                if rng.below(3) == 0 {
                    Action::Next
                } else {
                    let unit = run.roster[rng.index(run.roster.len())].id;
                    Action::Buy {
                        index: rng.index(stock.len()) as u32,
                        unit: Some(unit),
                    }
                }
            }
            Stage::Camp => {
                let option = ["rest", "train", "brew", "muster"][rng.index(4)];
                let unit = run.roster[rng.index(run.roster.len())].id;
                if rng.below(5) == 0 {
                    Action::Next
                } else {
                    Action::Camp {
                        option: option.to_string(),
                        unit: Some(unit),
                    }
                }
            }
            Stage::Event { id } => {
                let options = world.data.event(&id).expect("the event").options.len();
                Action::Answer {
                    option: rng.index(options) as u32,
                }
            }
            Stage::Upgrade { options, .. } => Action::Promote {
                index: rng.index(options.len()) as u32,
            },
            // The host tells how each move of the puzzle went; here a die does.
            Stage::Puzzle { .. } if rng.below(4) > 0 => {
                run.answer_puzzle(world, rng.below(2) == 0)
                    .expect("a puzzle is answered");
                continue;
            }
            Stage::Puzzle { .. } => Action::Next,
        };
        if let Err(error) = run.act(world, &action) {
            // What a full army or an empty purse refuses is fine; the run must not be stuck.
            let fallback = match &run.stage {
                Stage::Reward { .. } | Stage::Shop { .. } | Stage::Camp | Stage::Upgrade { .. } => Action::Next,
                Stage::Event { id } => {
                    let event = world.data.event(id).expect("the event");
                    let free = event
                        .options
                        .iter()
                        .position(|option| option.gold == 0)
                        .expect("a free answer");
                    Action::Answer { option: free as u32 }
                }
                _ => panic!("{action:?} was refused: {error}"),
            };
            // A free answer may still be refused (a full army): then manage and retry once.
            if run.act(world, &fallback).is_err() {
                let spare = run
                    .roster
                    .iter()
                    .find(|unit| run.leader(world).map(|leader| leader.id) != Some(unit.id))
                    .map(|unit| unit.id);
                if let Some(unit) = spare {
                    run.act(world, &Action::Dismiss { unit }).expect("a unit is dismissed");
                }
                if !run.potions.is_empty() {
                    run.act(world, &Action::Discard { potion: 0 })
                        .expect("a potion is thrown away");
                }
                run.act(world, &fallback)
                    .unwrap_or_else(|error| panic!("{fallback:?} was refused: {error}"));
            }
        }
    }
    battles
}

#[test]
fn every_mode_is_played_to_its_end() {
    let catalog = catalog();
    let data = catalog.quest();
    let world = catalog.quest_world().expect("the world");
    assert!(world.pool().len() > 200, "{} pieces to bring", world.pool().len());
    let codex = world.codex();
    assert_eq!(codex.modes.len(), data.modes.len());
    for mode in &data.modes {
        for (at, warband) in data.warbands_of(mode).enumerate() {
            let seed = 1000 + at as u32;
            let started = std::time::Instant::now();
            let mut run = Run::begin(&world, &mode.id, &warband.id, seed).expect("a run begins");
            let mut rng = Rng::new(u64::from(seed));
            let battles = play(&world, &mut run, &mut rng, 400, 85);
            println!(
                "{} / {}: {:?} act {} floor {} battles {} roster {} worth {} gold {} relics {} in {:?}",
                mode.id,
                warband.id,
                run.stage_name(),
                run.act,
                run.floor,
                battles,
                run.roster.len(),
                run.worth(&world),
                run.gold,
                run.relics.len(),
                started.elapsed()
            );
            if mode.acts != 0 {
                assert!(matches!(run.stage, Stage::Over { .. }), "the run of {} ends", mode.id);
            }
            // The same seed and the same choices give the same run.
            let mut again = Run::begin(&world, &mode.id, &warband.id, seed).expect("a run begins");
            play(&world, &mut again, &mut Rng::new(u64::from(seed)), 400, 85);
            assert_eq!(run, again);
        }
    }
}

#[test]
fn every_mode_is_played_on_past_its_last_act_when_it_has_no_end() {
    let catalog = catalog();
    let data = catalog.quest();
    let world = catalog.quest_world().expect("the world");
    // A league ends with its last round.
    for mode in data.modes.iter().filter(|mode| !mode.league) {
        let warband = data.warbands_of(mode).next().expect("an army");
        let mut run = Run::begin(&world, &mode.id, &warband.id, 77)
            .and_then(|run| run.without_end(&world))
            .expect("a run begins");
        // Every battle is won, and every one of them can be set up, however deep it is fought.
        play(&world, &mut run, &mut Rng::new(77), 600, 100);
        assert!(
            !matches!(run.stage, Stage::Over { .. }),
            "the run of {} goes on",
            mode.id
        );
        assert!(run.act > mode.acts + 3, "{}: only act {}", mode.id, run.act);
        assert!(
            run.stats.steps > 3 * DEEP,
            "{}: only {} steps",
            mode.id,
            run.stats.steps
        );
        assert_eq!(run.view(&world).endless, mode.acts != 0, "{}", mode.id);
    }
}

#[test]
fn a_view_does_not_tell_where_the_enemy_stands() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = Run::begin(&world, "tower", "guard", 7).expect("a run begins");
    run.act(&world, &Action::Go { node: 0 }).expect("the first step");
    let Stage::Battle(battle) = &run.stage else {
        panic!("the first floor is a battle")
    };
    assert_eq!(battle.kind, NodeKind::Battle);
    let text = format!("{:?}", run.view(&world));
    assert!(!text.contains("slot: 12") || run.roster.iter().any(|unit| unit.slot == 12));
    let _ = Loot::Life;
}

/// A run that stands before its first battle.
fn at_first_battle(world: &World, seed: u32) -> Run {
    let mut run = Run::begin(world, "tower", "guard", seed).expect("a run begins");
    run.act(world, &Action::Go { node: 0 }).expect("the first step");
    assert!(run.battle().is_some(), "the first floor is a battle");
    run
}

/// The game of the battle `run` stands at, on the ground `arena` when one is named.
fn game_on(world: &World, run: &mut Run, arena: Option<&str>) -> chess_quest::Composed {
    for _ in 0..40 {
        if let (Some(arena), Some(battle)) = (arena, run.battle_mut()) {
            battle.arena = arena.to_string();
        }
        let battle = run.battle().expect("the battle waits").clone();
        match compose(world, run, &battle) {
            Ok(composed) => return composed,
            Err(_) => {
                let _ = run.rearm(world);
            }
        }
    }
    panic!("no game on {arena:?}");
}

/// The grounds as an enemy without rules of its own fights on them, one against one: where potions
/// go along.
fn duels<'w, 'a>(world: &'w World<'a>) -> impl Iterator<Item = &'w chess_quest::Ground<'a>> {
    world
        .grounds()
        .iter()
        .filter(|ground| ground.rules.is_empty() && ground.players == 2)
}

#[test]
fn every_potion_goes_into_battle_on_every_ground_it_works_on() {
    let catalog = catalog();
    let data = catalog.quest();
    let world = catalog.quest_world().expect("the world");
    let mut left_home = 0;
    // A satchel at a time: their pieces and tiles must fit in one game. What is drunk on the way
    // has its own test (`quest_growth.rs`).
    let used: Vec<_> = data.potions.iter().filter(|potion| !potion.is_tonic()).collect();
    let satchels = used.chunks(chess_core::MAX_SATCHEL);
    for (ground, carried) in duels(&world).flat_map(|ground| satchels.clone().map(move |carried| (ground, carried))) {
        let mut run = at_first_battle(&world, 3);
        run.potions = carried.iter().map(|potion| potion.id.clone()).collect();
        let composed = game_on(&world, &mut run, Some(&ground.def.id));
        let view = chess_core::view_for(&composed.variant, &composed.start, Color::White);
        assert_eq!(view.items, composed.satchel, "{}", ground.def.id);
        assert!(
            chess_core::view_for(&composed.variant, &composed.start, Color::Black)
                .items
                .is_empty(),
            "the enemy carries nothing"
        );
        assert_eq!(composed.satchel.len() + composed.left.len(), carried.len());
        for id in &composed.left {
            assert!(!world.works_on(ground, id), "{id} stays behind on {}", ground.def.id);
        }
        left_home += composed.left.len();
        let info = composed.variant.info();
        for potion in carried {
            let listed = info.items.iter().any(|item| item.id == potion.id);
            assert_eq!(
                listed,
                composed.satchel.contains(&potion.id),
                "{} on {}",
                potion.id,
                ground.def.id
            );
        }
        // The move list never names an item that is not carried.
        let moves = composed.start.legal_moves(&composed.variant);
        for used in moves.iter().filter(|mv| mv.is_use()) {
            let item = used.promotion.as_deref().expect("a use names its item");
            assert!(composed.satchel.iter().any(|id| id == item));
        }
        assert!(
            moves.iter().any(|mv| mv.is_use()),
            "{}: something can be used at once",
            ground.def.id
        );
    }
    assert!(left_home > 0, "some potion needs fog");
}

#[test]
fn battles_with_potions_are_played_to_the_end() {
    let catalog = catalog();
    let data = catalog.quest();
    let world = catalog.quest_world().expect("the world");
    let (mut used, mut games) = (0, 0);
    for (at, ground) in duels(&world).enumerate() {
        let seed = 11 + u32::try_from(at).expect("few grounds");
        let mut rng = Rng::new(u64::from(seed));
        let mut run = at_first_battle(&world, seed);
        // As many as a run may carry at most, drawn anew for each ground.
        run.potions = (0..run.potion_slots(&world))
            .map(|_| data.potions[rng.index(data.potions.len())].id.clone())
            .collect();
        let composed = game_on(&world, &mut run, Some(&ground.def.id));
        let (variant, mut state) = (composed.variant, composed.start);
        let mut plies = 0;
        while state.outcome.is_none() && plies < 400 {
            plies += 1;
            let moves = state.legal_moves(&variant);
            assert!(!moves.is_empty(), "{}: a side to move has a move", ground.def.id);
            let uses: Vec<&chess_core::Move> = moves.iter().filter(|mv| mv.is_use()).collect();
            let choice = if !uses.is_empty() && rng.index(3) == 0 {
                uses[rng.index(uses.len())].clone()
            } else {
                moves[rng.index(moves.len())].clone()
            };
            let before = state.satchel(&variant, Color::White).len();
            state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("{}: {choice} was offered but refused: {error}", ground.def.id));
            used += before - state.satchel(&variant, Color::White).len();
        }
        games += 1;
    }
    assert!(games >= 10 && used >= games, "{used} potions used in {games} games");
}
