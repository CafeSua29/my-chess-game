//! The modes and systems roadmap 60 added to a run: battles won in time, a small army, rules drawn
//! for a battle, a league, stakes, the shadow, curses and levels, perks, and the run of the week.

use chess_data::Catalog;
use chess_quest::{
    Action, Casualties, Fought, Loot, MAX_STAKE, QuestData, Report, Run, Stage, StageView, Start, World, compose,
    ground_of,
};

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

/// The battle `run` stands at ends with `result`, without a unit lost.
fn fight(world: &World, run: &mut Run, result: Fought) {
    let survivors = run
        .fielded()
        .map(|unit| chess_quest::fielded_id(world, run, unit))
        .collect();
    run.battle_mut().expect("a battle waits").started = true;
    let report = Report {
        result,
        survivors,
        taken: 3,
        used: Vec::new(),
    };
    run.finish_battle(world, &report).expect("a battle ends");
}

/// Walks on, taking nothing, until `run` stands before a battle. `false`: the run is over.
fn to_battle(world: &World, run: &mut Run) -> bool {
    for _ in 0..60 {
        let action = match &run.stage {
            Stage::Battle(_) => return true,
            Stage::Over { .. } => return false,
            Stage::Path => Action::Go {
                node: u32::from(run.reachable()[0]),
            },
            Stage::Event { id } => {
                let event = world.data.event(id).expect("the event");
                let free = event.options.iter().position(|option| option.gold == 0);
                Action::Answer {
                    option: free.expect("a free answer") as u32,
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

/// A run of `mode` before its first battle.
fn begun(world: &World, mode: &str, warband: &str, seed: u32) -> Run {
    let mut run = Run::begin(world, mode, warband, seed).expect("a run begins");
    assert!(to_battle(world, &mut run), "a battle on the way");
    run
}

/// Every battle of `run` ends with `result`, to the end of the run.
fn play_out(world: &World, run: &mut Run, result: Fought) {
    for _ in 0..200 {
        if !to_battle(world, run) {
            return;
        }
        fight(world, run, result);
    }
    panic!("the run does not end");
}

#[test]
fn a_battle_not_won_in_time_is_lost() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.mode("blitz").expect("the mode");
    assert!(rules.deadline > 0);
    let mut run = begun(&world, "blitz", "guard", 3);
    let battle = run.battle().expect("the battle").clone();
    assert_eq!(battle.deadline, rules.deadline);
    let composed = compose(&world, &run, &battle).expect("the battle composes");
    assert_eq!(
        composed.variant.max_plies,
        rules.deadline * 2,
        "the game ends when the turns of both sides are used up"
    );
    let StageView::Battle { deadline, .. } = run.view(&world).stage else {
        panic!("the view of a battle")
    };
    assert_eq!(deadline, rules.deadline);

    fight(&world, &mut run, Fought::Drawn);
    assert_eq!(run.lives, rules.lives - 1, "a game that ran out of turns costs a life");
    assert_eq!(run.battle().map(|battle| battle.tries), Some(1), "and is fought again");

    // Where the mode has no deadline, a draw costs nothing.
    let mut tower = begun(&world, "tower", "guard", 3);
    assert_eq!(tower.battle().map(|battle| battle.deadline), Some(0));
    fight(&world, &mut tower, Fought::Drawn);
    assert_eq!(tower.lives, tower.max_lives);
}

#[test]
fn a_squad_is_never_more_than_its_mode_allows() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.mode("squad").expect("the mode");
    let cap = usize::from(rules.roster);
    for warband in world.data.warbands_of(rules) {
        assert!(warband.units.len() < cap, "{} fits", warband.id);
    }
    let mut found = false;
    for seed in 0..20 {
        let mut run = begun(&world, "squad", "vanguard", seed);
        assert_eq!(run.roster.len(), cap);
        let view = run.view(&world);
        assert_eq!(usize::from(view.roster_cap), cap);
        fight(&world, &mut run, Fought::Won);
        let Stage::Reward { groups, .. } = run.stage.clone() else {
            panic!("spoils after a battle won")
        };
        let unit = groups[0].loot.iter().position(|loot| matches!(loot, Loot::Unit { .. }));
        let Some(index) = unit else { continue };
        let take = Action::Take {
            group: 0,
            index: index as u32,
            unit: None,
        };
        let refused = run.act(&world, &take).expect_err("a full squad takes nobody");
        assert!(refused.contains("full"), "{refused}");
        let spare = run
            .roster
            .iter()
            .find(|unit| unit.slot != run.leader(&world).map_or(0, |leader| leader.slot));
        let spare = spare.expect("a unit that is not the leader").id;
        run.act(&world, &Action::Dismiss { unit: spare }).expect("a unit goes");
        run.act(&world, &take).expect("and another comes");
        assert_eq!(run.roster.len(), cap);
        found = true;
        break;
    }
    assert!(found, "a unit among the spoils of twenty runs");
    // Elsewhere an army is as large as two ranks.
    let tower = Run::begin(&world, "tower", "guard", 1).expect("a run begins");
    assert_eq!(tower.cap(&world), chess_quest::ROSTER);
}

#[test]
fn a_mode_of_twists_draws_rules_for_its_battles() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.mode("chaos").expect("the mode");
    let codex = world.codex();
    for twist in &rules.twists {
        let entry = codex.twists.iter().find(|entry| entry.id == *twist);
        let entry = entry.unwrap_or_else(|| panic!("the codex names the twist {twist}"));
        assert!(!entry.name.is_empty() && !entry.description.is_empty(), "{twist}");
    }
    let mut seen: Vec<String> = Vec::new();
    for seed in 0..40 {
        let mut run = Run::begin(&world, "chaos", "guard", seed).expect("a run begins");
        for _ in 0..4 {
            if !to_battle(&world, &mut run) {
                break;
            }
            let battle = run.battle().expect("the battle").clone();
            let foe = world.data.foe(&battle.foe).expect("the foe");
            if foe.rules.is_empty() {
                assert!(rules.twists.contains(&battle.twist), "{:?}", battle.twist);
            } else {
                assert!(battle.twist.is_empty(), "an enemy with rules of its own keeps them");
            }
            let ground = ground_of(&world, &battle).expect("the ground of the battle");
            assert_eq!(ground.rules, chess_quest::added_rules(foe, &battle.twist));
            if compose(&world, &run, &battle).is_err() {
                run.rearm(&world).expect("the battle is drawn anew");
            }
            let StageView::Battle { twist, .. } = run.view(&world).stage else {
                panic!("the view of a battle")
            };
            assert_eq!(twist, run.battle().expect("the battle").twist);
            if !twist.is_empty() && !seen.contains(&twist) {
                seen.push(twist);
            }
            fight(&world, &mut run, Fought::Won);
        }
    }
    assert_eq!(seen.len(), rules.twists.len(), "every twist is met: {seen:?}");
    // No other mode draws any.
    let tower = begun(&world, "tower", "guard", 5);
    assert!(tower.battle().expect("the battle").twist.is_empty());
}

#[test]
fn a_league_is_won_by_leading_its_table() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.mode("league").expect("the mode");
    let rivals = rules.rivals();
    assert_eq!(rivals.len(), 5);

    let mut run = begun(&world, "league", "guard", 11);
    assert_eq!(run.table.len(), rivals.len() + 1);
    assert!(run.table[0].foe.is_empty(), "the player comes first");
    let first = run.battle().expect("the battle").foe.clone();
    fight(&world, &mut run, Fought::Lost);
    assert_eq!(run.lives, rules.lives, "a round lost costs no life");
    assert!(run.battle().is_none(), "and is not played again");
    assert_eq!((run.table[0].won, run.table[0].lost), (0, 1));
    for standing in &run.table {
        let played = standing.won + standing.drawn + standing.lost;
        assert_eq!(played, 1, "everybody played the round: {standing:?}");
        if standing.foe == first {
            assert_eq!(standing.won, 1);
        }
    }
    let won: u32 = run.table.iter().map(|standing| u32::from(standing.won)).sum();
    let lost: u32 = run.table.iter().map(|standing| u32::from(standing.lost)).sum();
    assert_eq!(won, lost);
    // The view has the table by points, the player first among those level with them.
    let shown = run.view(&world).table;
    assert_eq!(shown.len(), run.table.len());
    assert!(
        shown.windows(2).all(|pair| pair[0].points >= pair[1].points),
        "{shown:?}"
    );
    assert_eq!(
        shown[0].foe, first,
        "who beat the player leads: three points, and met first"
    );
    let level: Vec<&str> = shown
        .iter()
        .filter(|line| line.points == 0)
        .map(|line| line.foe.as_str())
        .collect();
    assert_eq!(
        level.first(),
        Some(&""),
        "the player comes first among those without a point"
    );

    // Losing every round is losing the league, without ever losing a life.
    play_out(&world, &mut run, Fought::Lost);
    assert_eq!(run.stage, Stage::Over { won: false });
    assert_eq!(run.lives, rules.lives);
    assert_eq!(run.table[0].lost, 5);

    // Winning every round is winning it; the points count for the score.
    let mut champion = Run::begin(&world, "league", "guard", 11).expect("a run begins");
    play_out(&world, &mut champion, Fought::Won);
    assert_eq!(champion.stage, Stage::Over { won: true });
    assert_eq!(champion.table[0].points(), 15);
    assert!(
        champion
            .table
            .iter()
            .all(|standing| standing.won + standing.drawn + standing.lost == 5)
    );
    assert!(!champion.may_go_on(), "a league ends with its last round");
    assert!(champion.score() > run.score());

    // A draw is a point, also in the last round against the champions.
    let mut level = Run::begin(&world, "league", "guard", 11).expect("a run begins");
    play_out(&world, &mut level, Fought::Drawn);
    assert!(matches!(level.stage, Stage::Over { .. }));
    assert_eq!(level.table[0].points(), 5);

    let endless = Run::begin(&world, "league", "guard", 11).and_then(|run| run.without_end(&world));
    assert!(endless.is_err(), "a league has no run without end");
    assert!(
        Run::begin(&world, "tower", "guard", 11)
            .expect("a run")
            .table
            .is_empty()
    );
}

#[test]
fn a_stake_is_raised_twice_before_the_battle() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "gamble", "guard", 8);
    let calm = run.battle().expect("the battle").clone();
    assert_eq!(calm.stake, 0);
    assert!(run.may_raise(&world));
    for stake in 1..=MAX_STAKE {
        run.act(&world, &Action::Raise).expect("the stake is raised");
        let battle = run.battle().expect("the battle");
        assert_eq!(battle.stake, stake);
        assert_eq!((battle.kind, &battle.foe), (calm.kind, &calm.foe), "the same enemy");
    }
    let StageView::Battle { stake, raises, .. } = run.view(&world).stage else {
        panic!("the view of a battle")
    };
    assert_eq!((stake, raises), (MAX_STAKE, false));
    assert!(run.act(&world, &Action::Raise).is_err(), "no higher");
    fight(&world, &mut run, Fought::Won);
    let Stage::Reward { gold, groups } = &run.stage else {
        panic!("spoils after a battle won")
    };
    // The least a battle gives is 20; the highest stake more than doubles it.
    assert!(*gold >= 44, "{gold} gold");
    assert_eq!(groups.len(), 2, "the highest stake brings a relic to choose");
    assert!(groups[1].loot.iter().all(|loot| matches!(loot, Loot::Relic { .. })));

    // Not once the game is on, and not in a mode without stakes.
    let mut late = begun(&world, "gamble", "guard", 9);
    late.battle_mut().expect("the battle").started = true;
    assert!(late.act(&world, &Action::Raise).is_err());
    let mut tower = begun(&world, "tower", "guard", 9);
    assert!(!tower.may_raise(&world));
    assert!(tower.act(&world, &Action::Raise).is_err());

    // A battle lost keeps its stake for the next try.
    let mut again = begun(&world, "gamble", "guard", 10);
    again.act(&world, &Action::Raise).expect("the stake is raised");
    fight(&world, &mut again, Fought::Lost);
    assert_eq!(again.battle().map(|battle| battle.stake), Some(1));
}

