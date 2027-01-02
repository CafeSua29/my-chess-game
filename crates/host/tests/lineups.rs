//! Roadmap 26 on the host: before a game of janggi each side sets its horses and elephants out. That
//! is in the saved game and in a PGN game, but it is no turn of the game: not in the move list, not
//! on the clock, and never taken back.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{ARRANGE_ACTION, Color, Move, Outcome, PlayerView, ViewCell, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{Request, Response, Snapshot, TimeControl};
use chess_host::{Client, Host};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn new_game(human: Color, people: Option<Vec<Color>>, clock: Option<TimeControl>) -> Request {
    Request::NewGame {
        variant: "janggi".to_string(),
        mode: None,
        board: None,
        human,
        bot: "greedy".to_string(),
        seed: 5,
        level: chess_brain::DEFAULT_LEVEL,
        clock,
        people,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn play(text: &str) -> Request {
    Request::MakeMove {
        mv: Move::parse(text).unwrap(),
        hold_bots: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

/// The pieces of a rank from the a-file on, by the first letter of their ids.
fn rank(view: &PlayerView, rank: usize) -> String {
    view.cells[(rank - 1) * 9..rank * 9]
        .iter()
        .map(|cell| match cell {
            ViewCell::Piece { kind, .. } => match kind.as_str() {
                "horse" => 'h',
                "janggi_elephant" => 'e',
                _ => 'x',
            },
            _ => '.',
        })
        .collect()
}

fn saves(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("lineups").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn black_sets_its_pieces_out_first_and_white_answers() {
    let mut host = host();
    // The bot has Black: it has chosen when the game opens.
    let game = snapshot(host.handle(new_game(Color::White, None, None)));
    assert!(game.view.arranging && game.moves.is_empty() && !game.analysis);
    assert_eq!(
        (game.view.to_move, game.view.ply, game.lineups.len()),
        (Color::White, 0, 1)
    );
    assert!(
        game.view
            .legal_moves
            .iter()
            .all(|mv| mv.action.as_deref() == Some(ARRANGE_ACTION))
    );
    assert!(error_of(host.handle(play("a4a5"))).contains("first chooses"));
    let game = snapshot(host.handle(play("e2e2=right*arrange")));
    assert!(!game.view.arranging && game.moves.is_empty() && game.analysis);
    assert_eq!((game.view.to_move, game.view.ply), (Color::White, 0));
    assert_eq!(game.lineups[1], "right");
    assert_eq!(rank(&game.view, 1), "xhex.xhex");
    let game = snapshot(host.handle(play("a4a5")));
    assert_eq!((game.view.ply, game.moves.len()), (2, 2));

    // The person has Black: White's bot chooses and moves after that.
    let mut host = self::host();
    let game = snapshot(host.handle(new_game(Color::Black, None, None)));
    assert_eq!((game.view.to_move, game.lineups.len()), (Color::Black, 0));
    let game = snapshot(host.handle(play("e9e9=left*arrange")));
    assert_eq!(
        (game.view.to_move, game.view.ply, game.moves.len()),
        (Color::Black, 1, 1)
    );
    assert_eq!((game.lineups[0].as_str(), game.lineups.len()), ("left", 2));
    // Left as Black sees it: h10 and c10 hold the elephants.
    assert_eq!(rank(&game.view, 10), "xhex.xhex");
}

#[test]
fn taking_back_the_first_move_keeps_how_the_pieces_stand() {
    let mut host = host();
    snapshot(host.handle(new_game(Color::White, None, None)));
    assert!(error_of(host.handle(Request::Takeback)).contains("no move of yours"));
    let set_out = snapshot(host.handle(play("e2e2=outer*arrange")));
    snapshot(host.handle(play("a4a5")));
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!(back.view, set_out.view);
    assert_eq!(back.lineups, set_out.lineups);
    // Going over the game starts from there too.
    snapshot(host.handle(play("a4a5")));
    match host.handle(Request::GetPosition { turn: 0, eyes: None }) {
        Response::Position { view, .. } => assert_eq!(view.cells, set_out.view.cells),
        other => panic!("expected a position, got {other:?}"),
    }
    match host.handle(Request::AnalysisStart { turn: 0 }) {
        Response::Sandbox { sandbox } => assert_eq!(sandbox.view.cells, set_out.view.cells),
        other => panic!("expected the analysis board, got {other:?}"),
    }
}

#[test]
fn setting_the_pieces_out_takes_no_time() {
    let time = Arc::new(AtomicU64::new(1_000));
    let clock = {
        let time = Arc::clone(&time);
        move || time.load(Ordering::Relaxed)
    };
    let mut host = host().with_time(clock);
    let control = TimeControl::plain(60_000, 1_000);
    let both = Some(vec![Color::White, Color::Black]);
    let game = snapshot(host.handle(new_game(Color::White, both, Some(control))));
    assert_eq!(game.view.perspective, Color::Black, "Black is asked first");
    for text in ["e9e9=inner*arrange", "e2e2=inner*arrange"] {
        time.fetch_add(100_000, Ordering::Relaxed);
        let game = snapshot(host.handle(play(text)));
        assert_eq!(game.view.outcome, None);
        let clock = game.clock.expect("a clock");
        assert_eq!((clock.left_ms, clock.running), (vec![60_000, 60_000], None));
    }
    // White's first move starts the clocks, as in every game.
    let clock = snapshot(host.handle(play("a4a5"))).clock.expect("a clock");
    assert_eq!(clock.running, Some(Color::Black));
}

#[test]
fn a_saved_game_keeps_how_the_pieces_were_set_out() {
    let dir = saves("round_trip");
    let mut host = host().with_saves(dir.clone());
    snapshot(host.handle(new_game(Color::White, None, None)));
    snapshot(host.handle(play("e2e2=left*arrange")));
    let played = snapshot(host.handle(play("a4a5")));
    let save = match host.handle(Request::SaveGame { name: "J".to_string() }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    assert_eq!(save.ply, 2, "setting the pieces out is no move");
    let loaded = snapshot(host.handle(Request::LoadGame {
        file: save.file.clone(),
    }));
    assert_eq!((&loaded.view, &loaded.lineups), (&played.view, &played.lineups));

    // A save from before roadmap 26 has no such entries: its game started from the setup.
    let path = dir.join(&save.file);
    let mut file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    file["moves"] = serde_json::json!(["a4a5", "a7a6"]);
    std::fs::write(&path, file.to_string()).unwrap();
    let old = snapshot(host.handle(Request::LoadGame { file: save.file }));
    assert!(!old.view.arranging && old.lineups.is_empty());
    assert_eq!(rank(&old.view, 1), "xhex.xehx");
    assert_eq!(old.moves.len(), 2);
    // Taking its first move back does not ask how the pieces stand either.
    let back = snapshot(host.handle(Request::Takeback));
    assert!(!back.view.arranging);
    assert_eq!((back.view.ply, back.moves.len()), (0, 0));
}

#[test]
fn a_pgn_game_says_how_the_pieces_were_set_out() {
    let mut host = host();
    let mut import = |headers: &str| {
        host.handle(Request::ImportGame {
            text: format!("[VariantId \"janggi\"]\n{headers}\n1. Sa5 Sa6 2. -- *"),
            human: Some(Color::Black),
            bot: "random".to_string(),
            seed: 1,
            level: chess_brain::DEFAULT_LEVEL,
        })
    };
    let game = snapshot(import("[Lineups \"outer left\"]\n"));
    assert_eq!(game.lineups, ["outer", "left"]);
    assert_eq!((game.moves.len(), game.view.to_move), (3, Color::Black));
    assert_eq!(rank(&game.view, 10), "xehx.xhex");
    assert_eq!(rank(&game.view, 1), "xehx.xehx");
    let plain = snapshot(import(""));
    assert!(plain.lineups.is_empty());
    assert_eq!(rank(&plain.view, 1), "xhex.xehx");
    assert!(error_of(import("[Lineups \"outer middle\"]\n")).contains("'middle'"));
    assert!(error_of(import("[Lineups \"outer\"]\n")).contains("one side only"));
    assert!(error_of(import("[Lineups \"outer left left\"]\n")).contains("'left'"));
}

/// Two passes in a row end the game, and the points decide it.
#[test]
fn the_points_decide_and_the_players_see_them() {
    let mut host = host();
    let both = Some(vec![Color::White, Color::Black]);
    snapshot(host.handle(new_game(Color::White, both, None)));
    snapshot(host.handle(play("e9e9=inner*arrange")));
    let game = snapshot(host.handle(play("e2e2=inner*arrange")));
    assert_eq!(game.view.points, [72, 72]);
    snapshot(host.handle(play("e2e2*pass")));
    let end = snapshot(host.handle(play("e9e9*pass")));
    assert_eq!(
        end.view.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Points
        })
    );
}

/// In a room the guest is asked first when it has Black, and nobody can choose for the other.
#[test]
fn in_a_room_each_player_sets_out_its_own_pieces() {
    let mut host = host();
    let opened = host.handle(Request::OpenRoom {
        variant: "janggi".to_string(),
        mode: None,
        board: None,
        color: Some(Color::White),
        clock: None,
        name: "Ann".to_string(),
        bot: None,
        level: None,
        guests: None,
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    });
    assert!(matches!(opened, Response::Room { .. }), "{opened:?}");
    let (joined, _) = host.handle_from(
        Client::Peer(1),
        Request::JoinRoom {
            name: "Bob".to_string(),
        },
    );
    assert!(matches!(joined, Response::Joined { .. }), "{joined:?}");
    assert!(error_of(host.handle(play("e2e2=left*arrange"))).contains("not your turn"));
    let (guest, events) = host.handle_from(Client::Peer(1), play("e9e9=left*arrange"));
    assert_eq!(snapshot(guest).lineups, ["left"]);
    assert_eq!(events.len(), 1, "the other player is told");
    let game = snapshot(host.handle(play("e2e2=right*arrange")));
    assert_eq!(game.lineups, ["left", "right"]);
    assert_eq!(game.view.to_move, Color::White);
}
