//! Roadmap 51 on the host: a run of the PvE modes is begun, kept in the save folder and gone on
//! with, and its battles are games against a bot with the potions of the run in the player's
//! satchel.

use std::path::{Path, PathBuf};

use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain};
use chess_core::{Color, Move, Outcome, VariantInfo};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Request, Response, Snapshot};
use chess_quest::{Action, QuestView, StageView};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("quest").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn quest_of(response: Response) -> Option<QuestView> {
    match response {
        Response::Quest { quest } => quest.map(|quest| *quest),
        other => panic!("expected the run, got {other:?}"),
    }
}

fn run_of(response: Response) -> QuestView {
    quest_of(response).expect("a run is in progress")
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

fn begin(host: &mut Host, warband: &str, seed: u32) -> QuestView {
    run_of(host.handle(Request::QuestBegin {
        mode: "tower".to_string(),
        warband: warband.to_string(),
        seed,
        endless: false,
        level: 0,
        perks: Vec::new(),
    }))
}

fn act(host: &mut Host, action: Action) -> QuestView {
    run_of(host.handle(Request::QuestAct { action }))
}

/// Begins a run of the tower and takes its first step, which is a battle.
fn at_first_battle(host: &mut Host, warband: &str, seed: u32) -> QuestView {
    let run = begin(host, warband, seed);
    assert_eq!(run.stage, StageView::Path);
    let node = u32::from(*run.reachable.first().expect("a first step"));
    let run = act(host, Action::Go { node });
    assert!(
        matches!(run.stage, StageView::Battle { started: false, .. }),
        "{:?}",
        run.stage
    );
    run
}

fn arena_of(run: &QuestView) -> &str {
    match &run.stage {
        StageView::Battle { arena, .. } => arena,
        other => panic!("the run is not at a battle: {other:?}"),
    }
}

/// A seed whose first battle of the tower is fought on the open field, where nothing is hidden.
fn field_seed(host: &mut Host, warband: &str) -> u32 {
    (1..200)
        .find(|&seed| arena_of(&at_first_battle(host, warband, seed)) == "field")
        .expect("some run starts on the field")
}

/// How many more moves the battle the run stands at lets the player take back.
fn takebacks_left(host: &mut Host) -> u8 {
    match run_of(host.handle(Request::QuestState)).stage {
        StageView::Battle { takebacks, .. } => takebacks,
        other => panic!("a battle, found {other:?}"),
    }
}

fn make_move(host: &mut Host, mv: &Move) -> Snapshot {
    snapshot(host.handle(Request::MakeMove {
        mv: mv.clone(),
        hold_bots: false,
    }))
}

/// The first move of the list that is not the use of a potion.
fn plain_move(game: &Snapshot) -> Move {
    game.view
        .legal_moves
        .iter()
        .find(|mv| !mv.is_use())
        .cloned()
        .expect("a move to play")
}

#[test]
fn a_run_begins_and_its_battle_is_a_game_against_a_bot() {
    let mut host = Host::new(catalog());
    let Response::QuestCodex { codex } = host.handle(Request::QuestCodex) else {
        panic!("the codex");
    };
    assert!(codex.modes.len() >= 9 && codex.potions.len() >= 16 && codex.relics.len() >= 20);
    assert!(codex.modes.iter().any(|mode| mode.entry.id == "tower"));
    assert_eq!(quest_of(host.handle(Request::QuestState)), None);
    assert!(error_of(host.handle(Request::QuestFight)).contains("no run is in progress"));

    let run = at_first_battle(&mut host, "conclave", 5);
    assert_eq!(run.potions, ["lightning", "rock_wall"]);
    // Nothing is fought yet: the army may still be moved about.
    let unit = run.roster.iter().find(|unit| !unit.leader).expect("a unit").id;
    let free = (0..16u8)
        .find(|slot| run.roster.iter().all(|unit| unit.slot != *slot))
        .expect("a free square");
    let moved = act(
        &mut host,
        Action::Place {
            unit,
            slot: u32::from(free),
        },
    );
    assert!(moved.roster.iter().any(|other| other.id == unit && other.slot == free));

    let (info, game) = game_of(host.handle(Request::QuestFight));
    assert_eq!(info.players, 2);
    assert_eq!(game.view.perspective, Color::White);
    assert_eq!(game.view.to_move, Color::White);
    assert_eq!(game.view.items, ["lightning", "rock_wall"]);
    assert!(info.items.iter().any(|item| item.id == "lightning"));
    assert!(game.view.legal_moves.iter().any(Move::is_use));
    assert_eq!(game.players.len(), 2);
    // The run waits for the battle: nothing else is done meanwhile.
    let run = run_of(host.handle(Request::QuestState));
    assert!(matches!(run.stage, StageView::Battle { started: true, .. }));
    let error = error_of(host.handle(Request::QuestAct {
        action: Action::Place { unit, slot: 0 },
    }));
    assert!(error.contains("battle"), "{error}");
}

#[test]
fn a_lost_battle_costs_a_life_and_a_potion_used_is_gone() {
    let mut host = Host::new(catalog());
    let before = at_first_battle(&mut host, "conclave", 5);
    let game = snapshot(host.handle(Request::QuestFight));
    // A rock goes down on some empty square: that is always possible.
    let rock = game
        .view
        .legal_moves
        .iter()
        .find(|mv| mv.is_use() && mv.promotion.as_deref() == Some("rock_wall"))
        .cloned()
        .expect("a place for the rock");
    let game = make_move(&mut host, &rock);
    assert_eq!(game.view.items, ["lightning"]);
    // The potion was the whole turn: the bot has answered already.
    assert_eq!(game.moves.len(), 2);
    assert_eq!(game.moves[0].color, Color::White);
    assert_eq!(game.moves[0].notation, Some(format!("rock_wall@{}", rock.to)));
    let over = snapshot(host.handle(Request::Resign));
    assert!(matches!(
        over.view.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            ..
        })
    ));
    let run = run_of(host.handle(Request::QuestState));
    assert_eq!(run.lives + 1, before.lives);
    assert_eq!(run.potions, ["lightning"]);
    // The same enemy waits again.
    assert!(
        matches!(
            &run.stage,
            StageView::Battle {
                started: false,
                tries: 1,
                ..
            }
        ),
        "{:?}",
        run.stage
    );
    // The game that is over is told once only.
    let again = run_of(host.handle(Request::QuestState));
    assert_eq!(again, run);
    // Nor is the lost game played again as a game of its own.
    assert!(error_of(host.handle(Request::Rematch)).contains("the run says"));
    snapshot(host.handle(Request::GetView));
    assert_eq!(run_of(host.handle(Request::QuestState)), run);
}

