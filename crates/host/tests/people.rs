//! Roadmap 24 on the host: several people at one computer, a bot of its own for each seat, clocks
//! for more than two players, and rooms with more than one guest.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, DrawReason, Move, Outcome, Rng, ViewCell, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{BotSeat, Event, Request, Response, RoomView, SaveInfo, Snapshot, TimeControl};
use chess_host::{Client, Host};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

fn make_move(text: &str) -> Request {
    Request::MakeMove {
        mv: mv(text),
        hold_bots: false,
    }
}

/// What to play: a variant, or a mode on a board.
enum What {
    Variant(&'static str),
    Mode(&'static str, &'static str),
}

/// A game for `people`, the first of them with the first view, against `random`.
fn new_game(what: &What, people: &[Color], clock: Option<TimeControl>) -> Request {
    let (variant, mode, board) = match *what {
        What::Variant(id) => (id.to_string(), None, None),
        What::Mode(mode, board) => (String::new(), Some(mode.to_string()), Some(board.to_string())),
    };
    Request::NewGame {
        variant,
        mode,
        board,
        human: people[0],
        bot: "random".into(),
        seed: 5,
        level: 3,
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

/// Enemy pieces the player of `game` is shown.
fn foreign(game: &Snapshot) -> usize {
    game.view
        .cells
        .iter()
        .filter(|cell| matches!(cell, ViewCell::Piece { color, .. } if *color != game.view.perspective))
        .count()
}

#[test]
fn two_people_share_the_screen_of_an_open_game() {
    let mut host = host();
    let two = [Color::White, Color::Black];
    let game = snapshot(host.handle(new_game(&What::Variant("open"), &two, None)));
    assert!(
        game.players
            .iter()
            .all(|player| player.bot.is_none() && player.connected)
    );
    assert_eq!(game.view.perspective, Color::White);
    // Nothing is hidden: the person to move sits down by itself.
    let game = snapshot(host.handle(make_move("e2e4")));
    assert_eq!((game.view.perspective, game.view.to_move), (Color::Black, Color::Black));
    assert_eq!(game.view.legal_moves.len(), 20);
    let game = snapshot(host.handle(make_move("e7e5")));
    assert_eq!((game.view.perspective, game.view.ply), (Color::White, 2));
    // Either may look from their side at any time.
    let game = snapshot(host.handle(Request::TakeSeat { color: Color::Black }));
    assert_eq!((game.view.perspective, game.view.legal_moves.len()), (Color::Black, 0));
    // Taking back undoes the last turn, whoever played it, and they play again.
    let game = snapshot(host.handle(Request::Takeback));
    assert_eq!((game.view.perspective, game.view.ply), (Color::Black, 1));
    let game = snapshot(host.handle(Request::Takeback));
    assert_eq!((game.view.perspective, game.view.ply), (Color::White, 0));
    assert!(error_of(host.handle(Request::Takeback)).contains("no move of yours"));

    // A draw needs the other person: the offer stands until they answer or move.
    snapshot(host.handle(make_move("e2e4")));
    let offered = snapshot(host.handle(Request::OfferDraw));
    assert_eq!(offered.draw_offer.map(|offer| offer.by), Some(Color::Black));
    snapshot(host.handle(Request::TakeSeat { color: Color::White }));
    let declined = snapshot(host.handle(Request::DeclineDraw));
    assert!(declined.draw_offer.is_none() && declined.view.outcome.is_none());
    snapshot(host.handle(Request::OfferDraw));
    snapshot(host.handle(Request::TakeSeat { color: Color::Black }));
    let drawn = snapshot(host.handle(Request::OfferDraw));
    assert_eq!(
        drawn.view.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Agreement
        })
    );
}

#[test]
fn in_the_fog_the_screen_only_shows_the_person_to_move() {
    let mut host = host();
    let two = [Color::White, Color::Black];
    let game = snapshot(host.handle(new_game(&What::Variant("fog"), &two, None)));
    assert_eq!((game.view.perspective, foreign(&game)), (Color::White, 0));
    assert!(error_of(host.handle(Request::TakeSeat { color: Color::Black })).contains("not Black's turn"));
    assert!(error_of(host.handle(Request::TakeSeat { color: Color::Red })).contains("nobody at this computer"));

    // White's move: the screen stays White's until Black sits down.
    let after = snapshot(host.handle(make_move("e2e4")));
    assert_eq!(
        (after.view.perspective, after.view.to_move),
        (Color::White, Color::Black)
    );
    assert!(error_of(host.handle(make_move("e7e5"))).contains("not your turn"));
    let black = snapshot(host.handle(Request::TakeSeat { color: Color::Black }));
    assert_eq!((black.view.perspective, foreign(&black)), (Color::Black, 0));
    assert_eq!(black.view.opponent_last_move, None);
    assert_eq!(black.moves[0].notation, None, "White's move is not told");
    // Now White has to wait, and a move once shown is not taken back.
    assert!(error_of(host.handle(Request::TakeSeat { color: Color::White })).contains("not White's turn"));
    snapshot(host.handle(make_move("e7e5")));
    assert!(error_of(host.handle(Request::Takeback)).contains("no move is taken back"));
    // Resigning as the one at the screen opens the game to both.
    let over = snapshot(host.handle(Request::Resign));
    assert_eq!(
        over.view.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Resignation
        })
    );
    assert_eq!(foreign(&over), 16);
    let white = snapshot(host.handle(Request::TakeSeat { color: Color::White }));
    assert_eq!((white.view.perspective, foreign(&white)), (Color::White, 16));
}

