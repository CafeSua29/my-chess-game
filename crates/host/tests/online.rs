//! Roadmap 07 on the host: a room with two seats, the local player and one guest.

use std::path::Path;

use chess_core::{Color, Move, Outcome, ViewCell, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{Event, EventEnvelope, Request, Response, ResponseEnvelope, RoomPerson, RoomView, Snapshot};
use chess_host::{Client, Host};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

fn open(host: &mut Host, variant: &str, color: Option<Color>) -> RoomView {
    match host.handle(Request::OpenRoom {
        variant: variant.to_string(),
        mode: None,
        board: None,
        color,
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
    }) {
        Response::Room { room } => room,
        other => panic!("expected Room, got {other:?}"),
    }
}

fn join(host: &mut Host, peer: u32) -> (String, RoomView, Snapshot, Vec<(Client, Event)>) {
    let (response, events) = host.handle_from(
        Client::Peer(peer),
        Request::JoinRoom {
            name: "Bob".to_string(),
        },
    );
    match response {
        Response::Joined {
            token,
            room,
            game: Some(game),
            ..
        } => (token, *room, game, events),
        other => panic!("expected Joined, got {other:?}"),
    }
}

/// The person of a two-person room who does not receive the view.
fn opponent(room: &RoomView) -> Option<&RoomPerson> {
    room.people.iter().find(|person| !person.you)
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

fn fogged(snapshot: &Snapshot) -> usize {
    snapshot
        .view
        .cells
        .iter()
        .filter(|cell| matches!(cell, ViewCell::Fog))
        .count()
}

#[test]
fn a_guest_joins_and_each_player_sees_their_own_side() {
    let mut host = host();
    let room = open(&mut host, "fog", Some(Color::White));
    assert_eq!(
        (room.color, room.playing, opponent(&room).is_some()),
        (Color::White, false, false)
    );
    assert!(error_of(host.handle(Request::GetView)).contains("waiting for an opponent"));
    // Only a guest can join, and only a seated guest can play.
    assert!(error_of(host.handle(Request::JoinRoom { name: "me".into() })).contains("only a guest"));
    let (response, _) = host.handle_from(Client::Peer(1), Request::GetView);
    assert!(error_of(response).contains("not in this room"));

    let (token, room, game, events) = join(&mut host, 1);
    assert_eq!(token.len(), 32);
    assert_eq!((room.color, room.playing), (Color::Black, true));
    assert_eq!(opponent(&room).map(|opponent| opponent.name.as_str()), Some("Ann"));
    assert_eq!((game.view.perspective, game.view.to_move), (Color::Black, Color::White));
    assert_eq!(fogged(&game), 32);
    assert!(
        game.player(Color::Black).unwrap().you
            && game.player(Color::Black).unwrap().name == "Bob"
            && game.player(Color::White).unwrap().name == "Ann"
    );
    // The creator is told: a game started (from White's side) and the room changed.
    assert_eq!(events.len(), 2);
    let Event::Game { game: creator, .. } = &events[0].1 else {
        panic!("expected Event::Game, got {:?}", events[0])
    };
    assert_eq!((events[0].0, creator.view.perspective), (Client::Local, Color::White));
    assert_eq!(fogged(creator), 32);
    assert!(matches!(&events[1].1, Event::Room { room } if opponent(room).is_some_and(|o| o.name == "Bob")));

    // A second guest finds the room full.
    let (response, _) = host.handle_from(Client::Peer(2), Request::JoinRoom { name: "Eve".into() });
    assert!(error_of(response).contains("full"));
}

#[test]
fn moves_go_to_the_other_player_as_their_own_view() {
    let mut host = host();
    open(&mut host, "fog", Some(Color::Black));
    join(&mut host, 4);
    // The guest has White here.
    assert!(
        error_of(host.handle(Request::MakeMove {
            mv: mv("e7e5"),
            hold_bots: false
        }))
        .contains("not your turn")
    );
    let (response, events) = host.handle_from(
        Client::Peer(4),
        Request::MakeMove {
            mv: mv("e2e4"),
            hold_bots: false,
        },
    );
    let guest = snapshot(response);
    assert_eq!((guest.view.perspective, guest.view.ply), (Color::White, 1));
    assert_eq!(events.len(), 1);
    let (to, Event::View { game: creator }) = &events[0] else {
        panic!("expected a view for the creator, got {events:?}")
    };
    assert_eq!(*to, Client::Local);
    assert_eq!(
        (creator.view.perspective, creator.view.to_move),
        (Color::Black, Color::Black)
    );
    assert_eq!(
        creator.view.opponent_last_move, None,
        "fog: the guest's move stays hidden"
    );
    assert_eq!(creator.view.legal_moves.len(), 20);

    let (response, events) = host.handle_from(
        Client::Local,
        Request::MakeMove {
            mv: mv("e7e5"),
            hold_bots: false,
        },
    );
    assert_eq!(snapshot(response).view.ply, 2);
    assert!(matches!(&events[..], [(Client::Peer(4), Event::View { game })] if game.view.perspective == Color::White));
}

#[test]
fn a_guest_cannot_do_what_only_the_local_player_may() {
    let mut host = host();
    open(&mut host, "open", None);
    join(&mut host, 1);
    for request in [
        Request::ListBrains,
        Request::ListVariants,
        Request::ListSaves,
        Request::SaveGame { name: "x".into() },
        Request::LoadGame { file: "x.json".into() },
        Request::ResumeRoom {
            file: "x.json".into(),
            name: "x".into(),
        },
        Request::DeleteSave { file: "x.json".into() },
        Request::PeerLeft { peer: 1 },
        Request::OpenRoom {
            variant: "fog".into(),
            mode: None,
            board: None,
            color: None,
            clock: None,
            name: "x".into(),
            bot: None,
            level: None,
            guests: None,
            prepare: None,
            series: false,
            own_armies: false,
            ban_turns: None,
            odds: None,
        },
        Request::NewGame {
            variant: "fog".into(),
            mode: None,
            board: None,
            human: Color::White,
            bot: "random".into(),
            seed: 1,
            level: 4,
            clock: None,
            people: None,
            bots: None,
            prepare: None,
            series: false,
        },
    ] {
        let (response, events) = host.handle_from(Client::Peer(1), request.clone());
        assert!(error_of(response).contains("not allowed"), "{request:?}");
        assert!(events.is_empty());
    }
    // The room is still there.
    assert!(matches!(host.handle(Request::GetView), Response::View { .. }));
}

#[test]
fn a_random_colour_is_drawn_for_the_creator() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    let catalog = Catalog::load(&dir).expect("the shipped data directory is valid");
    let colours: Vec<Color> = (0..40)
        .map(|_| open(&mut Host::new(catalog.clone()), "fog", None).color)
        .collect();
    assert!(colours.contains(&Color::White) && colours.contains(&Color::Black));
}

#[test]
fn a_dropped_guest_comes_back_with_its_token() {
    let mut host = host();
    open(&mut host, "fog", Some(Color::White));
    let (token, ..) = join(&mut host, 1);
    host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    });

    let (response, events) = host.handle_from(Client::Local, Request::PeerLeft { peer: 1 });
    assert_eq!(response, Response::Done);
    assert!(
        matches!(&events[..], [(Client::Local, Event::Room { room })] if opponent(room).is_some_and(|o| !o.connected))
    );
    assert!(
        !snapshot(host.handle(Request::GetView))
            .player(Color::Black)
            .unwrap()
            .connected
    );
    // Another connection that does not know the token gets nothing.
    let (response, _) = host.handle_from(Client::Peer(2), Request::Reconnect { token: "nope".into() });
    assert!(error_of(response).contains("not yours"));
    let (response, _) = host.handle_from(
        Client::Peer(2),
        Request::MakeMove {
            mv: mv("e7e5"),
            hold_bots: false,
        },
    );
    assert!(error_of(response).contains("not in this room"));

    let (response, events) = host.handle_from(Client::Peer(2), Request::Reconnect { token: token.clone() });
    let Response::Joined {
        game: Some(game), room, ..
    } = response
    else {
        panic!("expected Joined")
    };
    assert_eq!((game.view.perspective, game.view.ply), (Color::Black, 1));
    assert!(game.player(Color::Black).unwrap().connected && room.playing);
    assert!(
        matches!(&events[..], [(Client::Local, Event::Room { room })] if opponent(room).is_some_and(|o| o.connected))
    );
    let (response, _) = host.handle_from(
        Client::Peer(2),
        Request::MakeMove {
            mv: mv("e7e5"),
            hold_bots: false,
        },
    );
    assert_eq!(snapshot(response).view.ply, 2);
    // The old connection is not the guest any more.
    let (response, _) = host.handle_from(Client::Peer(1), Request::GetView);
    assert!(error_of(response).contains("not in this room"));
}

