//! Roadmap 63: the trials and the puzzles of the way, against the real catalog.

use chess_data::Catalog;
use chess_quest::{
    Action, Fought, NodeKind, QuestData, Report, Run, Stage, StageView, Trial, TrialGoal, World, compose, fielded_id,
    ground_of,
};

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

/// The pieces of the army as a battle would leave them on the board, without the first `fallen`
/// units that are not the leader.
fn survivors(world: &World, run: &Run, fallen: usize) -> Vec<String> {
    let leader = run.leader(world).expect("a leader").id;
    let lost: Vec<u32> = run
        .fielded()
        .filter(|unit| unit.id != leader)
        .take(fallen)
        .map(|unit| unit.id)
        .collect();
    assert_eq!(lost.len(), fallen, "the army has that many soldiers");
    run.fielded()
        .filter(|unit| !lost.contains(&unit.id))
        .map(|unit| fielded_id(world, run, unit))
        .collect()
}

/// The battle `run` stands at ends with `result` and `fallen` units taken.
fn fight(world: &World, run: &mut Run, result: Fought, fallen: usize) {
    run.battle_mut().expect("a battle waits").started = true;
    let report = Report {
        result,
        survivors: survivors(world, run, fallen),
        taken: 0,
        used: Vec::new(),
    };
    run.finish_battle(world, &report).expect("a battle ends");
}

/// Walks `run` on, winning every fight and taking nothing, until it stands on a step of `kind`.
/// `false`: the run ended first.
fn walk_to(world: &World, run: &mut Run, kind: NodeKind) -> bool {
    for _ in 0..300 {
        let action = match &run.stage {
            Stage::Over { .. } => return false,
            Stage::Path => {
                let open = run.reachable();
                let floor = &run.map[usize::from(run.floor)];
                let node = open
                    .iter()
                    .copied()
                    .find(|node| floor[usize::from(*node)].kind == kind)
                    .unwrap_or(open[0]);
                run.act(world, &Action::Go { node: u32::from(node) })
                    .expect("a step is taken");
                if run.standing_on() == Some(kind) {
                    return true;
                }
                continue;
            }
            Stage::Battle(_) => {
                fight(world, run, Fought::Won, 0);
                continue;
            }
            Stage::Event { id } => {
                let event = world.data.event(id).expect("the event");
                let free = event.options.iter().position(|option| option.gold == 0);
                Action::Answer {
                    option: u32::try_from(free.expect("a free answer")).expect("few answers"),
                }
            }
            Stage::Upgrade { .. } => Action::Promote { index: 0 },
            Stage::Reward { .. } | Stage::Shop { .. } | Stage::Camp | Stage::Puzzle { .. } => Action::Next,
        };
        run.act(world, &action)
            .unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    panic!("the way does not go on");
}

/// A run of the tower that stands on a step of `kind`, and the seed it took.
fn standing_on(world: &World, kind: NodeKind, from: u32) -> (Run, u32) {
    for seed in from..from + 40 {
        let mut run = Run::begin(world, "tower", "guard", seed).expect("a run begins");
        if walk_to(world, &mut run, kind) {
            return (run, seed);
        }
    }
    panic!("no step of {kind:?} in forty runs");
}

/// A run before a trial, made into the trial `id`.
fn at_trial(world: &World, id: &str, quarry: &str) -> Run {
    let (mut run, _) = standing_on(world, NodeKind::Trial, 1);
    assert!(world.data.trial(id).is_some(), "the trial '{id}'");
    run.battle_mut().expect("the trial is a battle").trial = Some(Trial {
        id: id.to_string(),
        quarry: quarry.to_string(),
        met: false,
    });
    run
}

fn ids(pieces: &[&str]) -> Vec<String> {
    pieces.iter().map(|piece| piece.to_string()).collect()
}

#[test]
fn the_modes_that_have_trials_and_puzzles_meet_them() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut with = 0;
    for mode in &world.data.modes {
        let warband = world.data.warbands_of(mode).next().expect("an army");
        let (mut trials, mut puzzles) = (0, 0);
        for seed in 1..=30 {
            let run = Run::begin(&world, &mode.id, &warband.id, seed).expect("a run begins");
            let count = |kind: NodeKind| run.map.iter().flatten().filter(|node| node.kind == kind).count();
            trials += count(NodeKind::Trial);
            puzzles += count(NodeKind::Puzzle);
            if mode.trials + mode.puzzles > 0 {
                assert!(
                    run.map[0].iter().all(|node| node.kind == NodeKind::Battle),
                    "{}: the first floor is a battle wherever one goes",
                    mode.id
                );
            }
        }
        assert_eq!(trials > 0, mode.has_trials(), "{}: {trials} trials", mode.id);
        assert_eq!(puzzles > 0, mode.has_puzzles(), "{}: {puzzles} puzzles", mode.id);
        with += usize::from(mode.has_trials() && mode.has_puzzles());
    }
    assert!(with >= 7, "{with} modes have both");
    let tower = world.data.mode("tower").expect("the tower");
    assert!(tower.trials > 0 && tower.puzzles > 0);
    assert!(world.data.mode("endless").expect("endless").has_trials());
}