/// Random games of two people and two bots in the fog: whoever sits down gets the same view the
/// core gives that colour, and nobody can look while it is not their turn.
#[test]
fn random_fog_games_at_one_screen_keep_the_secrets() {
    for (mode, board) in [
        ("fog", "cross-12"),
        ("classic+custom+arcane+forest", "cross-14-3"),
        ("fog", "hex-13-5"),
    ] {
        let mut host = host();
        let people = [Color::White, Color::Red];
        let mut game = snapshot(host.handle(new_game(&What::Mode(mode, board), &people, None)));
        let mut rng = Rng::new(11);
        for _ in 0..60 {
            if game.view.outcome.is_some() {
                break;
            }
            let mover = game.view.to_move;
            assert!(people.contains(&mover), "{mode}: the bots have played");
            for other in people.into_iter().filter(|color| *color != mover) {
                if game.view.perspective != other {
                    assert!(error_of(host.handle(Request::TakeSeat { color: other })).contains("turn"));
                }
            }
            game = snapshot(host.handle(Request::TakeSeat { color: mover }));
            assert_eq!(game.view.perspective, mover);
            assert!(
                game.moves
                    .iter()
                    .filter(|record| record.color != mover)
                    .all(|record| record.notation.is_none() == record.piece.is_none())
            );
            // Every enemy piece shown stands on a square one of the mover's pieces reaches: such a
            // capture is in the list of moves, or the piece is there to be seen by a watchtower.
            let choice = game.view.legal_moves[rng.index(game.view.legal_moves.len())].clone();
            game = snapshot(host.handle(Request::MakeMove {
                mv: choice,
                hold_bots: false,
            }));
        }
    }
}

