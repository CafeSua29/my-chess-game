//! Ambush: an action that hides one of your pieces from the opponent.
//!
//! A hidden piece keeps its kind, value and moves. The opponent does not see it, even on a square
//! they would normally see, unless one of their pieces stands within its own `detect` range of it.
//! A non-royal piece standing on a tile that `conceals` (a forest) is concealed the same way for as
//! long as it stays there: it is *covered*. A `stealth` piece is covered wherever it stands.
//!
//! Because a list of legal moves computed on the true board would give hidden pieces away (a rook
//! that "cannot" slide past an apparently empty square), each side's moves and vision are computed
//! on the board that side *believes* in: the true board without the enemy pieces concealed from
//! it. A move chosen on that board is then carried out on the true board, where it may run into a
//! concealed piece ([`collision`]).
//!
//! With more than two players (roadmap 24) every opponent looks with their own pieces: a hidden
//! piece may be known to one of them and to nobody else.

use std::borrow::Cow;

use crate::board::{Board, Piece};
use crate::movegen::{Candidate, How, castle_path, lame_path, perimeter, seamed_leaps, tile_allows};
use crate::piece::MoveKind;
use crate::players::Geometry;
use crate::types::{Color, Square};
use crate::variant::Variant;

/// The action name used in [`crate::Move::action`].
pub const AMBUSH_ACTION: &str = "ambush";

/// True when a piece of `viewer` stands close enough to `target` to notice a hidden piece there.
pub fn is_detected(variant: &Variant, board: &Board, target: Square, viewer: Color) -> bool {
    board.pieces().any(|(square, piece)| {
        let range = variant.kind(piece.kind).detect;
        piece.color == viewer && range > 0 && variant.apart(square, target) <= range
    })
}

/// True when `piece` on `square` stands under cover: a non-royal piece on a tile that conceals,
/// a stealthy one anywhere (roadmap 20), or one next to a piece of its side that cloaks
/// (roadmap 21).
pub fn is_covered(variant: &Variant, board: &Board, square: Square, piece: Piece) -> bool {
    if !variant.has_cover() {
        return false;
    }
    // Nor does a stack that carries one (combined arms, roadmap 30).
    if variant.holds_royal(piece) {
        return false;
    }
    let kind = variant.kind(piece.kind);
    kind.stealth
        || variant.tile_kind(board.tile(square)).conceals
        || variant.neighbours(square).any(|next| {
            board
                .get(next)
                .is_some_and(|other| other.color == piece.color && variant.kind(other.kind).cloaks)
        })
}

/// True when `piece` on `square` is in ambush or under cover: concealed from the opponent unless
/// detected.
pub(crate) fn is_secretive(variant: &Variant, board: &Board, square: Square, piece: Piece) -> bool {
    piece.hidden || is_covered(variant, board, square, piece)
}

/// True when `viewer` must not learn about `piece` on `square`.
pub(crate) fn is_concealed(variant: &Variant, board: &Board, square: Square, piece: Piece, viewer: Color) -> bool {
    piece.color != viewer && is_secretive(variant, board, square, piece) && !is_detected(variant, board, square, viewer)
}

/// The board as `viewer` believes it to be. Borrowed when nothing is concealed, which is always
/// the case in variants without ambush and cover.
pub(crate) fn believed_board<'a>(variant: &Variant, board: &'a Board, viewer: Color) -> Cow<'a, Board> {
    if variant.ambush.is_none() && !variant.has_cover() {
        return Cow::Borrowed(board);
    }
    let concealed: Vec<Square> = board
        .pieces()
        .filter(|(square, piece)| is_concealed(variant, board, *square, *piece, viewer))
        .map(|(square, _)| square)
        .collect();
    if concealed.is_empty() {
        return Cow::Borrowed(board);
    }
    let mut believed = board.clone();
    for square in concealed {
        believed.set(square, None);
    }
    Cow::Owned(believed)
}

/// A move that ran into a concealed piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Blocked {
    /// Where the moving piece ends up: the last square it could stop on, possibly its origin.
    pub landed: Square,
    /// The concealed piece that stopped it. It is revealed.
    pub blocker: Square,
}

/// What becomes of a move chosen on the believed board once it meets the truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reality {
    /// Nothing concealed was in the way (or it was simply captured where the move ends).
    AsPlanned,
    /// The move happens, but ends on another square than the mover believed: a concealed piece
    /// stood on the portal it meant to go through and is captured there instead.
    Diverted(Candidate),
    Blocked(Blocked),
}