#[test]
fn a_trial_is_a_short_battle_of_two_armies() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut met = Vec::new();
    let mut from = 1;
    // A few of them, to meet more than one kind.
    for _ in 0..6 {
        let (mut run, seed) = standing_on(&world, NodeKind::Trial, from);
        from = seed + 1;
        let battle = run.battle().expect("a trial is a battle").clone();
        let trial = battle.trial.clone().expect("the battle is a trial");
        let def = world.data.trial(&trial.id).expect("the trial of the data");
        met.push(def.id.clone());
        assert_eq!(battle.kind, NodeKind::Battle);
        assert_eq!((battle.deadline, battle.survive), (def.turns, 0));
        assert!(battle.others.is_empty(), "two armies");
        let foe = world.data.foe(&battle.foe).expect("the foe");
        assert!(foe.kind == NodeKind::Battle && foe.survive == 0 && !foe.mirror);
        assert!(!run.may_raise(&world), "nothing to raise in a trial");

        // What a hunt is after is the dearest piece that is not the leader.
        let dearest = battle
            .enemy
            .iter()
            .filter(|placed| placed.piece != foe.leader)
            .map(|placed| world.cost(&placed.piece))
            .max()
            .expect("the enemy has soldiers");
        if def.goal == TrialGoal::Hunt {
            assert_eq!(world.cost(&trial.quarry), dearest);
            assert!(battle.enemy.iter().any(|placed| placed.piece == trial.quarry));
        } else {
            assert_eq!(trial.quarry, "");
        }

        let StageView::Battle {
            trial: shown,
            quarry,
            deadline,
            ..
        } = run.view(&world).stage
        else {
            panic!("the view of a battle")
        };
        assert_eq!(shown.as_deref(), Some(def.id.as_str()));
        assert_eq!(quarry.is_some(), def.goal == TrialGoal::Hunt);
        assert_eq!(deadline, def.turns);

        for _ in 0..40 {
            let battle = run.battle().expect("the trial waits").clone();
            match compose(&world, &run, &battle) {
                Ok(composed) => {
                    assert_eq!(composed.variant.max_plies, def.turns * 2, "{}", def.id);
                    assert_eq!(composed.variant.players().len(), 2);
                    break;
                }
                Err(_) => run.rearm(&world).expect("another army of the same enemy"),
            }
        }
        assert_eq!(
            run.battle()
                .and_then(|battle| battle.trial.as_ref())
                .map(|trial| &trial.id),
            Some(&def.id),
            "the same trial after the enemy is drawn again"
        );
    }
    met.sort();
    met.dedup();
    assert!(met.len() > 1, "more than one trial is met: {met:?}");
    let codex = world.codex();
    assert_eq!(codex.trials.len(), world.data.trials.len());
}

