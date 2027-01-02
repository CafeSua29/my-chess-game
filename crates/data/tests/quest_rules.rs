//! The rules of a run (roadmap 51), one at a time: what a battle won, lost or drawn does to it, who
//! sits out, what the score counts, and what the view of a battle tells.

use chess_core::Color;
use chess_data::Catalog;
use chess_quest::{
    Action, DEEP, Fought, Group, Layout, Loot, NodeKind, RelicEffect, Report, Run, Stage, StageView, World, compose,
    enemy_traits, fielded_id, geared_id, ground_of, square_on, traits_of, worth,
};

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

/// Walks on, taking nothing, until the run stands before a battle.
fn to_battle(world: &World, run: &mut Run) {
    for _ in 0..40 {
        let action = match &run.stage {
            Stage::Battle(_) => return,
            Stage::Path => Action::Go {
                node: u32::from(run.reachable()[0]),
            },
            Stage::Event { id } => {
                let event = world.data.event(id).expect("the event");
                let free = event.options.iter().position(|option| option.gold == 0);
                Action::Answer {
                    option: u32::try_from(free.expect("a free answer")).expect("few answers"),
                }
            }
            Stage::Over { .. } => panic!("the run is over"),
            _ => Action::Next,
        };
        run.act(world, &action)
            .unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    panic!("no battle on the way");
}

fn begun(world: &World, mode: &str, warband: &str, seed: u32) -> Run {
    let mut run = Run::begin(world, mode, warband, seed).expect("a run begins");
    to_battle(world, &mut run);
    run
}

/// The pieces of the army as a battle would leave them on the board, without the units `fallen`.
fn survivors(run: &Run, world: &World, fallen: &[u32]) -> Vec<String> {
    run.fielded()
        .filter(|unit| !fallen.contains(&unit.id))
        .map(|unit| fielded_id(world, run, unit))
        .collect()
}

fn fought(run: &mut Run, world: &World, result: Fought, fallen: &[u32]) {
    let report = Report {
        result,
        survivors: survivors(run, world, fallen),
        taken: 0,
        used: Vec::new(),
    };
    run.finish_battle(world, &report).expect("the battle ends");
}

/// A unit of the army that is not its leader.
fn soldier(run: &Run, world: &World) -> u32 {
    let leader = run.leader(world).expect("a leader").id;
    run.fielded().find(|unit| unit.id != leader).expect("a soldier").id
}

/// White's pieces at the start of the battle the run stands at.
fn on_the_board(world: &World, run: &mut Run) -> usize {
    for _ in 0..40 {
        let battle = run.battle().expect("the battle waits").clone();
        match compose(world, run, &battle) {
            Ok(composed) => {
                return composed
                    .start
                    .board
                    .pieces()
                    .filter(|(_, piece)| piece.color == Color::White)
                    .count();
            }
            Err(_) => run.rearm(world).expect("another enemy army"),
        }
    }
    panic!("the battle does not compose");
}

#[test]
fn a_unit_taken_in_the_tower_sits_out_one_battle() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "guard", 3);
    let army = run.roster.len();
    assert_eq!(on_the_board(&world, &mut run), army);
    let hurt = soldier(&run, &world);
    fought(&mut run, &world, Fought::Won, &[hurt]);
    assert!(matches!(run.stage, Stage::Reward { .. }), "{:?}", run.stage);
    assert_eq!(run.roster.len(), army, "nobody is gone");
    assert!(run.roster.iter().all(|unit| unit.wounded == (unit.id == hurt)));
    assert_eq!((run.stats.battles, run.stats.lost, run.stats.steps), (1, 1, 1));
    assert_eq!(run.score(), 30, "a step and a battle");
    assert!(run.notes.iter().any(|note| note.text_en.contains("wounded")));

    to_battle(&world, &mut run);
    assert_eq!(
        on_the_board(&world, &mut run),
        army - 1,
        "the wounded unit stays behind"
    );
    fought(&mut run, &world, Fought::Won, &[]);
    assert!(run.roster.iter().all(|unit| !unit.wounded), "one battle, no more");
    assert_eq!(run.stats.lost, 1);
}

