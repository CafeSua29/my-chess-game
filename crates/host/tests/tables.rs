//! Roadmap 46 on the host: banqi, where nobody knows whose a covered piece is, and bughouse, where two
//! teams of two play at two tables.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, FLIP_ACTION, Move, NOBODY, Outcome, Rng, ViewCell, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{BotSeat, MoveRecord, Request, Response, RoomView, Snapshot, TimeControl};
use chess_host::{Client, Host};

const EVERYBODY: [Color; 4] = [Color::White, Color::Black, Color::Red, Color::Blue];

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("tables").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn new_game(variant: &str, people: &[Color], bot: &str, seed: u32, clock: Option<TimeControl>) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
        human: people[0],
        bot: bot.to_string(),
        seed,
        level: 1,
        clock,
        people: Some(people.to_vec()),
        bots: None,
        prepare: None,
        series: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } | Response::Joined { game: Some(game), .. } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn room_of(response: Response) -> RoomView {
    match response {
        Response::Room { room } => room,
        other => panic!("expected the room, got {other:?}"),
    }
}

fn make_move(mv: &Move) -> Request {
    Request::MakeMove {
        mv: mv.clone(),
        hold_bots: false,
    }
}

fn play(host: &mut Host, client: Client, text: &str) -> Snapshot {
    snapshot(
        host.handle_from(client, make_move(&Move::parse(text).expect("a move")))
            .0,
    )
}

fn movetext(moves: &[MoveRecord]) -> String {
    let texts: Vec<String> = moves
        .iter()
        .map(|record| record.notation.clone().expect("every move is public"))
        .collect();
    texts.join(" ")
}

#[test]
fn nobody_is_told_whose_a_covered_piece_is() {
    let mut host = host();
    let Response::Preview { cells, facedown, .. } = host.handle(Request::PreviewVariant {
        variant: "banqi".into(),
    }) else {
        panic!("expected a preview")
    };
    assert_eq!((cells.len(), facedown.len()), (32, 32));
    let covered = |cell: &ViewCell| matches!(cell, ViewCell::Piece { color, kind, .. } if *color == NOBODY && kind == "banqi_covered");
    assert!(cells.iter().all(covered));

    let game = snapshot(host.handle(new_game("banqi", &[Color::White], "random", 5, None)));
    assert!(game.view.cells.iter().all(covered));
    assert!(!game.analysis, "the analysis would tell what lies there");
    assert!(error_of(host.handle(Request::GetFen { turn: None })).contains("once the game is over"));
    // The hint turns a piece up: there is nothing else to do.
    let Response::Hint { mv, .. } = host.handle(Request::Hint) else {
        panic!("expected a hint")
    };
    assert_eq!(mv.action.as_deref(), Some(FLIP_ACTION));
    // The first piece turned up is White's, whatever it was, and the list of moves names it.
    let game = play(&mut host, Client::Local, "c3c3*flip");
    let first = game.moves[0].notation.as_deref().expect("everybody saw it");
    assert!(
        first.starts_with("c3(") && first[3..4].chars().all(char::is_uppercase),
        "{first}"
    );
    assert!(matches!(
        &game.view.cells[18],
        ViewCell::Piece {
            color: Color::White,
            ..
        }
    ));
}

#[test]
fn two_people_share_the_screen_of_banqi() {
    let folder = save_dir("banqi");
    let mut host = host().with_saves(folder.clone());
    for seed in 0..3 {
        let mut game = snapshot(host.handle(new_game("banqi", &[Color::White, Color::Black], "random", seed, None)));
        let mut rng = Rng::new(u64::from(seed));
        while game.view.outcome.is_none() && game.view.ply < 90 {
            // Both know the same: whoever is to move sits down by themselves.
            assert_eq!(game.view.perspective, game.view.to_move);
            let mv = game.view.legal_moves[rng.index(game.view.legal_moves.len())].clone();
            game = snapshot(host.handle(make_move(&mv)));
        }
        let text = movetext(&game.moves);
        assert!(text.contains("(h)") || text.contains("(s)"), "{text}");
        // Its save goes back to the same pieces, and so does its record with the seed.
        let Response::Saved { save } = host.handle(Request::SaveGame { name: "b".into() }) else {
            panic!("the game is saved")
        };
        let loaded = snapshot(host.handle(Request::LoadGame { file: save.file }));
        assert_eq!(
            (&loaded.view.cells, &loaded.view.facedown),
            (&game.view.cells, &game.view.facedown)
        );
        let import = |text: String| Request::ImportGame {
            text,
            human: None,
            bot: "random".into(),
            seed: 77,
            level: 1,
        };
        let pgn = format!("[Variant \"banqi\"]\n[Seed \"{seed}\"]\n[FogChess \"44\"]\n\n{text} *");
        let imported = snapshot(host.handle(import(pgn)));
        assert_eq!(
            movetext(&imported.moves)[..text.len().min(300)],
            text[..text.len().min(300)]
        );
        let error = error_of(host.handle(import(format!("[Variant \"banqi\"]\n\n{text} *"))));
        assert!(error.contains("Seed header"), "{error}");
    }
    // A move that turned a piece up cannot be unseen.
    host.handle(new_game("banqi", &[Color::White, Color::Black], "random", 1, None));
    play(&mut host, Client::Local, "a1a1*flip");
    assert!(error_of(host.handle(Request::Takeback)).contains("hides something"));
}