/// The game of a trial ends the moment the enemy has lost enough. A game that ends, or does not,
/// tells of every piece that fell, so such a trial is never fought where pieces are hidden.
#[test]
fn a_trial_that_counts_what_the_enemy_loses_is_fought_where_nothing_is_hidden() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let (mut counting, mut hiding) = (0, 0);
    for mode in world.data.modes.iter().filter(|mode| mode.has_trials()) {
        let warband = world.data.warbands_of(mode).next().expect("an army");
        for seed in 1..=25 {
            let mut run = Run::begin(&world, &mode.id, &warband.id, seed).expect("a run begins");
            // A run without an end has trials for ever: three of each are enough.
            for _ in 0..3 {
                if !walk_to(&world, &mut run, NodeKind::Trial) {
                    break;
                }
                let battle = run.battle().expect("a trial is a battle").clone();
                let trial = battle.trial.as_ref().expect("the battle is a trial");
                let goal = world.data.trial(&trial.id).expect("the trial of the data").goal;
                let ground = ground_of(&world, &battle).expect("the ground of the battle");
                assert!(
                    !(goal.is_judged_in_play() && ground.hides()),
                    "{}, seed {seed}: '{}' is fought on '{}', which hides pieces",
                    mode.id,
                    trial.id,
                    ground.def.id
                );
                counting += usize::from(goal.is_judged_in_play());
                hiding += usize::from(ground.hides());
                fight(&world, &mut run, Fought::Won, 0);
            }
        }
    }
    assert!(
        counting > 0 && hiding > 0,
        "{counting} trials count, {hiding} are in hiding"
    );

    // Every ground of the tower in the mist hides something: its trials are judged at the end.
    let mist = world.data.mode("mist").expect("the mode");
    let offered: Vec<&TrialGoal> = world
        .data
        .trials
        .iter()
        .filter(|trial| world.offers_trial(mist, trial))
        .map(|trial| &trial.goal)
        .collect();
    assert!(!offered.is_empty() && offered.iter().all(|goal| !goal.is_judged_in_play()));
    let tower = world.data.mode("tower").expect("the mode");
    assert!(world.data.trials.iter().all(|trial| world.offers_trial(tower, trial)));
}

#[test]
fn the_enemy_of_a_trial_is_as_strong_as_the_trial_says() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let worth = |run: &Run| -> u32 {
        let battle = run.battle().expect("a battle");
        battle.enemy.iter().map(|placed| world.cost(&placed.piece)).sum()
    };
    let (run, _) = standing_on(&world, NodeKind::Trial, 1);
    let battle = run.battle().expect("a battle").clone();
    let plan = |id: &str| {
        // The same step, planned as another trial: `rearm` draws the enemy again when it cannot
        // stand, so an army is asked for through a line-up that is refused.
        let mut again = run.clone();
        again.battle_mut().expect("a battle").trial = Some(Trial {
            id: id.to_string(),
            quarry: String::new(),
            met: false,
        });
        again.battle_mut().expect("a battle").enemy.clear();
        // Whether that army may stand as it is does not matter here, only what it costs.
        let _ = again.rearm(&world);
        assert_eq!(again.battle().expect("a battle").foe, battle.foe);
        assert!(
            !again.battle().expect("a battle").enemy.is_empty(),
            "the enemy is drawn again"
        );
        worth(&again)
    };
    let (small, large) = (plan("regicide"), plan("hold_line"));
    assert!(
        small * 2 < large,
        "a band of 60 percent against one of 150: {small} and {large}"
    );
}

#[test]
fn a_hunt_is_after_the_dearest_piece_of_the_enemy() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut from = 1;
    for _ in 0..4 {
        let (mut run, seed) = standing_on(&world, NodeKind::Trial, from);
        from = seed + 1;
        // The step as a hunt: the enemy is drawn again, and its dearest piece marked.
        let battle = run.battle_mut().expect("a battle");
        battle.trial = Some(Trial {
            id: "headhunt".to_string(),
            quarry: String::new(),
            met: false,
        });
        battle.enemy.clear();
        let _ = run.rearm(&world);
        let battle = run.battle().expect("a battle");
        let leader = &world.data.foe(&battle.foe).expect("the foe").leader;
        let dearest = battle
            .enemy
            .iter()
            .filter(|placed| placed.piece != *leader)
            .map(|placed| world.cost(&placed.piece))
            .max()
            .expect("the enemy has soldiers");
        let quarry = &battle.trial.as_ref().expect("the hunt").quarry;
        assert!(battle.enemy.iter().any(|placed| placed.piece == *quarry), "{quarry}");
        assert!(quarry != leader);
        assert_eq!(world.cost(quarry), dearest);
        let StageView::Battle { quarry: shown, .. } = run.view(&world).stage else {
            panic!("the view of a battle")
        };
        assert_eq!(shown.as_ref(), Some(quarry));
    }
}

