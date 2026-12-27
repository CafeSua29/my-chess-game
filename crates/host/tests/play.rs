//! Roadmap 06 on the host: the move list, clocks, difficulty levels, saved games.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, Move, Outcome, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{MoveRecord, Request, Response, SaveInfo, Snapshot, TimeControl};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn host() -> Host {
    Host::new(catalog())
}

fn new_game(variant: &str, human: Color, bot: &str, seed: u32) -> Request {
    new_game_with(variant, human, bot, seed, chess_brain::DEFAULT_LEVEL, None)
}

fn new_game_with(variant: &str, human: Color, bot: &str, seed: u32, level: u32, clock: Option<TimeControl>) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
        human,
        bot: bot.to_string(),
        seed,
        level,
        clock,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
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

/// A host with a room on `variant`: the local player has White, guest 1 has Black.
fn room(variant: &str) -> Host {
    let mut host = host();
    let opened = host.handle(Request::OpenRoom {
        variant: variant.to_string(),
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
    host
}

/// Plays `moves` alternately for White (local) and Black (guest 1).
fn play(host: &mut Host, moves: &[&str]) {
    for (index, text) in moves.iter().enumerate() {
        let client = if index % 2 == 0 { Client::Local } else { Client::Peer(1) };
        let (response, _) = host.handle_from(
            client,
            Request::MakeMove {
                mv: mv(text),
                hold_bots: false,
            },
        );
        assert!(matches!(response, Response::View { .. }), "{text}: {response:?}");
    }
}

fn notations(records: &[MoveRecord]) -> Vec<String> {
    records
        .iter()
        .map(|record| record.notation.clone().unwrap_or_else(|| "?".to_string()))
        .collect()
}

fn list_of(host: &mut Host, client: Client) -> Vec<String> {
    let (response, _) = host.handle_from(client, Request::GetView);
    notations(&snapshot(response).moves)
}

#[test]
fn the_move_list_uses_algebraic_notation() {
    let mut host = room("standard");
    play(&mut host, &["e2e4", "e7e5", "f1c4", "b8c6", "d1h5", "g8f6", "h5f7"]);
    let expected = ["e4", "e5", "Bc4", "Nc6", "Qh5", "Nf6", "Qxf7#"];
    assert_eq!(list_of(&mut host, Client::Local), expected);
    assert_eq!(
        list_of(&mut host, Client::Peer(1)),
        expected,
        "no fog: both players see every move"
    );

    let mut host = room("standard");
    play(
        &mut host,
        &[
            "e2e4", "d7d5", "e4d5", "g8f6", "g1f3", "f6d5", "f1b5", "c7c6", "e1g1", "e7e5", "d2d4", "e5e4", "b1d2",
        ],
    );
    let list = list_of(&mut host, Client::Local);
    assert_eq!(
        list,
        [
            "e4", "d5", "exd5", "Nf6", "Nf3", "Nxd5", "Bb5+", "c6", "O-O", "e5", "d4", "e4", "Nbd2"
        ]
    );

    // En passant and promotion.
    let mut host = room("standard");
    play(
        &mut host,
        &[
            "e2e4",
            "a7a6",
            "e4e5",
            "d7d5",
            "e5d6",
            "a6a5",
            "d6c7",
            "a5a4",
            "c7b8=queen",
        ],
    );
    let list = list_of(&mut host, Client::Peer(1));
    assert_eq!(&list[4..], ["exd6", "a5", "dxc7", "a4", "cxb8=Q"]);
}

#[test]
fn a_turn_of_several_moves_is_one_entry_and_waits_for_its_end() {
    let mut host = room("chaos-10");
    let (response, _) = host.handle_from(
        Client::Local,
        Request::MakeMove {
            mv: mv("f2f3"),
            hold_bots: false,
        },
    );
    let mine = snapshot(response);
    assert!(mine.view.continuation.is_some(), "the marauder may go on");
    assert_eq!(notations(&mine.moves), ["Zf3"]);
    // The guest is not told that White has moved a piece yet.
    assert!(list_of(&mut host, Client::Peer(1)).is_empty());
    let (_, events) = host.handle_from(
        Client::Local,
        Request::MakeMove {
            mv: mv("f3f4"),
            hold_bots: false,
        },
    );
    assert!(events.is_empty(), "nothing is pushed in the middle of a turn");
    let (_, events) = host.handle_from(
        Client::Local,
        Request::MakeMove {
            mv: mv("f4f4*stop"),
            hold_bots: false,
        },
    );
    assert_eq!(events.len(), 1, "the end of the turn is pushed to the guest");
    assert_eq!(list_of(&mut host, Client::Peer(1)), ["Zf3 → Zf4"]);
    assert_eq!(list_of(&mut host, Client::Local), ["Zf3 → Zf4"]);
}

#[test]
fn the_fog_hides_the_opponents_moves_from_the_list() {
    // White plays e4; whatever Black answers out of White's sight, White's snapshot is the same.
    let answer = |reply: &str| {
        let mut host = room("fog");
        play(&mut host, &["e2e4", reply]);
        snapshot(host.handle(Request::GetView))
    };
    let knight = answer("b8c6");
    assert_eq!(knight, answer("g8f6"));
    assert_eq!(knight, answer("h7h6"));
    assert_eq!(notations(&knight.moves), ["e4", "?"]);
    assert_eq!(knight.moves[1].piece, None);

    // Black sees its own move, not White's.
    let mut host = room("fog");
    play(&mut host, &["e2e4", "b8c6"]);
    assert_eq!(list_of(&mut host, Client::Peer(1)), ["?", "Nc6"]);

    // Once the game is over every move is revealed.
    host.handle(Request::Resign);
    assert_eq!(list_of(&mut host, Client::Peer(1)), ["e4", "Nc6"]);
    assert_eq!(list_of(&mut host, Client::Local), ["e4", "Nc6"]);
}

/// Roadmap 22: a drop is written with the letter of the piece and `@`.
#[test]
fn a_drop_is_written_with_the_piece_and_its_square() {
    let mut host = room("crazyhouse");
    play(&mut host, &["e2e4", "d7d5", "e4d5", "d8d5", "a2a4", "a7a5"]);
    let after = snapshot(host.handle(Request::MakeMove {
        mv: mv("e6e6=pawn*drop"),
        hold_bots: false,
    }));
    assert_eq!(notations(&after.moves).last().map(String::as_str), Some("P@e6"));
    assert_eq!(
        list_of(&mut host, Client::Peer(1)).last().map(String::as_str),
        Some("P@e6")
    );
    assert!(after.view.hand.is_empty(), "the pawn left the hand");
    assert_eq!(after.view.opponent_hand.map(|hand| hand.len()), Some(1));
}

/// In the fog a drop out of sight is a move nobody told the opponent about, whatever the hand it
/// came from.
#[test]
fn a_drop_in_the_fog_stays_hidden_from_the_list_and_the_hand() {
    // White holds a pawn either way. Dropping it on a3 or bringing the knight there looks the
    // same to Black, who sees neither.
    let after = |reply: &str| {
        let mut host = room("crazyhouse-fog");
        play(&mut host, &["e2e4", "d7d5", "e4d5", "d8d5"]);
        play(&mut host, &[reply]);
        host
    };
    let mut dropped = after("a3a3=pawn*drop");
    assert_eq!(
        list_of(&mut dropped, Client::Local).last().map(String::as_str),
        Some("P@a3")
    );
    assert_eq!(
        list_of(&mut dropped, Client::Peer(1)).last().map(String::as_str),
        Some("?")
    );
    let mut moved = after("b1a3");
    let black = |host: &mut Host| snapshot(host.handle_from(Client::Peer(1), Request::GetView).0);
    let seen = black(&mut dropped);
    assert_eq!(seen, black(&mut moved));
    assert!(seen.view.opponent_hand.is_none(), "the hand of the opponent is hidden");
    // The end of the game shows everything.
    dropped.handle(Request::Resign);
    let seen = black(&mut dropped);
    assert_eq!(notations(&seen.moves).last().map(String::as_str), Some("P@a3"));
    assert_eq!(seen.view.opponent_hand.map(|hand| hand.len()), Some(0));
}

#[test]
fn an_ambush_is_written_down_for_its_owner_only() {
    let mut host = room("ambush-fog");
    play(&mut host, &["b1b1*ambush", "g8g8*ambush"]);
    assert_eq!(list_of(&mut host, Client::Local), ["(Nb1)", "?"]);
    assert_eq!(
        list_of(&mut host, Client::Peer(1)),
        ["?", "(Sg8)"],
        "a scout stands on g8"
    );
}

#[test]
fn random_fog_games_never_show_an_unseen_move() {
    // Both players pick moves from their own lists; until the end no list shows the other's moves.
    for (variant, seed) in [
        ("fog", 1u64),
        ("fantasy-fog", 2),
        ("ambush-fog", 3),
        ("chaos-fog", 4),
        ("commander-fog", 5),
    ] {
        let mut host = room(variant);
        let mut rng = chess_core::Rng::new(seed);
        for _ in 0..400 {
            let white = snapshot(host.handle_from(Client::Local, Request::GetView).0);
            if white.view.outcome.is_some() {
                break;
            }
            let black = snapshot(host.handle_from(Client::Peer(1), Request::GetView).0);
            for (mine, color) in [(&white, Color::White), (&black, Color::Black)] {
                for record in &mine.moves {
                    assert_eq!(
                        record.notation.is_some(),
                        record.color == color,
                        "{variant}: {color:?} sees {record:?}"
                    );
                }
            }
            let (client, view) = if white.view.to_move == Color::White {
                (Client::Local, &white.view)
            } else {
                (Client::Peer(1), &black.view)
            };
            let choice = view.legal_moves[rng.index(view.legal_moves.len())].clone();
            let (response, _) = host.handle_from(
                client,
                Request::MakeMove {
                    mv: choice,
                    hold_bots: false,
                },
            );
            assert!(matches!(response, Response::View { .. }), "{variant}: {response:?}");
        }
    }
}

/// A host whose clock is `time`, in milliseconds.
fn timed_host(time: &Arc<AtomicU64>) -> Host {
    let time = Arc::clone(time);
    host().with_time(move || time.load(Ordering::SeqCst))
}

const TEN_SECONDS: TimeControl = TimeControl::plain(10_000, 1_000);

#[test]
fn the_host_keeps_the_clock_and_a_flag_ends_the_game() {
    let time = Arc::new(AtomicU64::new(0));
    let mut host = timed_host(&time);
    let started = snapshot(host.handle(new_game_with("fog", Color::White, "random", 1, 4, Some(TEN_SECONDS))));
    let clock = started.clock.expect("a clock");
    assert_eq!((clock.left_ms, clock.running), (vec![10_000, 10_000], None));

    // The first move is free; then the bot answers at once and White's clock runs.
    time.store(4_000, Ordering::SeqCst);
    let after = snapshot(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    }));
    let clock = after.clock.unwrap();
    assert_eq!(
        (clock.left_ms, clock.running),
        (vec![10_000, 11_000], Some(Color::White))
    );

    time.store(7_000, Ordering::SeqCst);
    assert_eq!(snapshot(host.handle(Request::GetView)).clock.unwrap().left_ms[0], 7_000);
    time.store(10_000, Ordering::SeqCst);
    let after = snapshot(host.handle(Request::MakeMove {
        mv: mv("d2d4"),
        hold_bots: false,
    }));
    assert_eq!(after.clock.unwrap().left_ms[0], 5_000, "6 s used, 1 s added");

    // White runs out: the next request ends the game, and a late move is not played.
    time.store(10_000 + 5_001, Ordering::SeqCst);
    let late = snapshot(host.handle(Request::MakeMove {
        mv: mv("g1f3"),
        hold_bots: false,
    }));
    assert_eq!(
        late.view.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Timeout
        })
    );
    assert_eq!(late.view.ply, 4, "the late move was not played");
    let clock = late.clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.running), (0, None));
    assert!(
        error_of(host.handle(Request::MakeMove {
            mv: mv("g1f3"),
            hold_bots: false
        }))
        .contains("over")
    );

    // Bad time controls are refused.
    let short = TimeControl::plain(1_000, 0);
    assert!(
        error_of(host.handle(new_game_with("fog", Color::White, "random", 1, 4, Some(short))))
            .contains("starting time")
    );
}