/// The squares a path or edge move crosses before its target, in order.
fn crossed(variant: &Variant, candidate: &Candidate) -> Vec<Square> {
    match candidate.how {
        How::Path { .. } => candidate
            .how
            .path_squares(variant, candidate.piece.color, candidate.from),
        How::Edge { clockwise, .. } => {
            let ring = perimeter(variant);
            let Some(mut index) = ring.iter().position(|&square| square == candidate.from) else {
                return Vec::new();
            };
            let mut out = Vec::new();
            for _ in 1..ring.len() {
                index = if clockwise {
                    (index + 1) % ring.len()
                } else {
                    (index + ring.len() - 1) % ring.len()
                };
                if ring[index] == candidate.to {
                    break;
                }
                out.push(ring[index]);
            }
            out
        }
        _ => Vec::new(),
    }
}

/// The ways of `candidate` to its target along `step` on a board with seams (roadmap 35), as the
/// squares it crosses: where the middle file of the three kingdoms forks there may be several. Only those that go over what
/// the mover believes: `over` pieces (a hop jumps one).
fn seamed_ways(
    variant: &Variant,
    believed: &Board,
    candidate: &Candidate,
    step: (i8, i8),
    over: usize,
) -> Vec<Vec<Square>> {
    let (from, to) = (candidate.from, candidate.to);
    let mut found = Vec::new();
    let mut ways = vec![(from, variant.abroad(candidate.piece.color, from), Vec::new())];
    while let Some((at, turned, way)) = ways.pop() {
        for (next, _, turned) in seamed_leaps(variant, at, step, turned) {
            if next == to {
                found.push(way.clone());
            } else if next != from && way.len() < believed.area() {
                let mut longer = way.clone();
                longer.push(next);
                ways.push((next, turned, longer));
            }
        }
    }
    found.retain(|way: &Vec<Square>| way.iter().filter(|&&square| believed.get(square).is_some()).count() == over);
    found
}

/// The ways of a lame leap to its target on a board with seams that are free as the mover believes.
fn seamed_legs(variant: &Variant, believed: &Board, candidate: &Candidate) -> Vec<Vec<Square>> {
    let color = candidate.piece.color;
    let turned = variant.abroad(color, candidate.from);
    let own = variant.kind(candidate.piece.kind);
    let mut found: Vec<Vec<Square>> = own
        .rules
        .iter()
        .filter(|rule| rule.kind == MoveKind::Leap && rule.lame)
        .flat_map(|rule| &rule.vectors)
        .flat_map(|&(df, dr)| seamed_leaps(variant, candidate.from, variant.orient(color, df, dr), turned))
        .filter(|(at, _, _)| *at == candidate.to)
        .map(|(_, way, _)| way)
        .collect();
    found.retain(|way| {
        way.iter().all(|&square| {
            believed.get(square).is_none()
                && tile_allows(&own.pass, believed, square)
                && variant.portal_exit(believed.portal_stop(), square).is_none()
        })
    });
    found
}

/// The ways of a bent move to its target, as the squares it crosses, the corner first. On a round board
/// (roadmap 43) the legs of its rules may lead there by several ways, of which those count that are
/// free as the mover believes; anywhere else there is the one of `candidate`.
fn bent_ways(variant: &Variant, believed: &Board, candidate: &Candidate) -> Vec<Vec<Square>> {
    let How::Bent { leg, step, .. } = candidate.how else {
        return Vec::new();
    };
    let color = candidate.piece.color;
    let start = (candidate.from, variant.abroad(color, candidate.from));
    let way = |leg: (i8, i8), step: (i8, i8)| {
        let corner = variant.stride(start.0, leg, start.1)?;
        let mut out = vec![corner.0];
        let mut at = corner;
        loop {
            at = variant
                .stride(at.0, step, at.1)
                .filter(|(next, _)| *next != start.0 && *next != corner.0)?;
            if at.0 == candidate.to {
                return Some(out);
            }
            out.push(at.0);
        }
    };
    let mut found: Vec<Vec<Square>> = way(leg, step).into_iter().collect();
    if variant.geometry() == Geometry::Round {
        for rule in &variant.kind(candidate.piece.kind).rules {
            let Some(turn) = rule.turn.filter(|_| rule.kind == MoveKind::Bent) else {
                continue;
            };
            for &(df, dr) in &rule.vectors {
                let leg = variant.orient(color, df, dr);
                for step in turn.steps(leg.0, leg.1).into_iter().flatten() {
                    found.extend(way(leg, step).filter(|way| {
                        (rule.max == 0 || way.len() < usize::from(rule.max))
                            && way.iter().all(|&square| believed.get(square).is_none())
                    }));
                }
            }
        }
    }
    found
}

