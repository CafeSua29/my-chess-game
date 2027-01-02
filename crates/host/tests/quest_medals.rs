//! Roadmap 67 on the host: what an enemy forbids holds in the game of the battle, the medal of a
//! unit gives a move back, a detour is an action like any other, and a run kept before there were
//! medals goes on.

use std::path::{Path, PathBuf};

use chess_core::Move;
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Request, Response, Snapshot};
use chess_quest::{Action, Ban, QuestView, Run, StageView, World};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("quest_medals").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn run_of(response: Response) -> QuestView {
    match response {
        Response::Quest { quest: Some(quest) } => *quest,
        other => panic!("expected a run, got {other:?}"),
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::View { game } | Response::Game { game, .. } => game,
        other => panic!("expected a view, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn state(host: &mut Host) -> QuestView {
    run_of(host.handle(Request::QuestState))
}

/// A host that finds `run` in the folder `dir`, as if the app had been closed on it.
fn host_in(dir: &Path, run: &Run) -> Host {
    std::fs::create_dir_all(dir).expect("the folder of the test");
    let kept = serde_json::json!({ "format": "fog-chess-quest", "version": 1, "run": run });
    std::fs::write(dir.join("quest.json"), kept.to_string()).expect("the file of the test");
    Host::new(catalog()).with_saves(dir.to_path_buf())
}

/// A run of the tower before its first battle, on the open field, against `foe` where one is
/// named. It carries a potion and holds the relic that gives a move back.
fn before_battle(world: &World, foe: Option<&str>) -> Run {
    let mut run = Run::begin(world, "tower", "guard", 4).expect("a run begins");
    let node = u32::from(run.reachable()[0]);
    run.act(world, &Action::Go { node }).expect("the first step");
    run.potions = vec!["lightning".to_string()];
    run.relics.push("hourglass".to_string());
    let battle = run.battle_mut().expect("the first step is a battle");
    battle.arena = "field".to_string();
    battle.twist = String::new();
    battle.others.clear();
    if let Some(foe) = foe {
        battle.foe = foe.to_string();
    }
    run
}

/// Plays the first move there is that uses no potion.
fn play_on(host: &mut Host, game: &Snapshot) -> Snapshot {
    let moves = &game.view.legal_moves;
    let mv = moves.iter().find(|mv| !mv.is_use()).expect("a move to play");
    snapshot(host.handle(Request::MakeMove {
        mv: mv.clone(),
        hold_bots: false,
    }))
}

#[test]
fn what_an_enemy_forbids_holds_in_the_game_of_the_battle() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");

    // Nothing is forbidden: the potion is in the satchel, and a move is taken back.
    let mut host = host_in(&save_dir("free"), &before_battle(&world, None));
    let start = snapshot(host.handle(Request::QuestFight));
    assert_eq!(start.view.items, ["lightning"]);
    assert!(start.view.legal_moves.iter().any(Move::is_use));
    play_on(&mut host, &start);
    snapshot(host.handle(Request::Takeback));

    // The abbot forbids both, and says so before the battle.
    let mut host = host_in(&save_dir("abbot"), &before_battle(&world, Some("silent_abbot")));
    let shown = state(&mut host);
    let StageView::Battle { takebacks, .. } = &shown.stage else {
        panic!("a battle: {:?}", shown.stage)
    };
    assert_eq!(
        (shown.bans.as_slice(), *takebacks),
        (&[Ban::Potions, Ban::Takebacks][..], 0)
    );
    let start = snapshot(host.handle(Request::QuestFight));
    assert!(start.view.items.is_empty());
    assert!(!start.view.legal_moves.iter().any(Move::is_use));
    play_on(&mut host, &start);
    assert!(error_of(host.handle(Request::Takeback)).contains("forbids"));
    // What was not taken into the battle is still carried after it.
    snapshot(host.handle(Request::Resign));
    assert_eq!(state(&mut host).potions, ["lightning"]);
}

#[test]
fn the_medal_of_a_unit_gives_a_move_back_in_its_battles() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = before_battle(&world, None);
    run.relics.clear();
    let rook = run.roster.iter_mut().find(|unit| unit.piece == "rook");
    rook.expect("a rook").medal = Some("tactician".to_string());
    let mut host = host_in(&save_dir("tactician"), &run);
    let left = |host: &mut Host| match state(host).stage {
        StageView::Battle { takebacks, .. } => takebacks,
        other => panic!("a battle: {other:?}"),
    };
    let start = snapshot(host.handle(Request::QuestFight));
    assert_eq!(left(&mut host), 1);
    play_on(&mut host, &start);
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!((back.view.ply, left(&mut host)), (0, 0));
    play_on(&mut host, &back);
    assert!(error_of(host.handle(Request::Takeback)).contains("medals"));
}

#[test]
fn a_run_kept_before_medals_goes_on_and_takes_a_detour() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = before_battle(&world, None);
    // What the file of an older version held: a mark that is a medal now.
    let rook = run.roster.iter_mut().find(|unit| unit.piece == "rook").expect("a rook");
    rook.mark = Some("gilded".to_string());
    let rook = rook.id;
    run.battle_mut().expect("a battle waits").detour = Some("gold_vein".to_string());
    let gold = run.gold;

    let mut host = host_in(&save_dir("old"), &run);
    let shown = state(&mut host);
    let unit = shown.roster.iter().find(|unit| unit.id == rook).expect("the rook");
    assert_eq!((unit.mark.as_deref(), unit.medal.as_deref()), (None, Some("gilded")));
    assert!(matches!(shown.stage, StageView::Battle { .. }), "{:?}", shown.stage);
    assert_eq!(shown.detour.as_deref(), Some("gold_vein"));
    // The battle is passed by: the gift of the detour, and no game to play.
    let passed = run_of(host.handle(Request::QuestAct { action: Action::Detour }));
    assert_eq!(
        (passed.gold, passed.stats.detours, passed.stats.battles),
        (gold + 30, 1, 0)
    );
    assert_eq!(passed.stage, StageView::Path);
    error_of(host.handle(Request::QuestFight));
    error_of(host.handle(Request::QuestAct { action: Action::Detour }));

    // A mark no catalog knows is still not gone on with.
    rook_of(&mut run).mark = Some("no_such_mark".to_string());
    let mut host = host_in(&save_dir("unknown"), &run);
    assert!(matches!(
        host.handle(Request::QuestState),
        Response::Quest { quest: None }
    ));
}

fn rook_of(run: &mut Run) -> &mut chess_quest::Unit {
    run.roster.iter_mut().find(|unit| unit.piece == "rook").expect("a rook")
}
