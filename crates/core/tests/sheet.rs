//! The piece library (roadmap 13): every piece of the catalog has a card and a movement diagram,
//! and the diagram says what the move generator says.

mod common;

use chess_core::{Square, piece_card, piece_sheet};
use common::{piece_defs, sq, tile_defs};

fn squares(list: &[Square]) -> Vec<String> {
    let mut names: Vec<String> = list.iter().map(ToString::to_string).collect();
    names.sort();
    names
}

fn names(list: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = list.iter().map(ToString::to_string).collect();
    names.sort();
    names
}

#[test]
fn every_piece_of_the_catalog_has_a_card_and_a_sheet() {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    for piece in &pieces {
        let card = piece_card(&pieces, &tiles, &piece.id).unwrap_or_else(|error| panic!("{}: {error}", piece.id));
        assert_eq!(card.info.id, piece.id);
        assert!(
            card.related.iter().all(|other| !other.id.starts_with("sheet_")),
            "{}",
            piece.id
        );
        let sheet = piece_sheet(&pieces, &tiles, &piece.id).unwrap_or_else(|error| panic!("{}: {error}", piece.id));
        assert_eq!(sheet.card, card);
        assert_eq!(sheet.origin.file, sheet.size / 2);
        assert!(sheet.size % 2 == 1 && sheet.size >= 9);
        let reaches_somewhere = !sheet.moves.is_empty()
            || !sheet.captures.is_empty()
            || !sheet.screen_moves.is_empty()
            || !sheet.screen_captures.is_empty();
        // Pieces that move only on the edge, by swapping, by copying, or not at all show nothing.
        let quiet = piece.immobile
            || piece.copies.is_some()
            || piece
                .moves
                .iter()
                .all(|rule| matches!(rule.kind, chess_core::MoveKind::Edge | chess_core::MoveKind::Swap));
        assert!(reaches_somewhere || quiet, "{} shows no move at all", piece.id);
    }
}

#[test]
fn a_long_leaper_gets_a_board_large_enough() {
    let sheet = piece_sheet(&piece_defs(), &tile_defs(), "flamingo").expect("flamingo sheet");
    assert_eq!(sheet.size, 15);
    assert_eq!(sheet.moves.len(), 8);
}

#[test]
fn a_knight_reaches_its_eight_squares_and_takes_on_them() {
    let sheet = piece_sheet(&piece_defs(), &tile_defs(), "knight").expect("knight sheet");
    let expected = names(&["d7", "f7", "c6", "g6", "c4", "g4", "d3", "f3"]);
    assert_eq!(squares(&sheet.moves), expected);
    assert_eq!(squares(&sheet.captures), expected);
    assert!(sheet.first_moves.is_empty() && sheet.screen_moves.is_empty() && sheet.landings.is_empty());
}

#[test]
fn a_pawn_steps_twice_only_at_first_and_takes_diagonally() {
    let sheet = piece_sheet(&piece_defs(), &tile_defs(), "pawn").expect("pawn sheet");
    assert_eq!(squares(&sheet.moves), names(&["e6"]));
    assert_eq!(squares(&sheet.first_moves), names(&["e7"]));
    assert_eq!(squares(&sheet.captures), names(&["d6", "f6"]));
    assert!(sheet.card.info.promotes_to.contains(&"queen".to_string()));
    assert!(sheet.card.related.iter().any(|piece| piece.id == "queen"));
}

#[test]
fn a_cannon_needs_a_screen_to_capture() {
    let sheet = piece_sheet(&piece_defs(), &tile_defs(), "cannon").expect("cannon sheet");
    assert!(sheet.captures.is_empty());
    assert_eq!(sheet.moves.len(), 16);
    assert!(sheet.screen_captures.contains(&sq("e7")) && sheet.screen_captures.contains(&sq("a5")));
    assert!(
        !sheet.screen_captures.contains(&sq("e6")),
        "no room for a screen next to the cannon"
    );
}

#[test]
fn a_checker_takes_by_jumping_over_the_piece() {
    let sheet = piece_sheet(&piece_defs(), &tile_defs(), "checker").expect("checker sheet");
    assert_eq!(squares(&sheet.moves), names(&["d6", "f6"]));
    assert_eq!(squares(&sheet.captures), names(&["d4", "d6", "f4", "f6"]));
    assert_eq!(squares(&sheet.landings), names(&["c3", "c7", "g3", "g7"]));
}

#[test]
fn zone_limits_are_left_to_the_words() {
    let sheet = piece_sheet(&piece_defs(), &tile_defs(), "advisor").expect("advisor sheet");
    assert_eq!(squares(&sheet.moves), names(&["d4", "d6", "f4", "f6"]));
    let rule = sheet.card.info.moves.first().expect("advisor has a rule");
    assert_eq!(
        rule.to_zone, "palace",
        "the words still name the zone the diagram leaves out"
    );
}
