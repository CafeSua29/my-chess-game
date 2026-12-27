//! Mates of xiangqi with a name (roadmap 49): each from the last position, for either side, and those
//! of the shipped puzzles.

use std::path::Path;

use chess_brain::patterns::{PATTERNS, mate_patterns};
use chess_core::{GameState, Move, Outcome};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// The patterns of `mv` at `fen`, which wins the game.
fn told(catalog: &Catalog, fen: &str, mv: &str) -> Vec<&'static str> {
    let variant = catalog.variant("xiangqi").expect("xiangqi");
    let mut state = GameState::from_fen(variant, fen).expect("a position");
    let mv = Move::parse(mv).expect("a move");
    state.apply(variant, &mv).expect("a legal move");
    assert!(matches!(state.outcome, Some(Outcome::Win { .. })), "{fen} {mv}");
    mate_patterns(variant, &state, &mv)
}

/// The same position with the sides exchanged.
fn exchanged(fen: &str, mv: &str) -> (String, String) {
    let mut fields = fen.split(' ');
    let rows: Vec<String> = fields
        .next()
        .unwrap()
        .split('/')
        .rev()
        .map(|row| {
            row.chars()
                .map(|ch| {
                    if ch.is_ascii_uppercase() {
                        ch.to_ascii_lowercase()
                    } else {
                        ch.to_ascii_uppercase()
                    }
                })
                .collect()
        })
        .collect();
    let mv = Move::parse(mv).unwrap();
    let turned = |square: chess_core::Square| chess_core::Square::new(square.file, 9 - square.rank);
    (
        format!("{} b - - 0 1", rows.join("/")),
        format!("{}{}", turned(mv.from), turned(mv.to)),
    )
}

#[test]
fn the_named_mates_are_told_from_the_last_position() {
    let catalog = catalog();
    for (fen, mv, wanted) in [
        ("4g4/R8/9/9/9/9/9/9/9/1R1G5 w - - 0 1", "b1b10", vec!["double_chariot"]),
        ("3aga3/9/9/9/9/4C4/9/1C7/9/3G5 w - - 0 1", "b3e3", vec!["double_cannon"]),
        (
            "4ga3/4a4/4e4/s8/3R5/4C4/9/9/9/3G5 w - - 0 1",
            "d6d10",
            vec!["iron_bolt"],
        ),
        ("2e1ga3/4a4/9/9/9/9/9/8C/9/4G4 w - - 0 1", "i3i10", vec!["smothered"]),
        ("5g3/9/9/9/9/2R6/9/9/9/4G4 w - - 0 1", "c5f5", vec!["face_to_face"]),
        ("4g4/9/4H4/9/9/C8/9/9/9/3G5 w - - 0 1", "a5e5", vec!["horse_cannon"]),
        (
            "2e1gae2/4a4/9/3H5/9/9/9/9/3R5/4G4 w - - 0 1",
            "d7c9",
            vec!["trough_horse"],
        ),
        ("3aga3/R8/9/9/4H4/9/9/9/9/3G5 w - - 0 1", "e6d8", vec!["corner_horse"]),
        ("4ga3/9/2H6/9/9/9/9/9/9/R2G5 w - - 0 1", "a1a10", vec!["angler_horse"]),
    ] {
        let found = told(&catalog, fen, mv);
        for name in &wanted {
            assert!(found.contains(name), "{fen} {mv}: {found:?} without {name}");
        }
        let (other, turned) = exchanged(fen, mv);
        assert_eq!(told(&catalog, &other, &turned), found, "{other}");
    }
}

#[test]
fn a_general_that_cannot_move_and_the_rarer_ones() {
    let catalog = catalog();
    // Nothing gives check: the side to move has no move left.
    assert_eq!(
        told(&catalog, "3g5/9/4S4/9/9/9/9/9/9/4G4 w - - 0 1", "e8e9"),
        ["stalemate"]
    );
    // The horse steps off the file of its chariot, and both give check.
    let found = told(&catalog, "3aga3/9/9/9/4H4/9/9/9/4R4/3G5 w - - 0 1", "e6d8");
    assert!(found.contains(&"discovered_horse"), "{found:?}");
    // Two soldiers hold both ways out of the palace.
    let found = told(&catalog, "4g4/3S1S3/9/9/9/9/9/9/9/R2G5 w - - 0 1", "a1a10");
    assert!(found.contains(&"two_soldiers"), "{found:?}");
}

/// Everything the app says about the mates of the data comes from here.
#[test]
fn the_puzzles_carry_the_patterns_of_their_mates() {
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").expect("xiangqi");
    let mut met: Vec<&str> = Vec::new();
    for puzzle in catalog
        .puzzles()
        .iter()
        .filter(|puzzle| puzzle.variant == "xiangqi" && !puzzle.gain)
    {
        let mut state = GameState::from_fen(variant, &puzzle.fen).expect("a position");
        for mv in &puzzle.moves {
            state.apply(variant, mv).expect("a legal move");
        }
        let last = puzzle.moves.last().expect("a move");
        let found = mate_patterns(variant, &state, last);
        let written: Vec<&str> = puzzle
            .themes
            .iter()
            .map(String::as_str)
            .filter(|theme| PATTERNS.contains(theme))
            .collect();
        assert_eq!(written, found, "{}: run chess-cli retag", puzzle.id);
        met.extend(found);
    }
    met.sort_unstable();
    met.dedup();
    assert!(met.len() >= 8, "only {met:?}");
}
