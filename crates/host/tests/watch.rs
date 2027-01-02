//! Roadmap 39: people who watch the games of an online room. They hold no seat, and in a game that
//! hides something they learn nothing one of the players does not know anyway.

use std::path::Path;

use chess_core::{Color, Move, Outcome, Rng, ViewCell};
use chess_data::Catalog;
use chess_host::protocol::{Event, Request, Response, RoomView, Snapshot};
use chess_host::{Client, Host};

const GUEST: Client = Client::Peer(1);
const WATCHER: Client = Client::Peer(2);

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn open(host: &mut Host, mode: &str, board: &str, guests: u32) {
    let answer = host.handle(Request::OpenRoom {
        variant: String::new(),
        mode: Some(mode.to_string()),
        board: Some(board.to_string()),
        color: Some(Color::White),
        clock: None,
        name: "Ann".to_string(),
        bot: Some("random".to_string()),
        level: None,
        guests: Some(guests),
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    });
    assert!(matches!(answer, Response::Room { .. }), "{answer:?}");
}

fn join(host: &mut Host, client: Client) -> Response {
    host.handle_from(client, Request::JoinRoom { name: "Bob".into() }).0
}

type Seen = (String, RoomView, Option<Snapshot>);

fn watch(host: &mut Host, client: Client) -> Seen {
    joined(host.handle_from(client, Request::WatchRoom { name: "Cat".into() }).0)
}

fn joined(answer: Response) -> Seen {
    match answer {
        Response::Joined { token, room, game, .. } => (token, *room, game),
        other => panic!("expected to be let in, got {other:?}"),
    }
}

fn view_of(host: &mut Host, client: Client) -> Snapshot {
    snapshot(host.handle_from(client, Request::GetView).0)
}

fn snapshot(answer: Response) -> Snapshot {
    match answer {
        Response::View { game } | Response::Game { game, .. } => game,
        other => panic!("expected the game, got {other:?}"),
    }
}

