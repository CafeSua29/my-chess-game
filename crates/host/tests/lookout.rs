//! Roadmap 64: the help the UI draws for a player (threats, what a move would show, the game
//! through another player's eyes) never tells what that player's view does not.

use std::path::Path;

use chess_core::{Color, Move, PlayerView, Square};
use chess_data::Catalog;
use chess_host::protocol::{Request, Response, Snapshot};
use chess_host::{Client, Host};

const GUEST: Client = Client::Peer(1);

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn mv(text: &str) -> Move {
    Move::parse(text).expect("test move is valid")
}

fn square(name: &str) -> Square {
    Square::parse(name).expect("test square is valid")
}

fn make_move(text: &str) -> Request {
    Request::MakeMove {
        mv: mv(text),
        hold_bots: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn threats(response: Response) -> Vec<Square> {
    match response {
        Response::Threats { squares } => squares,
        other => panic!("expected threats, got {other:?}"),
    }
}

fn position(response: Response) -> PlayerView {
    match response {
        Response::Position { view, .. } => view,
        other => panic!("expected a position, got {other:?}"),
    }
}

fn is_error(response: &Response) -> bool {
    matches!(response, Response::Error { .. })
}

/// A room on `fog` where the local player has White and the guest Black, after `moves` played in
/// turn from White's first.
fn fog_room(moves: &[&str]) -> Host {
    let mut host = Host::new(catalog());
    let opened = host.handle(Request::OpenRoom {
        variant: "fog".to_string(),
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
        GUEST,
        Request::JoinRoom {
            name: "Bob".to_string(),
        },
    );
    assert!(matches!(joined, Response::Joined { .. }), "{joined:?}");
    for (index, text) in moves.iter().enumerate() {
        let client = if index % 2 == 0 { Client::Local } else { GUEST };
        let (played, _) = host.handle_from(client, make_move(text));
        assert!(!is_error(&played), "{text}: {played:?}");
    }
    host
}

#[test]
fn what_the_fog_hides_changes_no_answer() {
    // The black knight on f6 attacks the pawn on e4 from the fog; on c6 it attacks nothing.
    let mut attacked = fog_room(&["e2e4", "g8f6"]);
    let mut quiet = fog_room(&["e2e4", "b8c6"]);
    let view = |host: &mut Host| snapshot(host.handle(Request::GetView)).view;
    let white = view(&mut attacked);
    assert_eq!(white, view(&mut quiet), "White sees the same board in both games");
    let all = Request::Threats { of: None };
    assert_eq!(
        threats(attacked.handle(all.clone())),
        Vec::new(),
        "nothing in sight attacks anything"
    );
    assert_eq!(threats(quiet.handle(all)), Vec::new());
    // A square in the fog has no piece to ask about, whatever stands there.
    let knight = Request::Threats { of: Some(square("f6")) };
    assert_eq!(threats(attacked.handle(knight.clone())), threats(quiet.handle(knight)));
    for mv in &white.legal_moves {
        let foresee = Request::Foresee { mv: mv.clone() };
        assert_eq!(attacked.handle(foresee.clone()), quiet.handle(foresee), "{mv}");
    }
}

#[test]
fn a_guest_is_answered_from_their_own_view_and_a_piece_in_sight_threatens() {
    // The black pawn on d5 and the white pawn on e4 see each other.
    let mut host = fog_room(&["e2e4", "d7d5"]);
    let white = threats(host.handle(Request::Threats { of: None }));
    assert_eq!(
        white,
        vec![square("c4"), square("e4")],
        "the pawn White sees attacks both squares before it"
    );
    let (black, _) = host.handle_from(GUEST, Request::Threats { of: None });
    assert_eq!(
        threats(black),
        vec![square("d5"), square("f5")],
        "and the guest is told of the pawn they see"
    );
    let (reach, _) = host.handle_from(GUEST, Request::Threats { of: Some(square("e4")) });
    assert_eq!(
        threats(reach),
        vec![square("d5"), square("e5")],
        "the white pawn takes or steps on"
    );
    // It is White's turn: the guest has no move to look ahead with, and White has no such move.
    let (early, _) = host.handle_from(GUEST, Request::Foresee { mv: mv("d5e4") });
    assert!(is_error(&early), "{early:?}");
    assert!(is_error(&host.handle(Request::Foresee { mv: mv("e4e6") })));
    let foreseen = host.handle(Request::Foresee { mv: mv("e4d5") });
    assert!(matches!(foreseen, Response::Foresight { .. }), "{foreseen:?}");
    // Somebody who is not in the room has no view to be answered from.
    let (stranger, _) = host.handle_from(Client::Peer(7), Request::Threats { of: None });
    assert!(is_error(&stranger), "{stranger:?}");
}

#[test]
fn the_eyes_of_another_player_open_once_the_game_is_over() {
    let mut host = fog_room(&["e2e4"]);
    let (sent, _) = host.handle_from(GUEST, Request::GetView);
    let mut black_saw = snapshot(sent).view;
    black_saw.legal_moves.clear();
    let through_black = Request::GetPosition {
        turn: 1,
        eyes: Some(Color::Black),
    };
    assert!(
        is_error(&host.handle(through_black.clone())),
        "the game is still played"
    );
    let (own, _) = host.handle_from(GUEST, through_black.clone());
    assert!(is_error(&own), "not even one's own eyes: the plain request does that");
    let (resigned, _) = host.handle_from(GUEST, Request::Resign);
    assert!(!is_error(&resigned), "{resigned:?}");
    assert_eq!(
        position(host.handle(through_black)),
        black_saw,
        "what Black saw after the first turn"
    );
    // The plain request shows everything by then, and a colour nobody plays is refused.
    let truth = position(host.handle(Request::GetPosition { turn: 1, eyes: None }));
    assert_ne!(truth, black_saw);
    let nobody = host.handle(Request::GetPosition {
        turn: 1,
        eyes: Some(Color::Red),
    });
    assert!(is_error(&nobody), "{nobody:?}");
}

/// A game on `variant` against the random bot, with `human` at this computer.
fn solo(host: &mut Host, variant: &str, human: Color) -> Snapshot {
    snapshot(host.handle(Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
        human,
        bot: "random".into(),
        seed: 5,
        level: 3,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }))
}

#[test]
fn every_shipped_variant_answers_for_its_first_position() {
    let catalog = catalog();
    let games: Vec<(String, Color)> = catalog
        .variants()
        .iter()
        .map(|variant| (variant.id.clone(), variant.players()[0]))
        .collect();
    let mut host = Host::new(catalog);
    for (id, first) in games {
        let game = solo(&mut host, &id, first);
        let all = host.handle(Request::Threats { of: None });
        assert!(matches!(all, Response::Threats { .. }), "{id}: {all:?}");
        for mv in &game.view.legal_moves {
            let foreseen = host.handle(Request::Foresee { mv: mv.clone() });
            assert!(
                matches!(foreseen, Response::Foresight { .. }),
                "{id} {mv}: {foreseen:?}"
            );
        }
        // Asking changed nothing.
        assert_eq!(snapshot(host.handle(Request::GetView)).view, game.view, "{id}");
    }
}