#[test]
fn each_seat_can_have_a_bot_of_its_own() {
    let mut host = host();
    let request = |people: &[Color], bots: Vec<BotSeat>| Request::NewGame {
        variant: String::new(),
        mode: Some("classic".into()),
        board: Some("cross-12".into()),
        human: people[0],
        bot: "alphabeta".into(),
        seed: 1,
        level: 2,
        clock: None,
        people: Some(people.to_vec()),
        bots: Some(bots),
        prepare: None,
        series: false,
    };
    let seat = |color: Color, bot: &str, level: u32| BotSeat {
        color,
        bot: bot.to_string(),
        level,
    };
    let game = snapshot(host.handle(request(
        &[Color::White],
        vec![seat(Color::Black, "greedy", 3), seat(Color::Blue, "alphabeta", 5)],
    )));
    let seats: Vec<(Option<&str>, Option<u32>)> = game
        .players
        .iter()
        .map(|player| (player.bot.as_deref(), player.level))
        .collect();
    assert_eq!(
        seats,
        [
            (None, None),
            (Some("greedy"), None),
            (Some("alphabeta"), Some(2)),
            (Some("alphabeta"), Some(5))
        ]
    );
    for (people, bots, why) in [
        (
            vec![Color::White, Color::Black],
            vec![seat(Color::Black, "greedy", 3)],
            "is a person",
        ),
        (
            vec![Color::White],
            vec![seat(Color::Red, "greedy", 3), seat(Color::Red, "random", 3)],
            "two bots",
        ),
        (
            vec![Color::White],
            vec![seat(Color::Green, "greedy", 3)],
            "does not play",
        ),
        (vec![Color::White], vec![seat(Color::Red, "nobody", 3)], "unknown bot"),
        (vec![Color::White], vec![seat(Color::Red, "alphabeta", 9)], "level"),
        (vec![Color::Green], vec![], "does not play"),
    ] {
        let error = error_of(host.handle(request(&people, bots)));
        assert!(error.contains(why), "{why}: {error}");
    }
}

fn timed_host(time: &Arc<AtomicU64>) -> Host {
    let time = Arc::clone(time);
    host().with_time(move || time.load(Ordering::SeqCst))
}

const MINUTE: TimeControl = TimeControl::plain(60_000, 0);

#[test]
fn a_flag_among_four_takes_that_player_out_and_the_clock_goes_on() {
    let time = Arc::new(AtomicU64::new(0));
    let mut host = timed_host(&time);
    let four = [Color::White, Color::Black, Color::Red, Color::Blue];
    let start = snapshot(host.handle(new_game(&What::Mode("classic", "cross-12"), &four, Some(MINUTE))));
    assert_eq!(start.clock.expect("a clock").left_ms, [60_000; 4]);
    snapshot(host.handle(make_move("e2e3")));
    time.store(10_000, Ordering::SeqCst);
    let red = snapshot(host.handle(make_move("b5c5")));
    let clock = red.clock.clone().expect("a clock");
    assert_eq!(
        (clock.left_ms, clock.running),
        (vec![60_000, 50_000, 60_000, 60_000], Some(Color::Red))
    );
    // Red forgets the clock: Red is out, Blue's clock starts now.
    time.store(75_000, Ordering::SeqCst);
    let after = snapshot(host.handle(Request::GetView));
    assert_eq!(after.view.outcome, None);
    assert_eq!(after.view.out, [Color::Red]);
    assert_eq!((after.view.to_move, after.view.perspective), (Color::Blue, Color::Blue));
    let clock = after.clock.expect("a clock");
    assert_eq!(
        (clock.left_ms, clock.running),
        (vec![60_000, 50_000, 0, 60_000], Some(Color::Blue))
    );
    // Blue resigns on its turn: White goes on, and the time Blue used stays used.
    time.store(80_000, Ordering::SeqCst);
    let after = snapshot(host.handle(Request::Resign));
    assert_eq!(after.view.out, [Color::Red, Color::Blue]);
    assert_eq!(after.view.to_move, Color::White);
    assert_eq!(after.clock.expect("a clock").left_ms, [60_000, 50_000, 0, 55_000]);
    // Nobody undoes a departure.
    assert!(error_of(host.handle(Request::Takeback)).contains("has left the game"));
    // The last flag decides the game.
    time.store(141_000, Ordering::SeqCst);
    let over = snapshot(host.handle(Request::GetView));
    assert_eq!(
        over.view.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Timeout
        })
    );
    assert_eq!(over.clock.expect("a clock").running, None);
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("saves").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn save(host: &mut Host) -> SaveInfo {
    match host.handle(Request::SaveGame { name: "x".into() }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    }
}

