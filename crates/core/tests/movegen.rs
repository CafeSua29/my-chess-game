mod common;

use chess_core::{Board, Color, GameState, Move, Piece, Rng, Square, Variant, movegen, perft};
use common::{VARIANT_IDS, custom, mv, play, sq, variant};

#[test]
fn perft_on_open_matches_the_verified_numbers() {
    let variant = variant("open");
    let state = GameState::new(&variant);
    assert_eq!(perft(&variant, &state, 1), 20);
    assert_eq!(perft(&variant, &state, 2), 400);
    assert_eq!(perft(&variant, &state, 3), 8902);
    // Not 197281 as in standard chess: there is no check under capture_royal.
    assert_eq!(perft(&variant, &state, 4), 197_742);
}

#[test]
fn overlapping_rules_do_not_duplicate_moves() {
    let variant = variant("open");
    let state = GameState::new(&variant);
    // The one-step and two-step pawn rules both reach e3; it must be listed once.
    let from_e2 = movegen::moves_from(&variant, &state.board, sq("e2"));
    assert_eq!(from_e2, vec![mv("e2e3"), mv("e2e4")]);
    assert_eq!(movegen::moves_for(&variant, &state.board, Color::White).len(), 20);
    assert_eq!(movegen::moves_for(&variant, &state.board, Color::Black).len(), 20);
}

#[test]
fn dragon_and_mage_on_an_empty_board() {
    let variant = variant("fantasy-fog");
    for (id, expected) in [("dragon", 35), ("mage", 21), ("queen", 27), ("knight", 8)] {
        let mut board = Board::empty(8, 8);
        let kind = variant.kind_by_id(id).unwrap();
        board.set(sq("d4"), Some(Piece::new(Color::White, kind)));
        assert_eq!(
            movegen::moves_from(&variant, &board, sq("d4")).len(),
            expected,
            "{id} on d4"
        );
    }
}

#[test]
fn scout_on_an_empty_board() {
    let variant = variant("ambush-fog");
    let kind = variant.kind_by_id("scout").unwrap();
    assert_eq!(variant.kind(kind).detect, 2);
    let mut board = Board::empty(8, 8);
    board.set(sq("d4"), Some(Piece::new(Color::White, kind)));
    // Up to two squares in each of the eight directions.
    assert_eq!(movegen::moves_from(&variant, &board, sq("d4")).len(), 16);
    board.set(sq("a1"), Some(Piece::new(Color::White, kind)));
    assert_eq!(movegen::moves_from(&variant, &board, sq("a1")).len(), 6);
}

#[test]
fn empty_or_off_board_squares_have_no_moves() {
    let variant = variant("open");
    let state = GameState::new(&variant);
    assert!(movegen::moves_from(&variant, &state.board, sq("e4")).is_empty());
    assert!(movegen::moves_from(&variant, &state.board, sq("p16")).is_empty());
}

#[test]
fn blocked_pawn_cannot_push() {
    let variant = custom(false, &["7k", "8", "8", "8", "8", "4n3", "4P3", "7K"]);
    let state = GameState::new(&variant);
    assert!(movegen::moves_from(&variant, &state.board, sq("e2")).is_empty());

    // Blocked on the second square only: the single step remains.
    let variant = custom(false, &["7k", "8", "8", "8", "4n3", "8", "4P3", "7K"]);
    let state = GameState::new(&variant);
    assert_eq!(movegen::moves_from(&variant, &state.board, sq("e2")), vec![mv("e2e3")]);
}

#[test]
fn pawn_captures_diagonally_only() {
    let variant = custom(false, &["7k", "8", "8", "8", "8", "3nnn2", "4P3", "7K"]);
    let state = GameState::new(&variant);
    assert_eq!(
        movegen::moves_from(&variant, &state.board, sq("e2")),
        vec![mv("e2f3"), mv("e2d3")]
    );
}

#[test]
fn moved_pawn_cannot_double_step() {
    let variant = variant("open");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e3", "a7a6"]);
    assert_eq!(movegen::moves_from(&variant, &state.board, sq("e3")), vec![mv("e3e4")]);
    // An untouched pawn still has both.
    assert_eq!(movegen::moves_from(&variant, &state.board, sq("d2")).len(), 2);
}

#[test]
fn black_moves_down_the_board() {
    let variant = variant("open");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4"]);
    assert_eq!(
        movegen::moves_from(&variant, &state.board, sq("e7")),
        vec![mv("e7e6"), mv("e7e5")]
    );
}

#[test]
fn promotion_offers_every_choice() {
    let variant = custom(false, &["7k", "4P3", "8", "8", "8", "8", "8", "7K"]);
    let mut state = GameState::new(&variant);
    let moves = movegen::moves_from(&variant, &state.board, sq("e7"));
    assert_eq!(
        moves,
        vec![mv("e7e8=queen"), mv("e7e8=rook"), mv("e7e8=bishop"), mv("e7e8=knight")]
    );

    assert!(
        state.apply(&variant, &mv("e7e8")).is_err(),
        "promotion piece is mandatory"
    );
    assert!(
        state.apply(&variant, &mv("e7e8=king")).is_err(),
        "king is not a promotion choice"
    );
    assert_eq!(state.ply, 0, "rejected moves leave the state untouched");

    state.apply(&variant, &mv("e7e8=knight")).unwrap();
    let promoted = state.board.get(sq("e8")).unwrap();
    assert_eq!(variant.kind(promoted.kind).id, "knight");
    assert_eq!(promoted.color, Color::White);
    assert!(state.board.get(sq("e7")).is_none());
}