#[test]
fn the_shadow_is_the_army_of_the_player() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let shadow = world.data.foe("shadow").expect("the foe");
    assert!(shadow.mirror);
    let mut run = Run::begin(&world, "gauntlet", "guard", 21).expect("a run begins");
    let mut met = 0;
    while to_battle(&world, &mut run) {
        let battle = run.battle().expect("the battle").clone();
        if battle.foe == shadow.id {
            met += 1;
            let leader = run.leader(&world).expect("the leader").slot;
            let mut mine: Vec<(u8, String)> = run
                .fielded()
                .map(|unit| {
                    let piece = if unit.slot == leader {
                        shadow.leader.clone()
                    } else {
                        unit.piece.clone()
                    };
                    (unit.slot, piece)
                })
                .collect();
            let mut theirs: Vec<(u8, String)> = battle
                .enemy
                .iter()
                .map(|placed| (placed.slot, placed.piece.clone()))
                .collect();
            mine.sort();
            theirs.sort();
            assert_eq!(mine, theirs);
            compose(&world, &run, &battle).expect("the battle against the shadow composes");
        }
        fight(&world, &mut run, Fought::Won);
    }
    assert_eq!(met, 2, "the gauntlet meets the shadow twice");
    assert_eq!(run.stage, Stage::Over { won: true });
}

