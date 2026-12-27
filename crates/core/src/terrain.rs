//! Terrain that changes during the game. The schedule belongs to the variant and depends on the
//! ply alone; what depends on the game is which pieces happen to stand on a square that closes,
//! which pieces a current carries, and the switches the pieces press.

use crate::board::{Board, Piece};
use crate::movegen::tile_allows;
use crate::types::{Color, Square};
use crate::variant::Variant;

/// A piece that could not stay where it was after the map changed, or that a current carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Push {
    pub piece: Piece,
    pub from: Square,
    /// Where it was pushed to; `None` when no square was left and it was removed.
    pub to: Option<Square>,
}

/// Applies the terrain events due as the game reaches `ply` and pushes away the pieces that can
/// no longer stand on their square, then lets the currents carry the pieces of `mover` (the side
/// whose turn just ended). Returns the pushes, in the order they happened.
///
/// A pushed piece goes to the nearest free square it may stand on (distance in king steps,
/// portal ends, bombs and traps excluded). Among equally near squares it falls back towards its own side: the
/// rank closest to its back rank first, then the file closest to the a-file for White and to the
/// last file for Black, so that the rule is the same for both sides once the board is turned
/// around. It counts as moved. With no such square on the whole board it is removed.
pub(crate) fn advance(variant: &Variant, board: &mut Board, ply: u32, mover: Color) -> Vec<Push> {
    let mut changed = false;
    for event in variant.events() {
        if event.is_due(ply) {
            for change in &event.set {
                board.set_tile(change.square, change.tile);
            }
            changed = true;
        }
    }
    if variant.portals_move() {
        board.set_portal_stop(variant.portal_stop(ply));
    }
    let mut pushes = if changed {
        push_stranded(variant, board)
    } else {
        Vec::new()
    };
    if variant.has_drift() {
        drift(variant, board, mover, &mut pushes);
    }
    pushes
}

/// A switch was pressed: every tile that flips turns into its other state at once, and the pieces
/// left on a square they may not stand on are pushed away as by a terrain event.
pub(crate) fn flip(variant: &Variant, board: &mut Board) -> Vec<Push> {
    let flips: Vec<(Square, u8)> = board
        .squares()
        .filter_map(|square| variant.tile_kind(board.tile(square)).flips_to.map(|to| (square, to)))
        .collect();
    if flips.is_empty() {
        return Vec::new();
    }
    for (square, tile) in flips {
        board.set_tile(square, tile);
    }
    push_stranded(variant, board)
}

/// Moves every piece that may not stand where it is to its refuge (see [`advance`]).
pub(crate) fn push_stranded(variant: &Variant, board: &mut Board) -> Vec<Push> {
    let stranded: Vec<(Square, Piece)> = board
        .pieces()
        .filter(|(square, piece)| !tile_allows(&variant.kind(piece.kind).enter, board, *square))
        .collect();
    let mut pushes = Vec::with_capacity(stranded.len());
    for (from, piece) in stranded {
        let enter = &variant.kind(piece.kind).enter;
        let refuge = board
            .squares()
            .filter(|square| {
                board.get(*square).is_none()
                    && tile_allows(enter, board, *square)
                    && !variant.tile_kind(board.tile(*square)).is_deadly()
                    && variant.portal_exit(board.portal_stop(), *square).is_none()
            })
            .min_by_key(|square| {
                let distance = variant.reach_apart(*square, from);
                match piece.color {
                    Color::White => (distance, i16::from(square.rank), i16::from(square.file)),
                    Color::Black => (
                        distance,
                        i16::from(board.height() - 1 - square.rank),
                        i16::from(board.width() - 1 - square.file),
                    ),
                    // Towards the player's own side, in their own coordinates.
                    other => {
                        let (file, rank) = variant.own(other, *square);
                        (distance, rank, file)
                    }
                }
            });
        board.set(from, None);
        if let Some(to) = refuge {
            let mut placed = piece;
            placed.moved = true;
            board.set(to, Some(placed));
        }
        pushes.push(Push {
            piece,
            from,
            to: refuge,
        });
    }
    pushes
}

/// The currents carry the pieces of `mover` that stand on them one step, each at most once: onto
/// a free square it may stand on, not a portal entrance, not a bomb and not a trap. A piece waits for the one
/// in front of it to leave first, so a line of pieces in a current moves as one.
///
/// On the three-kingdoms board a current runs as the owner of its half sees it (roadmap 39); one
/// that meets the fork of the middle files, where one step leads to two squares, carries nobody on.
fn drift(variant: &Variant, board: &mut Board, mover: Color, pushes: &mut Vec<Push>) {
    let mut carried = vec![false; board.area()];
    loop {
        let mut moved = false;
        let squares: Vec<Square> = board.squares().collect();
        for from in squares {
            let index = board.index(from);
            if carried[index] {
                continue;
            }
            let Some(piece) = board.get(from).filter(|piece| piece.color == mover) else {
                continue;
            };
            let Some((df, dr)) = variant.tile_kind(board.tile(from)).drift else {
                continue;
            };
            let [Some((to, _)), None] = variant.step(from, df, dr) else {
                continue;
            };
            if board.get(to).is_some()
                || !tile_allows(&variant.kind(piece.kind).enter, board, to)
                || variant.portal_exit(board.portal_stop(), to).is_some()
                || variant.tile_kind(board.tile(to)).is_deadly()
            {
                continue;
            }
            let mut placed = piece;
            placed.moved = true;
            board.set(from, None);
            board.set(to, Some(placed));
            carried[board.index(to)] = true;
            pushes.push(Push {
                piece,
                from,
                to: Some(to),
            });
            moved = true;
        }
        if !moved {
            break;
        }
    }
}