#[test]
fn the_leader_is_never_among_the_fallen() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "ironman", "guard", 3);
    let leader = run.leader(&world).expect("a leader").id;
    // A report that does not list the leader (the game ended some other way) loses nobody.
    fought(&mut run, &world, Fought::Won, &[leader]);
    assert!(run.roster.iter().any(|unit| unit.id == leader));
    assert_eq!(run.stats.lost, 0);
}

#[test]
fn where_death_is_the_rule_a_unit_taken_is_gone_and_one_defeat_ends_the_run() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "ironman", "guard", 3);
    assert_eq!((run.lives, run.max_lives), (1, 1));
    let army = run.roster.len();
    let dead = soldier(&run, &world);
    fought(&mut run, &world, Fought::Won, &[dead]);
    assert_eq!(run.roster.len(), army - 1);
    assert!(run.roster.iter().all(|unit| unit.id != dead && !unit.wounded));

    to_battle(&world, &mut run);
    let before = run.score();
    fought(&mut run, &world, Fought::Lost, &[]);
    assert_eq!(run.stage, Stage::Over { won: false });
    assert_eq!(run.lives, 0);
    assert_eq!(run.score(), before, "a lost run earns nothing for losing");
    assert!(
        run.act(&world, &Action::Next).is_err(),
        "a run that is over takes no step"
    );
}

#[test]
fn where_nobody_is_hurt_the_army_comes_back_whole() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "endless", "guard", 3);
    let army = run.roster.len();
    let taken = soldier(&run, &world);
    fought(&mut run, &world, Fought::Won, &[taken]);
    assert_eq!(run.roster.len(), army);
    assert!(run.roster.iter().all(|unit| !unit.wounded));
    assert_eq!(run.stats.lost, 0);
}

#[test]
fn a_lost_battle_costs_a_life_and_is_fought_again() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "guard", 3);
    let first = run.battle().expect("a battle").clone();
    let (gold, hurt) = (run.gold, soldier(&run, &world));
    fought(&mut run, &world, Fought::Lost, &[hurt]);
    let second = run.battle().expect("the same enemy waits").clone();
    assert_eq!(run.lives, 2);
    assert_eq!(
        (second.foe.as_str(), second.kind, second.tries),
        (first.foe.as_str(), first.kind, 1)
    );
    assert_ne!(second.seed, first.seed, "another game");
    assert!(!second.started && second.moves.is_empty());
    assert_eq!(run.gold, gold);
    assert!(run.roster.iter().all(|unit| !unit.wounded), "a defeat wounds nobody");
    assert_eq!((run.stats.battles, run.stats.steps), (0, 1));

    fought(&mut run, &world, Fought::Lost, &[]);
    assert_eq!(run.lives, 1);
    fought(&mut run, &world, Fought::Lost, &[]);
    assert_eq!(run.stage, Stage::Over { won: false });
}

#[test]
fn a_draw_brings_no_spoils_and_a_boss_is_fought_again() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "guard", 3);
    let (gold, lives) = (run.gold, run.lives);
    fought(&mut run, &world, Fought::Drawn, &[]);
    assert_eq!(run.stage, Stage::Path, "the way goes on");
    assert_eq!((run.gold, run.lives, run.stats.battles), (gold, lives, 0));

    // A boss rush: a treasure, then the first boss.
    let mut rush = begun(&world, "bossrush", "guard", 3);
    let boss = rush.battle().expect("the boss").clone();
    assert_eq!(boss.kind, NodeKind::Boss);
    let lives = rush.lives;
    fought(&mut rush, &world, Fought::Drawn, &[]);
    let again = rush.battle().expect("the boss still bars the way");
    assert_eq!((again.foe.as_str(), again.tries), (boss.foe.as_str(), 1));
    assert_eq!(rush.lives, lives, "a draw costs no life");
}

