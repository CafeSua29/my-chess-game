//! `GameState::to_fen` over the shipped variants (roadmap 28): what it writes, `from_fen` reads back
//! as the same position.

use std::path::Path;

use chess_core::{GameState, Move, Rng};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn texts(moves: &[Move]) -> Vec<String> {
    let mut out: Vec<String> = moves.iter().map(ToString::to_string).collect();
    out.sort();
    out
}

#[test]
fn the_start_of_chess_is_written_as_everybody_writes_it() {
    let catalog = catalog();
    let standard = catalog.variant("standard").expect("standard");
    let mut state = GameState::new(standard);
    assert_eq!(
        state.to_fen(standard).as_deref(),
        Some("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
    );
    for (played, fen) in [
        ("e2e4", "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"),
        ("g8f6", "rnbqkb1r/pppppppp/5n2/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 1 2"),
        ("e1e2", "rnbqkb1r/pppppppp/5n2/8/4P3/8/PPPPKPPP/RNBQ1BNR b kq - 2 2"),
        ("h8g8", "rnbqkbr1/pppppppp/5n2/8/4P3/8/PPPPKPPP/RNBQ1BNR w q - 3 3"),
    ] {
        state
            .apply(standard, &Move::parse(played).expect("a move"))
            .expect("legal");
        assert_eq!(state.to_fen(standard).as_deref(), Some(fen), "after {played}");
    }
}

/// Random games of every variant with a FEN: the text is read back as a position with the same text.
/// In the games chess players write down it also has the same moves.
#[test]
fn what_is_written_is_read_back() {
    let catalog = catalog();
    let plain = [
        "standard",
        "open",
        "crazyhouse",
        "atomic",
        "three-check",
        "hill",
        "xiangqi",
        "makruk",
        "shatranj",
        "capablanca",
        "courier",
        "minishogi",
        "shogi",
    ];
    let mut written = 0;
    for variant in catalog.variants() {
        let mut rng = Rng::new(28);
        let mut state = GameState::new(variant);
        for ply in 0..40 {
            if state.outcome.is_some() {
                break;
            }
            let moves = state.legal_moves(variant);
            if ply % 4 == 0
                && let Some(fen) = state.to_fen(variant)
            {
                let read = GameState::from_fen(variant, &fen)
                    .unwrap_or_else(|error| panic!("{}: '{fen}': {error}", variant.id));
                assert_eq!(read.to_fen(variant).as_deref(), Some(fen.as_str()), "{}", variant.id);
                assert_eq!(read.to_move, state.to_move, "{}: '{fen}'", variant.id);
                if plain.contains(&variant.id.as_str()) {
                    assert_eq!(
                        texts(&read.legal_moves(variant)),
                        texts(&moves),
                        "{}: '{fen}'",
                        variant.id
                    );
                    written += 1;
                }
            }
            state
                .apply(variant, &moves[rng.index(moves.len())])
                .expect("a legal move");
        }
    }
    assert!(written > 100, "only {written} positions were written");
}
