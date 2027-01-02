//! The rules roadmap 57 added to a run: enemies with potions, with rules of their own and with a
//! third rank, wider boards, three armies, going on after a win, and merging units.

use chess_core::{Color, Rng, view_for};
use chess_data::Catalog;
use chess_quest::{
    Action, Composed, Fought, NodeKind, Report, Run, Stage, StageView, Unlock, WIDTH, World, compose, geared_id,
    ground_of,
};

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

/// A run of `mode` that stands before its first battle.
fn begun(world: &World, mode: &str, warband: &str, seed: u32) -> Run {
    let mut run = Run::begin(world, mode, warband, seed).expect("a run begins");
    for _ in 0..40 {
        let action = match &run.stage {
            Stage::Battle(_) => return run,
            Stage::Path => Action::Go {
                node: u32::from(run.reachable()[0]),
            },
            _ => Action::Next,
        };
        run.act(world, &action)
            .unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    panic!("no battle on the way");
}

/// The game of a battle of `run` against `foe` on the ground `arena`, with an army drawn for it.
fn game_against(world: &World, run: &mut Run, foe: &str, arena: &str) -> Composed {
    let def = world.data.foe(foe).expect("the foe");
    let ground = world.ground(arena, def).expect("the foe fights there");
    for _ in 0..60 {
        // A battle that cannot be set up is drawn anew, for the enemy it names.
        let battle = run.battle_mut().expect("the battle waits");
        battle.foe = foe.to_string();
        battle.kind = def.kind;
        battle.arena = "nowhere".to_string();
        let _ = run.rearm(world);
        let battle = run.battle_mut().expect("the battle waits");
        battle.arena = arena.to_string();
        battle
            .others
            .resize(usize::from(ground.players) - 2, battle.enemy.clone());
        let battle = battle.clone();
        if let Ok(composed) = compose(world, run, &battle) {
            return composed;
        }
    }
    panic!("no game against {foe} on {arena}");
}

/// The squares the pieces of `color` start on.
fn squares(composed: &Composed, color: Color) -> Vec<chess_core::Square> {
    composed
        .start
        .board
        .pieces()
        .filter(|(_, piece)| piece.color == color)
        .map(|(square, _)| square)
        .collect()
}

#[test]
fn an_enemy_carries_its_potions_and_the_player_is_told_which() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "conclave", 5);
    let foe = world.data.foe("archmage").expect("the archmage");
    assert!(!foe.potions.is_empty());
    let composed = game_against(&world, &mut run, "archmage", "field");
    assert_eq!(composed.enemy_satchel, foe.potions);
    let (white, black) = (
        view_for(&composed.variant, &composed.start, Color::White),
        view_for(&composed.variant, &composed.start, Color::Black),
    );
    // Each side sees its own satchel and nothing of the other's.
    assert_eq!(black.items, foe.potions);
    assert_eq!(white.items, composed.satchel);
    assert!(white.legal_moves.iter().all(|mv| {
        !mv.is_use()
            || composed
                .satchel
                .iter()
                .any(|id| Some(id.as_str()) == mv.promotion.as_deref())
    }));
    let StageView::Battle {
        enemy_potions, sides, ..
    } = run.view(&world).stage
    else {
        panic!("the run stands at a battle");
    };
    assert_eq!(enemy_potions, foe.potions);
    assert_eq!(sides, 2);
}

#[test]
fn a_game_against_potions_is_played_to_its_end() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut used = 0;
    for (seed, foe) in [
        (21, "archmage"),
        (22, "nightmare_king"),
        (23, "warlocks"),
        (24, "conclave_foe"),
    ] {
        let mut run = begun(&world, "tower", "guard", seed);
        let composed = game_against(&world, &mut run, foe, "field");
        let (variant, mut state) = (composed.variant, composed.start);
        let mut rng = Rng::new(u64::from(seed));
        let mut plies = 0;
        while state.outcome.is_none() && plies < 300 {
            plies += 1;
            let moves = state.legal_moves(&variant);
            let uses: Vec<&chess_core::Move> = moves.iter().filter(|mv| mv.is_use()).collect();
            let choice = if !uses.is_empty() && rng.index(2) == 0 {
                uses[rng.index(uses.len())].clone()
            } else {
                moves[rng.index(moves.len())].clone()
            };
            let before = state.satchel(&variant, Color::Black).len();
            state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("{foe}: {choice} was offered but refused: {error}"));
            used += before - state.satchel(&variant, Color::Black).len();
        }
    }
    assert!(used >= 4, "the enemies used {used} potions");
}

