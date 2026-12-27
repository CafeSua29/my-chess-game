//! Roadmap 46 on the host: pieces and time one of the two people of a room gives the other. What is
//! given stays with the person while the colours change hands.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, Move, Square, ViewCell};
use chess_data::Catalog;
use chess_host::protocol::{
    Event, Preparation, Request, Response, RoomOdds, RoomView, Snapshot, TimeControl, TimeOdds,
};
use chess_host::{Client, Host};

const GUEST: Client = Client::Peer(1);
const FIVE: TimeControl = TimeControl::plain(300_000, 0);

fn ticking() -> (Host, Arc<AtomicU64>) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    let time = Arc::new(AtomicU64::new(1_000));
    let clock = Arc::clone(&time);
    let host = Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
        .with_time(move || clock.load(Ordering::SeqCst));
    (host, time)
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("room-odds").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn squares(names: &[&str]) -> Vec<Square> {
    names.iter().map(|name| name.parse().expect("a square")).collect()
}

/// The creator, or the guest, gives a queen, the other rook, and starts with one minute.
fn odds(creator: bool) -> RoomOdds {
    RoomOdds {
        creator,
        white: squares(&["d1", "a1"]),
        black: squares(&["d8", "a8"]),
        initial_ms: Some(60_000),
    }
}

fn open(variant: &str, clock: Option<TimeControl>, odds: Option<RoomOdds>) -> Request {
    Request::OpenRoom {
        variant: variant.to_string(),
        mode: None,
        board: None,
        color: Some(Color::White),
        clock,
        name: "Ann".to_string(),
        bot: None,
        level: None,
        guests: Some(1),
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds,
    }
}