/// White takes the pawn of Blue, who sits across the first table: Red gets it, at the second.
const TAKES: [&str; 5] = ["e2e4", "k7k6", "k2k3", "d7d5", "e4d5"];

#[test]
fn what_one_takes_the_partner_holds() {
    let mut host = host();
    let mut game = snapshot(host.handle(new_game("bughouse", &EVERYBODY, "random", 1, None)));
    assert_eq!(game.view.hands.len(), 4);
    for (index, text) in TAKES.into_iter().enumerate() {
        assert_eq!(game.view.to_move, EVERYBODY[index % 4], "{text}");
        assert_eq!(
            game.view.perspective, game.view.to_move,
            "nothing is hidden: the next sits down"
        );
        game = play(&mut host, Client::Local, text);
    }
    let held = |game: &Snapshot, color: Color| {
        let hand = game
            .view
            .hands
            .iter()
            .find(|held| held.color == color)
            .expect("a player");
        hand.pieces
            .iter()
            .map(|piece| (piece.kind.clone(), piece.count))
            .collect::<Vec<_>>()
    };
    assert_eq!(held(&game, Color::Red), [("pawn".to_string(), 1)]);
    assert!(held(&game, Color::White).is_empty());
    play(&mut host, Client::Local, "l7l6");
    let game = play(&mut host, Client::Local, "l4l4=pawn*drop");
    assert!(held(&game, Color::Red).is_empty());
    assert_eq!(
        game.moves.last().and_then(|record| record.notation.as_deref()),
        Some("P@l4")
    );
    // The analysis is open as in any game that hides nothing, and judges each turn by the table it was played at.
    assert!(game.analysis);
    let Response::Analysis { turns, .. } = host.handle(Request::AnalyzeGame { from: 5, count: 2 }) else {
        panic!("expected an analysis")
    };
    assert_eq!(turns.len(), 2);
    assert!(turns.iter().all(|turn| turn.before.abs() < 2_000), "{turns:?}");
}

#[test]
fn a_team_loses_with_whoever_resigns_or_runs_out_of_time() {
    let time = Arc::new(AtomicU64::new(1_000));
    let clock = Arc::clone(&time);
    let mut host = host().with_time(move || clock.load(Ordering::SeqCst));
    let minute = Some(TimeControl::plain(60_000, 0));
    snapshot(host.handle(new_game("bughouse", &EVERYBODY, "random", 1, minute)));
    play(&mut host, Client::Local, "e2e4");
    // Black sits at the other table, across from Red.
    time.fetch_add(61_000, Ordering::SeqCst);
    let game = snapshot(host.handle(Request::GetView));
    let won = |winner, reason| Some(Outcome::Win { winner, reason });
    assert_eq!(game.view.outcome, won(Color::Red, WinReason::Timeout));

    snapshot(host.handle(new_game("bughouse", &EVERYBODY, "random", 1, None)));
    let game = snapshot(host.handle(Request::Resign));
    assert_eq!(game.view.outcome, won(Color::Blue, WinReason::Resignation));
}

#[test]
fn bots_take_the_seats_that_are_left() {
    let mut host = host();
    let mut request = new_game("bughouse", &[Color::White], "alphabeta", 3, None);
    if let Request::NewGame { bots, .. } = &mut request {
        *bots = Some(vec![BotSeat {
            color: Color::Red,
            bot: "greedy".into(),
            level: 1,
        }]);
    }
    let mut game = snapshot(host.handle(request));
    let mut rng = Rng::new(3);
    for _ in 0..12 {
        if game.view.outcome.is_some() {
            break;
        }
        assert_eq!(game.view.to_move, Color::White);
        let mv = game.view.legal_moves[rng.index(game.view.legal_moves.len())].clone();
        game = snapshot(host.handle(make_move(&mv)));
    }
    assert!(game.view.ply > 8 || game.view.outcome.is_some());
}