#[test]
fn every_enemy_with_rules_of_its_own_fights_under_them() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let tower = world.data.mode("tower").expect("the tower");
    let mut ruled = 0;
    for foe in world.data.foes.iter().filter(|foe| !foe.rules.is_empty()) {
        let grounds = world.grounds_of(tower, Some(foe), "", u8::MAX);
        assert!(!grounds.is_empty(), "{} has a ground", foe.id);
        let own = world.rules_of(foe).expect("its rules are a mode");
        // The player is told the rule the enemy adds, not the whole mix the game is made of.
        assert_eq!(own.id, foe.rules);
        assert!(!own.name.is_empty() && !own.name.contains('+'), "{}", own.name);
        for ground in grounds.into_iter().filter(|ground| ground.players == 2) {
            let plain = world
                .grounds_of(tower, None, "", u8::MAX)
                .into_iter()
                .find(|other| other.def.id == ground.def.id)
                .expect("the ground without the rules");
            assert_ne!(ground.mode, plain.mode, "{} on {}", foe.id, ground.def.id);
            assert_eq!(ground.mode.win, "capture_royal");
            let mut run = begun(&world, "tower", "guard", 9);
            run.potions = vec!["lightning".to_string(), "rally".to_string()];
            let composed = game_against(&world, &mut run, &foe.id, &ground.def.id);
            // The potions of the player go with any rules an enemy brings.
            assert_eq!(composed.satchel, run.potions, "{} on {}", foe.id, ground.def.id);
            ruled += 1;
        }
    }
    assert!(ruled >= 10, "{ruled} grounds with the rules of an enemy");
}

#[test]
fn a_horde_stands_on_three_ranks() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "guard", 4);
    // The khan is met in the second act.
    run.act = 2;
    assert_eq!(world.data.foe("khan").expect("the khan").ranks, 3);
    let composed = game_against(&world, &mut run, "khan", "field");
    let battle = run.battle().expect("the battle");
    assert!(
        battle.enemy.iter().any(|placed| placed.slot >= 2 * WIDTH),
        "{:?}",
        battle.enemy
    );
    assert!(battle.enemy.iter().all(|placed| placed.slot < 3 * WIDTH));
    let ranks: Vec<u8> = squares(&composed, Color::Black)
        .iter()
        .map(|square| square.rank)
        .collect();
    for rank in [5, 6, 7] {
        assert!(ranks.contains(&rank), "the horde has pieces on rank {rank}: {ranks:?}");
    }
    // Its soldiers are its foremost rank.
    let front = battle.enemy.iter().filter(|placed| placed.slot >= 2 * WIDTH);
    assert!(
        front
            .into_iter()
            .all(|placed| chess_quest::is_front(world.piece(&placed.piece).expect("a piece")))
    );
}

#[test]
fn far_down_a_run_without_end_an_enemy_fills_a_third_rank() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let third = |act: u8| {
        let mut run = Run::begin(&world, "endless", "guard", 31).expect("a run begins");
        run.act = act;
        run.act(&world, &Action::Go { node: 0 }).expect("the first step");
        let battle = run.battle().expect("the first step is a battle").clone();
        let horde = world.data.foe(&battle.foe).expect("the foe").ranks == 3;
        (
            battle.enemy.iter().filter(|placed| placed.slot >= 2 * WIDTH).count(),
            horde,
        )
    };
    // The longest run with a last act never gets this deep: its enemies are what they were.
    for act in [1, 2, 3] {
        let (deep, horde) = third(act);
        assert!(deep == 0 || horde, "act {act}: {deep} pieces on a third rank");
    }
    let (deep, _) = third(14);
    assert!(deep > 0, "an enemy of act 14 has a third rank");
}