#[test]
fn lasting_long_enough_wins_a_last_stand() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "siege", "guard", 3);
    let battle = run.battle().expect("a battle").clone();
    assert!(battle.survive > 0, "a battle of the siege asks for so many turns");
    let composed = (0..40)
        .find_map(|_| {
            let battle = run.battle().expect("the battle waits").clone();
            compose(&world, &run, &battle).ok().or_else(|| {
                run.rearm(&world).expect("another enemy army");
                None
            })
        })
        .expect("the battle composes");
    assert_eq!(composed.variant.max_plies, battle.survive * 2);
    fought(&mut run, &world, Fought::Drawn, &[]);
    assert!(matches!(run.stage, Stage::Reward { .. }), "{:?}", run.stage);
    assert_eq!(run.stats.battles, 1);
}

#[test]
fn gear_makes_a_unit_a_piece_of_its_own_in_the_battle() {
    let catalog = catalog();
    let data = catalog.quest();
    let world = catalog.quest_world().expect("the world");
    for gear in &data.gear {
        let mut run = begun(&world, "tower", "guard", 3);
        let wearer = soldier(&run, &world);
        let (piece, slot) = {
            let unit = run.roster.iter_mut().find(|unit| unit.id == wearer).expect("the unit");
            unit.gear = Some(gear.id.clone());
            (unit.piece.clone(), unit.slot)
        };
        let composed = (0..40)
            .find_map(|_| {
                let battle = run.battle().expect("the battle waits").clone();
                compose(&world, &run, &battle).ok().or_else(|| {
                    run.rearm(&world).expect("another enemy army");
                    None
                })
            })
            .unwrap_or_else(|| panic!("a battle with the {}", gear.id));
        let stands = composed
            .start
            .board
            .get(square_on(
                ground_of(&world, run.battle().expect("the battle waits")).expect("its ground"),
                slot,
            ))
            .expect("the unit stands there");
        assert_eq!(
            composed.variant.kind(stands.kind).source_id(),
            geared_id(&piece, Some(&gear.id))
        );
        // Whoever wears something and lives is the same unit after the battle.
        fought(&mut run, &world, Fought::Won, &[]);
        assert!(run.roster.iter().any(|unit| unit.id == wearer && !unit.wounded));
    }
}

#[test]
fn relics_give_what_they_say() {
    let catalog = catalog();
    let data = catalog.quest();
    let world = catalog.quest_world().expect("the world");
    let with = |wanted: fn(&RelicEffect) -> bool| {
        let relic = data.relics.iter().find(|relic| wanted(&relic.effect));
        let mut run = begun(&world, "tower", "guard", 3);
        run.relics.push(relic.expect("such a relic").id.clone());
        run
    };
    let plain = begun(&world, "tower", "guard", 3);
    assert_eq!(plain.takebacks(&world), 0);

    let slots = with(|effect| matches!(effect, RelicEffect::PotionSlots { .. }));
    assert!(slots.potion_slots(&world) > plain.potion_slots(&world));
    let back = with(|effect| matches!(effect, RelicEffect::Takebacks { .. }));
    assert!(back.takebacks(&world) > 0);
    let StageView::Battle { takebacks, .. } = back.view(&world).stage else {
        panic!("a battle");
    };
    assert_eq!(u32::from(takebacks), back.takebacks(&world));
    let cheap = with(|effect| matches!(effect, RelicEffect::Discount { .. }));
    let ware = chess_quest::Loot::Life;
    assert!(cheap.price(&world, &ware) < plain.price(&world, &ware));

    // Gold for every battle won.
    let mut rich = with(|effect| matches!(effect, RelicEffect::GoldPerWin { .. }));
    let mut poor = begun(&world, "tower", "guard", 3);
    fought(&mut rich, &world, Fought::Won, &[]);
    fought(&mut poor, &world, Fought::Won, &[]);
    assert!(rich.gold > poor.gold, "{} and {}", rich.gold, poor.gold);
}