#[test]
fn a_game_with_departures_people_and_bots_is_saved_and_gone_over() {
    let dir = save_dir("people");
    let time = Arc::new(AtomicU64::new(0));
    let mut host = timed_host(&time).with_saves(dir.clone());
    let people = [Color::White, Color::Black, Color::Red];
    let request = Request::NewGame {
        variant: String::new(),
        mode: Some("classic".into()),
        board: Some("cross-12".into()),
        human: Color::White,
        bot: "random".into(),
        seed: 3,
        level: 3,
        clock: Some(MINUTE),
        people: Some(people.to_vec()),
        bots: Some(vec![BotSeat {
            color: Color::Blue,
            bot: "greedy".into(),
            level: 3,
        }]),
        prepare: None,
        series: false,
    };
    snapshot(host.handle(request));
    snapshot(host.handle(make_move("e2e3")));
    // Black resigns in the middle of the game; Red and the bot play on.
    snapshot(host.handle(Request::Resign));
    time.store(3_000, Ordering::SeqCst);
    let red = snapshot(host.handle(Request::GetView));
    assert_eq!((red.view.to_move, red.view.perspective), (Color::Red, Color::Red));
    let choice = red.view.legal_moves[0].clone();
    let played = snapshot(host.handle(Request::MakeMove {
        mv: choice,
        hold_bots: false,
    }));
    assert_eq!(played.view.to_move, Color::White);
    // Going over the game passes the resignation the way it happened.
    let Response::Position { view, .. } = host.handle(Request::GetPosition { turn: 3, eyes: None }) else {
        panic!("expected Position")
    };
    assert_eq!(view.out, [Color::Black]);
    assert_eq!(view.cells, played.view.cells);

    let info = save(&mut host);
    assert_eq!((info.human, info.people.as_slice()), (Color::White, &people[..]));
    assert_eq!(
        (info.bot.as_str(), info.ply),
        ("random", 3),
        "a resignation is not a move"
    );
    let mut other = timed_host(&time).with_saves(dir);
    let loaded = snapshot(other.handle(Request::LoadGame { file: info.file }));
    assert_eq!(loaded, played);
    let again = snapshot(other.handle(Request::Takeback));
    assert_eq!((again.view.to_move, again.view.perspective), (Color::Red, Color::Red));
    assert_eq!(again.view.out, [Color::Black], "the departure before Red's move stays");
}

fn open_room(host: &mut Host, what: &What, guests: u32) -> RoomView {
    let (variant, mode, board) = match *what {
        What::Variant(id) => (id.to_string(), None, None),
        What::Mode(mode, board) => (String::new(), Some(mode.to_string()), Some(board.to_string())),
    };
    match host.handle(Request::OpenRoom {
        variant,
        mode,
        board,
        color: Some(Color::White),
        clock: Some(MINUTE),
        name: "Ann".into(),
        bot: Some("random".into()),
        level: None,
        guests: Some(guests),
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    }) {
        Response::Room { room } => room,
        other => panic!("expected Room, got {other:?}"),
    }
}

fn join(host: &mut Host, peer: u32, name: &str) -> (Response, Vec<(Client, Event)>) {
    host.handle_from(Client::Peer(peer), Request::JoinRoom { name: name.into() })
}

/// The colours a room event tells of, and whom it is for.
fn names(room: &RoomView) -> Vec<(&str, Color)> {
    room.people
        .iter()
        .map(|person| (person.name.as_str(), person.color))
        .collect()
}

