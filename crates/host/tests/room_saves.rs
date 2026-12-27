//! Roadmap 35 on the host: a game of an online room is saved by its creator and played on in a new
//! room, and the clock of a guest waits while their connection is down.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, Move, Outcome, ViewCell};
use chess_data::Catalog;
use chess_host::protocol::{Event, Request, Response, RoomView, SaveInfo, Snapshot, TimeControl};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// A new, empty save folder inside the target directory.
fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("room-saves")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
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

fn open(host: &mut Host, variant: &str, board: Option<&str>, guests: u32, clock: Option<TimeControl>) -> RoomView {
    room_of(host.handle(Request::OpenRoom {
        variant: variant.to_string(),
        mode: board.map(|_| "fog".to_string()),
        board: board.map(str::to_string),
        color: Some(Color::White),
        clock,
        name: "Ann".to_string(),
        bot: Some("random".to_string()),
        level: None,
        guests: Some(guests),
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    }))
}

/// `name` joins on the connection `peer`: the room, and the game when it started.
fn join(host: &mut Host, peer: u32, name: &str) -> (String, RoomView, Option<Snapshot>) {
    match host
        .handle_from(Client::Peer(peer), Request::JoinRoom { name: name.into() })
        .0
    {
        Response::Joined { token, room, game, .. } => (token, *room, game),
        other => panic!("expected to be seated, got {other:?}"),
    }
}

fn play(host: &mut Host, client: Client, text: &str) -> Snapshot {
    let mv = Move::parse(text).unwrap();
    match host.handle_from(client, Request::MakeMove { mv, hold_bots: false }).0 {
        Response::View { game } => game,
        other => panic!("{text} should be played, got {other:?}"),
    }
}

fn view(host: &mut Host, client: Client) -> Snapshot {
    match host.handle_from(client, Request::GetView).0 {
        Response::View { game } => game,
        other => panic!("expected the game, got {other:?}"),
    }
}

fn save(host: &mut Host) -> SaveInfo {
    match host.handle(Request::SaveGame { name: String::new() }) {
        Response::Saved { save } => save,
        other => panic!("the game should be saved, got {other:?}"),
    }
}

fn resume(host: &mut Host, file: &str) -> Response {
    host.handle(Request::ResumeRoom {
        file: file.to_string(),
        name: "Ann".to_string(),
    })
}

fn ticking(name: &str) -> (Host, Arc<AtomicU64>, PathBuf) {
    let time = Arc::new(AtomicU64::new(1_000));
    let clock = Arc::clone(&time);
    let dir = save_dir(name);
    let host = Host::new(catalog())
        .with_saves(dir.clone())
        .with_time(move || clock.load(Ordering::SeqCst));
    (host, time, dir)
}

const FIVE: TimeControl = TimeControl::plain(300_000, 0);

#[test]
fn a_game_of_a_room_is_saved_and_goes_on_in_a_new_one() {
    let (mut host, time, dir) = ticking("two");
    open(&mut host, "fog", None, 1, Some(FIVE));
    assert!(error_of(host.handle(Request::SaveGame { name: "x".into() })).contains("not started"));
    join(&mut host, 1, "Bob");
    play(&mut host, Client::Local, "e2e4");
    time.fetch_add(20_000, Ordering::SeqCst);
    let before = play(&mut host, Client::Peer(1), "e7e5");
    let info = save(&mut host);
    assert_eq!((info.guests.as_slice(), info.ply), (&["Bob".to_string()][..], 2));
    assert_eq!(
        (info.human, info.people.as_slice()),
        (Color::White, &[Color::White, Color::Black][..])
    );

    // Not on this computer: the screen would show Bob's side of the fog.
    let refused = error_of(host.handle(Request::LoadGame {
        file: info.file.clone(),
    }));
    assert!(refused.contains("ResumeRoom"), "{refused}");

    // The next day, in another run of the host.
    let mut host = Host::new(catalog()).with_saves(dir).with_time(|| 5_000);
    let room = room_of(resume(&mut host, &info.file));
    assert_eq!((room.free, room.playing), (1, false));
    assert_eq!(room.awaits, ["Bob"]);
    assert_eq!((room.color, room.clock), (Color::White, Some(FIVE)));
    let (_, room, game) = join(&mut host, 7, "bob ");
    let game = game.expect("everybody is here: the game goes on");
    assert!(room.awaits.is_empty() && room.playing);
    assert_eq!(game.view, before.view);
    assert_eq!(game.moves, before.moves);
    let clock = game.clock.as_ref().unwrap();
    assert_eq!(
        (clock.left_ms.as_slice(), clock.running),
        (&[300_000, 280_000][..], Some(Color::White))
    );
    // Bob still sees nothing of White's pieces but what stands in his sight.
    assert!(game.view.cells.contains(&ViewCell::Fog));
    play(&mut host, Client::Local, "g1f3");
    assert_eq!(play(&mut host, Client::Peer(7), "b8c6").view.ply, 4);
    // Taking a move back sets the saved game up again too.
    host.handle(Request::Takeback);
    let taken = host.handle_from(Client::Peer(7), Request::Takeback).0;
    assert!(matches!(taken, Response::View { game } if game.view.ply == 2));
}