#[test]
fn the_way_of_a_tower_starts_with_battles_and_ends_with_its_boss() {
    let catalog = catalog();
    let data = catalog.quest();
    let world = catalog.quest_world().expect("the world");
    for mode in data.modes.iter().filter(|mode| mode.layout == Layout::Branch) {
        for seed in 0..40 {
            let warband = data.warbands_of(mode).next().expect("an army");
            let run = Run::begin(&world, &mode.id, &warband.id, seed).expect("a run begins");
            let map = &run.map;
            assert_eq!(map.len(), usize::from(mode.floors) + 1, "{}", mode.id);
            assert!(map[0].iter().all(|step| step.kind == NodeKind::Battle));
            let top = map.last().expect("a boss");
            assert_eq!((top.len(), top[0].kind), (1, NodeKind::Boss));
            assert!(map[map.len() - 2].iter().all(|step| step.kind == NodeKind::Camp));
            let between = || map[1..map.len() - 2].iter().flatten();
            assert!(
                between().any(|step| step.kind == NodeKind::Shop),
                "{} seed {seed}: a shop",
                mode.id
            );
            assert!(
                between().any(|step| step.kind == NodeKind::Elite),
                "{} seed {seed}: an elite",
                mode.id
            );
            for (floor, steps) in map.iter().enumerate().take(map.len() - 1) {
                assert!((2..=4).contains(&steps.len()));
                let above = map[floor + 1].len();
                for step in steps {
                    assert!(!step.next.is_empty() && step.next.iter().all(|next| usize::from(*next) < above));
                }
                // Every step of the floor above can be reached.
                for target in 0..above {
                    assert!(steps.iter().any(|step| step.next.contains(&(target as u8))));
                }
            }
        }
    }
}

#[test]
fn the_same_seed_is_the_same_run_and_another_seed_another() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = |seed| begun(&world, "daily", "guard", seed);
    assert_eq!(run(20261230), run(20261230));
    let (one, other) = (run(20261230), run(20261231));
    assert!(
        one.map != other.map || one.battle() != other.battle(),
        "two days, two runs"
    );
}

#[test]
fn the_view_of_a_battle_names_the_kinds_of_the_enemy_and_nothing_more() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = begun(&world, "tower", "guard", 7);
    let battle = run.battle().expect("a battle");
    let view = run.view(&world);
    let StageView::Battle { enemy, started, .. } = &view.stage else {
        panic!("a battle, found {:?}", view.stage);
    };
    assert!(!started);
    assert!(
        battle.enemy.len() > enemy.len(),
        "several pieces of a kind are named once"
    );
    // Its races and classes follow from those kinds, whatever order its pieces were drawn in.
    let mut turned = battle.clone();
    turned.enemy.reverse();
    assert_eq!(enemy_traits(&world, battle), enemy_traits(&world, &turned));
    for (at, kind) in enemy.iter().enumerate() {
        assert!(battle.enemy.iter().any(|placed| &placed.piece == kind));
        assert!(!enemy[..at].contains(kind));
    }
    assert!(battle.enemy.iter().all(|placed| enemy.contains(&placed.piece)));
    // Neither where they stand nor what the next games are drawn from.
    let text = format!("{view:?}");
    assert_eq!(
        text.matches("slot:").count(),
        run.roster.len(),
        "only the player's units have a place"
    );
    assert!(
        !text.contains(&battle.seed.to_string()),
        "the seed of the battle stays with the run"
    );
}

/// Roadmap 52: the army on the field is what the page of the run said it adds up to.
#[test]
fn the_races_and_classes_of_an_army_count_in_its_battles() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "guard", 3);
    let battle = run.battle().expect("the battle waits").clone();
    let composed = compose(&world, &run, &battle).expect("the battle composes");
    let synergy = composed.variant.info().synergy.expect("they count");
    let view = run.view(&world);
    assert_eq!(synergy.armies[0], view.traits);
    let StageView::Battle { enemy_traits, .. } = &view.stage else {
        panic!("a battle");
    };
    assert_eq!(&synergy.armies[1], enemy_traits);

    // A battle that was under way before roadmap 52 is played on as it was.
    let old = chess_quest::Battle {
        synergy: false,
        ..battle.clone()
    };
    let composed = compose(&world, &run, &old).expect("the battle composes");
    assert!(composed.variant.info().synergy.is_none());
    assert!(
        composed
            .variant
            .info()
            .pieces
            .iter()
            .all(|piece| piece.made_of.is_empty())
    );

    // A unit that sits out does not count.
    let before = traits_of(&world, &run);
    for unit in &mut run.roster {
        unit.wounded = !world.piece(&unit.piece).expect("a piece").royal;
    }
    let after = traits_of(&world, &run);
    assert!(before.iter().any(|count| count.pieces.len() > 1));
    assert!(after.iter().all(|count| count.pieces.len() == 1 && count.reached == 0));
}