#[test]
fn a_level_bears_the_first_curses_and_lifts_the_score() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let data = world.data;
    assert!(data.curses.len() >= 8);
    let start = |level: u8| Start {
        mode: "sprint",
        warband: "guard",
        seed: 4,
        level,
        perks: &[],
    };
    let plain = Run::start(&world, &start(0)).expect("a run begins");
    assert!(plain.curses.is_empty());
    assert_eq!(plain.heat, 0);

    let highest = u8::try_from(data.curses.len()).expect("a few curses");
    for level in 1..=highest {
        let run = Run::start(&world, &start(level)).expect("a run begins");
        let first: Vec<&str> = data.curses[..usize::from(level)]
            .iter()
            .map(|curse| curse.id.as_str())
            .collect();
        assert_eq!(run.curses, first);
        let heat: u32 = data.curses[..usize::from(level)].iter().map(|curse| curse.heat).sum();
        assert_eq!(run.heat, heat);
        let view = run.view(&world);
        assert_eq!((view.level, view.heat, &view.curses), (level, heat, &run.curses));
        // The way is the one of the run without curses: a level changes the odds, not the map.
        assert_eq!(run.map, plain.map);
    }
    assert!(
        Run::start(&world, &start(highest + 1)).is_err(),
        "no level above the last curse"
    );

    // The same battles are worth more under curses.
    let mut cursed = Run::start(&world, &start(highest)).expect("a run begins");
    let mut calm = Run::start(&world, &start(0)).expect("a run begins");
    for run in [&mut cursed, &mut calm] {
        assert!(to_battle(&world, run));
        fight(&world, run, Fought::Won);
    }
    assert_eq!(cursed.stats.battles, calm.stats.battles);
    assert_eq!(cursed.score(), calm.score() * (100 + cursed.heat) / 100);

    // What the curses of the data do.
    let rules = data.mode("sprint").expect("the mode");
    assert_eq!(cursed.max_lives, rules.lives - 1, "frail");
    assert_eq!(
        cursed.casualties_rule(&world),
        Casualties::Death,
        "grim: a step worse than wounds"
    );
    assert_eq!(calm.casualties_rule(&world), rules.casualties);
    assert!(!cursed.rests(&world) && calm.rests(&world), "no rest");
    let relic = Loot::Relic {
        id: data.relics[0].id.clone(),
    };
    assert!(cursed.price(&world, &relic) > calm.price(&world, &relic), "dearer");
    let Stage::Reward {
        groups: few,
        gold: less,
    } = &cursed.stage
    else {
        panic!("spoils")
    };
    let Stage::Reward {
        groups: many,
        gold: more,
    } = &calm.stage
    else {
        panic!("spoils")
    };
    assert_eq!(few[0].loot.len() + 1, many[0].loot.len(), "fewer choices");
    assert!(less < more, "poorer: {less} against {more}");
    assert!(cursed.act(&world, &Action::Next).is_ok());
}