#[test]
fn levels_are_checked_and_listed() {
    let mut host = host();
    for level in [0, chess_brain::UNFAIR_LEVEL + 1] {
        let message = error_of(host.handle(new_game_with("fog", Color::White, "alphabeta", 1, level, None)));
        assert!(message.contains("level"), "{message}");
    }
    let game = snapshot(host.handle(new_game_with("open", Color::Black, "alphabeta", 1, 1, None)));
    assert_eq!(game.player(Color::White).unwrap().bot.as_deref(), Some("alphabeta"));
    assert_eq!(game.player(Color::White).unwrap().level, Some(1));
    assert!(game.player(Color::Black).unwrap().you && !game.player(Color::White).unwrap().you);
    // Bots without levels do not show one.
    let game = snapshot(host.handle(new_game("open", Color::White, "greedy", 1)));
    assert_eq!(
        (
            game.player(Color::Black).unwrap().bot.as_deref(),
            game.player(Color::Black).unwrap().level
        ),
        (Some("greedy"), None)
    );
    match host.handle(Request::ListBrains) {
        Response::Brains { brains } => {
            for brain in &brains {
                assert_eq!(
                    brain.levels,
                    brain.id == "alphabeta" || brain.id == "fsf",
                    "{}",
                    brain.id
                );
                assert!(
                    !brain.description_en.is_empty(),
                    "{} has no English description",
                    brain.id
                );
            }
        }
        other => panic!("{other:?}"),
    }
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("saves").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn saved(response: Response) -> SaveInfo {
    match response {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    }
}

/// A game of a mode has no variant of its own in the catalog: the list names it by its mode and
/// its board, as when it was played, not by the id it was composed under.
#[test]
fn a_saved_game_of_a_mode_is_listed_by_name() {
    let dir = save_dir("mode-name");
    let mut host = host().with_saves(dir);
    // A board of chess, and two that have a game of their own.
    for (mode, board, name, name_en) in [
        ("classic", "square-8", "Cờ vua cổ điển · 8×8", "Classic chess · 8×8"),
        (
            "classic+atomic",
            "kingdoms",
            "Cờ Tam Quốc · Nguyên tử",
            "Three Kingdoms · Atomic",
        ),
        (
            "classic+fog",
            "commander",
            "Cờ Tư Lệnh · Sương mù",
            "Commander Chess · Fog of war",
        ),
    ] {
        let request = Request::NewGame {
            variant: String::new(),
            mode: Some(mode.to_string()),
            board: Some(board.to_string()),
            human: Color::White,
            bot: "random".to_string(),
            seed: 3,
            level: 1,
            clock: None,
            people: None,
            bots: None,
            prepare: None,
            series: false,
        };
        let info = match host.handle(request) {
            Response::Game { info, .. } => info,
            response => panic!("{response:?}"),
        };
        assert_eq!((info.name.as_str(), info.name_en.as_str()), (name, name_en));
        let save = saved(host.handle(Request::SaveGame { name: String::new() }));
        assert_eq!(save.variant, info.id);
        assert_eq!(
            (save.variant_name.as_str(), save.variant_name_en.as_str()),
            (name, name_en)
        );
        match host.handle(Request::ListSaves) {
            Response::Saves { saves, .. } => assert!(saves.contains(&save), "{saves:?}"),
            response => panic!("{response:?}"),
        }
    }
}

#[test]
fn a_saved_game_loads_into_the_same_position() {
    let dir = save_dir("roundtrip");
    let mut host = host().with_saves(dir.clone());
    let mut view = snapshot(host.handle(new_game_with(
        "fantasy-fog",
        Color::Black,
        "greedy",
        7,
        4,
        Some(TimeControl::plain(600_000, 0)),
    )))
    .view;
    // Quiet moves behind the pawns keep the game going.
    for text in ["b7b6", "g7g6", "c8b7", "f8g7", "b7c8", "g7f8"] {
        assert!(view.outcome.is_none(), "the game ended early");
        view = snapshot(host.handle(Request::MakeMove {
            mv: mv(text),
            hold_bots: false,
        }))
        .view;
    }
    let before = snapshot(host.handle(Request::GetView));
    let save = saved(host.handle(Request::SaveGame {
        name: "  Ván thử\n".to_string(),
    }));
    assert_eq!(save.name, "Ván thử");
    assert_eq!(
        (save.variant.as_str(), save.human, save.bot.as_str()),
        ("fantasy-fog", Color::Black, "greedy")
    );
    assert_eq!((save.ply, save.finished), (13, false));
    let text = std::fs::read_to_string(dir.join(&save.file)).unwrap();
    assert!(text.contains(r#""format": "fog-chess-save""#) && text.contains(r#""version": 14"#));

    // Another host (a new start of the app) lists and loads it.
    let mut other = Host::new(catalog()).with_saves(dir.clone());
    match other.handle(Request::ListSaves) {
        Response::Saves { saves, .. } => assert_eq!(saves, std::slice::from_ref(&save)),
        response => panic!("{response:?}"),
    }
    let loaded = snapshot(other.handle(Request::LoadGame {
        file: save.file.clone(),
    }));
    assert_eq!(loaded.view, before.view);
    assert_eq!(loaded.moves, before.moves);
    assert_eq!(loaded.clock.map(|clock| clock.running), Some(Some(Color::Black)));
    // The game goes on.
    let choice = loaded.view.legal_moves[0].clone();
    assert_eq!(
        snapshot(other.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false
        }))
        .view
        .ply,
        15
    );

    // A resigned game stays resigned.
    host.handle(Request::Resign);
    let resigned = saved(host.handle(Request::SaveGame { name: String::new() }));
    assert!(resigned.finished);
    assert_eq!(resigned.name, "Fantasy Fog", "an empty name becomes the variant's");
    let loaded = snapshot(other.handle(Request::LoadGame { file: resigned.file }));
    assert_eq!(
        loaded.view.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Resignation
        })
    );

    // Deleting removes it from the list.
    match other.handle(Request::DeleteSave { file: save.file }) {
        Response::Saves { saves, .. } => assert_eq!(saves.len(), 1),
        response => panic!("{response:?}"),
    }
}