#[test]
fn a_battle_won_on_the_board_brings_its_reward() {
    let mut host = Host::new(catalog());
    let seed = field_seed(&mut host, "guard");
    let before = at_first_battle(&mut host, "guard", seed);
    let (info, mut game) = game_of(host.handle(Request::QuestFight));
    let variant = {
        // The bot of the test needs the rules: the game of the battle, built as the host built it.
        let catalog = catalog();
        let world = catalog.quest_world().expect("the world");
        let mut run = chess_quest::Run::begin(&world, "tower", "guard", seed).expect("the same run");
        let node = u32::from(*run.reachable().first().expect("a first step"));
        run.act(&world, &Action::Go { node }).expect("the first step");
        let battle = run.battle().expect("the battle").clone();
        chess_quest::compose(&world, &run, &battle).expect("the game").variant
    };
    assert_eq!(variant.id, info.id);
    let mut brain = AlphaBetaBrain::with_limits(u64::from(seed), Limits::nodes(6_000));
    let mut turns = 0;
    while game.view.outcome.is_none() {
        turns += 1;
        assert!(turns < 200, "the battle should be won long before");
        let mv = brain.choose_move(&variant, &game.view).expect("a move to play");
        game = make_move(&mut host, &mv);
    }
    assert!(
        matches!(
            game.view.outcome,
            Some(Outcome::Win {
                winner: Color::White,
                ..
            })
        ),
        "{:?} after {turns} turns",
        game.view.outcome
    );
    let run = run_of(host.handle(Request::QuestState));
    assert!(matches!(run.stage, StageView::Reward { .. }), "{:?}", run.stage);
    assert_eq!(run.lives, before.lives);
    assert_eq!(run.stats.battles, 1);
    assert!(run.gold > before.gold);
    // The reward is left, and the way goes on.
    let run = act(&mut host, Action::Next);
    assert_eq!(run.stage, StageView::Path);
    assert!(!run.reachable.is_empty());
}