#[test]
fn an_emblem_makes_a_unit_one_of_another_race_and_goes_to_no_unit_of_that_race() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "guard", 3);
    let wearer = soldier(&run, &world);
    let own = {
        let unit = run.roster.iter().find(|unit| unit.id == wearer).expect("the unit");
        world.piece(&unit.piece).expect("its piece").traits.clone()
    };
    let other = catalog
        .traits()
        .iter()
        .find(|def| !own.contains(&def.id))
        .expect("another race");
    let offer = |run: &mut Run, id: &str| {
        run.stage = Stage::Reward {
            gold: 0,
            groups: vec![Group {
                loot: vec![Loot::Gear {
                    id: format!("emblem_{id}"),
                }],
                taken: false,
            }],
        };
        run.act(
            &world,
            &Action::Take {
                group: 0,
                index: 0,
                unit: Some(wearer),
            },
        )
    };
    let of = |run: &Run, id: &str| {
        let count = traits_of(&world, run).into_iter().find(|count| count.id == id);
        count.map_or(0, |count| count.pieces.len())
    };
    let before = of(&run, &other.id);
    let error = offer(&mut run, &own[0]).expect_err("it is one already");
    assert!(error.contains(&own[0]), "{error}");
    offer(&mut run, &other.id).expect("the unit wears it");
    assert_eq!(of(&run, &other.id), before + 1);
    assert!(of(&run, &own[0]) > 0, "it stays what it was");
}

/// Units that bring the army closer to a tier turn up more often than chance has them.
#[test]
fn what_is_offered_leans_towards_what_the_army_has_begun() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let (mut close, mut all) = (0, 0);
    let mut by_chance = 0.0;
    for seed in 0..60 {
        let mut run = begun(&world, "tower", "guard", seed);
        let begun_with: Vec<String> = traits_of(&world, &run)
            .into_iter()
            .filter(|count| count.pieces.len() >= 2)
            .map(|count| count.id)
            .collect();
        let brings = |id: &str| {
            let piece = world.piece(id).expect("a piece");
            piece.traits.iter().any(|own| begun_with.contains(own))
        };
        let pool = world.pool();
        by_chance += pool.iter().filter(|piece| brings(&piece.id)).count() as f64 / pool.len() as f64;
        fought(&mut run, &world, Fought::Won, &[]);
        if let Stage::Reward { groups, .. } = &run.stage {
            for loot in groups.iter().flat_map(|group| &group.loot) {
                if let Loot::Unit { piece } = loot {
                    all += 1;
                    close += usize::from(brings(piece));
                }
            }
        }
    }
    let share = close as f64 / all as f64;
    assert!(
        share > by_chance / 60.0 + 0.1,
        "{share} of {all}, {} by chance",
        by_chance / 60.0
    );
}

/// Wins every battle until the run has taken as many steps as `steps`, and stands after the fight
/// that ended the last of them.
fn win_through(world: &World, run: &mut Run, steps: u32) {
    while run.stats.steps < steps || run.battle().is_some() {
        if run.battle().is_none() {
            to_battle(world, run);
        }
        fought(run, world, Fought::Won, &[]);
    }
}