#[test]
fn a_finished_game_of_a_room_is_looked_at_here() {
    let (mut host, _, _) = ticking("over");
    open(&mut host, "fog", None, 1, None);
    join(&mut host, 1, "Bob");
    play(&mut host, Client::Local, "e2e4");
    host.handle_from(Client::Peer(1), Request::Resign);
    let info = save(&mut host);
    assert!(info.finished);
    assert!(error_of(resume(&mut host, &info.file)).contains("is over"));
    let Response::Game { game, .. } = host.handle(Request::LoadGame { file: info.file }) else {
        panic!("a finished game loads");
    };
    assert!(matches!(
        game.view.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
    assert!(game.analysis);
}

#[test]
fn a_game_of_this_computer_does_not_become_a_room() {
    let (mut host, _, _) = ticking("solo");
    host.handle(Request::NewGame {
        variant: "open".into(),
        mode: None,
        board: None,
        human: Color::White,
        bot: "random".into(),
        seed: 1,
        level: 1,
        clock: None,
        people: None,
        bots: None,
        series: false,
        prepare: None,
    });
    let info = save(&mut host);
    assert!(info.guests.is_empty());
    assert!(error_of(resume(&mut host, &info.file)).contains("LoadGame"));
    let as_guest = Request::ResumeRoom {
        file: info.file,
        name: "x".into(),
    };
    assert!(error_of(host.handle_from(Client::Peer(1), as_guest).0).contains("not allowed"));
}

/// Four players: the creator, two guests and a bot. Everybody gets their own colour back, whatever
/// the order they come in, and a bot sits in for whoever does not come.
#[test]
fn everybody_gets_their_own_seat_back() {
    let (mut host, _, _) = ticking("four");
    open(&mut host, "", Some("cross-12"), 2, None);
    let (_, room, _) = join(&mut host, 1, "Bob");
    assert_eq!(room.awaits, [""; 0]);
    let (_, _, game) = join(&mut host, 2, "Cid");
    let game = game.expect("the room is full");
    let bobs = view(&mut host, Client::Peer(1));
    let first = view(&mut host, Client::Local).view.legal_moves[0].to_string();
    play(&mut host, Client::Local, &first);
    let (bob, cid) = (bobs.view.perspective, game.view.perspective);
    assert_ne!(bob, cid);
    let info = save(&mut host);
    assert_eq!(info.guests, ["Bob", "Cid"]);
    let of_bob = view(&mut host, Client::Peer(1)).view;
    let of_cid = view(&mut host, Client::Peer(2)).view;
    assert_ne!(of_bob.cells, of_cid.cells);

    let room = room_of(resume(&mut host, &info.file));
    assert_eq!((room.free, room.awaits.len()), (2, 2));
    // A guest who comes first does not take the seat of somebody else, nor sees their game.
    let (_, room, game) = join(&mut host, 5, "Cid");
    assert!(game.is_none());
    assert_eq!((room.color, room.awaits.as_slice()), (cid, &["Bob".to_string()][..]));
    let (_, room, game) = join(&mut host, 6, "Bob");
    assert_eq!(room.color, bob);
    assert_eq!(game.expect("everybody is here").view, of_bob);
    assert_eq!(view(&mut host, Client::Peer(5)).view, of_cid);

    // The same save again, but Bob stays away.
    resume(&mut host, &info.file);
    join(&mut host, 8, "Cid");
    let Response::Game { game, .. } = host.handle(Request::StartRoom) else {
        panic!("the creator starts without Bob");
    };
    assert!(game.player(bob).unwrap().bot.is_some());
    assert!(game.player(cid).unwrap().bot.is_none());
    assert_eq!(view(&mut host, Client::Peer(8)).view.perspective, cid);
}

#[test]
fn the_clock_of_a_guest_waits_for_the_connection() {
    let (mut host, time, _) = ticking("away");
    open(&mut host, "open", None, 1, Some(FIVE));
    let (token, ..) = join(&mut host, 1, "Bob");
    play(&mut host, Client::Local, "e2e4");
    time.fetch_add(10_000, Ordering::SeqCst);
    let (_, events) = host.handle_from(Client::Local, Request::PeerLeft { peer: 1 });
    let told = events.iter().find_map(|(to, event)| match event {
        Event::View { game } if *to == Client::Local => game.clock.clone(),
        _ => None,
    });
    let told = told.expect("the creator is told that the clock waits");
    assert_eq!((told.left_ms[1], told.waits_ms), (290_000, Some(120_000)));
    time.fetch_add(60_000, Ordering::SeqCst);
    let (response, events) = host.handle_from(Client::Peer(2), Request::Reconnect { token });
    let Response::Joined { game: Some(game), .. } = response else {
        panic!("Bob is back: {response:?}");
    };
    let clock = game.clock.unwrap();
    assert_eq!((clock.left_ms[1], clock.waits_ms), (290_000, None));
    assert!(events.iter().any(|(to, event)| *to == Client::Local
        && matches!(event, Event::View { game } if game.clock.as_ref().is_some_and(|clock| clock.waits_ms.is_none()))));
    // Away for good: a minute is left of the patience, then the clock runs out.
    host.handle_from(Client::Local, Request::PeerLeft { peer: 2 });
    time.fetch_add(60_000 + 289_999, Ordering::SeqCst);
    assert!(view(&mut host, Client::Local).view.outcome.is_none());
    time.fetch_add(1, Ordering::SeqCst);
    assert!(matches!(
        view(&mut host, Client::Local).view.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
}
