//! A short way through [`crate::movegen`] for the pieces of ordinary games (roadmap 50): leaps, slides
//! and hops on a board without seams, portals, auras or tiles that protect or slow a piece.
//!
//! [`crate::movegen`] knows every rule and asks about each of them on every square. For the pieces
//! [`quick_kinds`] picks, none of those questions can change the answer, so the walkers here leave them
//! out. They give exactly the same moves in the same order: `tests/quick.rs` compares the two on every
//! variant. A new rule for how a piece moves, takes or is protected needs no work here, but
//! [`quick_kinds`] has to turn away the pieces it concerns.

use crate::board::{Board, Piece};
use crate::movegen::{self, Candidate, EnPassant, How};
use crate::piece::{MoveKind, MoveMode};
use crate::players::{Frame, Geometry};
use crate::types::{MAX_BOARD_SIZE, Square};
use crate::variant::{CompiledRule, PieceKind, Variant};

/// What the walkers here know of a kind. Small, and side by side in memory: a [`PieceKind`] is neither, and
/// the search asks these things of every piece on the board, over and over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Quick {
    /// They may walk it.
    pub walks: bool,
    /// It may enter and cross every tile of the variant.
    pub goes_anywhere: bool,
    pub royal: bool,
    /// It castles, or something castles with it.
    pub castles: bool,
    /// Some rule of it only works before its first move.
    pub first_move: bool,
}

/// The ways from one square to another on the largest board without seams: so many files and ranks to
/// either side.
const FAR: i16 = MAX_BOARD_SIZE as i16 - 1;
const SPAN: usize = 2 * FAR as usize + 1;

/// Which ways a piece could take something along if the board were empty: one bit for each. What most
/// pieces on the board have to do with a square is settled by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ways([u64; (SPAN * SPAN).div_ceil(64)]);

impl Ways {
    /// The word and the bit of the way `(files, ranks)`; `None` for one no board is large enough for.
    fn place((files, ranks): (i16, i16)) -> Option<(usize, u64)> {
        let shifted = |by: i16| usize::try_from(by + FAR).ok().filter(|&at| at < SPAN);
        let index = shifted(ranks)? * SPAN + shifted(files)?;
        Some((index / 64, 1 << (index % 64)))
    }

    fn has(&self, way: (i16, i16)) -> bool {
        Ways::place(way).is_some_and(|(word, bit)| self.0[word] & bit != 0)
    }

    /// The ways of the rules of `kind` that may capture, for a player who sees the board from `frame`.
    fn of(kind: &PieceKind, frame: Frame) -> Ways {
        let mut ways = Ways([0; (SPAN * SPAN).div_ceil(64)]);
        for rule in kind.rules.iter().filter(|rule| rule.mode != MoveMode::Move) {
            let most = match rule.kind {
                MoveKind::Leap => 1,
                MoveKind::Slide if rule.max > 0 => i16::from(rule.max).min(FAR),
                _ => FAR,
            };
            for &(df, dr) in &rule.vectors {
                let (df, dr) = frame.orient(df, dr);
                for steps in 1..=most {
                    let Some((word, bit)) = Ways::place((i16::from(df) * steps, i16::from(dr) * steps)) else {
                        break;
                    };
                    ways.0[word] |= bit;
                }
            }
        }
        ways
    }
}

/// The [`Ways`] of every kind in the hands of every player, `frames` after `frames`. Empty when no kind is
/// walked here.
pub(crate) fn quick_ways(kinds: &[PieceKind], quick: &[Quick], frames: &[Frame]) -> Vec<Ways> {
    if !quick.iter().any(|quick| quick.walks) {
        return Vec::new();
    }
    kinds
        .iter()
        .flat_map(|kind| frames.iter().map(|&frame| Ways::of(kind, frame)))
        .collect()
}

/// Which kinds the walkers here may walk. `ordinary`: nothing on the board changes how the pieces of the
/// variant move or what may be taken (no portals, auras, granted moves, slow or sheltering tiles, units).
pub(crate) fn quick_kinds(kinds: &[PieceKind], geometry: Geometry, ordinary: bool) -> Vec<Quick> {
    let ordinary = ordinary && !geometry.has_seams() && !kinds.iter().any(|kind| kind.only_royal_captures);
    kinds
        .iter()
        .map(|kind| Quick {
            walks: ordinary
                && kind.copies.is_none()
                && kind.prey.is_empty()
                && !kind.spares_royal
                && kind.rules.iter().all(is_quick_rule),
            goes_anywhere: kind.enter.iter().chain(&kind.pass).all(|&allowed| allowed),
            royal: kind.royal,
            castles: kind.castling || kind.castle_partner,
            first_move: kind.has_first_move_rule,
        })
        .collect()
}