#[test]
fn black_promotes_on_the_first_rank() {
    let variant = custom(false, &["7k", "8", "8", "8", "8", "8", "p7", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2"]);
    assert_eq!(movegen::moves_from(&variant, &state.board, sq("a2")).len(), 4);
    play(&variant, &mut state, &["a2a1=queen"]);
    assert_eq!(variant.kind(state.board.get(sq("a1")).unwrap().kind).id, "queen");
}

#[test]
fn sliders_stop_at_the_first_piece() {
    let variant = custom(false, &["7k", "8", "8", "n7", "8", "P7", "8", "R6K"]);
    let state = GameState::new(&variant);
    // Up the file: a2 only (own pawn on a3). Along the rank: b1..g1 (own king on h1).
    let moves = movegen::moves_from(&variant, &state.board, sq("a1"));
    assert_eq!(moves.len(), 7);
    assert!(moves.contains(&mv("a1a2")) && !moves.contains(&mv("a1a3")));
}

/// A few positions of each variant: every tenth ply of a random game, up to ply 60.
fn sample_positions(variant: &Variant, seed: u64) -> Vec<GameState> {
    let mut rng = Rng::new(seed);
    let mut state = GameState::new(variant);
    let mut out = vec![state.clone()];
    while state.outcome.is_none() && state.ply < 60 {
        let moves = state.legal_moves(variant);
        let choice = moves[rng.index(moves.len())].clone();
        state.apply(variant, &choice).expect("generated moves are legal");
        if state.ply % 10 == 0 && state.pending.is_none() {
            out.push(state.clone());
        }
    }
    out
}

/// The square of the enemy piece `mv` takes on `board`, found by playing it: where an enemy piece
/// stood before and none stands after. This covers every way of capturing: landing on the piece
/// (through a portal too), jumping over it, shooting it from where it stands or going back.
fn taken(variant: &Variant, board: &Board, mv: &Move) -> Option<Square> {
    if mv.is_in_place() {
        return None;
    }
    let mover = board.get(mv.from)?.color;
    let mut after = board.clone();
    movegen::play(variant, &mut after, mv).ok()??;
    board.squares().find(|&square| {
        board.get(square).is_some_and(|piece| piece.color != mover)
            && after.get(square).is_none_or(|piece| piece.color == mover)
    })
}

/// `takeable` walks each piece once instead of asking `is_attacked` of every square: both must say
/// the same of every enemy piece, whoever takes it.
#[test]
fn what_can_be_taken_agrees_with_the_attack_tests() {
    for id in VARIANT_IDS {
        let variant = variant(id);
        for state in sample_positions(&variant, 7) {
            let board = &state.board;
            for &by in variant.players() {
                let takeable = movegen::takeable(&variant, board, by);
                for square in board.squares() {
                    let expected = board.get(square).is_some_and(|piece| piece.color != by)
                        && movegen::is_attacked(&variant, board, square, by);
                    assert_eq!(
                        takeable[board.index(square)],
                        expected,
                        "{id}, ply {}, {square} by {by:?}",
                        state.ply
                    );
                }
            }
        }
    }
}

#[test]
fn captures_for_lists_the_captures_and_promotions_of_moves_for_in_order() {
    for id in VARIANT_IDS {
        let variant = variant(id);
        for state in sample_positions(&variant, 3) {
            for color in [Color::White, Color::Black] {
                let board = &state.board;
                let expected: Vec<Move> = movegen::moves_for(&variant, board, color)
                    .into_iter()
                    .filter(|mv| taken(&variant, board, mv).is_some() || mv.promotion.is_some())
                    .collect();
                assert_eq!(
                    movegen::captures_for(&variant, board, color),
                    expected,
                    "{id}, ply {}, {color:?}",
                    state.ply
                );
            }
        }
    }
}

/// `is_attacked` skips the pieces too far away to capture (`capture_reach`): it must still agree
/// with every move list, the square holding an enemy royal piece when it is empty.
#[test]
fn attack_tests_agree_with_the_moves_onto_a_royal_piece() {
    for id in VARIANT_IDS {
        let variant = variant(id);
        for state in sample_positions(&variant, 5) {
            for by in [Color::White, Color::Black] {
                let board = &state.board;
                let Some(royal) = board
                    .pieces()
                    .map(|(_, piece)| piece)
                    .find(|piece| piece.color != by && variant.kind(piece.kind).royal)
                else {
                    continue;
                };
                let kind = variant.kind(royal.kind);
                if kind.only_royal_captures || kind.warded {
                    continue;
                }
                let reaches = |board: &Board, target: Square| {
                    movegen::moves_for(&variant, board, by)
                        .iter()
                        .any(|mv| taken(&variant, board, mv) == Some(target))
                };
                // Occupied squares share one move list; empty ones each get a royal piece.
                let occupied: Vec<Square> = board.pieces().map(|(square, _)| square).collect();
                let on_board = movegen::moves_for(&variant, board, by);
                for &target in &occupied {
                    let expected = board.get(target).is_some_and(|piece| piece.color != by)
                        && on_board.iter().any(|mv| taken(&variant, board, mv) == Some(target));
                    assert_eq!(
                        movegen::is_attacked(&variant, board, target, by),
                        expected,
                        "{id}, ply {}, {target} by {by:?}",
                        state.ply
                    );
                }
                for target in board.squares().filter(|square| board.get(*square).is_none()).step_by(7) {
                    let mut with_royal = board.clone();
                    with_royal.set(target, Some(Piece::new(by.opposite(), royal.kind)));
                    assert_eq!(
                        movegen::is_attacked(&variant, board, target, by),
                        reaches(&with_royal, target),
                        "{id}, ply {}, empty {target} by {by:?}",
                        state.ply
                    );
                }
            }
        }
    }
}

/// `threats` takes shortcuts; it must give what its definition says, worked out the slow way:
/// each move of `by` is played by lifting the piece and setting it down, and counts when it lands
/// on `target` or when, afterwards, `by` attacks `target` (if another piece did once the moving
/// piece had left) or the moved piece does (otherwise). With combined arms a move is played
/// as it is, and counts when it goes to `target`, takes there, or when `by` attacks `target`
/// afterwards.
#[test]
fn threats_match_their_definition() {
    for id in VARIANT_IDS {
        let variant = variant(id);
        for state in sample_positions(&variant, 9) {
            let board = &state.board;
            for by in [Color::White, Color::Black] {
                let Some((royal_square, royal)) = board
                    .pieces()
                    .find(|(_, piece)| piece.color != by && variant.kind(piece.kind).royal)
                else {
                    continue;
                };
                let kind = variant.kind(royal.kind);
                if kind.only_royal_captures || kind.warded {
                    continue;
                }
                let empty_near = board
                    .squares()
                    .filter(|square| board.get(*square).is_none())
                    .min_by_key(|square| {
                        square.file.abs_diff(royal_square.file) + square.rank.abs_diff(royal_square.rank)
                    });
                for target in std::iter::once(royal_square).chain(empty_near) {
                    // Whether the piece on `at` could capture on `target`, an empty target holding
                    // a royal piece (as `is_attacked` assumes).
                    let piece_attacks = |board: &Board, at: Square| {
                        let mut with_royal = board.clone();
                        if with_royal.get(target).is_none() {
                            with_royal.set(target, Some(Piece::new(by.opposite(), royal.kind)));
                        }
                        movegen::moves_from(&variant, &with_royal, at)
                            .iter()
                            .any(|mv| taken(&variant, &with_royal, mv) == Some(target))
                    };
                    if variant.has_combined_arms() {
                        let moves = movegen::moves_for(&variant, board, by);
                        let found: Vec<(Square, Square)> = moves
                            .iter()
                            .filter(|mv| {
                                let mut after = board.clone();
                                (mv.to == target && !mv.is_fire())
                                    || taken(&variant, board, mv) == Some(target)
                                    || (movegen::play(&variant, &mut after, mv).is_ok()
                                        && movegen::is_attacked(&variant, &after, target, by))
                            })
                            .map(|mv| (mv.from, if mv.is_fire() { mv.from } else { mv.to }))
                            .collect();
                        assert_eq!(
                            movegen::threats(&variant, board, by, target),
                            (moves.len(), found),
                            "{id}, ply {}, {by:?} against {target}",
                            state.ply
                        );
                        continue;
                    }
                    let mut moves = 0;
                    let mut found = Vec::new();
                    for (from, piece) in board.pieces().filter(|(_, piece)| piece.color == by) {
                        let destinations = movegen::destinations_from(&variant, board, from);
                        moves += destinations.len();
                        let mut scratch = board.clone();
                        scratch.set(from, None);
                        let opened = movegen::is_attacked(&variant, &scratch, target, by);
                        let mut placed = piece;
                        placed.moved = true;
                        for to in destinations {
                            let at = match board.get(to) {
                                Some(_) => to,
                                None => variant.portal_exit(board.portal_stop(), to).unwrap_or(to),
                            };
                            if at == target {
                                found.push((from, at));
                                continue;
                            }
                            let mut after = scratch.clone();
                            after.set(at, Some(placed));
                            let hits = if opened {
                                movegen::is_attacked(&variant, &after, target, by)
                            } else {
                                piece_attacks(&after, at)
                            };
                            if hits {
                                found.push((from, at));
                            }
                        }
                    }
                    assert_eq!(
                        movegen::threats(&variant, board, by, target),
                        (moves, found),
                        "{id}, ply {}, {by:?} against {target}",
                        state.ply
                    );
                }
            }
        }
    }
}