fn error_of(answer: Response) -> String {
    match answer {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn play(host: &mut Host, client: Client, mv: &Move) -> Vec<(Client, Event)> {
    let request = Request::MakeMove {
        mv: mv.clone(),
        hold_bots: false,
    };
    let (answer, events) = host.handle_from(client, request);
    snapshot(answer);
    events
}

/// The side to move, by its connection.
fn mover(host: &mut Host) -> Client {
    match view_of(host, Client::Local).view.to_move {
        Color::White => Client::Local,
        _ => GUEST,
    }
}

/// What the watcher got as the last view among `events`.
fn shown_to(client: Client, events: &[(Client, Event)]) -> Option<&Snapshot> {
    events.iter().rev().find_map(|(to, event)| match event {
        Event::View { game } if *to == client => Some(game),
        _ => None,
    })
}

#[test]
fn a_watcher_sees_an_open_game_and_touches_nothing() {
    let mut host = host();
    open(&mut host, "classic", "square-8", 1);
    // Before the game there is only the room.
    let (_, room, game) = watch(&mut host, WATCHER);
    assert!(room.watching && game.is_none());
    assert_eq!((room.free, room.people.len(), room.watchers.len()), (1, 1, 1));
    assert!(room.watchers[0].you && room.people.iter().all(|person| !person.you));
    let (answer, events) = host.handle_from(GUEST, Request::JoinRoom { name: "Bob".into() });
    let (_, room, _) = joined(answer);
    assert!(!room.watching && !room.watchers[0].you);
    let begun = |(to, event): &(Client, Event)| *to == WATCHER && matches!(event, Event::Game { .. });
    assert!(events.iter().any(begun), "the game is shown to who watches: {events:?}");

    let first = view_of(&mut host, Client::Local).view.legal_moves[0].clone();
    let events = play(&mut host, Client::Local, &first);
    let seen = shown_to(WATCHER, &events).expect("every move is shown");
    let own = view_of(&mut host, Client::Local);
    assert_eq!((&seen.view.cells, &seen.moves), (&own.view.cells, &own.moves));
    assert!(seen.players.iter().all(|player| !player.you) && !seen.analysis);

    // It is Black's move: from Black's side too the watcher has none.
    let side = host.handle_from(WATCHER, Request::WatchFrom { color: Color::Black }).0;
    let side = snapshot(side);
    assert_eq!((side.view.perspective, side.view.to_move), (Color::Black, Color::Black));
    assert!(side.view.legal_moves.is_empty() && side.view.continuation.is_none());
    let reply = view_of(&mut host, GUEST).view.legal_moves[0].clone();
    for request in [
        Request::MakeMove {
            mv: reply,
            hold_bots: false,
        },
        Request::Resign,
        Request::OfferDraw,
        Request::Takeback,
        Request::Rematch,
        Request::ShowWatchers { shown: true },
        Request::AnalyzeGame { from: 0, count: 1 },
        Request::RemoveWatcher { id: 1 },
        Request::StartRoom,
    ] {
        let label = format!("{request:?}");
        let message = error_of(host.handle_from(WATCHER, request).0);
        assert!(
            message.contains("only watch") || message.contains("not allowed"),
            "{label}: {message}"
        );
    }
    let start = host
        .handle_from(WATCHER, Request::GetPosition { turn: 0, eyes: None })
        .0;
    assert!(matches!(start, Response::Position { .. }));
    assert!(matches!(
        host.handle_from(WATCHER, Request::GameStart).0,
        Response::Preview { .. }
    ));
    // Neither a person of the room nor its creator watches it.
    for client in [Client::Local, GUEST, WATCHER] {
        error_of(host.handle_from(client, Request::WatchRoom { name: "x".into() }).0);
    }
    assert_eq!(view_of(&mut host, Client::Local), own, "nothing happened to the game");
}

/// Whatever a watcher is shown, each player could have worked out from their own view alone.
fn check_nothing_new(host: &mut Host, watched: &Snapshot, label: &str) {
    for client in [Client::Local, GUEST] {
        let own = view_of(host, client);
        let fog = own.view.cells.contains(&ViewCell::Fog);
        for (index, (cell, own)) in watched.view.cells.iter().zip(&own.view.cells).enumerate() {
            let known = match own {
                ViewCell::Piece { hidden: true, .. } => ViewCell::Empty,
                other => other.clone(),
            };
            assert!(
                *cell == ViewCell::Fog || (!fog && *cell == known),
                "{label}: {client:?} learns {cell:?} on square {index}, seeing {own:?}"
            );
        }
        assert_eq!(watched.moves.len(), own.moves.len(), "{label}");
        // Not even a move both saw: the one who made it may not know what it took.
        let told = watched
            .moves
            .iter()
            .find(|record| record.notation.is_some() || record.piece.is_some());
        assert_eq!(told, None, "{label}");
        assert_eq!(watched.view.tiles, own.view.tiles, "{label}");
    }
    let view = &watched.view;
    assert!(
        view.legal_moves.is_empty()
            && view.lost.is_empty()
            && view.unmoved.is_empty()
            && view.promoted.is_empty()
            && view.points.is_empty()
            && view.my_last_move.is_none()
            && view.opponent_last_move.is_none()
            && view.collision.is_none()
            && view.halfmove_clock.is_none()
            && view.opponent_hand.is_none(),
        "{label}: {view:?}"
    );
}

#[test]
fn a_hidden_game_tells_a_watcher_nothing_new_until_it_is_over() {
    for (mode, board) in [
        ("fog", "square-8"),
        ("classic+ambush", "square-8"),
        ("classic+fog+ambush+forest", "square-10"),
        ("arcane+ambush", "square-8"),
        ("drops+fog", "square-8"),
    ] {
        let mut host = host();
        open(&mut host, mode, board, 1);
        join(&mut host, GUEST);
        let (_, _, start) = watch(&mut host, WATCHER);
        check_nothing_new(&mut host, &start.expect("the game is on"), mode);
        let mut rng = Rng::new(39);
        for ply in 0..60 {
            if view_of(&mut host, Client::Local).view.outcome.is_some() {
                break;
            }
            let client = mover(&mut host);
            let moves = view_of(&mut host, client).view.legal_moves;
            // Ambushes when there are any, so that something is hidden without fog too.
            let hides: Vec<&Move> = moves
                .iter()
                .filter(|mv| mv.action.as_deref() == Some("ambush"))
                .collect();
            let mv = if ply % 3 == 0 && !hides.is_empty() {
                hides[rng.index(hides.len())].clone()
            } else {
                moves[rng.index(moves.len())].clone()
            };
            play(&mut host, client, &mv);
            let watched = view_of(&mut host, WATCHER);
            if watched.view.outcome.is_some() {
                break;
            }
            check_nothing_new(&mut host, &watched, &format!("{mode}, ply {ply}"));
            let turn = u32::try_from(watched.moves.len()).unwrap();
            let Response::Position { view, .. } =
                host.handle_from(WATCHER, Request::GetPosition { turn, eyes: None }).0
            else {
                panic!("the watcher goes over the game")
            };
            let mut again = watched.clone();
            again.view = view;
            assert_eq!(again.view.cells, watched.view.cells);
            check_nothing_new(&mut host, &again, &format!("{mode}, turn {turn}"));
        }
        // Over: everything is shown.
        if view_of(&mut host, Client::Local).view.outcome.is_none() {
            host.handle(Request::Resign);
        }
        let end = view_of(&mut host, WATCHER);
        assert!(matches!(
            end.view.outcome,
            Some(Outcome::Win { .. } | Outcome::Draw { .. })
        ));
        assert!(!end.view.cells.contains(&ViewCell::Fog), "{mode}");
        assert!(end.moves.iter().all(|record| record.notation.is_some()), "{mode}");
        let start = host
            .handle_from(WATCHER, Request::GetPosition { turn: 1, eyes: None })
            .0;
        assert!(matches!(start, Response::Position { view, .. } if !view.cells.contains(&ViewCell::Fog)));
    }
}

#[test]
fn a_player_may_let_watchers_look_over_their_shoulder() {
    let mut host = host();
    open(&mut host, "classic+fog+ambush", "square-8", 1);
    join(&mut host, GUEST);
    watch(&mut host, WATCHER);
    let (answer, events) = host.handle_from(GUEST, Request::ShowWatchers { shown: true });
    let Response::Room { room } = answer else {
        panic!("expected the room, got {answer:?}")
    };
    let shows: Vec<bool> = room.people.iter().map(|person| person.shows).collect();
    assert_eq!(shows, [false, true]);
    // Everybody is told that the guest is watched.
    let told = |(to, event): &(Client, Event)| {
        *to == Client::Local && matches!(event, Event::Room { room } if room.people[1].shows)
    };
    assert!(events.iter().any(told));
    // The watcher still looks from White's side, and White shows nothing.
    let from_white = shown_to(WATCHER, &events).expect("the view may have changed");
    check_nothing_new(&mut host, from_white, "White");
    let from_black = snapshot(host.handle_from(WATCHER, Request::WatchFrom { color: Color::Black }).0);
    let own = view_of(&mut host, GUEST);
    assert_eq!(from_black.view.cells, own.view.cells);
    assert_eq!(from_black.moves, own.moves);
    let mv = view_of(&mut host, Client::Local).view.legal_moves[3].clone();
    let events = play(&mut host, Client::Local, &mv);
    let (seen, own) = (shown_to(WATCHER, &events), shown_to(GUEST, &events));
    let (seen, own) = (seen.expect("the watcher is told"), own.expect("Black is told"));
    assert_eq!((&seen.view.cells, &seen.moves), (&own.view.cells, &own.moves));
    assert!(seen.view.legal_moves.is_empty() && !own.view.legal_moves.is_empty());
    // And no longer.
    let (_, events) = host.handle_from(GUEST, Request::ShowWatchers { shown: false });
    let hidden = shown_to(WATCHER, &events).expect("the view changed").clone();
    check_nothing_new(&mut host, &hidden, "Black");
}

#[test]
fn watchers_come_and_go() {
    let mut host = host();
    open(&mut host, "fog", "square-8", 1);
    let (token, ..) = watch(&mut host, WATCHER);
    let named = |events: &[(Client, Event)]| {
        events.iter().rev().find_map(|(to, event)| match event {
            Event::Room { room } if *to == Client::Local => Some(room.watchers.len()),
            _ => None,
        })
    };
    // A dropped connection comes back with its token, and nobody waits for it.
    let (_, events) = host.handle_from(Client::Local, Request::PeerLeft { peer: 2 });
    assert_eq!(named(&events), Some(0));
    let (answer, events) = host.handle_from(Client::Peer(3), Request::Reconnect { token });
    assert!(joined(answer).1.watching);
    assert_eq!(named(&events), Some(1));
    // Eight may watch at once.
    for peer in 4..11 {
        watch(&mut host, Client::Peer(peer));
    }
    let full = host
        .handle_from(Client::Peer(11), Request::WatchRoom { name: "x".into() })
        .0;
    assert!(error_of(full).contains("too many"));
    host.handle_from(Client::Local, Request::PeerLeft { peer: 10 });
    let (_, room, _) = watch(&mut host, Client::Peer(11));
    assert_eq!(room.watchers.len(), 8);
    // One leaves, and the creator puts another out.
    assert_eq!(host.handle_from(Client::Peer(3), Request::LeaveRoom).0, Response::Done);
    let id = room.watchers[1].id;
    let (answer, events) = host.handle_from(Client::Local, Request::RemoveWatcher { id });
    assert!(matches!(answer, Response::Room { room } if room.watchers.len() == 6));
    let closed = |(to, event): &(Client, Event)| *to == Client::Peer(4) && matches!(event, Event::Closed { .. });
    assert!(events.iter().any(closed), "{events:?}");
    error_of(host.handle_from(Client::Peer(4), Request::GetView).0);
    // One of them sits down, and the game begins for all the others.
    let (answer, events) = host.handle_from(Client::Peer(5), Request::JoinRoom { name: "Bob".into() });
    let (_, room, game) = joined(answer);
    assert_eq!((room.watching, room.watchers.len(), room.free), (false, 5, 0));
    assert!(!game.expect("the game starts").view.cells.is_empty());
    let begun = events.iter().filter(|(_, event)| matches!(event, Event::Game { .. }));
    assert_eq!(begun.count(), 6, "the creator and five who watch");
    // The room closes for everybody.
    let (_, events) = host.handle_from(Client::Local, Request::LeaveRoom);
    let closed = events.iter().filter(|(_, event)| matches!(event, Event::Closed { .. }));
    assert_eq!(closed.count(), 6);
}

/// A watcher who sees more than a player does not tell them during a game.
#[test]
fn what_a_watcher_says_waits_for_the_end_of_the_game() {
    let mut host = host();
    open(&mut host, "fog", "square-8", 1);
    watch(&mut host, WATCHER);
    watch(&mut host, Client::Peer(3));
    let say = |host: &mut Host, speaker: Client| {
        let (answer, events) = host.handle_from(speaker, Request::Say { text: "hi".into() });
        assert_eq!(answer, Response::Done);
        let mut to: Vec<Client> = Vec::new();
        for (client, event) in events {
            let Event::Said { color, .. } = event else {
                panic!("only words, got {event:?}")
            };
            assert_eq!(color.is_none(), !matches!(speaker, Client::Local | GUEST));
            to.push(client);
        }
        to
    };
    assert_eq!(say(&mut host, WATCHER), [Client::Local, WATCHER, Client::Peer(3)]);
    join(&mut host, GUEST);
    assert_eq!(say(&mut host, WATCHER), [WATCHER, Client::Peer(3)]);
    assert_eq!(say(&mut host, GUEST).len(), 4);
    host.handle(Request::Resign);
    assert_eq!(say(&mut host, WATCHER).len(), 4);
}

/// Four play, one of them a bot: the watcher sees each side of an open game.
#[test]
fn a_game_of_four_is_watched() {
    let mut host = host();
    open(&mut host, "classic", "cross-12", 2);
    join(&mut host, GUEST);
    watch(&mut host, WATCHER);
    join(&mut host, Client::Peer(3));
    let own = view_of(&mut host, Client::Local);
    for color in [Color::White, Color::Black, Color::Red, Color::Blue] {
        let seen = snapshot(host.handle_from(WATCHER, Request::WatchFrom { color }).0);
        assert_eq!((seen.view.perspective, &seen.view.cells), (color, &own.view.cells));
    }
    error_of(host.handle_from(WATCHER, Request::WatchFrom { color: Color::Green }).0);
}