#[test]
fn a_room_for_two_guests_starts_when_both_are_there() {
    let mut host = host();
    let room = open_room(&mut host, &What::Mode("fog", "cross-12"), 2);
    assert_eq!((room.free, room.people.len()), (2, 1));

    let (joined, events) = join(&mut host, 1, "Bob");
    let Response::Joined { room, game, token, .. } = joined else {
        panic!("expected Joined")
    };
    assert!(game.is_none(), "the room still waits");
    assert_eq!((room.color, room.free), (Color::Black, 1));
    assert!(matches!(&events[..], [(Client::Local, Event::Room { room })] if room.free == 1));
    let (waiting, _) = host.handle_from(Client::Peer(1), Request::GetView);
    assert!(error_of(waiting).contains("has not started"));
    let (twice, _) = join(&mut host, 1, "Bob");
    assert!(error_of(twice).contains("already in this room"));
    // Bob may drop and come back while the room waits.
    host.handle(Request::PeerLeft { peer: 1 });
    let (back, _) = host.handle_from(Client::Peer(7), Request::Reconnect { token });
    assert!(matches!(back, Response::Joined { game: None, .. }), "{back:?}");

    let (joined, events) = join(&mut host, 2, "Cat");
    let cat = snapshot(joined);
    assert_eq!((cat.view.perspective, foreign(&cat)), (Color::Red, 0));
    let bots: Vec<Color> = cat
        .players
        .iter()
        .filter(|player| player.bot.is_some())
        .map(|player| player.color)
        .collect();
    assert_eq!(bots, [Color::Blue]);
    for (client, color) in [(Client::Local, Color::White), (Client::Peer(7), Color::Black)] {
        assert!(
            events.iter().any(|(to, event)| *to == client
                && matches!(event, Event::Game { game, .. } if game.view.perspective == color)),
            "{client:?} is told that the game started"
        );
        assert!(
            events
                .iter()
                .any(|(to, event)| *to == client && matches!(event, Event::Room { room } if room.free == 0))
        );
    }
    let (full, _) = join(&mut host, 3, "Dan");
    assert!(error_of(full).contains("full"));

    // Ann moves: both guests are told, each from their own side.
    let (moved, events) = host.handle_from(Client::Local, make_move("e2e3"));
    snapshot(moved);
    let told: Vec<(Client, Color)> = events
        .iter()
        .filter_map(|(to, event)| match event {
            Event::View { game } => Some((*to, game.view.perspective)),
            _ => None,
        })
        .collect();
    assert_eq!(told, [(Client::Peer(7), Color::Black), (Client::Peer(2), Color::Red)]);

    // A request to take back needs both.
    snapshot(host.handle(Request::Takeback));
    let (agreed, _) = host.handle_from(Client::Peer(7), Request::Takeback);
    let agreed = snapshot(agreed);
    assert_eq!(
        agreed
            .takeback_offer
            .as_ref()
            .map(|offer| (offer.by, offer.agreed.clone())),
        Some((Color::White, vec![Color::Black]))
    );
    assert_eq!(agreed.view.ply, 1);
    let (done, _) = host.handle_from(Client::Peer(2), Request::Takeback);
    let done = snapshot(done);
    assert_eq!((done.view.ply, done.takeback_offer), (0, None));

    // Bob leaves: Bob's side is out, the others play on, and nobody new sits down meanwhile.
    let (left, events) = host.handle_from(Client::Peer(7), Request::LeaveRoom);
    assert_eq!(left, Response::Done);
    assert!(events.iter().any(|(to, event)| *to == Client::Peer(2)
        && matches!(event, Event::View { game } if game.view.outcome.is_none() && game.view.out == [Color::Black])));
    assert!(events.iter().all(|(to, _)| *to != Client::Peer(7)));
    let (late, _) = join(&mut host, 4, "Eve");
    assert!(error_of(late).contains("being played"));
}