#[test]
fn a_battle_left_in_the_middle_goes_on_after_the_app_was_closed() {
    let dir = save_dir("resume");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    at_first_battle(&mut host, "conclave", 9);
    let mut game = snapshot(host.handle(Request::QuestFight));
    for _ in 0..3 {
        let mv = plain_move(&game);
        game = make_move(&mut host, &mv);
    }
    assert!(game.view.outcome.is_none(), "three moves do not end it");
    drop(host);

    // Nothing of it is the "unfinished game" of the list of saves.
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let Response::Saves { saves, current } = host.handle(Request::ListSaves) else {
        panic!("the saves");
    };
    assert!(saves.is_empty() && current.is_none());
    let run = run_of(host.handle(Request::QuestState));
    assert!(
        matches!(run.stage, StageView::Battle { started: true, .. }),
        "{:?}",
        run.stage
    );
    let resumed = snapshot(host.handle(Request::QuestFight));
    assert_eq!(resumed.view, game.view);
    assert_eq!(resumed.moves, game.moves);

    // Another game in between does not end the battle either.
    snapshot(host.handle(Request::NewGame {
        variant: "open".to_string(),
        mode: None,
        board: None,
        human: Color::White,
        bot: "random".to_string(),
        seed: 3,
        level: 4,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }));
    let back = snapshot(host.handle(Request::QuestFight));
    assert_eq!(back.view, game.view);
}

#[test]
fn a_battle_is_no_saved_game_and_takes_no_move_back_without_a_relic() {
    let dir = save_dir("relic");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    at_first_battle(&mut host, "guard", 4);
    let start = snapshot(host.handle(Request::QuestFight));
    let after = make_move(&mut host, &plain_move(&start));
    assert!(
        error_of(host.handle(Request::SaveGame {
            name: "trận".to_string()
        }))
        .contains("kept with the run")
    );
    assert!(error_of(host.handle(Request::Takeback)).contains("relic"));
    assert_eq!(takebacks_left(&mut host), 0);
    assert_eq!(snapshot(host.handle(Request::GetView)).view, after.view);
    drop(host);

    // With the hourglass one move of a battle is taken back, and no more.
    let path = dir.join("quest.json");
    let text = std::fs::read_to_string(&path).expect("the run is kept");
    let mut kept: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    kept["run"]["relics"]
        .as_array_mut()
        .expect("the relics")
        .push(serde_json::Value::from("hourglass"));
    std::fs::write(&path, kept.to_string()).expect("the file of the test");
    let mut host = Host::new(catalog()).with_saves(dir);
    let run = run_of(host.handle(Request::QuestState));
    assert!(run.relics.contains(&"hourglass".to_string()));
    let resumed = snapshot(host.handle(Request::QuestFight));
    assert_eq!(resumed.view, after.view);
    assert_eq!(takebacks_left(&mut host), 1);
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!(takebacks_left(&mut host), 0);
    assert_eq!(back.view.cells, start.view.cells);
    assert_eq!(back.view.ply, 0);
    let again = make_move(&mut host, &plain_move(&back));
    assert_eq!(again.view.ply, after.view.ply);
    assert!(error_of(host.handle(Request::Takeback)).contains("relic"));
}

#[test]
fn a_run_given_up_is_over_and_a_new_one_takes_its_place() {
    let dir = save_dir("abandon");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    at_first_battle(&mut host, "guard", 4);
    snapshot(host.handle(Request::QuestFight));
    let run = run_of(host.handle(Request::QuestAbandon));
    assert_eq!(
        run.stage,
        StageView::Over {
            won: false,
            continues: false
        }
    );
    // The battle went with it.
    assert!(matches!(host.handle(Request::GetView), Response::Error { .. }));
    assert!(matches!(host.handle(Request::QuestFight), Response::Error { .. }));
    assert!(matches!(
        host.handle(Request::QuestAct { action: Action::Next }),
        Response::Error { .. }
    ));
    let fresh = begin(&mut host, "riders", 12);
    assert_eq!(
        (fresh.stage.clone(), fresh.warband.as_str()),
        (StageView::Path, "riders")
    );
    drop(host);
    let mut host = Host::new(catalog()).with_saves(dir);
    assert_eq!(run_of(host.handle(Request::QuestState)), fresh);
}