/// Saves written before roadmap 24 (version 1: two players, one bot, the clock as two fields).
#[test]
fn a_save_of_the_first_version_still_loads() {
    let dir = save_dir("version-1");
    std::fs::create_dir_all(&dir).unwrap();
    let old = r#"{"format":"fog-chess-save","version":1,"name":"x","saved_at":1,"variant":"fog","human":"White","bot":"random","level":4,"seed":1,"clock":{"control":{"initial_ms":60000,"increment_ms":0},"white_ms":41000,"black_ms":52000},"moves":["e2e4","e7e5"]}"#;
    std::fs::write(dir.join("old.json"), old).unwrap();
    let mut host = host().with_saves(dir);
    let game = snapshot(host.handle(Request::LoadGame {
        file: "old.json".into(),
    }));
    assert_eq!((game.view.ply, game.view.to_move), (2, Color::White));
    // White is to move, so White's clock already runs in real time; Black's stands still.
    let left = game.clock.expect("a clock").left_ms;
    assert!((31_000..=41_000).contains(&left[0]), "{left:?}");
    assert_eq!(left[1..], [52_000]);
    let people = game.players.iter().filter(|player| player.bot.is_none()).count();
    assert_eq!(people, 1);
}

#[test]
fn saving_is_refused_where_it_makes_no_sense() {
    assert!(error_of(host().handle(Request::ListSaves)).contains("save folder"));
    let dir = save_dir("refused");
    let mut host = host().with_saves(dir.clone());
    assert!(error_of(host.handle(Request::SaveGame { name: "x".into() })).contains("NewGame"));
    for file in ["../secret.json", "a/b.json", "notes.txt"] {
        let message = error_of(host.handle(Request::LoadGame { file: file.to_string() }));
        assert!(message.contains("not the name of a saved game"), "{message}");
    }
    assert!(
        error_of(host.handle(Request::LoadGame {
            file: "missing.json".into()
        }))
        .contains("cannot read")
    );
    // A damaged save says so, and a bad move inside it names the move.
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bad.json"), "{ not json").unwrap();
    assert!(
        error_of(host.handle(Request::LoadGame {
            file: "bad.json".into()
        }))
        .contains("damaged")
    );
    let illegal = r#"{"format":"fog-chess-save","version":1,"name":"x","saved_at":1,"variant":"fog","human":"White","bot":"random","level":4,"seed":1,"moves":["e2e4","e2e4"]}"#;
    std::fs::write(dir.join("illegal.json"), illegal).unwrap();
    let message = error_of(host.handle(Request::LoadGame {
        file: "illegal.json".into(),
    }));
    assert!(message.contains("move 2 (e2e4)"), "{message}");
    // Listing skips what it cannot read.
    match host.handle(Request::ListSaves) {
        Response::Saves { saves, .. } => assert_eq!(saves.len(), 1, "only illegal.json is a save"),
        response => panic!("{response:?}"),
    }
    // The game of a room is saved (roadmap 35), but it opens as a room only: loaded here, it would show
    // its creator the pieces of both sides. A guest never saves it.
    let mut room = room("fog").with_saves(dir);
    let (asked, _) = room.handle_from(Client::Peer(1), Request::SaveGame { name: "x".into() });
    error_of(asked);
    let file = match room.handle(Request::SaveGame { name: "x".into() }) {
        Response::Saved { save } => save.file,
        response => panic!("{response:?}"),
    };
    let message = error_of(room.handle(Request::LoadGame { file }));
    assert!(message.contains("room"), "{message}");
}