#[test]
fn a_trial_is_judged_by_what_the_enemy_has_lost() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let pawn = world.cost("pawn");
    assert_eq!(pawn, 100);

    let mut take = at_trial(&world, "skirmish", "");
    assert!(!take.judge_trial(&world, &ids(&["pawn", "knight"])));
    assert!(take.judge_trial(&world, &ids(&["pawn", "knight", "pawn"])));
    assert!(
        take.battle()
            .and_then(|battle| battle.trial.as_ref())
            .expect("the trial")
            .met
    );

    let mut worth = at_trial(&world, "plunder", "");
    assert!(
        !worth.judge_trial(&world, &ids(&["pawn"; 7])),
        "seven pawns are not eight"
    );
    assert!(worth.judge_trial(&world, &ids(&["pawn"; 8])));
    assert!(worth.judge_trial(&world, &ids(&["queen"])), "one piece may be enough");

    let mut hunt = at_trial(&world, "headhunt", "rook");
    assert!(!hunt.judge_trial(&world, &ids(&["pawn", "queen"])));
    assert!(hunt.judge_trial(&world, &ids(&["pawn", "rook"])));

    // The other two are judged when the game is over.
    for id in ["hold_line", "regicide"] {
        let mut run = at_trial(&world, id, "");
        assert!(!run.judge_trial(&world, &ids(&["queen"; 9])), "{id}");
    }
    // And a battle that is no trial has nothing to judge.
    let mut plain = Run::begin(&world, "tower", "guard", 5).expect("a run begins");
    assert!(walk_to(&world, &mut plain, NodeKind::Battle));
    assert!(!plain.judge_trial(&world, &ids(&["queen"; 9])));
}

/// What `run` has after the trial it stands at ended with `result`, `fallen` units taken.
fn after(world: &World, run: &Run, result: Fought, fallen: usize) -> Run {
    let mut run = run.clone();
    fight(world, &mut run, result, fallen);
    run
}

#[test]
fn a_trial_pays_when_its_goal_is_met_and_costs_nothing_when_it_is_not() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let unmet = |before: &Run, run: &Run, why: &str| {
        assert_eq!(run.gold, before.gold, "{why}: no gold");
        assert_eq!(run.stats.trials, 0, "{why}");
        assert_eq!(run.lives, before.lives, "{why}: no life is lost");
        assert_eq!(run.roster, before.roster, "{why}: nobody is hurt");
        assert_eq!(run.stage, Stage::Path, "{why}: it is not fought again");
    };
    let met = |before: &Run, run: &Run, id: &str| {
        let def = world.data.trial(id).expect("the trial");
        assert_eq!(run.gold, before.gold + def.gold, "{id}: its gold");
        assert_eq!(run.stats.trials, 1, "{id}");
        assert_eq!(run.roster, before.roster, "{id}: nobody is hurt");
        assert!(run.score() > before.score(), "{id}: it counts for the score");
        match (&run.stage, def.loot) {
            (Stage::Path, None) => {}
            (Stage::Reward { gold, groups }, Some(_)) => {
                assert_eq!(*gold, def.gold);
                assert_eq!(groups.len(), 1, "{id}: one thing to choose");
                assert!(groups[0].loot.len() >= 2, "{id}: among a few");
            }
            (stage, loot) => panic!("{id}: {stage:?} with {loot:?}"),
        }
    };

    // Taking pieces: met when the host saw it and the enemy gave up, or at the end of the turns.
    let mut take = at_trial(&world, "skirmish", "");
    unmet(&take, &after(&world, &take, Fought::Drawn, 2), "the turns ran out");
    unmet(&take, &after(&world, &take, Fought::Lost, 3), "the leader fell");
    met(&take, &after(&world, &take, Fought::Won, 3), "skirmish");
    assert!(take.judge_trial(&world, &ids(&["pawn"; 3])));
    met(&take, &after(&world, &take, Fought::Drawn, 0), "skirmish");
    unmet(
        &take,
        &after(&world, &take, Fought::Lost, 0),
        "the leader fell after the goal",
    );

    let first = at_trial(&world, "first_blood", "");
    met(&first, &after(&world, &first, Fought::Won, 1), "first_blood");

    // Holding out: the units lost are counted whichever way the game ends.
    let hold = at_trial(&world, "hold_line", "");
    met(&hold, &after(&world, &hold, Fought::Drawn, 1), "hold_line");
    met(&hold, &after(&world, &hold, Fought::Won, 0), "hold_line");
    unmet(&hold, &after(&world, &hold, Fought::Drawn, 2), "two units fell");
    unmet(
        &hold,
        &after(&world, &hold, Fought::Won, 2),
        "two units fell in a game won",
    );

    // Nothing less than the leader.
    let slay = at_trial(&world, "regicide", "");
    unmet(&slay, &after(&world, &slay, Fought::Drawn, 0), "the leader lives");
    met(&slay, &after(&world, &slay, Fought::Won, 4), "regicide");
}