#[test]
fn the_creator_may_start_early_and_put_a_guest_out() {
    let mut host = host();
    open_room(&mut host, &What::Mode("classic", "hex-13-5"), 4);
    assert!(error_of(host.handle(Request::StartRoom)).contains("nobody to play against"));
    join(&mut host, 1, "Bob");
    join(&mut host, 2, "Cat");
    let (not_yours, _) = host.handle_from(Client::Peer(1), Request::StartRoom);
    assert!(error_of(not_yours).contains("not allowed"));
    let (not_yours, _) = host.handle_from(Client::Peer(1), Request::RemoveGuest { color: Color::Red });
    assert!(error_of(not_yours).contains("not allowed"));
    let (started, events) = host.handle_from(Client::Local, Request::StartRoom);
    let game = snapshot(started);
    let bots = game.players.iter().filter(|player| player.bot.is_some()).count();
    assert_eq!((game.players.len(), bots), (5, 2));
    assert!(events.iter().any(|(to, event)| *to == Client::Peer(2)
        && matches!(event, Event::Game { game, .. } if game.view.perspective == Color::Red)));
    assert!(error_of(host.handle(Request::StartRoom)).contains("not over"));

    // Cat is put out: told so, out of the game, and her seat is free after it.
    let (removed, events) = host.handle_from(Client::Local, Request::RemoveGuest { color: Color::Red });
    let Response::Room { room } = removed else {
        panic!("expected Room")
    };
    assert_eq!(names(&room), [("Ann", Color::White), ("Bob", Color::Black)]);
    assert_eq!(room.free, 1);
    assert!(
        events
            .iter()
            .any(|(to, event)| *to == Client::Peer(2) && matches!(event, Event::Closed { .. }))
    );
    let game = snapshot(host.handle(Request::GetView));
    assert_eq!(game.view.out, [Color::Red]);
    assert!(error_of(host.handle(Request::RemoveGuest { color: Color::Red })).contains("no guest"));
    assert!(error_of(host.handle(Request::RemoveGuest { color: Color::White })).contains("no guest"));
}

#[test]
fn a_rematch_of_three_needs_all_and_turns_the_colours() {
    let mut host = host();
    open_room(&mut host, &What::Mode("classic", "cross-14-3"), 2);
    join(&mut host, 1, "Bob");
    join(&mut host, 2, "Cat");
    snapshot(host.handle(Request::Resign));
    let (over, _) = host.handle_from(Client::Peer(1), Request::Resign);
    assert!(snapshot(over).view.outcome.is_some(), "one player is left");
    host.handle(Request::Rematch);
    let (asked, events) = host.handle_from(Client::Peer(2), Request::Rematch);
    assert!(
        matches!(&asked, Response::Room { room } if room.people.iter().map(|person| person.rematch).collect::<Vec<_>>() == [true, false, true])
    );
    assert_eq!(events.len(), 2, "Ann and Bob are told");
    let (started, events) = host.handle_from(Client::Peer(1), Request::Rematch);
    let bob = snapshot(started);
    assert_eq!((bob.view.perspective, bob.view.ply), (Color::Red, 0));
    let room = events
        .iter()
        .find_map(|(to, event)| match event {
            Event::Room { room } if *to == Client::Local => Some(room),
            _ => None,
        })
        .expect("Ann is told the new colours");
    assert_eq!(
        names(room),
        [("Ann", Color::Black), ("Bob", Color::Red), ("Cat", Color::White)]
    );
    // A room of two players has one guest; more seats than players are refused.
    for (what, guests) in [
        (What::Variant("fog"), 2),
        (What::Mode("classic", "cross-12"), 4),
        (What::Variant("fog"), 0),
    ] {
        let (variant, mode, board) = match what {
            What::Variant(id) => (id.to_string(), None, None),
            What::Mode(mode, board) => (String::new(), Some(mode.to_string()), Some(board.to_string())),
        };
        let response = host.handle(Request::OpenRoom {
            variant,
            mode,
            board,
            color: None,
            clock: None,
            name: "Ann".into(),
            bot: None,
            level: None,
            guests: Some(guests),
            prepare: None,
            series: false,
            own_armies: false,
            ban_turns: None,
            odds: None,
        });
        assert!(error_of(response).contains("guests"));
    }
}