#[test]
fn without_an_end_a_run_goes_on_where_its_mode_is_won() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    // A league ends with its last round (roadmap 60).
    for mode in world.data.modes.iter().filter(|mode| mode.acts != 0 && !mode.league) {
        let warband = &world.data.warbands_of(mode).next().expect("an army").id;
        let mut won = Run::begin(&world, &mode.id, warband, 21).expect("a run begins");
        let mut on = won.clone().without_end(&world).expect("a run without end");
        let steps = u32::from(mode.acts) * u32::try_from(won.map.len()).expect("few floors");
        assert!(
            steps - 1 <= DEEP,
            "{}: its enemies grow like those of a run without end",
            mode.id
        );
        win_through(&world, &mut won, steps);
        win_through(&world, &mut on, steps);
        assert_eq!(won.stage, Stage::Over { won: true }, "{}", mode.id);

        // Up to there both are the same run; then one has the spoils of the boss, and another act.
        assert_eq!(
            (&on.map, &on.roster, &on.stats.steps),
            (&won.map, &won.roster, &won.stats.steps)
        );
        // A relic, a unit, and a mark for a unit (roadmap 63).
        assert!(
            matches!(&on.stage, Stage::Reward { groups, .. } if groups.len() == 3),
            "{}",
            mode.id
        );
        on.act(&world, &Action::Next).expect("the way goes on");
        assert_eq!(
            (on.stage.clone(), on.act, on.floor),
            (Stage::Path, mode.acts + 1, 0),
            "{}",
            mode.id
        );
        assert!(
            on.notes
                .iter()
                .any(|note| note.text_en.contains("last act of this mode"))
        );
        let view = on.view(&world);
        assert_eq!((view.endless, view.acts), (true, 0));
        assert_eq!((won.view(&world).endless, won.view(&world).acts), (false, mode.acts));
        // Told once: the acts after it begin like any other.
        let floors = u32::try_from(on.map.len()).expect("few floors");
        win_through(&world, &mut on, steps + floors);
        on.act(&world, &Action::Next).expect("the way goes on");
        assert!(
            !on.notes
                .iter()
                .any(|note| note.text_en.contains("last act of this mode"))
        );

        // It ends like every run that is not won: with the last life, or given up.
        let mut given_up = on.clone();
        given_up.abandon();
        assert_eq!(given_up.stage, Stage::Over { won: false });
        while !matches!(on.stage, Stage::Over { .. }) {
            to_battle(&world, &mut on);
            fought(&mut on, &world, Fought::Lost, &[]);
        }
        assert_eq!((on.stage, on.lives), (Stage::Over { won: false }, 0), "{}", mode.id);
    }
    // The mode that never had an end is what it was.
    let endless = Run::begin(&world, "endless", "guard", 21).expect("a run begins");
    assert_eq!(endless.clone().without_end(&world), Ok(endless));
}

#[test]
fn the_deeper_a_run_without_end_the_stronger_its_enemies() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    // The first battle of an act of the tower, met by an army that never changes: what the enemy
    // brings, over many draws, and how deep its bot thinks.
    let met = |act: u8| {
        let (mut total, mut level) = (0, 0);
        for seed in 0..20 {
            let mut run = Run::begin(&world, "tower", "guard", seed)
                .and_then(|run| run.without_end(&world))
                .expect("a run begins");
            run.act = act;
            run.act(&world, &Action::Go { node: 0 }).expect("the first step");
            let battle = run.battle().expect("the first floor is a battle");
            total += worth(&world, &battle.enemy);
            level = level.max(battle.level);
        }
        (total / 20, level)
    };
    let acts: Vec<(u32, u8)> = [1, 2, 3, 4, 5, 6, 8, 10].into_iter().map(met).collect();
    for pair in acts.windows(2) {
        assert!(pair[1].0 > pair[0].0 && pair[1].1 >= pair[0].1, "{acts:?}");
    }
    // Then the board is full of the strongest there are, and stays so.
    let (full, level) = met(12);
    assert_eq!(level, 5);
    assert!(full > 12_000, "{full}");
    for act in [20, 60, u8::MAX] {
        assert!(met(act).0 > full * 95 / 100, "act {act}: {} after {full}", met(act).0);
    }
}

#[test]
fn where_no_relic_is_left_one_purse_is_offered() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "bossrush", "guard", 5);
    run.relics = world.data.relics.iter().map(|relic| relic.id.clone()).collect();
    fought(&mut run, &world, Fought::Won, &[]);
    let Stage::Reward { groups, .. } = &run.stage else {
        panic!("a boss leaves spoils: {:?}", run.stage)
    };
    assert_eq!(groups[0].loot, [Loot::Gold { amount: 60 }]);
}