fn is_quick_rule(rule: &CompiledRule) -> bool {
    let known = match rule.kind {
        MoveKind::Leap | MoveKind::Slide => true,
        MoveKind::Hop => rule.shuns.is_empty(),
        MoveKind::Bent | MoveKind::Teleport | MoveKind::Path | MoveKind::Edge | MoveKind::Swap | MoveKind::Jump => {
            false
        }
    };
    known && rule.remote.is_none()
}

/// Where pieces stand: a board, or a board once a move has been made on it.
trait Stand {
    /// The board, for its size and its tiles.
    fn ground(&self) -> &Board;
    fn at(&self, square: Square) -> Option<&Piece>;
}

impl Stand for Board {
    fn ground(&self) -> &Board {
        self
    }

    fn at(&self, square: Square) -> Option<&Piece> {
        Board::at(self, square)
    }
}

/// `board` once the piece on `left` has gone to `landed`, taking what stood there. Cheaper than a copy.
struct After<'a> {
    board: &'a Board,
    left: Square,
    landed: Square,
    piece: &'a Piece,
}

impl Stand for After<'_> {
    fn ground(&self) -> &Board {
        self.board
    }

    fn at(&self, square: Square) -> Option<&Piece> {
        if square == self.landed {
            Some(self.piece)
        } else if square == self.left {
            None
        } else {
            self.board.at(square)
        }
    }
}

/// The squares one piece looks at, and what stands there.
struct Look<'a, B: Stand> {
    board: &'a B,
    kind: &'a PieceKind,
    /// Every tile lets it in and through.
    anywhere: bool,
}

impl<B: Stand> Look<'_, B> {
    fn enters(&self, square: Square) -> bool {
        self.anywhere || movegen::tile_allows(&self.kind.enter, self.board.ground(), square)
    }

    /// Whether the piece may travel over `square`: it is empty, on a tile that lets it through.
    fn crosses(&self, square: Square) -> bool {
        self.board.at(square).is_none() && self.passes(square)
    }

    fn passes(&self, square: Square) -> bool {
        self.anywhere || movegen::tile_allows(&self.kind.pass, self.board.ground(), square)
    }
}