#[test]
fn curses_make_the_enemy_stronger_and_smarter() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let highest = u8::try_from(world.data.curses.len()).expect("a few curses");
    let (mut calm_worth, mut cursed_worth) = (0, 0);
    for seed in 0..12 {
        let begin = |level: u8| {
            let start = Start {
                mode: "sprint",
                warband: "guard",
                seed,
                level,
                perks: &[],
            };
            let mut run = Run::start(&world, &start).expect("a run begins");
            assert!(to_battle(&world, &mut run));
            run
        };
        let (calm, cursed) = (begin(0), begin(highest));
        let (calm, cursed) = (calm.battle().expect("a battle"), cursed.battle().expect("a battle"));
        assert_eq!(cursed.level, calm.level + 2, "two curses make the bot think deeper");
        calm_worth += chess_quest::worth(&world, &calm.enemy);
        cursed_worth += chess_quest::worth(&world, &cursed.enemy);
    }
    assert!(cursed_worth > calm_worth, "{cursed_worth} against {calm_worth}");
}

#[test]
fn perks_are_brought_to_a_run() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.mode("tower").expect("the mode");
    let all: Vec<String> = world.data.perks.iter().map(|perk| perk.id.clone()).collect();
    assert!(all.len() >= 8);
    let start = |perks: &'static [&'static str]| -> Result<Run, String> {
        let perks: Vec<String> = perks.iter().map(|perk| perk.to_string()).collect();
        Run::start(
            &world,
            &Start {
                mode: "tower",
                warband: "guard",
                seed: 6,
                level: 0,
                perks: &perks,
            },
        )
    };
    let plain = start(&[]).expect("a run begins");
    let gifted = start(&["nest_egg", "iron_will", "deep_satchel", "second_thought"]).expect("a run begins");
    assert_eq!(gifted.gold, rules.gold + 30);
    assert_eq!((gifted.lives, gifted.max_lives), (rules.lives + 1, rules.lives + 1));
    assert_eq!(gifted.potion_slots(&world), plain.potion_slots(&world) + 1);
    assert_eq!(gifted.takebacks(&world), plain.takebacks(&world) + 1);
    assert_eq!(gifted.map, plain.map, "perks change the odds, not the map");
    assert_eq!(gifted.view(&world).perks.len(), 4);
    assert_eq!(gifted.heat, 0);

    assert!(start(&["no_such_perk"]).is_err());
    assert!(start(&["nest_egg", "nest_egg"]).is_err());

    // Every perk of the data starts a run.
    let run = Run::start(
        &world,
        &Start {
            mode: "tower",
            warband: "guard",
            seed: 6,
            level: 2,
            perks: &all,
        },
    )
    .expect("a run with every perk");
    run.check(&world).expect("the run is sound");
}