#[test]
fn a_potion_used_in_a_trial_is_used_up() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = at_trial(&world, "skirmish", "");
    run.potions = ids(&["spark", "rally"]);
    run.battle_mut().expect("a battle").started = true;
    let report = Report {
        result: Fought::Drawn,
        survivors: survivors(&world, &run, 0),
        taken: 0,
        used: ids(&["spark"]),
    };
    run.finish_battle(&world, &report).expect("the trial ends");
    assert_eq!(run.potions, ids(&["rally"]));
}

#[test]
fn a_puzzle_step_asks_for_harder_puzzles_further_up() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.puzzles.as_ref().expect("the puzzles of the way");
    let mut ratings = Vec::new();
    let mut from = 1;
    for _ in 0..5 {
        let (mut run, seed) = standing_on(&world, NodeKind::Puzzle, from);
        from = seed + 1;
        loop {
            let Stage::Puzzle {
                variant, rating, wrong, ..
            } = run.stage.clone()
            else {
                panic!("the run stands at a puzzle")
            };
            assert!(rules.variants.contains(&variant));
            assert!(catalog.puzzles().iter().any(|puzzle| puzzle.variant == variant));
            assert_eq!(wrong, 0);
            assert!(rating >= rules.rating && rating <= rules.most);
            ratings.push((run.stats.steps, rating));
            let StageView::Puzzle {
                rating: shown,
                tries,
                gold,
                ..
            } = run.view(&world).stage
            else {
                panic!("the view of a puzzle")
            };
            assert_eq!((shown, tries, gold), (rating, rules.tries, rules.gold));
            run.act(&world, &Action::Next).expect("a puzzle may be left");
            if !walk_to(&world, &mut run, NodeKind::Puzzle) {
                break;
            }
        }
    }
    let (first, last) = (
        ratings.iter().min().expect("puzzles were met"),
        ratings.iter().max().expect("puzzles were met"),
    );
    assert!(
        last.0 > first.0 && last.1 > first.1,
        "later steps ask for more: {first:?} and {last:?}"
    );
    assert_eq!(
        last.1,
        (rules.rating + rules.per_step * (last.0 - 1)).min(rules.most),
        "by the step"
    );
}

#[test]
fn a_puzzle_pays_when_solved_and_closes_after_too_many_wrong_moves() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.puzzles.as_ref().expect("the puzzles of the way");
    let (run, _) = standing_on(&world, NodeKind::Puzzle, 1);

    let mut solved = run.clone();
    solved.answer_puzzle(&world, true).expect("the answer is told");
    assert_eq!(solved.gold, run.gold + rules.gold);
    assert_eq!(solved.stats.puzzles, 1);
    assert!(solved.score() > run.score());
    let Stage::Reward { gold, groups } = &solved.stage else {
        panic!("something to choose: {:?}", solved.stage)
    };
    assert_eq!((*gold, groups.len()), (rules.gold, 1));
    assert!(
        solved.answer_puzzle(&world, true).is_err(),
        "a puzzle is solved once: the run has left it"
    );

    let mut failed = run.clone();
    for wrong in 1..=rules.tries {
        failed.answer_puzzle(&world, false).expect("a wrong move is told");
        assert!(
            matches!(failed.stage, Stage::Puzzle { wrong: counted, .. } if counted == wrong),
            "{wrong} wrong moves are forgiven"
        );
    }
    // A wrong move, then the right ones: still solved.
    let mut late = failed.clone();
    late.answer_puzzle(&world, true).expect("the answer is told");
    assert_eq!(late.gold, run.gold + rules.gold);
    // One wrong move too many.
    failed.answer_puzzle(&world, false).expect("a wrong move is told");
    assert_eq!(failed.stage, Stage::Path, "the puzzle is closed");
    assert_eq!((failed.gold, failed.stats.puzzles), (run.gold, 0));
    assert_eq!((failed.lives, &failed.roster), (run.lives, &run.roster));

    let mut left = run.clone();
    left.act(&world, &Action::Next).expect("a puzzle may be left");
    assert_eq!((left.stage.clone(), left.gold), (Stage::Path, run.gold));
}

