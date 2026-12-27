//! The seeing bot behind the hidden level "Unfair" (roadmap 14): legal moves only, repeatable,
//! and it gains from seeing through the fog.

use std::path::Path;

use chess_brain::search::Limits;
use chess_brain::seer::{SeeingSearch, Seer};
use chess_brain::{AlphaBetaBrain, Brain};
use chess_core::{Color, GameState, Outcome, Variant, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// Plays the seer against a brain that sees only its view, both on the same node budget.
/// Panics when the seer picks a move the host would refuse.
fn play(variant: &Variant, seer_color: Color, seed: u64, nodes: u64) -> GameState {
    let mut seer = SeeingSearch::with_limits(seed, Limits::nodes(nodes));
    let mut brain = AlphaBetaBrain::with_limits(seed + 1, Limits::nodes(nodes));
    let mut state = GameState::new(variant);
    while state.outcome.is_none() {
        let mover = state.to_move;
        if mover == seer_color {
            let legal = state.legal_moves(variant);
            let mv = seer
                .choose_move(variant, &state)
                .expect("the game is not over, so there is a move");
            assert!(
                legal.contains(&mv),
                "{}: the seer chose {mv:?}, not in its list",
                variant.id
            );
            state.apply(variant, &mv).expect("a move from the list is accepted");
        } else {
            let view = view_for(variant, &state, mover);
            let played = brain
                .choose_move(variant, &view)
                .is_some_and(|mv| state.apply(variant, &mv).is_ok());
            if !played {
                state.resign(variant, mover).expect("the game is running");
            }
        }
    }
    state
}

#[test]
fn the_seer_plays_legal_moves_the_same_way_each_time() {
    let catalog = catalog();
    // Ambush and the chaos map; plain fog is played by the next test.
    for (id, color) in [("ambush-fog", Color::White), ("chaos-fog", Color::Black)] {
        let variant = catalog.variant(id).unwrap();
        let first = play(variant, color, 3, 300);
        assert!(first.outcome.is_some(), "{id}: the game should end");
        let again = play(variant, color, 3, 300);
        assert_eq!((first.outcome, first.ply), (again.outcome, again.ply), "{id}");
    }
    let seer = SeeingSearch::new(1);
    assert_eq!(seer.id(), "alphabeta", "the interface shows it as the ordinary search");
}

#[test]
fn seeing_through_the_fog_wins_more_than_it_loses() {
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let (mut wins, mut losses) = (0, 0);
    for seed in 0..8u64 {
        let color = if seed % 2 == 0 { Color::White } else { Color::Black };
        match play(variant, color, seed * 10, 2_000).outcome {
            Some(Outcome::Win { winner, .. }) if winner == color => wins += 1,
            Some(Outcome::Win { .. }) => losses += 1,
            _ => {}
        }
    }
    assert!(wins > losses * 2, "the seer won {wins} and lost {losses} of 8 games");
}