#[test]
fn on_a_wide_board_the_armies_stand_in_the_middle() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    for (arena, width, height) in [("plain", 10, 10), ("moor", 10, 10), ("highlands", 12, 12)] {
        let mut run = begun(&world, "tower", "guard", 6);
        let composed = game_against(&world, &mut run, "patrol", arena);
        let ground = ground_of(&world, run.battle().expect("the battle")).expect("its ground");
        assert_eq!((ground.board.width, ground.board.height), (width, height));
        let offset = (width - WIDTH) / 2;
        assert_eq!(ground.offset, offset);
        let mine = squares(&composed, Color::White);
        assert_eq!(mine.len(), run.fielded().count());
        for square in mine {
            assert!(
                (offset..offset + WIDTH).contains(&square.file) && square.rank < 2,
                "{square}"
            );
        }
        for square in squares(&composed, Color::Black) {
            assert!(
                (offset..offset + WIDTH).contains(&square.file) && square.rank >= height - 2,
                "{square}"
            );
        }
        // The leader stands where the run put it.
        let leader = run.leader(&world).expect("a leader");
        let stands = composed
            .start
            .board
            .get(chess_quest::square_on(ground, leader.slot))
            .expect("the leader stands there");
        assert_eq!(
            composed.variant.kind(stands.kind).source_id(),
            geared_id(&leader.piece, None)
        );
    }
}

#[test]
fn where_three_armies_meet_no_potion_goes_along() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = begun(&world, "tower", "conclave", 8);
    assert!(!run.potions.is_empty(), "the conclave starts with potions");
    let composed = game_against(&world, &mut run, "archmage", "crossroads");
    assert_eq!(composed.variant.players().len(), 3);
    assert_eq!(composed.enemies, 2);
    assert!(composed.satchel.is_empty() && composed.enemy_satchel.is_empty());
    assert_eq!(composed.left, run.potions);
    for color in composed.variant.players() {
        assert!(view_for(&composed.variant, &composed.start, *color).items.is_empty());
        assert!(!squares(&composed, *color).is_empty(), "{color:?} has an army");
    }
    let StageView::Battle {
        enemy_potions, sides, ..
    } = run.view(&world).stage
    else {
        panic!("the run stands at a battle");
    };
    assert!(enemy_potions.is_empty());
    assert_eq!(sides, 3);
    // A battle won by lasting is fought against one enemy.
    let siege = world.data.mode("siege").expect("the siege");
    let besiegers = world.data.foe("besiegers").expect("the besiegers");
    assert!(
        world
            .grounds_of(siege, Some(besiegers), "", u8::MAX)
            .iter()
            .all(|ground| ground.players == 2)
    );
}

/// Plays `run` on, winning every battle without a loss and taking the first of everything.
fn win_through(world: &World, run: &mut Run, most: usize) {
    for _ in 0..most {
        let action = match run.stage.clone() {
            Stage::Over { .. } => return,
            Stage::Path => Action::Go {
                node: u32::from(run.reachable()[0]),
            },
            Stage::Battle(_) => {
                if let Some(battle) = run.battle_mut() {
                    battle.started = true;
                }
                let survivors = run
                    .fielded()
                    .map(|unit| chess_quest::fielded_id(world, run, unit))
                    .collect();
                let report = Report {
                    result: Fought::Won,
                    survivors,
                    taken: 3,
                    used: Vec::new(),
                };
                run.finish_battle(world, &report).expect("the battle ends");
                continue;
            }
            Stage::Event { id } => {
                let event = world.data.event(&id).expect("the event");
                let free = event.options.iter().position(|option| option.gold == 0);
                Action::Answer {
                    option: u32::try_from(free.expect("a free answer")).expect("few answers"),
                }
            }
            _ => Action::Next,
        };
        run.act(world, &action)
            .unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
}

#[test]
fn a_run_that_was_won_goes_on_without_an_end() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = Run::begin(&world, "sprint", "guard", 12).expect("a run begins");
    assert!(
        run.act(&world, &Action::Continue).is_err(),
        "a run under way does not go on"
    );
    win_through(&world, &mut run, 60);
    assert_eq!(run.stage, Stage::Over { won: true });
    let (score, steps) = (run.score(), run.stats.steps);
    assert_eq!(
        run.view(&world).stage,
        StageView::Over {
            won: true,
            continues: true
        }
    );
    run.act(&world, &Action::Continue).expect("the run goes on");
    assert!(run.endless);
    // What the last boss left behind is taken first.
    let Stage::Reward { groups, .. } = &run.stage else {
        panic!("the spoils of the last boss: {:?}", run.stage);
    };
    assert_eq!(groups.len(), 2);
    assert!(run.act(&world, &Action::Continue).is_err(), "it goes on once");
    run.act(&world, &Action::Next).expect("the spoils are left");
    assert_eq!((run.act, run.floor, &run.stage), (2, 0, &Stage::Path));
    let view = run.view(&world);
    assert_eq!((view.acts, view.endless), (0, true));
    win_through(&world, &mut run, 12);
    assert!(
        run.stats.steps > steps && run.score() < score + 300,
        "no second prize for winning"
    );

    // A run that was lost stays lost.
    let mut lost = Run::begin(&world, "sprint", "guard", 12).expect("a run begins");
    lost.abandon();
    assert_eq!(
        lost.view(&world).stage,
        StageView::Over {
            won: false,
            continues: false
        }
    );
    assert!(lost.act(&world, &Action::Continue).is_err());
}

