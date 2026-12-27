//! Where to put the duck (`duck = true`, roadmap 45). Nearly every empty square is a legal place, far
//! too many to look at each: the bots weigh the few that get in the way of the enemy.

use chess_core::{Board, Color, DUCK_ACTION, Move, Square, Variant, movegen};

/// What cutting off one quiet move of the enemy counts for, against the centipawns of a piece saved.
const QUIET: u32 = 4;
/// What the royal piece counts for when the enemy is about to take it.
const ROYAL: u32 = 100_000;

/// The places for the duck of `mover` worth a look on `board`, best first, at most `most`: those that
/// cut the enemy off from the most valuable captures, then those its pieces would most like to go
/// through or to. Always at least one when `legal` has any.
pub(crate) fn places(variant: &Variant, board: &Board, mover: Color, legal: &[Move], most: usize) -> Vec<Move> {
    let area = board.area();
    let mut worth = vec![0u32; area];
    let enemy = mover.opposite();
    for (from, piece) in board.pieces().filter(|(_, piece)| piece.color == enemy) {
        for to in movegen::destinations_from(variant, board, from) {
            let gain = board
                .get(to)
                .filter(|victim| victim.color == mover)
                .map_or(QUIET, |victim| {
                    if variant.holds_royal(victim) {
                        ROYAL
                    } else {
                        // A piece that takes something cheaper than itself may be taken back.
                        let (won, risked) = (variant.piece_value(victim), variant.piece_value(piece));
                        won.saturating_sub(risked / 4).max(QUIET)
                    }
                });
            for square in on_the_way(variant, board, from, to) {
                let place = &mut worth[board.index(square)];
                *place = place.saturating_add(gain);
            }
            // The duck may stand where a piece was going.
            if gain == QUIET && board.get(to).is_none() {
                let place = &mut worth[board.index(to)];
                *place = place.saturating_add(QUIET);
            }
        }
    }
    let mut places: Vec<&Move> = legal
        .iter()
        .filter(|mv| mv.action.as_deref() == Some(DUCK_ACTION))
        .collect();
    places.sort_by_key(|mv| std::cmp::Reverse(worth[board.index(mv.to)]));
    places.into_iter().take(most).cloned().collect()
}

/// The empty squares strictly between `from` and `to` along a line of the board; none when they are
/// on no line (a leap goes over a duck).
fn on_the_way(variant: &Variant, board: &Board, from: Square, to: Square) -> Vec<Square> {
    let (df, dr) = (
        i16::from(to.file) - i16::from(from.file),
        i16::from(to.rank) - i16::from(from.rank),
    );
    let Some((x, y)) = variant.line_step(df, dr) else {
        return Vec::new();
    };
    let steps = if x != 0 { df / x } else { dr / y };
    let mut squares = Vec::new();
    for step in 1..steps {
        let at = |start: u8, by: i16| u8::try_from(i16::from(start) + by * step).ok();
        let (Some(file), Some(rank)) = (at(from.file, x), at(from.rank, y)) else {
            break;
        };
        let square = Square { file, rank };
        if board.get(square).is_none() {
            squares.push(square);
        }
    }
    squares
}