fn room(response: Response) -> RoomView {
    match response {
        Response::Room { room } => room,
        other => panic!("expected the room, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn view(host: &mut Host, client: Client) -> Snapshot {
    match host.handle_from(client, Request::GetView).0 {
        Response::View { game } => game,
        other => panic!("expected the game, got {other:?}"),
    }
}

fn play(host: &mut Host, client: Client, text: &str) {
    let mv = Move::parse(text).expect("a move");
    let (response, _) = host.handle_from(client, Request::MakeMove { mv, hold_bots: false });
    assert!(matches!(response, Response::View { .. }), "{text}: {response:?}");
}

/// The empty squares of the two back ranks.
fn left_out(game: &Snapshot) -> Vec<String> {
    let width = usize::from(game.view.width);
    game.view
        .cells
        .iter()
        .enumerate()
        .filter(|(index, _)| [0, 7].contains(&(index / width)))
        .filter(|(_, cell)| matches!(cell, ViewCell::Empty))
        .map(|(index, _)| {
            let square = Square::new((index % width) as u8, (index / width) as u8);
            square.to_string()
        })
        .collect()
}

#[test]
fn what_is_given_follows_the_person() {
    for creator in [true, false] {
        let (mut host, _) = ticking();
        let opened = room(host.handle(open("standard", Some(FIVE), Some(odds(creator)))));
        assert_eq!(opened.odds, Some(odds(creator)), "everybody is told before the game");
        let (joined, _) = host.handle_from(GUEST, Request::JoinRoom { name: "Bob".into() });
        let Response::Joined { room, .. } = joined else {
            panic!("expected to be seated, got {joined:?}")
        };
        assert_eq!(room.odds, Some(odds(creator)));
        // The creator has White, then Black, then White.
        for round in 0..3 {
            let game = view(&mut host, Client::Local);
            let white_gives = creator == (round % 2 == 0);
            let expected = if white_gives { ["a1", "d1"] } else { ["a8", "d8"] };
            assert_eq!(left_out(&game), expected, "creator {creator}, round {round}");
            assert_eq!(game.view.cells, view(&mut host, GUEST).view.cells);
            let clock = game.clock.expect("a game with a clock");
            let times = if white_gives {
                [60_000, 300_000]
            } else {
                [300_000, 60_000]
            };
            assert_eq!(clock.left_ms, times);
            assert!(matches!(host.handle(Request::Resign), Response::View { .. }));
            host.handle(Request::Rematch);
            host.handle_from(GUEST, Request::Rematch);
        }
    }
}

#[test]
fn a_saved_game_goes_on_with_its_odds() {
    let (host, _) = ticking();
    let mut host = host.with_saves(save_dir("resume"));
    room(host.handle(open("standard", Some(FIVE), Some(odds(true)))));
    host.handle_from(GUEST, Request::JoinRoom { name: "Bob".into() });
    play(&mut host, Client::Local, "e2e4");
    play(&mut host, GUEST, "e7e5");
    let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
        panic!("the game is saved")
    };
    let resumed = room(host.handle(Request::ResumeRoom {
        file: save.file,
        name: "Ann".to_string(),
    }));
    assert_eq!(resumed.odds, Some(odds(true)));
    host.handle_from(GUEST, Request::JoinRoom { name: "Bob".into() });
    let game = view(&mut host, Client::Local);
    assert_eq!(
        (game.view.ply, left_out(&game)),
        (2, vec!["a1".to_string(), "d1".to_string()])
    );
    // The next game of the room gives away the pieces of the other colour.
    host.handle(Request::Resign);
    host.handle(Request::Rematch);
    host.handle_from(GUEST, Request::Rematch);
    let game = view(&mut host, Client::Local);
    assert_eq!(
        (game.view.ply, left_out(&game)),
        (0, vec!["a8".to_string(), "d8".to_string()])
    );
    assert_eq!(game.clock.expect("a clock").left_ms, [300_000, 60_000]);
}

#[test]
fn a_move_taken_back_leaves_the_odds() {
    let (mut host, _) = ticking();
    room(host.handle(open(
        "standard",
        None,
        Some(RoomOdds {
            initial_ms: None,
            ..odds(false)
        }),
    )));
    host.handle_from(GUEST, Request::JoinRoom { name: "Bob".into() });
    play(&mut host, Client::Local, "e2e4");
    host.handle(Request::Takeback);
    host.handle_from(GUEST, Request::Takeback);
    let game = view(&mut host, Client::Local);
    assert_eq!(
        (game.view.ply, left_out(&game)),
        (0, vec!["a8".to_string(), "d8".to_string()])
    );
}

#[test]
fn odds_that_make_no_game_are_refused() {
    let (mut host, _) = ticking();
    let mut refused = |variant: &str, clock: Option<TimeControl>, odds: RoomOdds, why: &str| {
        let error = error_of(host.handle(open(variant, clock, Some(odds))));
        assert!(error.contains(why), "{why}: {error}");
    };
    let plain = |white: &[&str], black: &[&str], initial_ms| RoomOdds {
        creator: true,
        white: squares(white),
        black: squares(black),
        initial_ms,
    };
    refused(
        "standard",
        Some(FIVE),
        plain(&["d1"], &[], None),
        "for White and for Black",
    );
    refused("standard", Some(FIVE), plain(&[], &[], None), "pieces, time or both");
    refused("standard", None, plain(&[], &[], Some(60_000)), "with a clock");
    refused("standard", Some(FIVE), plain(&[], &[], Some(1)), "time");
    refused(
        "standard",
        None,
        plain(&["d8"], &["d1"], None),
        "White has no piece on d8",
    );
    refused(
        "standard",
        None,
        plain(&["d4"], &["d8"], None),
        "White has no piece on d4",
    );
    refused("standard", None, plain(&["e1"], &["e8"], None), "royal");
    refused("three-kingdoms", None, plain(&["d1"], &["d8"], None), "only two people");
    refused("banqi", None, plain(&["d1"], &["d4"], None), "dealt first");
    refused("bughouse", None, plain(&["d1"], &["d8"], None), "only two people");
    // The clock of the room, and what is prepared for a game on one computer, name a colour.
    let clock = TimeControl {
        odds: Some(TimeOdds {
            color: Color::White,
            initial_ms: 60_000,
        }),
        ..FIVE
    };
    assert!(error_of(host.handle(open("standard", Some(clock), None))).contains("'odds'"));
    let Request::OpenRoom { variant, name, .. } = open("standard", None, None) else {
        unreachable!("it was just made")
    };
    let error = error_of(host.handle(Request::OpenRoom {
        variant,
        mode: None,
        board: None,
        color: None,
        clock: None,
        name,
        bot: None,
        level: None,
        guests: None,
        prepare: Some(Preparation {
            handicap: squares(&["d1"]),
            ..Preparation::default()
        }),
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    }));
    assert!(error.contains("'odds'"), "{error}");
}

/// The guest of a game that was already played is told of the odds with the room, not of a colour's.
#[test]
fn the_room_says_who_gives_what() {
    let (mut host, _) = ticking();
    room(host.handle(open("fog", Some(FIVE), Some(odds(false)))));
    let (_, events) = host.handle_from(GUEST, Request::JoinRoom { name: "Bob".into() });
    let told = events.iter().any(|(_, event)| match event {
        Event::Room { room } => room.odds == Some(odds(false)),
        _ => false,
    });
    let started = events.iter().any(|(_, event)| matches!(event, Event::Game { .. }));
    assert!(told || started, "{events:?}");
    // Under fog the creator does not see which pieces are missing over there; the room said so.
    let game = view(&mut host, Client::Local);
    assert!(!left_out(&game).iter().any(|square| square.ends_with('8')));
}
