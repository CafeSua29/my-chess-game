//! The shipped puzzles (roadmap 28), played out by the rules.

use std::path::Path;

use chess_core::{GameState, Outcome};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// That no other first move wins as fast, and that the defence is the best one, is what
/// `chess_brain::mate` worked out when the files were made; `brain/tests/mate.rs` checks a sample.
#[test]
fn every_puzzle_is_solved_by_its_line() {
    let catalog = catalog();
    assert!(
        catalog.puzzles().len() >= 200,
        "only {} puzzles",
        catalog.puzzles().len()
    );
    for puzzle in catalog.puzzles() {
        let id = &puzzle.id;
        let variant = catalog.variant(&puzzle.variant).expect("the variant of a puzzle");
        let mut state = GameState::from_fen(variant, &puzzle.fen).unwrap_or_else(|error| panic!("{id}: {error}"));
        let solver = state.to_move;
        assert!(state.outcome.is_none(), "{id}: the game is over at the start");
        assert_eq!(state.to_fen(variant).as_deref(), Some(puzzle.fen.as_str()), "{id}");
        let mut turns = 1;
        for mv in &puzzle.moves {
            assert!(state.outcome.is_none(), "{id}: over before {mv}");
            let theirs = !variant.same_side(state.to_move, solver);
            assert!(state.legal_moves(variant).contains(mv), "{id}: {mv} is not legal");
            state
                .apply(variant, mv)
                .unwrap_or_else(|error| panic!("{id}: {mv}: {error}"));
            turns += u32::from(theirs && variant.same_side(state.to_move, solver));
        }
        assert_eq!(turns, puzzle.mate, "{id}: the turns of the solver");
        // A puzzle that wins something (roadmap 47) stops while the game goes on, and so does one of two
        // teams, where the king is lost but not taken yet: `shipped_puzzles_have_one_solution` looks at it.
        assert!(
            if puzzle.gain || variant.teams {
                state.outcome.is_none()
            } else {
                matches!(&state.outcome, Some(Outcome::Win { winner, .. }) if *winner == solver)
            },
            "{id}: the line ends with {:?}",
            state.outcome
        );
        assert!((300..=3000).contains(&puzzle.rating), "{id}: rating {}", puzzle.rating);
        assert!((1..=4).contains(&puzzle.mate), "{id}: a win in {}", puzzle.mate);
    }
}

/// The page shows one card per kind of chess: the games of the first setup step.
#[test]
fn there_are_puzzles_for_the_well_known_games() {
    let catalog = catalog();
    for id in ["standard", "xiangqi", "shogi"] {
        let count = catalog.puzzles().iter().filter(|puzzle| puzzle.variant == id).count();
        assert!(count >= 30, "only {count} puzzles of {id}");
    }
}