#[test]
fn resigning_then_a_rematch_swaps_the_colours() {
    let mut host = host();
    open(&mut host, "fog", Some(Color::White));
    join(&mut host, 1);
    assert!(error_of(host.handle(Request::Rematch)).contains("not over"));
    let (response, events) = host.handle_from(Client::Peer(1), Request::Resign);
    let resigned = Some(Outcome::Win {
        winner: Color::White,
        reason: WinReason::Resignation,
    });
    assert_eq!(snapshot(response).view.outcome, resigned);
    assert!(matches!(&events[..], [(Client::Local, Event::View { game })] if game.view.outcome == resigned));

    let (response, events) = host.handle_from(Client::Local, Request::Rematch);
    let Response::Room { room } = response else {
        panic!("expected Room")
    };
    let asked = |room: &RoomView| -> Vec<(bool, bool)> {
        room.people.iter().map(|person| (person.you, person.rematch)).collect()
    };
    assert_eq!(asked(&room), [(true, true), (false, false)]);
    assert!(
        matches!(&events[..], [(Client::Peer(1), Event::Room { room })] if asked(room) == [(false, true), (true, false)])
    );

    let (response, events) = host.handle_from(Client::Peer(1), Request::Rematch);
    let guest = snapshot(response);
    assert_eq!(
        (guest.view.perspective, guest.view.ply, guest.view.outcome),
        (Color::White, 0, None)
    );
    let [
        (Client::Local, Event::Game { game: creator, .. }),
        (Client::Local, Event::Room { room }),
        (Client::Peer(1), Event::Room { .. }),
    ] = &events[..]
    else {
        panic!("expected a new game for the creator and the new colours, got {events:?}")
    };
    assert_eq!(room.color, Color::Black);
    assert!(asked(room).iter().all(|(_, rematch)| !rematch));
    assert_eq!(creator.view.perspective, Color::Black);
    assert!(creator.moves.is_empty());
}