fn open(guests: u32) -> Request {
    Request::OpenRoom {
        variant: "bughouse".into(),
        mode: None,
        board: None,
        color: Some(Color::White),
        clock: None,
        name: "Ann".into(),
        bot: Some("random".into()),
        level: None,
        guests: Some(guests),
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    }
}

#[test]
fn in_a_room_the_first_guest_is_the_partner() {
    for (guests, colors) in [
        (1, vec![Color::White, Color::Red]),
        (2, vec![Color::White, Color::Red, Color::Blue]),
        (3, vec![Color::White, Color::Red, Color::Blue, Color::Black]),
    ] {
        let mut host = host();
        room_of(host.handle(open(guests)));
        for guest in 1..=guests {
            let name = format!("Guest {guest}");
            let (joined, _) = host.handle_from(Client::Peer(guest), Request::JoinRoom { name });
            assert!(matches!(joined, Response::Joined { .. }), "{joined:?}");
        }
        let seated = |host: &mut Host| -> Vec<Color> {
            let mut colors = vec![snapshot(host.handle(Request::GetView)).view.perspective];
            for guest in 1..=guests {
                let view = host.handle_from(Client::Peer(guest), Request::GetView).0;
                colors.push(snapshot(view).view.perspective);
            }
            colors
        };
        assert_eq!(seated(&mut host), colors);
        // One of a team gives up: the game is over for all four.
        let (over, _) = host.handle_from(Client::Peer(1), Request::Resign);
        assert_eq!(
            snapshot(over).view.outcome,
            Some(Outcome::Win {
                winner: Color::Black,
                reason: WinReason::Resignation
            })
        );
        // In the next game the teams change sides and stay together.
        host.handle(Request::Rematch);
        for guest in 1..=guests {
            host.handle_from(Client::Peer(guest), Request::Rematch);
        }
        let next: Vec<Color> = [Color::Black, Color::Blue, Color::Red, Color::White]
            .into_iter()
            .take(colors.len())
            .collect();
        assert_eq!(seated(&mut host), next);
    }
}

fn call(wants: &[&str], keep: &[&str]) -> Request {
    let ids = |kinds: &[&str]| kinds.iter().map(ToString::to_string).collect();
    Request::CallPartner {
        wants: ids(wants),
        keep: ids(keep),
    }
}

/// What a player and its partner ask for, as they are told.
fn calls(game: &Snapshot) -> [(Vec<&str>, Vec<&str>); 2] {
    let calls = game.calls.as_ref().expect("a player of a team");
    [&calls.own, &calls.partner].map(|call| {
        (
            call.wants.iter().map(String::as_str).collect(),
            call.keep.iter().map(String::as_str).collect(),
        )
    })
}

/// Roadmap 48: a call is for the partner alone. The others are not even told that something was said.
#[test]
fn only_the_partner_hears_a_call() {
    let mut host = host();
    room_of(host.handle(open(3)));
    // White; then Red, its partner, Blue and Black.
    for guest in 1..=3 {
        let name = format!("Guest {guest}");
        host.handle_from(Client::Peer(guest), Request::JoinRoom { name });
    }
    let watcher = Client::Peer(9);
    host.handle_from(watcher, Request::WatchRoom { name: "Eve".into() });
    let nothing: [(Vec<&str>, Vec<&str>); 2] = Default::default();
    let seen = |host: &mut Host, client: Client| snapshot(host.handle_from(client, Request::GetView).0);
    assert_eq!(calls(&seen(&mut host, Client::Local)), nothing);

    let before: Vec<Snapshot> = [2, 3, 9].map(|peer| seen(&mut host, Client::Peer(peer))).into();
    let (answer, events) = host.handle_from(Client::Peer(1), call(&["pawn", "knight", "pawn"], &["queen"]));
    assert_eq!(
        calls(&snapshot(answer)),
        [(vec!["pawn", "knight"], vec!["queen"]), (vec![], vec![])]
    );
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].0, Client::Local);
    assert_eq!(
        calls(&seen(&mut host, Client::Local)),
        [(vec![], vec![]), (vec!["pawn", "knight"], vec!["queen"])]
    );
    let after: Vec<Snapshot> = [2, 3, 9].map(|peer| seen(&mut host, Client::Peer(peer))).into();
    assert_eq!(after, before);
    assert_eq!(calls(&after[0]), nothing);
    assert!(after[2].calls.is_none(), "somebody who watches hears nobody");
    assert!(error_of(host.handle_from(watcher, call(&["pawn"], &[])).0).contains("watch"));

    // White takes a pawn: Red has what it asked for, but for the knight.
    let seats = [Client::Local, Client::Peer(3), Client::Peer(1), Client::Peer(2)];
    for (index, text) in TAKES.into_iter().enumerate() {
        play(&mut host, seats[index % 4], text);
    }
    assert_eq!(
        calls(&seen(&mut host, Client::Peer(1))),
        [(vec!["knight"], vec!["queen"]), (vec![], vec![])]
    );
    // Two empty lists take the rest back, and nobody asks for anything once the game is over.
    host.handle_from(Client::Peer(1), call(&[], &[]));
    assert_eq!(calls(&seen(&mut host, Client::Local)), nothing);
    host.handle_from(Client::Peer(1), call(&["rook"], &[]));
    host.handle_from(Client::Peer(3), Request::Resign);
    assert!(seen(&mut host, Client::Local).calls.is_none());
    assert!(error_of(host.handle(call(&["rook"], &[]))).contains("over"));
}

