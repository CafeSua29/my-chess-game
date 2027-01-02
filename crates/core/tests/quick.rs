//! The short way ordinary pieces are walked (`src/quick.rs`, roadmap 50) gives what the walker that
//! knows every rule gives: the same moves in the same order, the same attacks, the same views.

mod common;

use chess_core::{Board, Color, GameState, KindId, Piece, Rng, Variant, movegen, view_for};
use common::{VARIANT_IDS, variant};

/// How many variants have a piece that takes the short way at all.
const WITH_SHORT_WAYS: usize = 45;

fn has_short_ways(variant: &Variant) -> bool {
    variant.clone().without_short_ways() != *variant
}

/// Everything move generation says about `board` is the same both ways.
fn compare(quick: &Variant, long: &Variant, board: &Board, what: &str) {
    for color in [Color::White, Color::Black] {
        assert_eq!(
            movegen::moves_for(quick, board, color),
            movegen::moves_for(long, board, color),
            "{what}: the moves of {color}"
        );
        assert_eq!(
            movegen::captures_for(quick, board, color),
            movegen::captures_for(long, board, color),
            "{what}: the captures of {color}"
        );
        assert_eq!(
            movegen::mobility(quick, board, color),
            movegen::mobility(long, board, color),
            "{what}: the mobility of {color}"
        );
        assert_eq!(
            movegen::has_any_move(quick, board, color),
            movegen::has_any_move(long, board, color),
            "{what}: whether {color} has a move"
        );
        assert_eq!(
            movegen::takeable(quick, board, color),
            movegen::takeable(long, board, color),
            "{what}: what {color} could take"
        );
        for square in board.squares() {
            assert_eq!(
                movegen::is_attacked(quick, board, square, color),
                movegen::is_attacked(long, board, square, color),
                "{what}: whether {color} attacks {square}"
            );
        }
    }
}

/// `board` with other pieces thrown on it: any kind of the variant on any square, moved or not, thinly or
/// thickly. Meetings a short random game never comes to.
fn thrown(variant: &Variant, board: &Board, rng: &mut Rng) -> Board {
    let mut board = board.clone();
    let share = 2 + rng.index(5);
    let squares: Vec<_> = board.squares().collect();
    for square in squares {
        let piece = (rng.index(share) == 0 && !variant.is_hole(square)).then(|| {
            let kind = KindId(u16::try_from(rng.index(variant.kinds().len())).expect("few kinds"));
            let color = [Color::White, Color::Black][rng.index(2)];
            let mut piece = Piece::new(color, kind);
            piece.moved = rng.index(2) == 0;
            piece
        });
        board.set(square, piece);
    }
    board
}

/// The variants number `part`, `part + parts`, …: the tests below run side by side.
fn check(part: usize, parts: usize) {
    for id in VARIANT_IDS.iter().skip(part).step_by(parts) {
        let quick = variant(id);
        if !has_short_ways(&quick) {
            continue;
        }
        let long = quick.clone().without_short_ways();
        let mut rng = Rng::new(50);
        let mut state = GameState::new(&quick);
        while state.outcome.is_none() && state.ply < 60 {
            let what = format!("{id}, ply {}", state.ply);
            let moves = state.legal_moves(&quick);
            assert_eq!(moves, state.legal_moves(&long), "{what}: the legal moves");
            if state.ply % 6 == 0 && state.pending.is_none() {
                compare(&quick, &long, &state.board, &what);
                for color in [Color::White, Color::Black] {
                    let (seen, expected) = (view_for(&quick, &state, color), view_for(&long, &state, color));
                    assert!(seen == expected, "{what}: the view of {color}");
                }
            }
            let choice = moves[rng.index(moves.len())].clone();
            let mut other = state.clone();
            state.apply(&quick, &choice).expect("generated moves are legal");
            other.apply(&long, &choice).expect("generated moves are legal");
            assert!(state == other, "{what}: after {choice}");
        }
        for round in 0..12 {
            let board = thrown(&quick, &state.board, &mut rng);
            compare(&quick, &long, &board, &format!("{id}, thrown board {round}"));
        }
    }
}

#[test]
fn the_short_way_gives_the_same_moves_1() {
    check(0, 4);
}

#[test]
fn the_short_way_gives_the_same_moves_2() {
    check(1, 4);
}

#[test]
fn the_short_way_gives_the_same_moves_3() {
    check(2, 4);
}

#[test]
fn the_short_way_gives_the_same_moves_4() {
    check(3, 4);
}

/// The tests above compare something: most variants have pieces that take the short way, chess among
/// them, and where an aura or a portal could stop a piece none does.
#[test]
fn ordinary_pieces_take_the_short_way() {
    let count = VARIANT_IDS.iter().filter(|id| has_short_ways(&variant(id))).count();
    assert!(count >= WITH_SHORT_WAYS, "only {count}");
    assert!(has_short_ways(&variant("standard")));
    for id in ["round", "kingdoms", "commander"] {
        if VARIANT_IDS.contains(&id) {
            assert!(!has_short_ways(&variant(id)), "{id}");
        }
    }
}