#[test]
fn a_run_of_the_calendar_takes_no_level_and_no_perk() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let perk = vec![world.data.perks[0].id.clone()];
    for mode in ["daily", "weekly"] {
        let rules = world.data.mode(mode).expect("the mode");
        assert!(rules.is_calendar());
        let start = |level: u8, perks: &[String]| {
            Run::start(
                &world,
                &Start {
                    mode,
                    warband: "guard",
                    seed: 20270104,
                    level,
                    perks,
                },
            )
        };
        assert!(start(1, &[]).is_err(), "{mode} with a level");
        assert!(start(0, &perk).is_err(), "{mode} with a perk");
        assert!(start(0, &[]).is_ok());
    }
    let codex = world.codex();
    for info in &codex.modes {
        let rules = world.data.mode(&info.entry.id).expect("the mode");
        assert_eq!(info.levels, !rules.is_calendar());
    }
}

#[test]
fn the_run_of_the_week_draws_its_curses_from_the_seed() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.mode("weekly").expect("the mode");
    assert!(rules.weekly && rules.curses > 0);
    let mut sets: Vec<Vec<String>> = Vec::new();
    for seed in 202701..202713 {
        let run = Run::begin(&world, "weekly", "guard", seed).expect("a run begins");
        assert_eq!(run.curses.len(), usize::from(rules.curses));
        assert_ne!(run.curses[0], run.curses[1]);
        assert_eq!(run.level, 0);
        let heat: u32 = run
            .curses
            .iter()
            .map(|id| world.data.curse(id).expect("the curse").heat)
            .sum();
        assert_eq!(run.heat, heat);
        let again = Run::begin(&world, "weekly", "guard", seed).expect("a run begins");
        assert_eq!(again, run, "the same week is the same run");
        if !sets.contains(&run.curses) {
            sets.push(run.curses.clone());
        }
    }
    assert!(sets.len() > 3, "the weeks differ: {sets:?}");
}