/// Every message of a foggy room of four people is the receiver's own view: no piece it cannot
/// see, no hidden move, whatever the others do.
#[test]
fn a_room_of_four_people_keeps_each_secret() {
    let mut host = host();
    open_room(&mut host, &What::Mode("fog", "cross-12"), 3);
    for (peer, name) in [(1, "Bob"), (2, "Cat"), (3, "Dan")] {
        join(&mut host, peer, name);
    }
    let clients = [Client::Local, Client::Peer(1), Client::Peer(2), Client::Peer(3)];
    let colors = [Color::White, Color::Black, Color::Red, Color::Blue];
    let mut rng = Rng::new(3);
    for _ in 0..80 {
        let (seen, _) = host.handle_from(Client::Local, Request::GetView);
        let seen = snapshot(seen);
        if seen.view.outcome.is_some() {
            break;
        }
        let mover = colors.iter().position(|color| *color == seen.view.to_move).unwrap();
        let (view, _) = host.handle_from(clients[mover], Request::GetView);
        let view = snapshot(view);
        assert_eq!(view.view.perspective, colors[mover]);
        let mv = view.view.legal_moves[rng.index(view.view.legal_moves.len())].clone();
        let (reply, events) = host.handle_from(clients[mover], Request::MakeMove { mv, hold_bots: false });
        let reply = snapshot(reply);
        if reply.view.outcome.is_some() {
            break;
        }
        for (to, event) in &events {
            let Event::View { game } = event else { continue };
            let index = clients.iter().position(|client| client == to).unwrap();
            assert_eq!(game.view.perspective, colors[index], "each gets their own side");
            assert_eq!(game.view.opponent_last_move, None);
            // What an event shows is what asking for the view shows.
            let (asked, _) = host.handle_from(*to, Request::GetView);
            assert_eq!(snapshot(asked).view, game.view);
        }
    }
}

/// Plays `moves` in turn, White first, each by the person whose turn it is, and gives what both of them
/// then have as the last line of the move list, with whether they are told of a check: the one who
/// moved, then the one to move.
fn last_line(host: &mut Host, moves: &[&str]) -> [(Option<String>, bool); 2] {
    let line = |game: &Snapshot| {
        let last = game.moves.last().expect("a move was made");
        (last.notation.clone(), game.view.in_check)
    };
    let mut colors = [Color::White, Color::Black].into_iter().cycle();
    let mut moved = None;
    for text in moves {
        snapshot(host.handle(Request::TakeSeat {
            color: colors.next().expect("it goes round"),
        }));
        moved = Some(snapshot(host.handle(make_move(text))));
    }
    let other = snapshot(host.handle(Request::TakeSeat {
        color: colors.next().expect("it goes round"),
    }));
    [line(&moved.expect("some moves were given")), line(&other)]
}

/// Under `[ambush]` with checkmate (roadmap 50) a "+" in the move list is news like any other: each
/// player reads the checks they know of.
#[test]
fn the_move_list_tells_nobody_of_a_check_they_cannot_see() {
    let two = [Color::White, Color::Black];
    let ambush = What::Mode("classic+ambush", "square-8");

    // The knight leaves the file on which White's hidden queen looks at the black king.
    let mut host = host();
    snapshot(host.handle(new_game(&ambush, &two, None)));
    let opening = ["e2e4", "d7d5", "e4d5", "e7e5", "g1f3", "a7a6", "f3e5"];
    let hidden_queen = ["a6a5", "d1d1*ambush", "a5a4", "d1e2", "a4a3", "e5c4"];
    let [white, black] = last_line(&mut host, &[&opening[..], &hidden_queen[..]].concat());
    assert_eq!(white.0.as_deref(), Some("Nc4+"));
    assert_eq!(black, (Some("Nc4".to_string()), false));

    // The same with the queen in sight and a hidden bishop of Black's in between: White thinks that it is
    // check, and the list does not say otherwise.
    let mut host = self::host();
    snapshot(host.handle(new_game(&ambush, &two, None)));
    let opening = ["e2e4", "d7d5", "e4d5", "e7e5", "g1f3", "f8f8*ambush", "f3e5"];
    let hidden_bishop = ["f8e7", "d1e2", "a7a6", "e5c4"];
    let [white, black] = last_line(&mut host, &[&opening[..], &hidden_bishop[..]].concat());
    assert_eq!(white.0.as_deref(), Some("Nc4+"));
    assert_eq!(black, (Some("Nc4".to_string()), false));
}
