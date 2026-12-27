//! Thinking on the part of the board a player sees, for when the view cannot become a full
//! position because the enemy royal piece is out of sight. Each move is judged by a search of
//! captures between the pieces in sight: what it wins, and what the visible enemy pieces can win
//! back. Pieces in the fog do not exist for it; guessing them is roadmap 03.

use chess_core::{Board, Color, Move, Piece, PlayerView, Variant, ViewCell, movegen};

use crate::position::{army_value, cargo_at, face_at, square_at};

/// Score of taking a royal piece. Far above any material count.
const ROYAL: i32 = 100_000;
const INFINITY: i32 = 1_000_000;
/// Captures searched in a row at most.
const DEPTH: u32 = 8;
/// Cost of walking the royal piece about: out of its corner it is easier to find in the fog.
const ROYAL_WALK: i32 = 60;

/// The board `view` shows: pieces in sight with what the view says about them, the map, and
/// nothing on the squares in the fog.
pub(crate) fn visible_board(variant: &Variant, view: &PlayerView) -> Board {
    let mut board = Board::empty(view.width, view.height);
    board.set_tiles(view.tiles.clone());
    board.set_portal_stop(variant.portal_stop(view.ply));
    for (index, cell) in view.cells.iter().enumerate() {
        if let ViewCell::Piece { color, kind, hidden } = cell
            && let Some(kind) = variant.kind_by_id(kind)
        {
            let square = square_at(view.width, index);
            let mut piece = Piece::new(*color, kind);
            piece.moved = !view.unmoved.contains(&square);
            piece.hidden = *hidden;
            piece.cargo = cargo_at(variant, view, square);
            piece.face = face_at(view, square, kind);
            board.set(square, Some(piece));
        }
    }
    board
}

/// The best of `moves` judged on the visible board. Among equal moves the first one wins, so the
/// caller decides the order.
pub(crate) fn choose(variant: &Variant, view: &PlayerView, moves: &[Move]) -> Move {
    let board = visible_board(variant, view);
    let us = view.perspective;
    let mut best = &moves[0];
    let mut best_score = -INFINITY - 1;
    for mv in moves {
        let mut after = board.clone();
        let royal_moves = board
            .get(mv.from)
            .is_some_and(|piece| !mv.is_in_place() && moves_royal(variant, piece, mv));
        // Only a score above the best one matters: the search may stop once a move cannot reach it.
        let score = match movegen::play(variant, &mut after, mv) {
            Ok(Some(taken)) if variant.holds_royal(taken) => ROYAL,
            Ok(taken) => {
                let walk = if royal_moves && taken.is_none() { ROYAL_WALK } else { 0 };
                -quiescence(variant, &after, us.opposite(), -INFINITY, -(best_score + walk), 0) - walk
            }
            // Actions and en passant captures leave the visible board as it is.
            Err(_) => -quiescence(variant, &board, us.opposite(), -INFINITY, -best_score, 0),
        };
        if score > best_score {
            best = mv;
            best_score = score;
        }
    }
    best.clone()
}

/// Whether `mv` of `piece` displaces a royal piece: `piece` itself, or the one it carries.
pub(crate) fn moves_royal(variant: &Variant, piece: Piece, mv: &Move) -> bool {
    if mv.unit.is_none() {
        return variant.holds_royal(piece);
    }
    mv.unit_ids()
        .filter_map(|unit| variant.kind_by_id(unit))
        .any(|unit| variant.kind(unit).royal)
}

/// Score for `side` to move on `board` once the captures in sight have been played out.
fn quiescence(variant: &Variant, board: &Board, side: Color, mut alpha: i32, beta: i32, depth: u32) -> i32 {
    let stand_pat = material(variant, board, side);
    // Nothing is taken under benedict.
    if stand_pat >= beta || depth >= DEPTH || variant.benedict {
        return stand_pat;
    }
    alpha = alpha.max(stand_pat);
    let mut best = stand_pat;
    let mut captures: Vec<(i64, Move)> = movegen::moves_for(variant, board, side)
        .into_iter()
        .filter_map(|mv| {
            let target = match (board.get(mv.to), variant.portal_exit(board.portal_stop(), mv.to)) {
                (None, Some(exit)) => board.get(exit),
                (piece, _) => piece,
            };
            let taken = target.filter(|piece| piece.color != side)?;
            let worth = if variant.holds_royal(taken) {
                i64::from(ROYAL)
            } else {
                i64::from(army_value(variant, taken))
            };
            let risked = board
                .get(mv.from)
                .map_or(0, |piece| i64::from(army_value(variant, piece)));
            Some((risked - 16 * worth, mv))
        })
        .collect();
    // The most valuable piece first, taken by the cheapest: the order changes how soon the search
    // can stop, not the score, and with many pieces in reach of each other it is the difference
    // between milliseconds and minutes.
    captures.sort_by_key(|&(order, _)| order);
    for (_, mv) in captures {
        let mut after = board.clone();
        let score = match movegen::play(variant, &mut after, &mv) {
            Ok(Some(taken)) if variant.holds_royal(taken) => return ROYAL,
            Ok(_) => -quiescence(variant, &after, side.opposite(), -beta, -alpha, depth + 1),
            Err(_) => continue,
        };
        best = best.max(score);
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }
    best
}

/// Value of the non-royal pieces of `side` minus those of the other side. Nothing positional:
/// quiet moves score the same, so the caller's order (random) picks among them, and the army
/// spreads out and explores the fog instead of settling on the same squares.
fn material(variant: &Variant, board: &Board, side: Color) -> i32 {
    board
        .pieces()
        .map(|(_, piece)| {
            let value = i32::try_from(army_value(variant, piece)).unwrap_or(0);
            if piece.color == side { value } else { -value }
        })
        .sum()
}