/// The moves of `piece` on `from`, as [`crate::movegen`] walks them when nothing is a phantom and no way
/// is recorded. The kind has to be one that `Variant::quick` says walks.
pub(crate) fn walk<F: FnMut(Candidate) -> bool>(
    variant: &Variant,
    board: &Board,
    en_passant: Option<EnPassant>,
    captures_only: bool,
    from: Square,
    piece: Piece,
    visit: &mut F,
) -> bool {
    let kind = variant.kind(piece.kind);
    let look = Look {
        board,
        kind,
        anywhere: variant.quick(piece.kind).goes_anywhere,
    };
    let frame = variant.frame(piece.color);
    let (width, height) = (board.width(), board.height());
    let en_passant = en_passant.filter(|_| kind.en_passant && !captures_only);
    // Whether a move of `rule` may end on `to`.
    let arrives = |rule: &CompiledRule, to: Square| {
        let found = board.at(to);
        let fits = match found {
            None => rule.mode != MoveMode::Capture && !rule.royal_only,
            Some(other) => {
                other.color != piece.color
                    && rule.mode != MoveMode::Move
                    && (!rule.royal_only || variant.holds_royal(*other))
            }
        };
        fits && look.enters(to) && variant.zone_allows(rule, piece, to)
    };
    // The pawn a move of `rule` onto the empty square `to` takes en passant.
    let passed_pawn = |rule: &CompiledRule, to: Square| {
        let ep = en_passant.filter(|ep| {
            ep.target == to
                && rule.mode == MoveMode::Capture
                && !rule.royal_only
                && board.at(to).is_none()
                && look.enters(to)
                && variant.zone_allows(rule, piece, to)
        })?;
        board
            .at(ep.victim)
            .is_some_and(|victim| victim.color != piece.color)
            .then_some(ep.victim)
    };
    for rule in &kind.rules {
        if (rule.only_unmoved && piece.moved)
            || (captures_only && rule.mode == MoveMode::Move)
            || rule
                .from_zone
                .is_some_and(|zone| !variant.in_zone(zone, piece.color, from))
        {
            continue;
        }
        let captures = rule.mode != MoveMode::Move;
        let candidate = |to: Square, how: How| Candidate {
            from,
            piece,
            to,
            landing: to,
            how,
        };
        for &(df, dr) in &rule.vectors {
            let (df, dr) = frame.orient(df, dr);
            match rule.kind {
                MoveKind::Leap => {
                    let Some(to) = from.offset(df, dr, width, height) else {
                        continue;
                    };
                    if rule.lame && !leaps_freely(variant, &look, from, (df, dr)) {
                        continue;
                    }
                    let how = if arrives(rule, to) {
                        How::Leap {
                            vector: (df, dr),
                            captures,
                            lame: rule.lame,
                        }
                    } else if let Some(victim) = passed_pawn(rule, to) {
                        How::EnPassant { victim }
                    } else {
                        continue;
                    };
                    if visit(candidate(to, how)) {
                        return true;
                    }
                }
                MoveKind::Slide => {
                    let mut current = from;
                    let mut steps: u16 = 0;
                    while rule.max == 0 || steps < u16::from(rule.max) {
                        let Some(to) = current.offset(df, dr, width, height) else {
                            break;
                        };
                        steps += 1;
                        // Closer than `min` it may pass a square but not stop on it.
                        if steps >= u16::from(rule.min) {
                            let how = if arrives(rule, to) {
                                Some(How::Slide {
                                    step: (df, dr),
                                    captures,
                                    min: rule.min,
                                })
                            } else {
                                passed_pawn(rule, to).map(|victim| How::EnPassant { victim })
                            };
                            if let Some(how) = how
                                && visit(candidate(to, how))
                            {
                                return true;
                            }
                        }
                        if !look.crosses(to) {
                            break;
                        }
                        current = to;
                    }
                }
                MoveKind::Hop => {
                    let mut current = from;
                    let screen = loop {
                        let Some(next) = current.offset(df, dr, width, height) else {
                            break None;
                        };
                        if board.at(next).is_some() {
                            break Some(next);
                        }
                        if !look.passes(next) {
                            break None;
                        }
                        current = next;
                    };
                    let Some(mut current) = screen else {
                        continue;
                    };
                    let mut steps: u16 = 0;
                    while rule.max == 0 || steps < u16::from(rule.max) {
                        let Some(to) = current.offset(df, dr, width, height) else {
                            break;
                        };
                        let how = How::Hop {
                            step: (df, dr),
                            captures,
                        };
                        if arrives(rule, to) && visit(candidate(to, how)) {
                            return true;
                        }
                        if !look.crosses(to) {
                            break;
                        }
                        current = to;
                        steps += 1;
                    }
                }
                // Turned away by `is_quick_rule`.
                MoveKind::Bent
                | MoveKind::Teleport
                | MoveKind::Path
                | MoveKind::Edge
                | MoveKind::Swap
                | MoveKind::Jump => {}
            }
        }
    }
    false
}

/// Whether nothing stands in the way of a lame leap of `vector`.
fn leaps_freely<B: Stand>(variant: &Variant, look: &Look<B>, from: Square, (df, dr): (i8, i8)) -> bool {
    let ground = look.board.ground();
    let (width, height) = (ground.width(), ground.height());
    movegen::lame_path(variant.geometry(), df, dr).all(|(x, y)| {
        from.offset(x, y, width, height)
            .is_some_and(|square| look.crosses(square))
    })
}

/// Whether `piece` on `from` could take what stands on `target`, an empty square counting as if a royal
/// enemy piece stood there. The kind has to be one that `Variant::quick` says walks.
///
/// Nothing is walked: a rule reaches `target` when it lies on one of its lines, and only the squares in
/// between are looked at.
pub(crate) fn attacks(variant: &Variant, board: &Board, from: Square, piece: &Piece, target: Square) -> bool {
    takes_on(variant, board, from, piece, target)
}