#[test]
fn a_file_that_is_no_run_is_left_alone_and_wrong_requests_are_errors() {
    let dir = save_dir("damaged");
    std::fs::create_dir_all(&dir).expect("the folder of the test");
    std::fs::write(dir.join("quest.json"), "{\"format\":\"something else\"}").expect("the file of the test");
    let mut host = Host::new(catalog()).with_saves(dir);
    assert_eq!(quest_of(host.handle(Request::QuestState)), None);
    for request in [
        Request::QuestAct { action: Action::Next },
        Request::QuestAbandon,
        Request::QuestFight,
        Request::QuestBegin {
            mode: "nowhere".to_string(),
            warband: "guard".to_string(),
            seed: 1,
            endless: false,
            level: 0,
            perks: Vec::new(),
        },
        Request::QuestBegin {
            mode: "tower".to_string(),
            warband: "nobody".to_string(),
            seed: 1,
            endless: false,
            level: 0,
            perks: Vec::new(),
        },
    ] {
        assert!(
            matches!(host.handle(request.clone()), Response::Error { .. }),
            "{request:?}"
        );
    }
    // The requests of a run are written like every other.
    let lines = host.handle_line(r#"{"id":7,"req":{"type":"QuestBegin","mode":"tower","warband":"guard","seed":3}}"#);
    assert!(
        lines[0].contains(r#""type":"Quest""#) && lines[0].contains(r#""id":7"#),
        "{}",
        lines[0]
    );
    let lines = host.handle_line(r#"{"id":8,"req":{"type":"QuestAct","action":{"kind":"go","node":0}}}"#);
    assert!(lines[0].contains(r#""at":"battle""#), "{}", lines[0]);
}

#[test]
fn a_battle_is_fought_without_hints_or_analysis_until_it_is_over() {
    let mut host = Host::new(catalog());
    at_first_battle(&mut host, "conclave", 5);
    let game = snapshot(host.handle(Request::QuestFight));
    assert!(game.view.legal_moves.iter().any(Move::is_use));
    assert!(!game.analysis, "nothing analyses a battle that is being fought");
    assert!(error_of(host.handle(Request::Hint)).contains("without hints"));
    assert!(error_of(host.handle(Request::AnalysisStart { turn: 0 })).contains("once the game is over"));
    // Once it is over it is a game to look back at like any other.
    let over = snapshot(host.handle(Request::Resign));
    assert!(over.view.outcome.is_some());
    assert!(over.analysis);
}

/// The file of the run, as JSON.
fn kept(dir: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(dir.join("quest.json")).expect("the run is kept");
    serde_json::from_str(&text).expect("the file of a run is JSON")
}

#[test]
fn a_run_without_end_is_kept_as_one_and_an_older_file_has_its_last_act() {
    let dir = save_dir("endless");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let line = r#"{"id":1,"req":{"type":"QuestBegin","mode":"sprint","warband":"guard","seed":3,"endless":true}}"#;
    let reply = &host.handle_line(line)[0];
    assert!(
        reply.contains(r#""endless":true"#) && reply.contains(r#""acts":0"#),
        "{reply}"
    );
    let run = run_of(host.handle(Request::QuestState));
    assert_eq!((run.endless, run.act, run.acts), (true, 1, 0));
    drop(host);
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    assert_eq!(run_of(host.handle(Request::QuestState)), run);
    drop(host);

    // A file written before there was a choice says nothing of it.
    let mut file = kept(&dir);
    let fields = file["run"].as_object_mut().expect("the run");
    assert_eq!(fields.remove("endless"), Some(serde_json::Value::Bool(true)));
    std::fs::write(dir.join("quest.json"), file.to_string()).expect("the file of the test");
    let mut host = Host::new(catalog()).with_saves(dir);
    let run = run_of(host.handle(Request::QuestState));
    assert_eq!((run.endless, run.act, run.acts), (false, 1, 1));
}