#[test]
fn leaving_resigns_and_closing_tells_the_guest() {
    let mut host = host();
    open(&mut host, "fog", Some(Color::White));
    join(&mut host, 1);
    let (response, events) = host.handle_from(Client::Peer(1), Request::LeaveRoom);
    assert_eq!(response, Response::Done);
    assert!(matches!(&events[0], (Client::Local, Event::View { game }) if game.view.outcome.is_some()));
    assert!(matches!(&events[1], (Client::Local, Event::Room { room }) if opponent(room).is_none() && room.free == 1));
    // The seat is free again: a new guest starts a new game.
    let (_, _, game, _) = join(&mut host, 2);
    assert_eq!((game.view.ply, game.view.outcome), (0, None));

    // The creator closes the room: the guest is told and the game counts as resigned.
    let (response, events) = host.handle_from(Client::Local, Request::LeaveRoom);
    assert_eq!(response, Response::Done);
    assert!(matches!(&events[0], (Client::Peer(2), Event::View { game }) if game.view.outcome.is_some()));
    assert!(matches!(&events[1], (Client::Peer(2), Event::Closed { .. })));
    assert!(error_of(host.handle(Request::GetView)).contains("NewGame"));

    // Starting a game against a bot also closes an open room.
    open(&mut host, "fog", None);
    join(&mut host, 3);
    let (_, events) = host.handle_from(
        Client::Local,
        Request::NewGame {
            variant: "fog".into(),
            mode: None,
            board: None,
            human: Color::White,
            bot: "random".into(),
            seed: 1,
            level: 4,
            clock: None,
            people: None,
            bots: None,
            prepare: None,
            series: false,
        },
    );
    assert!(matches!(&events[..], [(Client::Peer(3), Event::Closed { .. })]));
}