/// Whether the royal pieces of the mover are safe once `candidate` is made: the answer of the engine
/// where a move does nothing but bring a piece from one square to another. `None` where it does more, or
/// where some piece takes a long way.
pub(crate) fn leaves_royals_safe(variant: &Variant, board: &Board, candidate: &Candidate) -> Option<bool> {
    let plain = matches!(candidate.how, How::Leap { .. } | How::Slide { .. } | How::Hop { .. });
    if !plain || !variant.moves_do_no_more() {
        return None;
    }
    let (left, landed) = (candidate.from, candidate.landing);
    let mover = candidate.piece.color;
    let after = After {
        board,
        left,
        landed,
        piece: &candidate.piece,
    };
    let safe = |royal: Square| {
        !board
            .standing_of(mover.opposite())
            .any(|(from, piece)| from != landed && takes_on(variant, &after, from, piece, royal))
    };
    Some(
        board
            .standing_of(mover)
            .filter(|(_, piece)| variant.holds_royal(**piece))
            .all(|(square, _)| safe(if square == left { landed } else { square })),
    )
}

/// [`attacks`], wherever the pieces stand.
fn takes_on<B: Stand>(variant: &Variant, board: &B, from: Square, piece: &Piece, target: Square) -> bool {
    let away = (
        i16::from(target.file) - i16::from(from.file),
        i16::from(target.rank) - i16::from(from.rank),
    );
    if variant
        .quick_ways(piece.kind, piece.color)
        .is_some_and(|ways| !ways.has(away))
    {
        return false;
    }
    let found = board.at(target);
    if from == target || found.is_some_and(|other| other.color == piece.color) {
        return false;
    }
    let kind = variant.kind(piece.kind);
    let look = Look {
        board,
        kind,
        anywhere: variant.quick(piece.kind).goes_anywhere,
    };
    let royal = || found.is_none_or(|other| variant.holds_royal(*other));
    let frame = variant.frame(piece.color);
    // The square `steps` steps of `(df, dr)` from the start. All that are asked for lie on the board, for
    // `target` lies beyond them.
    let at = |(df, dr): (i8, i8), steps: i16| {
        let step = |from: u8, by: i8| u8::try_from(i16::from(from) + i16::from(by) * steps).ok();
        Some(Square::new(step(from.file, df)?, step(from.rank, dr)?))
    };
    kind.rules.iter().any(|rule| {
        if rule.mode == MoveMode::Move || (rule.only_unmoved && piece.moved) {
            return false;
        }
        let reaches = rule.vectors.iter().any(|&(df, dr)| {
            let vector = frame.orient(df, dr);
            if rule.kind == MoveKind::Leap {
                return (i16::from(vector.0), i16::from(vector.1)) == away
                    && (!rule.lame || leaps_freely(variant, &look, from, vector));
            }
            let Some(steps) = steps_along(vector, away) else {
                return false;
            };
            let crosses = |step: i16| at(vector, step).is_some_and(|square| look.crosses(square));
            if rule.kind == MoveKind::Slide {
                return steps >= i16::from(rule.min)
                    && (rule.max == 0 || steps <= i16::from(rule.max))
                    && (1..steps).all(crosses);
            }
            // A hop: over the first piece on the way, and on from there.
            let occupied = |step: i16| at(vector, step).is_some_and(|square| board.at(square).is_some());
            let Some(screen) = (1..steps).find(|&step| occupied(step)) else {
                return false;
            };
            (rule.max == 0 || steps - screen <= i16::from(rule.max))
                && (1..screen).chain(screen + 1..steps).all(crosses)
        });
        reaches
            && (!rule.royal_only || royal())
            && look.enters(target)
            && rule
                .from_zone
                .is_none_or(|zone| variant.in_zone(zone, piece.color, from))
            && variant.zone_allows(rule, *piece, target)
    })
}

/// How many steps of `(df, dr)` make the way `(x, y)`, when a whole number of them does.
fn steps_along((df, dr): (i8, i8), (x, y): (i16, i16)) -> Option<i16> {
    let (df, dr) = (i16::from(df), i16::from(dr));
    let steps = if df != 0 {
        x / df
    } else if dr != 0 {
        y / dr
    } else {
        0
    };
    (steps >= 1 && (steps * df, steps * dr) == (x, y)).then_some(steps)
}

#[cfg(test)]
mod tests {
    use super::steps_along;

    #[test]
    fn steps_are_counted_along_a_line_only() {
        assert_eq!(steps_along((1, 0), (3, 0)), Some(3));
        assert_eq!(steps_along((1, 0), (3, 1)), None);
        assert_eq!(steps_along((1, 0), (-3, 0)), None);
        assert_eq!(steps_along((0, -1), (0, -4)), Some(4));
        assert_eq!(steps_along((2, 1), (4, 2)), Some(2));
        assert_eq!(steps_along((2, 1), (3, 2)), None);
        assert_eq!(steps_along((0, 0), (0, 0)), None);
    }
}