#[test]
fn three_units_of_a_kind_merge_where_the_mode_lets_them() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let three_knights = |mode: &str| {
        let warband = world
            .data
            .warbands_of(world.data.mode(mode).expect("the mode"))
            .next()
            .expect("an army")
            .id
            .clone();
        let mut run = Run::begin(&world, mode, &warband, 3).expect("a run begins");
        let leader = run.leader(&world).expect("a leader").id;
        let mut made = 0;
        for unit in run.roster.iter_mut().filter(|unit| unit.id != leader).take(3) {
            unit.piece = "knight".to_string();
            made += 1;
        }
        assert_eq!(made, 3, "{mode}: the army has three soldiers");
        run
    };
    let merge = Action::Merge {
        piece: "knight".to_string(),
    };

    let mut run = three_knights("clans");
    assert!(world.data.mode("clans").expect("the clans").merge);
    let knights = "knight".to_string();
    assert!(run.view(&world).merges.contains(&knights));
    let (before, knight) = (run.roster.len(), world.cost("knight"));
    let first = run
        .roster
        .iter()
        .find(|unit| unit.piece == "knight")
        .expect("a knight")
        .clone();
    run.act(&world, &merge).expect("three knights merge");
    assert_eq!(run.roster.len(), before - 2);
    let merged = run
        .roster
        .iter()
        .find(|unit| unit.id == first.id)
        .expect("the first of them stays");
    assert_eq!(merged.slot, first.slot);
    let cost = world.cost(&merged.piece);
    assert!(
        cost * 100 >= knight * 150 && cost * 100 <= knight * 260,
        "a {} for three knights",
        merged.piece
    );
    assert!(!run.view(&world).merges.contains(&knights));
    assert!(run.act(&world, &merge).is_err(), "no knight is left to merge");
    // The same seed merges into the same piece.
    let mut again = three_knights("clans");
    again.act(&world, &merge).expect("three knights merge");
    assert_eq!(again, run);

    let mut tower = three_knights("tower");
    assert!(tower.view(&world).merges.is_empty());
    assert!(tower.act(&world, &merge).is_err(), "the tower does not merge");
}

#[test]
fn the_codex_tells_what_is_locked_and_what_an_enemy_brings() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let codex = world.codex();
    let mode = |id: &str| codex.modes.iter().find(|mode| mode.entry.id == id).expect("the mode");
    assert_eq!(
        mode("ironman").unlock,
        Some(Unlock::Wins {
            count: 1,
            mode: "tower".to_string()
        })
    );
    assert!(mode("tower").unlock.is_none() && mode("clans").merge);
    assert!(codex.warbands.iter().any(|warband| warband.unlock.is_some()));
    assert!(
        codex
            .warbands
            .iter()
            .any(|warband| warband.entry.id == "guard" && warband.unlock.is_none())
    );
    let foe = |id: &str| codex.foes.iter().find(|foe| foe.entry.id == id).expect("the foe");
    assert_eq!(foe("khan").ranks, 3);
    assert_eq!(foe("patrol").ranks, 2);
    assert!(foe("tyrant").rules.is_some() && foe("patrol").rules.is_none());
    assert!(!foe("archmage").potions.is_empty());
    // An arena is listed once, whatever rules enemies bring to it.
    assert_eq!(codex.arenas.len(), world.data.arenas.len());
    let cross = codex
        .arenas
        .iter()
        .find(|arena| arena.entry.id == "crossroads")
        .expect("the crossroads");
    assert_eq!(cross.players, 3);
    assert_eq!(world.data.foe("doom").expect("doom").kind, NodeKind::Boss);
}
