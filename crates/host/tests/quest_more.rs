//! Roadmap 57 on the host: enemies that use potions of their own, battles of three armies, and
//! the steps of a run the roadmap added, each through the requests the app sends.

use std::path::{Path, PathBuf};

use chess_core::{Color, Move, Outcome, VariantInfo};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Request, Response, Snapshot};
use chess_quest::{Action, QuestView, Run, Stage, StageView, World, compose};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("quest_more").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn run_of(response: Response) -> QuestView {
    match response {
        Response::Quest { quest: Some(quest) } => *quest,
        other => panic!("expected a run, got {other:?}"),
    }
}

fn game_of(response: Response) -> (VariantInfo, Snapshot) {
    match response {
        Response::Game { info, game } => (info, game),
        other => panic!("expected a game, got {other:?}"),
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::View { game } | Response::Game { game, .. } => game,
        other => panic!("expected a view, got {other:?}"),
    }
}

/// A host that finds `run` in its save folder, as if the app had been closed on it.
fn host_with(name: &str, run: &Run) -> Host {
    let dir = save_dir(name);
    std::fs::create_dir_all(&dir).expect("the folder of the test");
    let kept = serde_json::json!({ "format": "fog-chess-quest", "version": 1, "run": run });
    std::fs::write(dir.join("quest.json"), kept.to_string()).expect("the file of the test");
    Host::new(catalog()).with_saves(dir)
}

/// A run of the tower that stands before a battle against `foe` on the ground `arena`.
fn before_battle(world: &World, warband: &str, seed: u32, foe: &str, arena: &str) -> Run {
    let mut run = Run::begin(world, "tower", warband, seed).expect("a run begins");
    let node = u32::from(run.reachable()[0]);
    run.act(world, &Action::Go { node }).expect("the first step");
    assert!(matches!(run.stage, Stage::Battle(_)), "{:?}", run.stage);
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
        if compose(world, &run, &battle).is_ok() {
            return run;
        }
    }
    panic!("no game against {foe} on {arena}");
}

/// The first move of the list that is not the use of a potion.
fn plain_move(game: &Snapshot) -> Option<Move> {
    game.view.legal_moves.iter().find(|mv| !mv.is_use()).cloned()
}

#[test]
fn an_enemy_uses_its_potions_and_the_player_never_holds_them() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let foe = world.data.foe("archmage").expect("the archmage");
    let mut used = 0;
    for seed in 1..=4 {
        let run = before_battle(&world, "guard", seed, "archmage", "field");
        assert!(run.potions.iter().all(|potion| !foe.potions.contains(potion)));
        let mut host = host_with(&format!("potions-{seed}"), &run);
        let (_, mut game) = game_of(host.handle(Request::QuestFight));
        for _ in 0..30 {
            assert_eq!(game.view.items, run.potions, "the satchel of the player alone");
            let Some(mv) = plain_move(&game).filter(|_| game.view.outcome.is_none()) else {
                break;
            };
            game = snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
        }
        // On the open field nothing is hidden, and what the enemy did is in the list of moves.
        used += game
            .moves
            .iter()
            .filter(|record| record.color == Color::Black)
            .filter_map(|record| record.notation.as_deref())
            .filter(|text| foe.potions.iter().any(|potion| text.starts_with(potion.as_str())))
            .count();
    }
    assert!(used > 0, "the archmage used no potion in four battles");
}

#[test]
fn a_battle_of_three_armies_is_lost_with_the_leader() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = before_battle(&world, "guard", 7, "patrol", "crossroads");
    let lives = run.lives;
    let mut host = host_with("three", &run);
    let before = run_of(host.handle(Request::QuestState));
    assert!(
        matches!(before.stage, StageView::Battle { sides: 3, .. }),
        "{:?}",
        before.stage
    );
    let (info, mut game) = game_of(host.handle(Request::QuestFight));
    assert_eq!(info.players, 3);
    assert_eq!(game.players.iter().filter(|player| player.bot.is_some()).count(), 2);
    assert_eq!(
        game.view.to_move,
        Color::White,
        "both enemies moved and it is the player's turn"
    );
    for _ in 0..3 {
        let mv = plain_move(&game).expect("a move to play");
        game = snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
        assert!(game.view.outcome.is_none());
    }
    // Without the player the two enemies do not play it out: the battle is lost at once.
    let over = snapshot(host.handle(Request::Resign));
    assert!(
        matches!(over.view.outcome, Some(Outcome::Win { winner, .. }) if winner != Color::White),
        "{:?}",
        over.view.outcome
    );
    let after = run_of(host.handle(Request::QuestState));
    assert_eq!(after.lives + 1, lives);
}

#[test]
fn three_units_merge_and_a_run_under_way_does_not_go_on() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mode = world.data.mode("clans").expect("the clans");
    let warband = world.data.warbands_of(mode).next().expect("an army").id.clone();
    let mut run = Run::begin(&world, "clans", &warband, 3).expect("a run begins");
    let leader = run.leader(&world).expect("a leader").id;
    for unit in run.roster.iter_mut().filter(|unit| unit.id != leader).take(3) {
        unit.piece = "knight".to_string();
    }
    let mut host = host_with("merge", &run);
    let before = run_of(host.handle(Request::QuestState));
    assert!(before.merges.contains(&"knight".to_string()), "{:?}", before.merges);
    let line = r#"{"id":1,"req":{"type":"QuestAct","action":{"kind":"merge","piece":"knight"}}}"#;
    let reply = &host.handle_line(line)[0];
    assert!(reply.contains(r#""type":"Quest""#), "{reply}");
    let after = run_of(host.handle(Request::QuestState));
    assert_eq!(after.roster.len() + 2, before.roster.len());
    assert!(!after.merges.contains(&"knight".to_string()));

    let line = r#"{"id":2,"req":{"type":"QuestAct","action":{"kind":"continue"}}}"#;
    let reply = &host.handle_line(line)[0];
    assert!(reply.contains(r#""type":"Error""#), "{reply}");
    assert_eq!(run_of(host.handle(Request::QuestState)), after);
}
