//! Roadmap 45: the bots in duck chess, Racing Kings and Horde. As in `new_rules.rs` every test gives a
//! position where not knowing the rule picks another move.

use std::path::Path;

use chess_brain::arena::play_match;
use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain, GreedyBrain, RandomBrain};
use chess_core::{Color, GameState, Move, Outcome, Variant, WinReason, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn from_fen<'a>(catalog: &'a Catalog, id: &str, fen: &str) -> (&'a Variant, GameState) {
    let variant = catalog.variant(id).expect("catalog variant");
    let state = GameState::from_fen(variant, fen).unwrap_or_else(|error| panic!("{id}, {fen}: {error}"));
    (variant, state)
}

/// Lets `brain` play its whole turn, the duck as well.
fn turn(brain: &mut dyn Brain, variant: &Variant, state: &mut GameState) -> Vec<Move> {
    let mover = state.to_move;
    let mut moves = Vec::new();
    while state.outcome.is_none() && state.to_move == mover {
        let mv = brain
            .choose_move(variant, &view_for(variant, state, mover))
            .expect("a move");
        state.apply(variant, &mv).expect("the bot plays legal moves");
        moves.push(mv);
    }
    moves
}

/// A greedy bot and a searching one.
fn both(seed: u64) -> [Box<dyn Brain>; 2] {
    [
        Box::new(GreedyBrain::new(seed)),
        Box::new(AlphaBetaBrain::with_limits(seed, Limits::nodes(20_000))),
    ]
}

#[test]
fn the_bots_take_a_king_in_duck_chess() {
    let catalog = catalog();
    for seed in 0..3 {
        for mut brain in both(seed) {
            // The queen is there to be taken as well.
            let (variant, mut state) = from_fen(&catalog, "duck", "3qk3/8/8/8/8/8/8/3QR1K1 w - - 0 1");
            let moves = turn(brain.as_mut(), variant, &mut state);
            assert_eq!(moves, [Move::parse("e1e8").unwrap()]);
            assert_eq!(
                state.outcome,
                Some(Outcome::Win {
                    winner: Color::White,
                    reason: WinReason::RoyalCaptured
                })
            );
        }
    }
}

#[test]
fn the_duck_stands_between_the_king_and_the_rook() {
    // White takes the queen, and the duck closes the file on which the rook looks at the king.
    let catalog = catalog();
    for seed in 0..3 {
        let (variant, mut state) = from_fen(&catalog, "duck", "4r2k/8/8/q7/8/8/8/R3K3 w - - 0 1");
        let mut brain = AlphaBetaBrain::with_limits(seed, Limits::nodes(40_000));
        let moves = turn(&mut brain, variant, &mut state);
        assert_eq!((moves.len(), moves[0].to_string().as_str()), (2, "a1a5"), "{moves:?}");
        let duck = moves[1].to;
        assert!(duck.file == 4 && (1..7).contains(&duck.rank), "the duck went to {duck}");
    }
}

#[test]
fn the_bots_run_to_the_last_rank() {
    let catalog = catalog();
    for seed in 0..3 {
        for mut brain in both(seed) {
            // Black is one step away, and may take a queen instead.
            let (variant, mut state) = from_fen(&catalog, "racing-kings", "8/7k/8/8/8/K7/8/Q6r b - - 0 1");
            turn(brain.as_mut(), variant, &mut state);
            assert_eq!(
                state.outcome,
                Some(Outcome::Win {
                    winner: Color::Black,
                    reason: WinReason::Goal
                })
            );
        }
    }
}

#[test]
fn searching_beats_chance_in_the_three_of_them() {
    let catalog = catalog();
    for id in ["duck", "racing-kings", "horde"] {
        let variant = catalog.variant(id).unwrap();
        let result = play_match(
            variant,
            8,
            1,
            &|seed| Box::new(AlphaBetaBrain::with_limits(seed, Limits::nodes(1_500))),
            &|seed| Box::new(RandomBrain::new(seed)),
            &mut |_| {},
        );
        assert!(result.score_rate() >= 0.75, "{id}: {}", result.score_rate());
    }
}
