//! When a bot takes a draw it is offered (roadmap 16): only from its own view.

use std::path::Path;

use chess_brain::draw::accepts_draw;
use chess_core::{Color, GameState, Move, Variant, view_for};
use chess_data::Catalog;

fn variant(id: &str) -> Variant {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    let catalog = Catalog::load(&dir).expect("the shipped data directory is valid");
    catalog.variant(id).cloned().expect("shipped variant")
}

fn takes(variant: &Variant, fen: &str, bot: Color) -> bool {
    let state = GameState::from_fen(variant, fen).expect("test FEN is valid");
    accepts_draw(variant, &view_for(variant, &state, bot))
}

#[test]
fn a_bot_takes_a_draw_when_behind_or_bare_and_refuses_when_even_or_ahead() {
    let standard = variant("standard");
    // Even at the start: no.
    let start = GameState::new(&standard);
    assert!(!accepts_draw(&standard, &view_for(&standard, &start, Color::Black)));
    // Black is a rook down: Black takes it, White does not.
    let rook_down = "4k3/pppppppp/8/8/8/8/PPPPPPPP/R3K3 w - - 0 1";
    assert!(takes(&standard, rook_down, Color::Black));
    assert!(!takes(&standard, rook_down, Color::White));
    // A bare king always takes it.
    assert!(takes(&standard, "4k3/8/8/8/8/8/8/R3K3 w - - 0 1", Color::Black));
    // An even game: only after a long game.
    let even = "4k3/4p3/8/8/8/8/4P3/4K3 w - - 0 1";
    assert!(!takes(&standard, even, Color::Black));
    let even_late = "4k3/4p3/8/8/8/8/4P3/4K3 w - - 0 60";
    assert!(takes(&standard, even_late, Color::Black));
}

#[test]
fn under_fog_only_the_enemy_pieces_in_sight_count() {
    let fog = variant("fog");
    // Material is even, but most of White's army is in the fog: what Black sees puts it ahead,
    // so it refuses. The answer comes from the view alone, so what the fog hides cannot change it.
    let mut state = GameState::new(&fog);
    for text in ["g1f3", "g8f6"] {
        state.apply(&fog, &Move::parse(text).unwrap()).unwrap();
    }
    let view = view_for(&fog, &state, Color::Black);
    assert!(!accepts_draw(&fog, &view));
    // Even a long fog game that looks even is not drawn by the bot.
    let mut long = view.clone();
    long.ply = 200;
    assert!(!accepts_draw(&fog, &long));
}
