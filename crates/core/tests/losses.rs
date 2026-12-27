//! Roadmap 03: the view tells a player where their pieces were taken since their last turn
//! (`PlayerView::lost`). They see their own pieces anyway, so this must never say more than that.

mod common;

use chess_core::{Color, GameState, Square, Variant, VariantDef, view_for};
use common::{build, custom, play, sq, variant};

fn lost(variant: &Variant, state: &GameState, color: Color) -> Vec<Square> {
    view_for(variant, state, color).lost
}

fn squares(names: &[&str]) -> Vec<Square> {
    names.iter().map(|name| sq(name)).collect()
}

/// An 8-file position with the chess pieces and the pieces of a turn with several moves: A reaver
/// (one more move after its first capture), Z marauder (three steps a turn). Optionally a bomb on
/// d4.
fn several_moves(setup: &[&str], bomb: bool) -> Variant {
    let mut def = VariantDef {
        id: "losses".to_string(),
        name: "Losses".to_string(),
        description: "Test position".to_string(),
        width: 8,
        height: u8::try_from(setup.len()).expect("test setups are small"),
        pieces: [
            "pawn", "knight", "bishop", "rook", "queen", "king", "reaver", "marauder",
        ]
        .map(String::from)
        .to_vec(),
        fog: false,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: setup.iter().map(|row| row.to_string()).collect(),
        ..VariantDef::default()
    };
    if bomb {
        def.tiles = vec!["bomb".to_string()];
        def.map = ["8", "8", "8", "8", "3*4", "8", "8", "8"].map(String::from).to_vec();
    }
    build(&def)
}

#[test]
fn the_view_says_where_your_pieces_were_taken() {
    let variant = variant("open");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "d7d5", "e4d5"]);
    assert_eq!(lost(&variant, &state, Color::Black), squares(&["d5"]));
    assert_eq!(lost(&variant, &state, Color::White), squares(&[]));
    play(&variant, &mut state, &["d8d5"]);
    assert_eq!(lost(&variant, &state, Color::White), squares(&["d5"]));
    // Once Black has moved again, the loss is old news.
    assert_eq!(lost(&variant, &state, Color::Black), squares(&[]));
    play(&variant, &mut state, &["g1f3"]);
    assert_eq!(lost(&variant, &state, Color::Black), squares(&[]));
    assert_eq!(lost(&variant, &state, Color::White), squares(&[]));
}

#[test]
fn a_pawn_taken_en_passant_is_lost_on_its_own_square() {
    let variant = variant("standard");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "a7a6", "e4e5", "d7d5", "e5d6"]);
    assert_eq!(lost(&variant, &state, Color::Black), squares(&["d5"]));
}

#[test]
fn a_turn_of_several_moves_lists_every_loss_in_order() {
    // The black marauder takes d5 and d4 in one turn; the white reaver then takes f7 and must go
    // on.
    let variant = several_moves(&["7k", "5p2", "3z1A2", "3N4", "3N4", "8", "8", "K7"], false);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a2", "d6d5"]);
    // The turn is not over, but the piece is already gone.
    assert_eq!(lost(&variant, &state, Color::White), squares(&["d5"]));
    play(&variant, &mut state, &["d5d4", "d4d4*stop"]);
    assert_eq!(lost(&variant, &state, Color::White), squares(&["d5", "d4"]));
    play(&variant, &mut state, &["f6f7"]);
    // In the middle of its own turn White still sees what it lost before.
    assert!(view_for(&variant, &state, Color::White).continuation.is_some());
    assert_eq!(lost(&variant, &state, Color::White), squares(&["d5", "d4"]));
    assert_eq!(lost(&variant, &state, Color::Black), squares(&["f7"]));
    play(&variant, &mut state, &["f7f6"]);
    assert_eq!(lost(&variant, &state, Color::Black), squares(&["f7"]));
    assert_eq!(lost(&variant, &state, Color::White), squares(&[]));
}

#[test]
fn pieces_blown_up_by_the_enemy_are_lost_too() {
    let variant = several_moves(&["7k", "8", "8", "2p5", "4n3", "2B5", "8", "K2R4"], true);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d1d4"]);
    let mut black = lost(&variant, &state, Color::Black);
    black.sort_by_key(|square| (square.rank, square.file));
    assert_eq!(black, squares(&["e4", "c5"]));
    // The mover blew up its own bishop and rook: it knows, the list is about the enemy's doing.
    assert_eq!(lost(&variant, &state, Color::White), squares(&[]));
}

#[test]
fn a_loss_does_not_tell_what_took_the_piece_in_the_fog() {
    // A rook from e8 or a bishop from b7 takes the knight on e4; White sees neither, before or after.
    let views: Vec<_> = [
        (["4r2k", "8", "8", "8", "4N3", "8", "8", "K7"], "e8e4"),
        (["7k", "1b6", "8", "8", "4N3", "8", "8", "K7"], "b7e4"),
    ]
    .into_iter()
    .map(|(setup, capture)| {
        let variant = custom(true, &setup);
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["a1a2", capture]);
        view_for(&variant, &state, Color::White)
    })
    .collect();
    assert_eq!(views[0], views[1]);
    assert_eq!(views[0].lost, squares(&["e4"]));
}