#[test]
fn the_same_seed_meets_the_same_trials_and_puzzles() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    for kind in [NodeKind::Trial, NodeKind::Puzzle] {
        let (once, seed) = standing_on(&world, kind, 7);
        let mut again = Run::begin(&world, "tower", "guard", seed).expect("a run begins");
        assert!(walk_to(&world, &mut again, kind));
        assert_eq!(once, again, "{kind:?}");
        assert!(once.check(&world).is_ok());
    }
}

#[test]
fn data_that_cannot_hold_its_trials_is_refused() {
    let catalog = catalog();
    let data = catalog.quest();
    let refused = |change: &dyn Fn(&mut QuestData)| -> String {
        let mut broken = data.clone();
        change(&mut broken);
        broken
            .validate(catalog.pieces(), catalog.tiles())
            .expect_err("the data is refused")
    };
    let mode = |data: &mut QuestData, id: &str| -> usize {
        data.modes.iter().position(|mode| mode.id == id).expect("the mode")
    };
    assert!(data.validate(catalog.pieces(), catalog.tiles()).is_ok());

    let error = refused(&|data| data.trials.clear());
    assert!(error.contains("trial"), "{error}");
    let error = refused(&|data| data.puzzles = None);
    assert!(error.contains("puzzles"), "{error}");
    let error = refused(&|data| {
        let at = mode(data, "tower");
        (data.modes[at].trials, data.modes[at].puzzles) = (30, 20);
    });
    assert!(error.contains("tower"), "{error}");
    // A line has its steps written out: a share of the rolls means nothing there.
    let error = refused(&|data| {
        let at = mode(data, "bossrush");
        data.modes[at].trials = 5;
    });
    assert!(error.contains("bossrush"), "{error}");
    // A round of a league is a game of the table, and an auto battle has nobody to meet a goal.
    for id in ["league", "auto"] {
        let error = refused(&|data| {
            let at = mode(data, id);
            data.modes[at].pattern.push("trial".to_string());
        });
        assert!(
            error.contains(id) && error.contains("a trial is played by the player"),
            "{error}"
        );
    }
    let error = refused(&|data| data.trials[0].turns = 0);
    assert!(error.contains(&data.trials[0].id), "{error}");
    let error = refused(&|data| data.trials[0].goal = TrialGoal::Take { count: 0 });
    assert!(error.contains(&data.trials[0].id), "{error}");
    let error = refused(&|data| data.trials.push(data.trials[0].clone()));
    assert!(error.contains(&data.trials[0].id), "{error}");
    let error = refused(&|data| {
        let rules = data.puzzles.as_mut().expect("the puzzles");
        rules.most = rules.rating - 1;
    });
    assert!(error.contains("puzzles"), "{error}");
}

#[test]
fn a_mode_of_three_armies_has_no_trials() {
    let catalog = catalog();
    let mut data = catalog.quest().clone();
    let melee = data.modes.iter_mut().find(|mode| mode.id == "melee").expect("the mode");
    melee.trials = 8;
    let error = World::new(&data, catalog.sources(), catalog.boards(), catalog.modes(), &|id| {
        catalog.mode(id)
    })
    .expect_err("no ground for two");
    assert!(error.contains("melee") && error.contains("two"), "{error}");
}
