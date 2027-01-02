//! What the UI draws to help a player (roadmap 64) is worked out from that player's view alone.

use std::path::Path;

use chess_brain::lookout::{foresee, reach, threats};
use chess_core::{Color, GameState, Move, PlayerView, Square, Variant, ViewCell, view_for};
use chess_data::Catalog;

fn variant(id: &str) -> Variant {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    let catalog = Catalog::load(&dir).expect("the shipped data directory is valid");
    catalog.variant(id).cloned().expect("shipped variant")
}

fn square(name: &str) -> Square {
    Square::parse(name).expect("test square is valid")
}

fn squares(names: &str) -> Vec<Square> {
    names.split_whitespace().map(square).collect()
}

fn mv(text: &str) -> Move {
    Move::parse(text).expect("test move is valid")
}

/// The squares `view` shows, as a list of flags.
fn in_sight(view: &PlayerView) -> Vec<bool> {
    view.cells.iter().map(|cell| *cell != ViewCell::Fog).collect()
}

// White: king e1, rook e2. Black: rook e8, king a8.
const PINNED_ROOK: &str = "k3r3/8/8/8/8/8/4R3/4K3 w - - 0 1";

#[test]
fn the_enemy_pieces_in_sight_threaten_the_squares_they_could_take_on() {
    let open = variant("open");
    let state = GameState::from_fen(&open, PINNED_ROOK).expect("test FEN is valid");
    let view = view_for(&open, &state, Color::White);
    let danger = threats(&open, &view).expect("both kings are in sight");
    // The rook's file down to the piece that stops it, its rank, and the squares next to the king.
    for name in ["e2", "e5", "e7", "f8", "h8", "b8", "a7", "b7"] {
        assert!(danger.contains(&square(name)), "{name} is attacked");
    }
    // Behind the white rook, far from everything, and the enemy's own squares.
    for name in ["e1", "a1", "h1", "d4", "e8", "a8"] {
        assert!(!danger.contains(&square(name)), "{name} is not attacked");
    }
}

#[test]
fn one_enemy_piece_reaches_what_its_moves_reach_on_the_board_in_sight() {
    let open = variant("open");
    let state = GameState::from_fen(&open, PINNED_ROOK).expect("test FEN is valid");
    let view = view_for(&open, &state, Color::White);
    let rook = reach(&open, &view, square("e8")).expect("both kings are in sight");
    assert_eq!(
        rook,
        squares("e2 e3 e4 e5 e6 e7 b8 c8 d8 f8 g8 h8"),
        "up to the white rook it takes, and along the back rank up to its own king"
    );
    assert!(reach(&open, &view, square("d4")).expect("as above").is_empty());
}

#[test]
fn a_move_that_uncovers_a_royal_piece_names_who_could_take_it() {
    let open = variant("open");
    let state = GameState::from_fen(&open, PINNED_ROOK).expect("test FEN is valid");
    let view = view_for(&open, &state, Color::White);
    let aside = foresee(&open, &view, &mv("e2a2")).expect("both kings are in sight");
    assert_eq!(aside.exposed, squares("e8"), "the rook left the file of its king");
    let ahead = foresee(&open, &view, &mv("e2e5")).expect("as above");
    assert!(ahead.exposed.is_empty(), "the rook still covers its king");
    // Nothing is hidden here, so no move shows or hides a square.
    assert!(aside.gains.is_empty() && aside.losses.is_empty());
}

#[test]
fn with_nothing_in_the_way_a_move_shows_what_it_was_foreseen_to_show() {
    let fog = variant("fog");
    let mut state = GameState::new(&fog);
    // Black only shuffles a knight that no white piece comes to see.
    let turns = [("e2e4", "g8f6"), ("d2d4", "f6g8"), ("g1f3", "g8f6"), ("b1c3", "f6g8")];
    for (text, answer) in turns {
        let before = view_for(&fog, &state, Color::White);
        let foreseen = foresee(&fog, &before, &mv(text)).expect("the fog variant needs no royal piece in sight");
        state.apply(&fog, &mv(text)).expect("test move is legal");
        let after = view_for(&fog, &state, Color::White);
        let (seen, sees) = (in_sight(&before), in_sight(&after));
        let changed = |gained: bool| -> Vec<Square> {
            (0..seen.len())
                .filter(|&index| sees[index] == gained && seen[index] != gained)
                .map(|index| Square {
                    file: u8::try_from(index % usize::from(before.width)).expect("a board is at most 16 wide"),
                    rank: u8::try_from(index / usize::from(before.width)).expect("a board is at most 16 high"),
                })
                .collect()
        };
        assert_eq!(foreseen.gains, changed(true), "squares {text} brings into sight");
        assert_eq!(foreseen.losses, changed(false), "squares {text} gives up");
        state.apply(&fog, &mv(answer)).expect("test move is legal");
    }
}

#[test]
fn what_stands_in_the_fog_is_no_threat_and_an_action_in_place_foresees_nothing() {
    let fog = variant("fog");
    let state = GameState::new(&fog);
    let view = view_for(&fog, &state, Color::White);
    assert!(threats(&fog, &view).expect("no royal piece is needed").is_empty());
    let ambush = variant("ambush-fog");
    let state = GameState::new(&ambush);
    let view = view_for(&ambush, &state, Color::White);
    let hide = view
        .legal_moves
        .iter()
        .find(|mv| mv.is_in_place())
        .expect("the ambush variant starts with an ambush to lay");
    assert_eq!(foresee(&ambush, &view, hide).expect("as above"), Default::default());
}