#[test]
fn a_call_names_pieces_that_change_hands() {
    let mut host = host();
    assert!(error_of(host.handle(call(&["knight"], &[]))).contains("no game"));
    host.handle(new_game("standard", &[Color::White], "random", 1, None));
    assert!(error_of(host.handle(call(&["knight"], &[]))).contains("nobody plays with you"));
    let game = snapshot(host.handle(new_game("bughouse", &[Color::White], "random", 1, None)));
    assert_eq!(calls(&game), <[(Vec<&str>, Vec<&str>); 2]>::default());
    assert!(error_of(host.handle(call(&["king"], &[]))).contains("never changes hands"));
    assert!(error_of(host.handle(call(&[], &["dragon"]))).contains("no piece 'dragon'"));
    // A call outlasts a move taken back.
    snapshot(host.handle(call(&["knight"], &[])));
    play(&mut host, Client::Local, "e2e4");
    let game = snapshot(host.handle(Request::Takeback));
    assert_eq!(calls(&game)[0].0, ["knight"]);
}

fn import(text: &str, human: Color) -> Request {
    Request::ImportGame {
        text: text.to_string(),
        human: Some(human),
        bot: "alphabeta".into(),
        seed: 5,
        level: 1,
    }
}

/// White takes the knight and Red mates with it at the other table: Red needs one, and the bot that has
/// White says so.
const NEEDS_A_KNIGHT: &str = "4k3/8/8/n7/8/8/8/R3K3[]|5brk/6pp/6pp/8/8/8/8/7K[] w Q|- -|- 0 1";

#[test]
fn a_bot_tells_its_partner_what_it_needs() {
    let mut host = host();
    let pgn = |fen: &str| format!("[Variant \"bughouse\"]\n[SetUp \"1\"]\n[FEN \"{fen}\"]\n\n*");
    let game = snapshot(host.handle(import(&pgn(NEEDS_A_KNIGHT), Color::White)));
    assert_eq!(game.view.to_move, Color::White);
    let Response::Fen { fen } = host.handle(Request::GetFen { turn: None }) else {
        panic!("nothing is hidden: the position is told")
    };
    assert_eq!(fen, NEEDS_A_KNIGHT);
    let [own, partner] = calls(&game);
    assert_eq!(own, (vec![], vec![]));
    assert_eq!(partner.0, ["knight"]);
    // What wins for Red is what White takes: the other bots have a move each, and Red mates.
    let game = play(&mut host, Client::Local, "a1a5");
    let mate = game.moves[2].notation.as_deref().expect("nothing is hidden");
    assert_eq!(mate, "N@p7");
    let king = play(&mut host, Client::Local, "e1e2");
    assert_eq!(
        king.view.outcome,
        Some(Outcome::Win {
            winner: Color::Red,
            reason: WinReason::RoyalCaptured
        })
    );
}

#[test]
fn a_position_of_banqi_with_every_piece_turned_up_can_be_set_up() {
    let mut host = host();
    let fen = "8/1g6/1S6/7H w - - 3 40";
    let game = snapshot(host.handle(import(
        &format!("[Variant \"banqi\"]\n[FEN \"{fen}\"]\n\n*"),
        Color::White,
    )));
    assert!(
        game.view.legal_moves.iter().any(|mv| mv.to_string() == "b2b3"),
        "{:?}",
        game.view.legal_moves
    );
    let covered = "8/1x6/1S6/7H w - - 3 40";
    let error = error_of(host.handle(import(
        &format!("[Variant \"banqi\"]\n[FEN \"{covered}\"]\n\n*"),
        Color::White,
    )));
    assert!(error.contains("covered piece"), "{error}");
}
