//! Roadmap 15 on the host: games of more than two players against bots and in online rooms, on
//! crosses and hexagons.

use std::path::{Path, PathBuf};

use chess_core::{Color, Move, Outcome, ViewCell, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{Event, Request, Response, SaveInfo, Snapshot, TimeControl};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn mode_game(mode: &str, board: &str, human: Color, clock: Option<TimeControl>) -> Request {
    Request::NewGame {
        variant: String::new(),
        mode: Some(mode.to_string()),
        board: Some(board.to_string()),
        human,
        bot: "greedy".to_string(),
        seed: 4,
        level: 1,
        clock,
        people: None,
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

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

#[test]
fn a_game_of_four_against_bots_waits_for_the_person() {
    let mut host = Host::new(catalog());
    let (info, game) = match host.handle(mode_game("classic", "cross-12", Color::Red, None)) {
        Response::Game { info, game } => (info, game),
        other => panic!("expected a game, got {other:?}"),
    };
    assert_eq!((info.players, info.frames.len()), (4, 4));
    // White and Black are bots and have moved; Red is the person.
    assert_eq!(
        (game.view.perspective, game.view.to_move, game.view.ply),
        (Color::Red, Color::Red, 2)
    );
    let colors: Vec<Color> = game.players.iter().map(|player| player.color).collect();
    assert_eq!(colors, [Color::White, Color::Black, Color::Red, Color::Blue]);
    for player in &game.players {
        assert_eq!(player.you, player.color == Color::Red);
        assert_eq!(player.bot.is_some(), player.color != Color::Red);
    }
    // Red's pawns go down the board; after Red, Blue's bot answers and White's comes round.
    let game = snapshot(host.handle(Request::MakeMove {
        mv: mv("e11e10"),
        hold_bots: false,
    }));
    assert_eq!((game.view.to_move, game.view.ply), (Color::Red, 6));
    assert_eq!(game.moves.len(), 6);
}

#[test]
fn a_colour_that_does_not_play_is_refused() {
    let mut host = Host::new(catalog());
    let error = error_of(host.handle(mode_game("classic", "square-8", Color::Red, None)));
    assert!(error.contains("does not play"), "{error}");
    let error = error_of(host.handle(mode_game("circe", "cross-12", Color::White, None)));
    assert!(error.contains("two players"), "{error}");
}

/// Roadmap 24: ambush with four. The bots play on what they see, and a game goes round.
#[test]
fn four_players_may_hide_their_pieces() {
    let mut host = Host::new(catalog());
    let game = snapshot(host.handle(mode_game("ambush", "cross-12", Color::White, None)));
    let hide = game
        .view
        .legal_moves
        .iter()
        .find(|mv| mv.action.as_deref() == Some("ambush"))
        .expect("a piece may hide")
        .clone();
    let game = snapshot(host.handle(Request::MakeMove {
        mv: hide.clone(),
        hold_bots: false,
    }));
    assert_eq!((game.view.to_move, game.view.ply), (Color::White, 4));
    assert_eq!(game.view.my_last_move, Some(hide));
}

#[test]
fn resigning_a_game_of_four_ends_it_on_material() {
    let mut host = Host::new(catalog());
    snapshot(host.handle(mode_game("classic", "cross-12", Color::White, None)));
    let game = snapshot(host.handle(Request::Resign));
    match game.view.outcome {
        Some(Outcome::Win { winner, reason }) => {
            assert_eq!(reason, WinReason::Adjudicated);
            assert_ne!(winner, Color::White);
        }
        other => panic!("expected a win on material, got {other:?}"),
    }
    assert_eq!(game.view.out, [Color::White]);
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("saves").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_saved_game_of_six_loads_where_it_was() {
    let dir = save_dir("players");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let start = snapshot(host.handle(mode_game("terrain", "hex-13-6", Color::Green, None)));
    assert_eq!(start.view.ply, 4);
    let mv = start.view.legal_moves.last().expect("a move").clone();
    let played = snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
    assert_eq!(played.view.outcome, None, "the game goes on");
    let save: SaveInfo = match host.handle(Request::SaveGame { name: String::new() }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    assert_eq!(save.human, Color::Green);
    let mut other = Host::new(catalog()).with_saves(dir);
    let loaded = snapshot(other.handle(Request::LoadGame {
        file: save.file.clone(),
    }));
    assert_eq!(loaded.view, played.view);
    assert_eq!(loaded.players.len(), 6);

    // A resigned game loads finished, with the same winner.
    let finished = snapshot(host.handle(Request::Resign));
    let save: SaveInfo = match host.handle(Request::SaveGame {
        name: "done".to_string(),
    }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    let loaded = snapshot(other.handle(Request::LoadGame { file: save.file }));
    assert_eq!(loaded.view.outcome, finished.view.outcome);
}

fn open_room(host: &mut Host, mode: &str, board: &str) {
    let opened = host.handle(Request::OpenRoom {
        variant: String::new(),
        mode: Some(mode.to_string()),
        board: Some(board.to_string()),
        color: Some(Color::White),
        clock: None,
        name: "Ann".to_string(),
        bot: Some("greedy".to_string()),
        level: None,
        guests: None,
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    });
    assert!(matches!(opened, Response::Room { .. }), "{opened:?}");
}

#[test]
fn a_room_of_four_seats_two_people_and_two_bots() {
    let mut host = Host::new(catalog());
    open_room(&mut host, "classic", "cross-12");
    let (joined, events) = host.handle_from(Client::Peer(1), Request::JoinRoom { name: "Bob".into() });
    let guest = snapshot(joined);
    assert_eq!(
        (guest.view.perspective, guest.view.to_move),
        (Color::Black, Color::White)
    );
    let bots: Vec<Color> = guest
        .players
        .iter()
        .filter(|player| player.bot.as_deref() == Some("greedy"))
        .map(|player| player.color)
        .collect();
    assert_eq!(bots, [Color::Red, Color::Blue]);
    assert!(
        events
            .iter()
            .any(|(client, event)| *client == Client::Local && matches!(event, Event::Game { .. }))
    );
    // Ann moves, Bob moves, the two bots answer, and it is Ann's turn again: both are told.
    snapshot(host.handle(Request::MakeMove {
        mv: mv("e2e3"),
        hold_bots: false,
    }));
    let (moved, events) = host.handle_from(
        Client::Peer(1),
        Request::MakeMove {
            mv: mv("b5c5"),
            hold_bots: false,
        },
    );
    let moved = snapshot(moved);
    assert_eq!((moved.view.to_move, moved.view.ply), (Color::White, 4));
    let told = events.iter().find_map(|(client, event)| match (client, event) {
        (Client::Local, Event::View { game }) => Some(game),
        _ => None,
    });
    assert_eq!(
        told.map(|game| (game.view.perspective, game.view.ply)),
        Some((Color::White, 4))
    );
    // The bots never take the unfair level, and a room never takes an unknown bot.
    for (bot, level) in [("alphabeta", Some(6)), ("nobody", None)] {
        let response = host.handle(Request::OpenRoom {
            variant: String::new(),
            mode: Some("classic".into()),
            board: Some("cross-12".into()),
            color: None,
            clock: None,
            name: "Ann".into(),
            bot: Some(bot.into()),
            level,
            guests: None,
            prepare: None,
            series: false,
            own_armies: false,
            ban_turns: None,
            odds: None,
        });
        assert!(matches!(response, Response::Error { .. }), "{bot}: {response:?}");
    }
}

#[test]
fn in_a_foggy_room_of_four_each_person_sees_only_their_own_side() {
    let mut host = Host::new(catalog());
    open_room(&mut host, "fog", "cross-14");
    let (joined, _) = host.handle_from(Client::Peer(1), Request::JoinRoom { name: "Bob".into() });
    let guest = snapshot(joined);
    let foreign = |game: &Snapshot| {
        game.view
            .cells
            .iter()
            .filter(|cell| matches!(cell, ViewCell::Piece { color, .. } if *color != game.view.perspective))
            .count()
    };
    assert_eq!(foreign(&guest), 0, "Bob sees nobody else's pieces at the start");
    let creator = snapshot(host.handle(Request::GetView));
    assert_eq!((creator.view.perspective, foreign(&creator)), (Color::White, 0));
    assert_eq!(creator.view.opponent_last_move, None);
}