#[test]
fn lines_carry_the_peer_both_ways() {
    let mut host = host();
    open(&mut host, "fog", Some(Color::White));
    let lines = host.handle_line(r#"{"id":3,"req":{"type":"JoinRoom","name":"Bob"},"peer":7}"#);
    assert_eq!(lines.len(), 3, "the reply, then two events for the creator");
    let reply: ResponseEnvelope = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!((reply.id, reply.peer), (3, Some(7)));
    assert!(matches!(reply.res, Response::Joined { .. }));
    for line in &lines[1..] {
        let event: EventEnvelope = serde_json::from_str(line).unwrap();
        assert_eq!(event.peer, None);
        assert!(!line.contains("peer"));
    }

    let lines = host.handle_line(
        r#"{"id":4,"req":{"type":"MakeMove","mv":{"from":{"file":4,"rank":1},"to":{"file":4,"rank":3}}}}"#,
    );
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with(r#"{"id":4,"res":{"type":"View""#) && !lines[0].contains(r#""peer""#));
    let event: EventEnvelope = serde_json::from_str(&lines[1]).unwrap();
    assert_eq!(event.peer, Some(7));
    assert!(lines[1].starts_with(r#"{"event":{"type":"View","game":"#));

    // A broken line from a guest goes back to that guest.
    let lines = host.handle_line(r#"{"id":5,"req":{"type":"Fly"},"peer":7}"#);
    let reply: ResponseEnvelope = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!((reply.id, reply.peer), (5, Some(7)));
    assert!(matches!(reply.res, Response::Error { .. }));
}

#[test]
fn a_room_never_shows_one_player_the_other_players_secrets() {
    // White hides a knight; whichever Black piece Black then hides, White's snapshot is the same,
    // and Black's never shows White's hidden knight.
    let play = |black: &str| {
        let mut host = host();
        open(&mut host, "ambush-fog", Some(Color::White));
        join(&mut host, 1);
        host.handle(Request::MakeMove {
            mv: mv("b1b1*ambush"),
            hold_bots: false,
        });
        let (response, _) = host.handle_from(
            Client::Peer(1),
            Request::MakeMove {
                mv: mv(black),
                hold_bots: false,
            },
        );
        let black_view = snapshot(response);
        (snapshot(host.handle(Request::GetView)), black_view)
    };
    let (white_a, black_a) = play("g8g8*ambush");
    let (white_b, _) = play("b8b8*ambush");
    assert_eq!(white_a, white_b);
    assert_eq!(black_a.view.cells[1], ViewCell::Fog, "b1 is out of Black's sight");
    assert!(!serde_json::to_string(&black_a).unwrap().contains("(Nb1)"));
}

/// Roadmap 28: what is said goes to everybody in the room, cleaned up, and nobody floods the others.
#[test]
fn people_in_a_room_can_talk() {
    let mut host = host();
    let say = |text: &str| Request::Say { text: text.to_string() };
    assert!(error_of(host.handle(say("anybody?"))).contains("room"));
    open(&mut host, "fog", Some(Color::White));
    let (_, _, before, _) = join(&mut host, 7);

    let (reply, events) = host.handle_from(Client::Peer(7), say("  good\n luck\u{7} "));
    assert_eq!(reply, Response::Done);
    let said = Event::Said {
        color: Some(Color::Black),
        name: "Bob".to_string(),
        text: "good luck".to_string(),
    };
    assert_eq!(events, vec![(Client::Local, said.clone()), (Client::Peer(7), said)]);
    let (_, events) = host.handle_from(Client::Local, say(&"x".repeat(500)));
    let [(_, Event::Said { color, name, text }), _] = events.as_slice() else {
        panic!("expected the words of the creator twice, got {events:?}")
    };
    assert_eq!(
        (*color, name.as_str(), text.chars().count()),
        (Some(Color::White), "Ann", 200)
    );

    // Talking changes nothing about the game, and says nothing about it.
    assert_eq!(
        snapshot(host.handle_from(Client::Peer(7), Request::GetView).0).view,
        before.view
    );
    assert!(error_of(host.handle(say(" \n "))).contains("nothing"));
    let refused = (0..10)
        .filter(|_| matches!(host.handle_from(Client::Peer(7), say("spam")).0, Response::Error { .. }))
        .count();
    assert_eq!(refused, 5, "six in a row at most, one of them was said before");
    // The other one may still talk; a stranger may not.
    assert_eq!(host.handle(say("calm down")), Response::Done);
    assert!(matches!(
        host.handle_from(Client::Peer(8), say("hi")).0,
        Response::Error { .. }
    ));
}