/// Whether the piece of `candidate`, which slides along a ring by `step`, slides the other way as well.
fn both_ways_round(variant: &Variant, candidate: &Candidate, step: (i8, i8)) -> bool {
    variant.kind(candidate.piece.kind).rules.iter().any(|rule| {
        rule.kind == MoveKind::Slide && rule.vectors.contains(&step) && rule.vectors.contains(&(-step.0, 0))
    })
}

/// Checks `candidate`, generated on the `believed` board, against the `truth`.
///
/// - Arriving on a concealed piece with a rule that may capture takes it, as it would any piece,
///   unless only royal pieces may capture it and the mover is not royal: then the move stops
///   short like a move that cannot capture.
/// - A slide (or a path or edge move) that meets a concealed piece on the way stops on the last
///   square before it where the piece may stand.
/// - A teleport may not take a `warded` piece it finds: it does not happen.
/// - A move that cannot capture (a pawn push), a lame leap whose way is barred, a hop whose line
///   holds an unexpected piece, castling or an en passant capture that needs a square a concealed
///   piece stands on does not happen at all.
///
/// In the last two cases the piece is returned as [`Blocked`]; the turn is still used up.
pub(crate) fn collision(variant: &Variant, truth: &Board, believed: &Board, candidate: &Candidate) -> Reality {
    let concealed = |square: Square| truth.get(square).is_some() && believed.get(square).is_none();
    let (from, to) = (candidate.from, candidate.to);
    let (width, height) = (truth.width(), truth.height());
    let blocked = |landed: Square, blocker: Square| Reality::Blocked(Blocked { landed, blocker });
    // Where the piece stops when the end of its move turns out to be barred.
    let mut stop = from;
    // On the three-kingdoms board a way runs over the river, and may fork there; on a round board there
    // are two ways round a ring. The move goes through when one of its ways is free, else it meets
    // what stands on the first.
    let seams = variant.geometry().has_seams();
    let clear = |ways: &[Vec<Square>]| ways.iter().any(|way| !way.iter().any(|&square| concealed(square)));
    match candidate.how {
        How::Leap { lame: true, .. } if seams => {
            let ways = seamed_legs(variant, believed, candidate);
            if !clear(&ways)
                && let Some(&met) = ways
                    .first()
                    .and_then(|way| way.iter().find(|&&square| concealed(square)))
            {
                return blocked(from, met);
            }
        }
        How::Hop { step, .. } if seams => {
            let ways = seamed_ways(variant, believed, candidate, step, 1);
            if !clear(&ways)
                && let Some(&met) = ways
                    .first()
                    .and_then(|way| way.iter().find(|&&square| concealed(square)))
            {
                return blocked(from, met);
            }
        }
        How::Slide { step, min, .. } if seams => {
            let mut ways = seamed_ways(variant, believed, candidate, step, 0);
            if variant.geometry() == Geometry::Round && step.1 == 0 && both_ways_round(variant, candidate, step) {
                ways.extend(seamed_ways(variant, believed, candidate, (-step.0, 0), 0));
            }
            let way = ways
                .iter()
                .find(|way| !way.iter().any(|&square| concealed(square)))
                .or(ways.first());
            let enter = &variant.kind(candidate.piece.kind).enter;
            for (steps, &square) in (1u16..).zip(way.into_iter().flatten()) {
                if concealed(square) {
                    return blocked(stop, square);
                }
                if tile_allows(enter, truth, square) && steps >= u16::from(min) {
                    stop = square;
                }
            }
        }
        How::Leap { lame, .. } => {
            if lame {
                let step = (
                    i16::from(to.file) - i16::from(from.file),
                    i16::from(to.rank) - i16::from(from.rank),
                );
                if let (Ok(df), Ok(dr)) = (i8::try_from(step.0), i8::try_from(step.1)) {
                    for (x, y) in lame_path(variant.geometry(), df, dr) {
                        if let Some(square) = from.offset(x, y, width, height)
                            && concealed(square)
                        {
                            return blocked(from, square);
                        }
                    }
                }
            }
        }
        How::Slide { step, min, .. } => {
            let enter = &variant.kind(candidate.piece.kind).enter;
            let mut current = from;
            let mut steps: u16 = 0;
            loop {
                let Some(next) = current.offset(step.0, step.1, width, height) else {
                    return Reality::AsPlanned;
                };
                if next == to {
                    break;
                }
                if concealed(next) {
                    return blocked(stop, next);
                }
                steps += 1;
                // A piece that only travels over a tile cannot be left standing on it, and one
                // with a minimum distance cannot stop short of it.
                if tile_allows(enter, truth, next) && steps >= u16::from(min) {
                    stop = next;
                }
                current = next;
            }
        }
        How::Bent { min, .. } => {
            let enter = &variant.kind(candidate.piece.kind).enter;
            let ways = bent_ways(variant, believed, candidate);
            let way = ways
                .iter()
                .find(|way| !way.iter().any(|&square| concealed(square)))
                .or(ways.first());
            // Without its first leg the piece does not move at all: the squares count from there.
            for (steps, &square) in (1u16..).zip(way.into_iter().flatten()) {
                if concealed(square) {
                    return blocked(stop, square);
                }
                if tile_allows(enter, truth, square) && steps >= u16::from(min) {
                    stop = square;
                }
            }
        }
        How::Hop { step, .. } => {
            // Any extra piece on the line changes what the hop jumps over: it does not happen.
            let mut current = from;
            loop {
                let Some(next) = current.offset(step.0, step.1, width, height) else {
                    return Reality::AsPlanned;
                };
                if next == to {
                    break;
                }
                if concealed(next) {
                    return blocked(from, next);
                }
                current = next;
            }
        }
        How::Castle { .. } => {
            let met = castle_path(candidate).into_iter().find(|&square| concealed(square));
            return met.map_or(Reality::AsPlanned, |square| blocked(from, square));
        }
        How::EnPassant { .. } => {
            return if concealed(to) {
                blocked(from, to)
            } else {
                Reality::AsPlanned
            };
        }
        How::Path { .. } | How::Edge { .. } => {
            // Step by step, like a slide that may turn.
            let enter = &variant.kind(candidate.piece.kind).enter;
            for square in crossed(variant, candidate) {
                if concealed(square) {
                    return blocked(stop, square);
                }
                if tile_allows(enter, truth, square) {
                    stop = square;
                }
            }
        }
        How::Jump { step, victim } => {
            // A concealed piece on the way would be the one it meets, and one behind its victim
            // leaves it nowhere to land: either way the jump does not happen. A long leap goes on
            // past its first victim: a concealed piece anywhere on its way stops it the same.
            let way = variant
                .straight_way(from, to, step, candidate.piece.color)
                .unwrap_or_default();
            if let Some(&met) = way.iter().find(|&&next| next != victim && concealed(next)) {
                return blocked(from, met);
            }
            return if concealed(to) {
                blocked(from, to)
            } else {
                Reality::AsPlanned
            };
        }
        // Both pieces are the mover's own, and neither is in ambush.
        How::Swap => return Reality::AsPlanned,
        // Combined arms meet the truth in `GameState::meet_truth` (corps.rs, roadmap 30).
        How::Unit { .. } => return Reality::AsPlanned,
        How::Teleport => {}
    }

    let mover_royal = variant.kind(candidate.piece.kind).royal;
    let teleport = candidate.how == How::Teleport;
    // Whether the move may take what really stands on `square`.
    let may_take = |square: Square| {
        candidate.how.captures()
            && truth.get(square).is_none_or(|piece| {
                let kind = variant.kind(piece.kind);
                (mover_royal || !kind.only_royal_captures)
                    && !(teleport && kind.warded)
                    && !variant.shelters(truth, square, piece)
            })
    };
    let captures = may_take(to);
    if concealed(to) {
        // A piece on a portal plugs it: the mover takes it and stays there.
        return match (captures, candidate.landing == to) {
            (true, true) => Reality::AsPlanned,
            (true, false) => Reality::Diverted(Candidate {
                landing: to,
                ..*candidate
            }),
            (false, _) => blocked(stop, to),
        };
    }
    if candidate.landing != to && concealed(candidate.landing) && !may_take(candidate.landing) {
        return blocked(stop, candidate.landing);
    }
    Reality::AsPlanned
}