#[test]
fn an_auto_battle_is_played_by_bots() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = begun(&world, "auto", "guard", 2);
    let battle = run.battle().expect("the battle").clone();
    assert!(compose(&world, &run, &battle).expect("the battle composes").auto);
    assert!(run.view(&world).auto);
    let tower = begun(&world, "tower", "guard", 2);
    let battle = tower.battle().expect("the battle").clone();
    assert!(!compose(&world, &tower, &battle).expect("the battle composes").auto);
}

/// The data without what roadmap 60 keeps for its own modes: the modes that name a ground kept
/// for them or draw rules, and those grounds.
fn without_named_grounds(data: &QuestData) -> QuestData {
    let mut plain = data.clone();
    let named = |id: &String| data.arenas.iter().any(|arena| arena.named && arena.id == *id);
    plain
        .modes
        .retain(|mode| mode.twists.is_empty() && !mode.arenas.iter().any(named));
    plain.arenas.retain(|arena| !arena.named);
    plain
}

#[test]
fn the_grounds_of_the_new_modes_change_nothing_for_the_others() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let plain = without_named_grounds(world.data);
    assert!(plain.modes.len() < world.data.modes.len() && plain.arenas.len() < world.data.arenas.len());
    let before = World::new(&plain, catalog.sources(), catalog.boards(), catalog.modes(), &|id| {
        catalog.mode(id)
    })
    .expect("the world without them");
    let ids = |world: &World| -> Vec<String> { world.pool().iter().map(|piece| piece.id.clone()).collect() };
    assert_eq!(ids(&before), ids(&world), "the same pieces are brought");
    for mode in &plain.modes {
        if mode.league {
            continue;
        }
        let warband = plain.warbands_of(mode).next().expect("an army");
        let mut old = Run::begin(&before, &mode.id, &warband.id, 31).expect("a run begins");
        let mut new = Run::begin(&world, &mode.id, &warband.id, 31).expect("a run begins");
        for _ in 0..6 {
            let (more, also) = (to_battle(&before, &mut old), to_battle(&world, &mut new));
            assert_eq!(more, also, "{}", mode.id);
            assert_eq!(old, new, "{}: the same run", mode.id);
            if !more {
                break;
            }
            fight(&before, &mut old, Fought::Won);
            fight(&world, &mut new, Fought::Won);
        }
        assert_eq!(old, new, "{}: the same run", mode.id);
    }
}
