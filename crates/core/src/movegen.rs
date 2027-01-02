//! Move generation on a bare board. These are pseudo-legal moves: under `capture_royal` they are
//! the legal moves, under `checkmate` [`crate::GameState`] filters out the ones that leave a royal
//! piece attacked.
//!
//! One walker ([`walk`]) knows how pieces move over the map: tiles that stop or block them,
//! portals, zones. Move lists, attack tests and fog vision are all built on it, so they cannot
//! disagree.

use std::cell::{Cell, OnceCell};

use serde::{Deserialize, Serialize};

use crate::board::{Board, KindId, LastEnemy, Piece, Squares};
use crate::corps::{self, Unit};
use crate::error::CoreError;
use crate::piece::{Copies, MAX_PATH, MoveKind, MoveMode, Turn};
use crate::players::{self, Geometry, HEX_DIAGONALS, HEX_STEPS};
use crate::quick;
use crate::types::{Color, MAX_BOARD_SIZE, Move, Square};
use crate::variant::{CompiledRule, PieceKind, Variant};

/// Room for the moves of most positions: a list that starts with it seldom has to grow.
pub(crate) const USUAL_MOVES: usize = 48;

/// Set for one ply after a piece with `en_passant = true` advances two ranks: `target` is the
/// square it skipped, `victim` the square it now stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct EnPassant {
    pub target: Square,
    pub victim: Square,
}

/// How a generated move is carried out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum How {
    /// A jump of `vector` (oriented for the mover's colour). `captures` tells whether the rule may
    /// take a piece on the target square; a `lame` leap needs the squares on its way to be free.
    Leap {
        vector: (i8, i8),
        captures: bool,
        lame: bool,
    },
    /// A slide along `step` (already oriented for the mover's colour). The piece may not stop
    /// before `min` steps.
    Slide { step: (i8, i8), captures: bool, min: u8 },
    /// A jump of `leg`, then a slide along `step`. `min` counts the jump as the first step.
    Bent {
        leg: (i8, i8),
        step: (i8, i8),
        captures: bool,
        min: u8,
    },
    /// A slide along `step` that jumps exactly one piece on the way.
    Hop { step: (i8, i8), captures: bool },
    /// The king moves two files towards an unmoved partner, which lands on the square it crossed;
    /// or, as in Chess960, both go to their fixed files, either of them possibly standing there.
    Castle { partner_from: Square, partner_to: Square },
    /// A capture onto the empty en passant square; the piece on `victim` is removed.
    EnPassant { victim: Square },
    /// Straight to the target. A move teleport only targets squares the mover sees empty, so a
    /// piece it finds there was out of sight: it takes it (or is blocked by it, see
    /// [`crate::GameState::apply`]). A capture teleport targets an enemy piece in sight.
    Teleport,
    /// Single steps through empty squares: the first `len` entries of `steps`, in order.
    Path {
        steps: [(i8, i8); MAX_PATH as usize],
        len: u8,
        captures: bool,
    },
    /// Along the edge of the board, one way round or the other (see [`perimeter`]).
    Edge { clockwise: bool, captures: bool },
    /// The piece changes places with the piece of its own side on the target square.
    Swap,
    /// Along `step` over empty squares, over the enemy piece on `victim` (which is removed), onto
    /// the empty square right behind it.
    Jump { step: (i8, i8), victim: Square },
    /// Combined arms (roadmap 23): the move of one of the pieces that share the square, or of all
    /// of them. It takes the enemy piece on the target, or goes on board with a piece of its side
    /// there. `stays`: it fires at the target and does not move.
    Unit { unit: Unit, stays: bool },
}

impl How {
    /// Whether this move may take a piece standing where it arrives.
    pub(crate) fn captures(self) -> bool {
        match self {
            How::Leap { captures, .. }
            | How::Slide { captures, .. }
            | How::Hop { captures, .. }
            | How::Bent { captures, .. }
            | How::Path { captures, .. }
            | How::Edge { captures, .. } => captures,
            How::Teleport | How::Jump { .. } | How::Unit { .. } => true,
            How::Castle { .. } | How::EnPassant { .. } | How::Swap => false,
        }
    }

    /// The squares a path move of a piece of `color` crosses before its target, from the start.
    pub(crate) fn path_squares(self, variant: &Variant, color: Color, from: Square) -> Vec<Square> {
        let mut out = Vec::new();
        if let How::Path { steps, len, .. } = self {
            let mut at = (from, variant.abroad(color, from));
            for &step in steps.iter().take(usize::from(len).saturating_sub(1)) {
                match variant.stride(at.0, step, at.1) {
                    Some(next) => {
                        out.push(next.0);
                        at = next;
                    }
                    None => break,
                }
            }
        }
        out
    }
}

/// The straight way a move goes: what a piece leaves behind when it `withdraws`, comes up to when it
/// `approaches` and `pushes` before it lies on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Line {
    /// One step of it, as the mover's colour runs.
    pub step: (i8, i8),
    /// Whether it runs turned at the start and at the target (only on a round board, see
    /// [`crate::Geometry::turn`]).
    pub turned: (bool, bool),
}

impl Line {
    /// The square right behind `from`, where the move started.
    pub(crate) fn behind(self, variant: &Variant, from: Square) -> Option<Square> {
        let (df, dr) = self.step;
        Some(variant.stride(from, (-df, -dr), self.turned.0)?.0)
    }

    /// The square right after `to`, the target of the move.
    pub(crate) fn beyond(self, variant: &Variant, to: Square) -> Option<Square> {
        Some(variant.stride(to, self.step, self.turned.1)?.0)
    }
}

/// The straight way of `candidate`, if it goes along one. On a round board two ways may lead to one
/// square (round the ring by the right and by the left, or over the middle): a slide then counts as
/// going the shortest way that is free on `board`, the first one its rules name when two are as short.
pub(crate) fn line_of(variant: &Variant, board: &Board, candidate: &Candidate) -> Option<Line> {
    let (from, to) = (candidate.from, candidate.to);
    if variant.geometry() != Geometry::Round {
        let (x, y) = variant.line_step(
            i16::from(to.file) - i16::from(from.file),
            i16::from(to.rank) - i16::from(from.rank),
        )?;
        return Some(Line {
            step: (i8::try_from(x).ok()?, i8::try_from(y).ok()?),
            turned: (false, false),
        });
    }
    let color = candidate.piece.color;
    let start = variant.abroad(color, from);
    // The way along `step`, with its length; `free`: over empty squares only.
    let way = |step: (i8, i8), free: bool| {
        let mut at = (from, start);
        let mut length = 0u16;
        loop {
            at = variant.stride(at.0, step, at.1).filter(|(next, _)| *next != from)?;
            length += 1;
            if at.0 == to {
                let turned = (start, at.1);
                return Some((length, Line { step, turned }));
            }
            if free && board.get(at.0).is_some() {
                return None;
            }
        }
    };
    let shortest = |steps: &[(i8, i8)], longest: u16| {
        steps
            .iter()
            .filter_map(|&step| way(step, true))
            .filter(|(length, _)| *length <= longest)
            .min_by_key(|(length, _)| *length)
            .map(|(_, line)| line)
    };
    match candidate.how {
        How::Slide { step, .. } => {
            let steps: Vec<(i8, i8)> = variant
                .kind(candidate.piece.kind)
                .rules
                .iter()
                .filter(|rule| rule.kind == MoveKind::Slide)
                .flat_map(|rule| &rule.vectors)
                .map(|&(df, dr)| variant.orient(color, df, dr))
                .filter(|&(df, dr)| df.abs() <= 1 && dr.abs() <= 1)
                .collect();
            shortest(&steps, u16::MAX).or_else(|| way(step, false).map(|(_, line)| line))
        }
        How::Edge { .. } => shortest(&[(1, 0), (-1, 0)], u16::MAX),
        How::Path { len, .. } => shortest(&players::KING_STEPS, u16::from(len)),
        How::Hop { step, .. } | How::Jump { step, .. } => way(step, false).map(|(_, line)| line),
        How::Leap { vector: (df, dr), .. } => {
            let (x, y) = variant.line_step(i16::from(df), i16::from(dr))?;
            way((i8::try_from(x).ok()?, i8::try_from(y).ok()?), false).map(|(_, line)| line)
        }
        How::Bent { .. }
        | How::Castle { .. }
        | How::EnPassant { .. }
        | How::Teleport
        | How::Swap
        | How::Unit { .. } => None,
    }
}

/// True when `target` lies on the straight way from `origin` along `step`, one or more steps away.
fn on_ray(origin: Square, (df, dr): (i8, i8), target: Square) -> bool {
    let (tx, ty) = (
        i32::from(target.file) - i32::from(origin.file),
        i32::from(target.rank) - i32::from(origin.rank),
    );
    let (df, dr) = (i32::from(df), i32::from(dr));
    let k = if df != 0 {
        if tx % df != 0 {
            return false;
        }
        tx / df
    } else if dr != 0 {
        if ty % dr != 0 {
            return false;
        }
        ty / dr
    } else {
        return false;
    };
    k >= 1 && tx == k * df && ty == k * dr
}

/// The squares on the edge of the board, in order round it: along the first rank, up the last file,
/// back along the last rank and down the first file. Of a round board the ring at the rim.
pub(crate) fn perimeter(variant: &Variant) -> Vec<Square> {
    let (width, height) = (variant.width, variant.height);
    if variant.geometry() == Geometry::Round {
        return (0..width).map(|file| Square { file, rank: 0 }).collect();
    }
    let mut out = Vec::new();
    let mut push = |square: Square| {
        if !out.contains(&square) {
            out.push(square);
        }
    };
    for file in 0..width {
        push(Square { file, rank: 0 });
    }
    for rank in 1..height {
        push(Square { file: width - 1, rank });
    }
    for file in (0..width.saturating_sub(1)).rev() {
        push(Square { file, rank: height - 1 });
    }
    for rank in (1..height.saturating_sub(1)).rev() {
        push(Square { file: 0, rank });
    }
    out
}

/// The square after `index` on `ring`, going one way round or the other.
fn ring_next(ring: &[Square], index: usize, clockwise: bool) -> usize {
    if clockwise {
        (index + 1) % ring.len()
    } else {
        (index + ring.len() - 1) % ring.len()
    }
}

/// The squares a side cannot see under fog (see [`candidates_for`]), worked out the first time a
/// walk asks about one: most moves never need it (no teleport, no enemy aura nearby), and vision
/// costs about as much as a whole move list.
pub(crate) struct Unseen<'a> {
    variant: &'a Variant,
    board: &'a Board,
    en_passant: Option<EnPassant>,
    color: Color,
    mask: OnceCell<Vec<bool>>,
}

impl<'a> Unseen<'a> {
    /// What `color` cannot see on `board` (the board it believes in).
    pub(crate) fn new(
        variant: &'a Variant,
        board: &'a Board,
        en_passant: Option<EnPassant>,
        color: Color,
    ) -> Unseen<'a> {
        Unseen {
            variant,
            board,
            en_passant,
            color,
            mask: OnceCell::new(),
        }
    }

    pub(crate) fn contains(&self, square: Square) -> bool {
        let mask = self.mask.get_or_init(|| {
            crate::view::visible_with(self.variant, self.board, self.en_passant, self.color)
                .into_iter()
                .map(|seen| !seen)
                .collect()
        });
        mask[self.board.index(square)]
    }
}

/// One generated move before promotion choices are multiplied out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Candidate {
    pub from: Square,
    pub piece: Piece,
    /// The square the player names.
    pub to: Square,
    /// Where the piece ends up: `to`, or the other end of the portal on `to`.
    pub landing: Square,
    pub how: How,
}

impl Candidate {
    /// The square of the piece this move takes, when it takes one: where it lands, or the square
    /// it jumps over, or the pawn it takes en passant.
    pub(crate) fn taken_on(&self) -> Square {
        match self.how {
            How::Jump { victim, .. } | How::EnPassant { victim } => victim,
            _ => self.landing,
        }
    }

    /// Whether the piece shoots from where it stands and does not move.
    pub(crate) fn fires(&self) -> bool {
        matches!(self.how, How::Unit { stays: true, .. })
    }

    /// True when an enemy piece stands on `board` where this move takes one.
    pub(crate) fn takes(&self, board: &Board) -> bool {
        board
            .get(self.taken_on())
            .is_some_and(|other| other.color != self.piece.color)
    }
}

/// Whether a move has to, may or cannot promote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Promotion {
    None,
    Optional,
    Mandatory,
}

/// Every move of `color`, in board index order of the moving piece. En passant needs game
/// history and is therefore only generated through [`crate::GameState`].
pub fn moves_for(variant: &Variant, board: &Board, color: Color) -> Vec<Move> {
    let mut moves = Vec::new();
    for candidate in candidates_for(variant, board, None, None, color) {
        expand(variant, &candidate, candidate.takes(board), &mut moves);
    }
    moves
}

/// The moves of [`moves_for`] that take an enemy piece or promote, in the same order: what a
/// quiescence search looks at. Cheaper than filtering [`moves_for`], because a piece that cannot
/// promote only walks the rules that may capture.
pub fn captures_for(variant: &Variant, board: &Board, color: Color) -> Vec<Move> {
    let every_rule = Walk::moves(variant, board, None, None);
    let capturing_rules = Walk {
        captures_only: true,
        ..Walk::moves(variant, board, None, None)
    };
    let mut moves = Vec::new();
    let mut candidates = Vec::new();
    for (from, piece) in board.pieces_of(color) {
        let promotes = !variant.kind(piece.kind).promotes_to.is_empty();
        candidates.clear();
        push_candidates(
            if promotes { &every_rule } else { &capturing_rules },
            from,
            piece,
            &mut candidates,
        );
        for candidate in &candidates {
            let takes = board
                .get(candidate.taken_on())
                .is_some_and(|other| other.color != color);
            let first = moves.len();
            expand(variant, candidate, candidate.takes(board), &mut moves);
            if !takes {
                // Only the promotions of a move that takes nothing.
                let mut index = first;
                while index < moves.len() {
                    if moves[index].promotion.is_some() {
                        index += 1;
                    } else {
                        moves.remove(index);
                    }
                }
            }
        }
    }
    moves
}

/// The squares where a jump of `piece` from `from` onto the empty square `to` may take a piece,
/// when one of its own jump rules has that shape (`to` a whole number of steps of at least two
/// away along a jump vector): the square one step short of `to`, or for a long leap (`multi`)
/// every square in between, nearest first. Empty otherwise. The board is not looked at; a caller
/// that knows the move is legal and sees an enemy piece there knows the move takes it. Cheap:
/// meant for move ordering.
pub fn jumped_squares(variant: &Variant, piece: Piece, from: Square, to: Square) -> Vec<Square> {
    let kind = variant.kind(piece.kind);
    if variant.geometry() == Geometry::Round {
        return jumped_round(variant, piece, from, to);
    }
    let (tx, ty) = (
        i16::from(to.file) - i16::from(from.file),
        i16::from(to.rank) - i16::from(from.rank),
    );
    let frame = variant.frame(piece.color);
    for rule in kind.rules.iter().filter(|rule| rule.kind == MoveKind::Jump) {
        for &(df, dr) in &rule.vectors {
            let (df, dr) = frame.orient(df, dr);
            let (df, dr) = (i16::from(df), i16::from(dr));
            let times = if df != 0 { tx / df } else { ty / dr };
            if times < 2 || tx != times * df || ty != times * dr {
                continue;
            }
            let first = if rule.multi { 1 } else { times - 1 };
            // `to` is on the board and `times` steps away, so every step before it is too.
            return (first..times)
                .filter_map(|step| {
                    Some(Square {
                        file: u8::try_from(i16::from(from.file) + step * df).ok()?,
                        rank: u8::try_from(i16::from(from.rank) + step * dr).ok()?,
                    })
                })
                .collect();
        }
    }
    Vec::new()
}

/// [`jumped_squares`] on a round board, where the way is followed step by step: the shortest one when
/// several lead to `to`.
fn jumped_round(variant: &Variant, piece: Piece, from: Square, to: Square) -> Vec<Square> {
    let rules = variant.kind(piece.kind).rules.iter();
    rules
        .filter(|rule| rule.kind == MoveKind::Jump)
        .flat_map(|rule| rule.vectors.iter().map(|vector| (rule.multi, vector)))
        .filter_map(|(multi, &(df, dr))| {
            let way = variant.straight_way(from, to, variant.orient(piece.color, df, dr), piece.color)?;
            (!way.is_empty()).then_some((multi, way))
        })
        .min_by_key(|(_, way)| way.len())
        .map(|(multi, mut way)| way.split_off(if multi { 0 } else { way.len() - 1 }))
        .unwrap_or_default()
}

/// Every move of the piece on `from`. Empty when the square is empty or off the board.
pub fn moves_from(variant: &Variant, board: &Board, from: Square) -> Vec<Move> {
    let mut moves = Vec::new();
    for candidate in candidates_from(variant, board, None, None, from) {
        expand(variant, &candidate, candidate.takes(board), &mut moves);
    }
    moves
}

/// Squares the piece on `from` can move to, without duplicates. Promotion choices do not multiply
/// the result: each square appears once. A portal counts as the square the player names, not as
/// the square the piece comes out on.
pub fn destinations_from(variant: &Variant, board: &Board, from: Square) -> Vec<Square> {
    let mut out: Vec<Square> = Vec::new();
    for candidate in candidates_from(variant, board, None, None, from) {
        // Several units of a stack may go to one square.
        if !variant.has_combined_arms() || !out.contains(&candidate.to) {
            out.push(candidate.to);
        }
    }
    out
}

/// Plays `mv` on a bare board, the way [`moves_from`] generates it: the piece moves (and comes
/// out of a portal it lands on), takes what stands where it lands, promotes when `mv` names a
/// promotion, and a castling partner moves along. Returns the piece taken. Fails when the piece
/// on `mv.from` has no such move on this board. Game rules beyond the board (en passant, pieces
/// in ambush, terrain events, the end of the game) are not applied: this is for thinking ahead on a
/// board that is only partly known. Anti-air fire is the one of the guns on `board`.
pub fn play(variant: &Variant, board: &mut Board, mv: &Move) -> Result<Option<Piece>, CoreError> {
    let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
    if mv.is_in_place() {
        return Err(illegal("actions are not moves on the board"));
    }
    if variant.has_combined_arms() && (mv.is_fire() || !corps::goes_its_own_way(variant, board, mv.from)) {
        let candidate = candidates_from(variant, board, None, None, mv.from)
            .into_iter()
            .find(|candidate| corps::to_move(variant, candidate) == *mv)
            .ok_or_else(|| illegal("the piece cannot move there"))?;
        return Ok(corps::play(variant, board, &candidate));
    }
    let candidate = candidates_from(variant, board, None, None, mv.from)
        .into_iter()
        .find(|candidate| candidate.to == mv.to && !candidate.fires())
        .ok_or_else(|| illegal("the piece cannot move there"))?;
    let promoted_to = match &mv.promotion {
        None => None,
        Some(id) => Some(
            variant
                .kind_by_id(id)
                .filter(|target| variant.kind(candidate.piece.kind).promotes_to.contains(target))
                .ok_or_else(|| illegal("that promotion is not available"))?,
        ),
    };
    Ok(execute(variant, board, &candidate, promoted_to))
}

/// How many moves the pieces of `color` have, counted with repetitions when rules overlap and
/// without promotion choices or en passant. Cheap: nothing is allocated. Meant for evaluation.
pub fn mobility(variant: &Variant, board: &Board, color: Color) -> usize {
    let setup = Walk::moves(variant, board, None, None);
    let mut count = 0;
    for (from, piece) in board.pieces_of(color) {
        walk(&setup, from, piece, &mut |_| {
            count += 1;
            false
        });
    }
    count
}

/// True when `color` has at least one move.
pub fn has_any_move(variant: &Variant, board: &Board, color: Color) -> bool {
    has_any_candidate(variant, board, None, None, color)
}

/// True when `color` has at least one move, en passant included. `unseen`: see [`candidates_for`].
pub(crate) fn has_any_candidate(
    variant: &Variant,
    board: &Board,
    en_passant: Option<EnPassant>,
    unseen: Option<&Unseen>,
    color: Color,
) -> bool {
    let setup = Walk::moves(variant, board, en_passant, unseen);
    board
        .pieces_of(color)
        .any(|(from, piece)| walk(&setup, from, piece, &mut |_| true))
}

/// True when a piece of `by` could capture on `target`. An empty `target` is treated as if a
/// royal enemy piece stood there, so this also answers "would a king standing here be attacked".
pub fn is_attacked(variant: &Variant, board: &Board, target: Square, by: Color) -> bool {
    let setup = Walk {
        phantom: Some(target),
        captures_only: true,
        ..Walk::moves(variant, board, None, None)
    };
    board
        .standing_of(by)
        .any(|(from, piece)| attacks(&setup, from, piece, target))
}

/// For each square: whether a piece stands there that one of `by` could take. The same as asking
/// [`is_attacked`] of every piece on the board, but each piece of `by` is walked only once.
pub fn takeable(variant: &Variant, board: &Board, by: Color) -> Vec<bool> {
    let setup = Walk {
        captures_only: true,
        ..Walk::moves(variant, board, None, None)
    };
    let mut out = vec![false; board.area()];
    for (from, piece) in board.pieces_of(by) {
        walk(&setup, from, piece, &mut |candidate| {
            let square = candidate.taken_on();
            if board.get(square).is_some_and(|other| other.color != by) {
                out[board.index(square)] = true;
            }
            false
        });
    }
    out
}

/// False when `piece` on `from` is too far from `target` to capture there with any move it has,
/// its own or one a neighbour grants it: attack tests skip it.
pub(crate) fn may_capture_at(variant: &Variant, board: &Board, from: Square, piece: Piece, target: Square) -> bool {
    // Without a bound on boards with seams, where the grid says little.
    let distance = from.file.abs_diff(target.file).max(from.rank.abs_diff(target.rank));
    let within = |kind: KindId| variant.capture_reach(kind).is_none_or(|reach| distance <= reach);
    within(piece.kind)
        || piece.cargo.iter().any(within)
        || (variant.has_granters()
            && variant.neighbours(from).any(|square| {
                board.get(square).is_some_and(|other| {
                    other.color == piece.color && variant.kind(other.kind).grants.is_some_and(within)
                })
            }))
}

/// What the moves of `by` do to `target`: how many moves `by` has (one per square a piece can go
/// to, promotion choices not told apart), and the moves after which `by` attacks `target`, with
/// the piece that moved or with one whose way it opened, as (square left, square landed on). A move
/// onto `target` counts. The moving piece is only lifted and set down: castling partners, pawns
/// taken en passant and promotions are left out. Meant for evaluation: much cheaper than playing
/// every move and calling [`is_attacked`].
pub fn threats(variant: &Variant, board: &Board, by: Color, target: Square) -> (usize, Vec<(Square, Square)>) {
    if variant.has_combined_arms() {
        return unit_threats(variant, board, by, target);
    }
    // One walk of every piece of `by` towards `target` tells which of them attack it and which
    // squares their ways cross. Lifting or setting down a piece off those squares then changes
    // nothing for the others, unless it freezes or grants moves to its neighbours.
    let crossed: Vec<Cell<bool>> = vec![Cell::new(false); board.area()];
    let record = Walk {
        phantom: Some(target),
        captures_only: true,
        crossed: Some(&crossed),
        ..Walk::moves(variant, board, None, None)
    };
    let attackers: Vec<Square> = board
        .pieces()
        .filter(|&(from, piece)| {
            piece.color == by
                && may_capture_at(variant, board, from, piece, target)
                && walk(&record, from, piece, &mut |candidate| candidate.taken_on() == target)
        })
        .map(|(from, _)| from)
        .collect();
    let in_the_way = |square: Square| crossed[board.index(square)].get();

    let mut moves = 0;
    let mut found = Vec::new();
    let mut scratch = board.clone();
    for (from, piece) in board.pieces() {
        if piece.color != by {
            continue;
        }
        let candidates = candidates_from(variant, board, None, None, from);
        if candidates.is_empty() {
            continue;
        }
        moves += candidates.len();
        let kind = variant.kind(piece.kind);
        let changes_neighbours = kind.freezes || kind.paralyzes || kind.grants.is_some();
        // When the piece neither stood in the way nor changes its neighbours, the others attack
        // `target` once it has left exactly when they did before.
        let shortcut = !changes_neighbours && !in_the_way(from);
        scratch.set(from, None);
        // Another piece attacks `target` once this one has left, unless it comes back in the way.
        let opened = if shortcut {
            attackers.iter().any(|&attacker| attacker != from)
        } else {
            is_attacked(variant, &scratch, target, by)
        };
        let mut placed = piece;
        placed.moved = true;
        for candidate in &candidates {
            let landing = candidate.landing;
            if landing == target {
                found.push((from, landing));
                continue;
            }
            // Set down off the others' ways, it cannot stop them.
            if opened && shortcut && !in_the_way(landing) {
                found.push((from, landing));
                continue;
            }
            let before = scratch.get(landing);
            scratch.set(landing, Some(placed));
            let hits = if opened {
                is_attacked(variant, &scratch, target, by)
            } else {
                attacks_from(variant, &scratch, landing, target)
            };
            scratch.set(landing, before);
            if hits {
                found.push((from, landing));
            }
        }
        scratch.set(from, Some(piece));
    }
    (moves, found)
}

/// [`threats`] for combined arms (roadmap 23): every move is played out, because a move may leave
/// pieces behind, take others on board or open a way for aircraft.
fn unit_threats(variant: &Variant, board: &Board, by: Color, target: Square) -> (usize, Vec<(Square, Square)>) {
    let candidates = candidates_for(variant, board, None, None, by);
    // The pieces close enough to attack `target`, and whether they do before the move. After it, only
    // those have to be asked again that a change on the way to `target` concerns, or all of them when
    // an anti-air gun is gone.
    let near: Vec<(Square, bool)> = board
        .pieces()
        .filter(|&(from, piece)| piece.color == by && may_capture_at(variant, board, from, piece, target))
        .map(|(from, _)| (from, attacks_from(variant, board, from, target)))
        .collect();
    let between = |square: Square, from: Square| {
        let within = |at: u8, a: u8, b: u8| (a.min(b)..=a.max(b)).contains(&at);
        within(square.file, from.file, target.file) && within(square.rank, from.rank, target.rank)
    };
    let mut found = Vec::new();
    let mut after = board.clone();
    // Through a portal any change may open or close a way (roadmap 30), and so may one to a piece that
    // freezes the others (roadmap 40).
    let anywhere = variant.has_portals() || variant.has_auras();
    for candidate in &candidates {
        let hits = candidate.taken_on() == target || {
            let (left, went) = (candidate.from, candidate.landing);
            if matches!(candidate.how, How::Unit { .. }) {
                corps::play(variant, &mut after, candidate);
            } else {
                execute(variant, &mut after, candidate, None);
            }
            let gun_taken = candidate.takes(board)
                && board
                    .get(went)
                    .is_some_and(|taken| variant.kind(taken.kind).flak != [0, 0]);
            let ours_attacks = |square: Square| {
                after.get(square).is_some_and(|piece| piece.color == by)
                    && attacks_from(variant, &after, square, target)
            };
            let hits = ours_attacks(went)
                || ours_attacks(left)
                || near.iter().any(|&(from, before)| {
                    if from == left || from == went {
                        false
                    } else if gun_taken || anywhere || between(left, from) || between(went, from) {
                        ours_attacks(from)
                    } else {
                        before
                    }
                });
            // A move only changes the squares it starts from and goes to, and the one it jumps over.
            for square in [left, went, candidate.taken_on()] {
                after.set(square, board.get(square));
            }
            hits
        };
        if hits {
            found.push((candidate.from, final_square(variant, candidate, false)));
        }
    }
    (candidates.len(), found)
}

/// Whether `piece` on `from` could capture on `target`, the phantom of `setup`.
fn attacks(setup: &Walk, from: Square, piece: &Piece, target: Square) -> bool {
    let (variant, board) = (setup.variant, setup.board);
    if variant.quick(piece.kind).walks {
        return quick::attacks(variant, board, from, piece, target);
    }
    may_capture_at(variant, board, from, *piece, target)
        && walk(setup, from, *piece, &mut |candidate| candidate.taken_on() == target)
}

/// True when the piece on `from` could capture on `target` (see [`is_attacked`]).
fn attacks_from(variant: &Variant, board: &Board, from: Square, target: Square) -> bool {
    let setup = Walk {
        phantom: Some(target),
        captures_only: true,
        ..Walk::moves(variant, board, None, None)
    };
    board.at(from).is_some_and(|piece| attacks(&setup, from, piece, target))
}

/// Every move of `color`. `unseen` marks the squares `color` cannot see under fog: a teleport
/// may go there even when an enemy piece stands there, so that the list does not tell where the
/// enemy pieces in the fog are. `None` without fog.
pub(crate) fn candidates_for(
    variant: &Variant,
    board: &Board,
    en_passant: Option<EnPassant>,
    unseen: Option<&Unseen>,
    color: Color,
) -> Vec<Candidate> {
    let setup = Walk::moves(variant, board, en_passant, unseen);
    let mut out = Vec::with_capacity(USUAL_MOVES);
    for (from, piece) in board.pieces_of(color) {
        push_candidates(&setup, from, piece, &mut out);
    }
    out
}

/// Whether `found` says yes to one of the moves of [`candidates_for`], asked in the same order. The
/// moves are made piece by piece, so an early yes costs the moves of a piece or two, not of all.
pub(crate) fn any_candidate_for(
    variant: &Variant,
    board: &Board,
    en_passant: Option<EnPassant>,
    unseen: Option<&Unseen>,
    color: Color,
    found: &mut dyn FnMut(&Candidate) -> bool,
) -> bool {
    let setup = Walk::moves(variant, board, en_passant, unseen);
    let mut out = Vec::new();
    for (from, piece) in board.pieces_of(color) {
        out.clear();
        push_candidates(&setup, from, piece, &mut out);
        if out.iter().any(&mut *found) {
            return true;
        }
    }
    false
}

pub(crate) fn candidates_from(
    variant: &Variant,
    board: &Board,
    en_passant: Option<EnPassant>,
    unseen: Option<&Unseen>,
    from: Square,
) -> Vec<Candidate> {
    let mut out = Vec::new();
    if let Some(piece) = board.get(from) {
        push_candidates(&Walk::moves(variant, board, en_passant, unseen), from, piece, &mut out);
    }
    out
}

/// What the piece on `from` makes visible: the squares it can move to, plus the enemy pieces it
/// would capture if only royal pieces were not the only ones allowed to. Teleports show nothing.
/// A copying piece sees with its own rules as well as with those it borrows; with `own_rules` it
/// sees with its own rules only, which is what decides what it may borrow (so that this never
/// depends on itself).
pub(crate) fn vision_candidates_from(
    variant: &Variant,
    board: &Board,
    en_passant: Option<EnPassant>,
    from: Square,
    own_rules: bool,
) -> Vec<Candidate> {
    let mut out = Vec::new();
    if let Some(piece) = board.get(from) {
        let setup = Walk {
            vision: true,
            own_rules,
            ..Walk::moves(variant, board, en_passant, None)
        };
        push_candidates(&setup, from, piece, &mut out);
    }
    out
}

fn push_candidates(setup: &Walk, from: Square, piece: Piece, out: &mut Vec<Candidate>) {
    let board = setup.board;
    if setup.variant.has_combined_arms() {
        // Each unit counts on its own, and so does firing.
        let first = out.len();
        let unit = setup.variant.moves_as_a_unit(piece.kind);
        walk(setup, from, piece, &mut |candidate| {
            if !out[first..]
                .iter()
                .any(|other| other.to == candidate.to && (!unit || other.how == candidate.how))
            {
                out.push(candidate);
            }
            false
        });
        return;
    }
    // Rules may overlap (a pawn's one-step and two-step rules both reach the first square): the
    // first rule that reaches a square wins. On a round board a slide and a jump may lead to one free
    // square by two ways (roadmap 43): the jump, which takes a piece, is the move then.
    let round = setup.variant.geometry() == Geometry::Round;
    let first = out.len();
    let mut seen = Squares::default();
    walk(setup, from, piece, &mut |candidate| {
        if seen.insert(board.index(candidate.to)) {
            out.push(candidate);
        } else if round
            && matches!(candidate.how, How::Jump { .. })
            && let Some(known) = out[first..].iter_mut().find(|known| known.to == candidate.to)
            && !matches!(known.how, How::Jump { .. })
        {
            *known = candidate;
        }
        false
    });
}

/// Turns a candidate into moves: one per promotion choice, plus the plain move unless promoting
/// is mandatory. `captures`: the move takes a piece the mover knows of; a piece that stays home
/// after a capture (`returns`, rifle chess) does not promote then, and where only a move into the
/// zone promotes (`[promotions]`), so does a capture.
pub(crate) fn expand(variant: &Variant, candidate: &Candidate, captures: bool, moves: &mut Vec<Move>) {
    if matches!(candidate.how, How::Unit { .. }) {
        moves.push(corps::to_move(variant, candidate));
        return;
    }
    let kind = variant.kind(candidate.piece.kind);
    let promotion = if captures && variant.returns_after_capture(kind) {
        Promotion::None
    } else {
        promotion(variant, candidate.piece, candidate.from, candidate.landing, captures)
    };
    if promotion != Promotion::Mandatory {
        moves.push(Move::new(candidate.from, candidate.to));
    }
    if promotion != Promotion::None {
        for &target in &kind.promotes_to {
            moves.push(Move {
                promotion: Some(variant.kind(target).id.clone()),
                ..Move::new(candidate.from, candidate.to)
            });
        }
    }
}

/// Whether `piece` going from `from` to `landing` promotes. Without a promotion zone it must at
/// the far end of the board, like a chess pawn: where one more step forward leaves the board or
/// falls into a hole. With one it may whenever the move starts or ends in the zone; under
/// `[drops]` it must where it could never move again (a shogi pawn on the last rank).
///
/// Under `[promotions]` with `on_entry` it may when the move enters the zone, or `captures` a piece
/// from or in the zone; and a piece promotes once only.
pub(crate) fn promotion(variant: &Variant, piece: Piece, from: Square, landing: Square, captures: bool) -> Promotion {
    let kind = variant.kind(piece.kind);
    // A piece that lies face down is turned up by its move: only its cover would promote.
    if kind.promotes_to.is_empty() || piece.is_down() || (variant.promotes_once && piece.origin.is_some()) {
        return Promotion::None;
    }
    match kind.promotes_in {
        None => {
            if variant.at_far_end(piece.color, landing) {
                Promotion::Mandatory
            } else {
                Promotion::None
            }
        }
        Some(zone) => {
            if variant.dead_drop(piece.color, piece.kind, landing) {
                return Promotion::Mandatory;
            }
            let (leaves, enters) = (
                variant.in_zone(zone, piece.color, from),
                variant.in_zone(zone, piece.color, landing),
            );
            let may = if variant.promotes_on_entry {
                (enters && !leaves) || (captures && (enters || leaves))
            } else {
                enters || leaves
            };
            if may { Promotion::Optional } else { Promotion::None }
        }
    }
}

/// Carries out `candidate` on `board` and returns the captured piece, if any. Besides moving the
/// piece this swaps places (`swap` rules), removes the piece a jump goes over, brings a piece that
/// `returns` back after a capture, leaves the piece (or the tile) a `leaves` (`leaves_tile`) kind
/// leaves behind, and breaks the tile the piece ends on when it breaks that kind of tile.
pub(crate) fn execute(
    variant: &Variant,
    board: &mut Board,
    candidate: &Candidate,
    promoted_to: Option<KindId>,
) -> Option<Piece> {
    if matches!(candidate.how, How::Unit { .. }) {
        return corps::execute(variant, board, candidate);
    }
    let kind = variant.kind(candidate.piece.kind);
    let mut placed = candidate.piece;
    placed.moved = true;
    if candidate.how == How::Swap {
        let mut other = board.get(candidate.landing);
        if let Some(other) = other.as_mut() {
            other.moved = true;
        }
        board.set(candidate.from, other);
        board.set(candidate.landing, Some(placed));
        return None;
    }
    let captured = match candidate.how {
        // Lifted first: the king may land on its square.
        How::Castle { .. } => None,
        How::EnPassant { victim } | How::Jump { victim, .. } => {
            let captured = board.get(victim);
            board.set(victim, None);
            captured
        }
        _ => board.get(candidate.landing),
    };
    let mut partner = None;
    if let How::Castle { partner_from, .. } = candidate.how {
        partner = board.get(partner_from);
        board.set(partner_from, None);
    }
    board.set(candidate.from, None);
    // A piece that returns (every piece in rifle chess) takes what it hits and goes back where it
    // started; it does not promote there.
    let stands = if captured.is_some() && variant.returns_after_capture(kind) {
        board.set(candidate.landing, None);
        candidate.from
    } else {
        if let Some(kind) = promoted_to {
            // Once taken it goes to a hand as what it was before; or it may not promote again.
            if variant.remembers_promotions() {
                placed.origin = placed.origin.or(Some(placed.kind));
            }
            placed.kind = kind;
        }
        candidate.landing
    };
    board.set(stands, Some(placed));
    if let How::Castle { partner_to, .. } = candidate.how
        && let Some(mut partner) = partner
    {
        partner.moved = true;
        board.set(partner_to, Some(partner));
    }
    if stands != candidate.from
        && let Some(left) = kind.leaves
        && board.get(candidate.from).is_none()
        && tile_allows(&variant.kind(left).enter, board, candidate.from)
    {
        let mut new_piece = Piece::new(candidate.piece.color, left);
        new_piece.moved = true;
        // It shares the secret of the piece that left it: nothing appears out of nowhere.
        new_piece.hidden = candidate.piece.hidden;
        board.set(candidate.from, Some(new_piece));
    }
    if stands != candidate.from
        && let Some(tile) = kind.leaves_tile
        && board.get(candidate.from).is_none()
        && board.tile(candidate.from) == 0
        && !variant.is_portal_end(candidate.from)
    {
        board.set_tile(candidate.from, tile);
    }
    if kind
        .breaks
        .get(usize::from(board.tile(stands)))
        .copied()
        .unwrap_or(false)
    {
        board.set_tile(stands, variant.bare(board.tile(stands)));
    }
    captured
}

/// Where the piece of `candidate` stands once [`execute`] has carried it out.
pub(crate) fn final_square(variant: &Variant, candidate: &Candidate, captured: bool) -> Square {
    if let How::Unit { stays, .. } = candidate.how {
        return if stays { candidate.from } else { candidate.landing };
    }
    if captured && variant.returns_after_capture(variant.kind(candidate.piece.kind)) && candidate.how != How::Swap {
        candidate.from
    } else {
        candidate.landing
    }
}

/// The squares a lame leap of `(df, dr)` crosses before it lands, as offsets from the start: the
/// piece first steps straight along the longer axis, then diagonally. A knight leap crosses one
/// square, an elephant leap of (2, 2) crosses (1, 1). On a hexagonal board: see [`hex_legs`].
pub(crate) fn lame_path(geometry: Geometry, df: i8, dr: i8) -> impl Iterator<Item = (i8, i8)> {
    let on_hexagons = (geometry == Geometry::Hex).then(|| hex_legs(df, dr).unwrap_or_default());
    let on_squares = on_hexagons.is_none().then(|| straight_then_diagonal(df, dr));
    on_squares
        .into_iter()
        .flatten()
        .chain(on_hexagons.into_iter().flatten())
}

fn straight_then_diagonal(df: i8, dr: i8) -> impl Iterator<Item = (i8, i8)> {
    let (ax, ay) = (df.unsigned_abs(), dr.unsigned_abs());
    let (sx, sy) = (df.signum(), dr.signum());
    let diagonal = ax.min(ay);
    let straight = ax.max(ay) - diagonal;
    let (ox, oy) = if ax > ay { (sx, 0) } else { (0, sy) };
    let scale = |unit: i8, times: u8| unit.saturating_mul(i8::try_from(times).unwrap_or(i8::MAX));
    // The last position is the landing square itself.
    (1..straight + diagonal).map(move |step| {
        if step <= straight {
            (scale(ox, step), scale(oy, step))
        } else {
            let extra = step - straight;
            (
                scale(ox, straight).saturating_add(scale(sx, extra)),
                scale(oy, straight).saturating_add(scale(sy, extra)),
            )
        }
    })
}

/// The cells a lame leap crosses on a hexagonal board (roadmap 35): those on its line when it runs
/// along one, else the neighbour from which one step across a corner lands, as for the horse of
/// xiangqi. `None` for a leap that is neither.
pub(crate) fn hex_legs(df: i8, dr: i8) -> Option<Vec<(i8, i8)>> {
    for &(x, y) in HEX_STEPS.iter().chain(&HEX_DIAGONALS) {
        for times in 1..=i8::try_from(MAX_BOARD_SIZE).unwrap_or(i8::MAX) {
            if (x * times, y * times) == (df, dr) {
                return Some((1..times).map(|step| (x * step, y * step)).collect());
            }
        }
    }
    HEX_STEPS
        .iter()
        .find(|&&(x, y)| HEX_DIAGONALS.contains(&(df - x, dr - y)))
        .map(|&leg| vec![leg])
}

/// The squares one move of `(df, dr)` from `square` reaches on a board with seams (the
/// three-kingdoms board, a round board), each with the squares it crosses on the way and whether the
/// move runs turned from there (see [`Geometry::turn`]). `turned`: it already does at `square`.
pub(crate) fn seamed_leaps(
    variant: &Variant,
    square: Square,
    (df, dr): (i8, i8),
    turned: bool,
) -> Vec<(Square, Vec<Square>, bool)> {
    let steps = players::unit_steps(df, dr);
    let mut out = Vec::new();
    let mut ways = vec![(square, Vec::new(), turned, 0usize)];
    while let Some((at, way, turned, done)) = ways.pop() {
        let Some(&(sx, sy)) = steps.get(done) else {
            if done > 0 {
                out.push((at, way, turned));
            }
            continue;
        };
        let (sx, sy) = if turned {
            variant.geometry().turn(sx, sy)
        } else {
            (sx, sy)
        };
        for (next, seam) in variant.step(at, sx, sy).into_iter().flatten() {
            let mut crossed = way.clone();
            if done > 0 {
                crossed.push(at);
            }
            ways.push((next, crossed, turned ^ seam, done + 1));
        }
    }
    out
}

/// The steps of a path move so far (see [`How::Path`]).
type PathSteps = [(i8, i8); MAX_PATH as usize];

/// What a walk looks at.
pub(crate) struct Walk<'a> {
    pub variant: &'a Variant,
    pub board: &'a Board,
    pub en_passant: Option<EnPassant>,
    /// A square to treat as holding a royal enemy piece when it is empty (attack tests).
    pub phantom: Option<Square>,
    /// Skip everything that cannot capture: move-only rules, castling, en passant, teleports.
    pub captures_only: bool,
    /// Walking for vision: enemy pieces that only royal pieces may capture still count as reached,
    /// and teleports are skipped.
    pub vision: bool,
    /// Squares the mover cannot see; see [`candidates_for`].
    pub unseen: Option<&'a Unseen<'a>>,
    /// A copying piece uses its own rules, whatever it could borrow.
    pub own_rules: bool,
    /// Marks every square whose occupant could stop a move on its way: the squares a move
    /// crosses, the screen of a hop, and a portal it would step on. See [`threats`].
    pub crossed: Option<&'a [Cell<bool>]>,
}

impl<'a> Walk<'a> {
    /// A walk that generates moves.
    pub(crate) fn moves(
        variant: &'a Variant,
        board: &'a Board,
        en_passant: Option<EnPassant>,
        unseen: Option<&'a Unseen<'a>>,
    ) -> Walk<'a> {
        Walk {
            variant,
            board,
            en_passant,
            phantom: None,
            captures_only: false,
            vision: false,
            unseen,
            own_rules: false,
            crossed: None,
        }
    }
}

/// Generates the moves of `piece` on `from` and hands them to `visit` until it returns `true`.
/// Returns whether it was stopped that way. The same square may be visited more than once when
/// rules overlap.
///
/// The kinds that move in ordinary ways take the short way of [`crate::quick`], which gives the same.
fn walk<F: FnMut(Candidate) -> bool>(setup: &Walk, from: Square, piece: Piece, visit: &mut F) -> bool {
    let variant = setup.variant;
    if setup.phantom.is_none() && setup.crossed.is_none() && variant.quick(piece.kind).walks {
        return quick::walk(
            variant,
            setup.board,
            setup.en_passant,
            setup.captures_only,
            from,
            piece,
            visit,
        ) || castles(setup, from, piece, visit);
    }
    // Units of combined arms stuck in mud still shoot: their walker sees to it (roadmap 30).
    if variant.has_slow_tiles()
        && !variant.moves_as_a_unit(piece.kind)
        && variant.tile_kind(setup.board.tile(from)).slows
    {
        // A piece stuck in mud goes no further than a king, though a troop shoots farther.
        let mut near =
            |candidate: Candidate| (variant.is_king_move(from, candidate.to) || candidate.fires()) && visit(candidate);
        return walk_unslowed(setup, from, piece, &mut near);
    }
    walk_unslowed(setup, from, piece, visit)
}

/// The piece next to `from` that keeps `piece` there from moving: one that freezes, or an enemy one
/// that paralyzes. `in_fog` says which squares the mover cannot see: enemy pieces there do not
/// count, for it does not know of them.
pub(crate) fn frozen_by(
    variant: &Variant,
    board: &Board,
    from: Square,
    piece: Piece,
    in_fog: &dyn Fn(Square) -> bool,
) -> Option<Square> {
    if !variant.has_auras() {
        return None;
    }
    let kind = variant.kind(piece.kind);
    variant.neighbours(from).find(|&square| {
        board.get(square).is_some_and(|other| {
            let other_kind = variant.kind(other.kind);
            let freezes = other_kind.freezes && !kind.freezes;
            // A chameleon paralyzes the enemy pieces that paralyze (roadmap 21).
            let paralyzes = other.color != piece.color
                && (other_kind.paralyzes || (kind.paralyzes && other_kind.copies == Some(Copies::Victims)));
            (freezes || paralyzes) && (other.color == piece.color || !in_fog(square))
        })
    })
}

/// The piece that shields a royal piece on `square` from the captures of `taker`, as far as that
/// side knows (see [`frozen_by`]).
pub(crate) fn shield_of(
    variant: &Variant,
    board: &Board,
    square: Square,
    taker: Color,
    in_fog: &dyn Fn(Square) -> bool,
) -> Option<Square> {
    if !variant.has_auras() {
        return None;
    }
    board
        .pieces()
        .find(|&(at, other)| {
            let range = variant.kind(other.kind).shields;
            other.color != taker && range > 0 && variant.apart(at, square) <= range && !in_fog(at)
        })
        .map(|(at, _)| at)
}

/// The piece that guards a non-royal piece of `color` on `square`, as far as the taker knows (see
/// [`frozen_by`]).
pub(crate) fn guard_of(
    variant: &Variant,
    board: &Board,
    square: Square,
    color: Color,
    in_fog: &dyn Fn(Square) -> bool,
) -> Option<Square> {
    if !variant.has_auras() {
        return None;
    }
    board
        .pieces()
        .find(|&(at, other)| {
            let range = variant.kind(other.kind).guards;
            other.color == color && range > 0 && at != square && variant.apart(at, square) <= range && !in_fog(at)
        })
        .map(|(at, _)| at)
}

/// The squares the piece on `from` would reach if nothing protected the enemy pieces and, with
/// `unslowed`, if the tile it stands on did not slow it. For telling why a move is not possible.
pub(crate) fn free_reach(variant: &Variant, board: &Board, from: Square, unslowed: bool) -> Vec<Square> {
    let mut out = Vec::new();
    if let Some(piece) = board.get(from) {
        let setup = Walk {
            vision: true,
            ..Walk::moves(variant, board, None, None)
        };
        let mut visit = |candidate: Candidate| {
            out.push(candidate.to);
            false
        };
        if unslowed {
            walk_unslowed(&setup, from, piece, &mut visit);
        } else {
            walk(&setup, from, piece, &mut visit);
        }
    }
    out
}

/// [`walk`] for a piece that stands on a tile that does not slow it.
fn walk_unslowed(setup: &Walk, from: Square, piece: Piece, visit: &mut dyn FnMut(Candidate) -> bool) -> bool {
    if setup.variant.moves_as_a_unit(piece.kind) {
        return corps::walk(setup, from, piece, visit);
    }
    let &Walk {
        variant,
        board,
        en_passant,
        phantom,
        captures_only,
        vision,
        unseen,
        own_rules,
        crossed,
    } = setup;
    let mark = |square: Square| {
        if let Some(crossed) = crossed {
            crossed[board.index(square)].set(true);
        }
    };
    // Whether a recording walk marks the squares of a straight way from `origin` along `step`:
    // only when that way could end on the phantom target. Through a portal any way could.
    let toward = |origin: Square, step: (i8, i8)| {
        crossed.is_some()
            && (variant.has_portals()
                || variant.geometry().has_seams()
                || phantom.is_none_or(|target| on_ray(origin, step, target)))
    };
    let kind = variant.kind(piece.kind);
    let (width, height) = (board.width(), board.height());
    // A square the mover cannot see under fog: what an enemy piece there does to the mover's
    // pieces is unknown to it, so it is left out (the move then meets the truth, see
    // `crate::GameState::apply`).
    let in_fog = |square: Square| unseen.is_some_and(|unseen| unseen.contains(square));
    // A frozen piece has no move, nor one an enemy paralyzer stands next to. It still sees what it
    // could reach.
    if !vision && variant.has_auras() && frozen_by(variant, board, from, piece, &in_fog).is_some() {
        return false;
    }
    let frame = variant.frame(piece.color);
    let seams = variant.geometry().has_seams();
    // On the three-kingdoms board a piece in another player's half moves turned half round; on a round
    // board forward is outwards there.
    let abroad = variant.abroad(piece.color, from);
    let is_phantom = |square: Square| phantom == Some(square) && board.get(square).is_none();
    // The phantom only needs a colour; its kind is never looked up.
    let occupant = |square: Square| {
        board
            .get(square)
            .or_else(|| is_phantom(square).then_some(Piece::new(piece.color.opposite(), piece.kind)))
    };
    // Whether a hop of `rule` leaves the piece on `square` alone: it neither jumps over it nor
    // takes it (`shuns`).
    let shunned = |rule: &CompiledRule, square: Square| {
        board
            .get(square)
            .is_some_and(|other| !rule.target_kinds[usize::from(other.kind.0)])
    };
    // Whether a royal enemy piece on `square` is out of reach because a piece of its side shields
    // it, as far as the mover knows.
    let shielded = |square: Square| shield_of(variant, board, square, piece.color, &in_fog).is_some();
    // Whether a non-royal enemy piece on `square` is out of reach because a piece of its side
    // guards it, as far as the mover knows.
    let guarded = |square: Square, color: Color| guard_of(variant, board, square, color, &in_fog).is_some();
    // An enemy piece on `square` that this piece may not capture. Vision ignores all of it: a
    // piece sees what it could take but for the rules that protect it.
    let immune = |square: Square, teleport: bool| {
        if vision {
            return false;
        }
        let real = board.get(square).filter(|other| other.color != piece.color);
        let royal = is_phantom(square) || real.is_some_and(|other| variant.holds_royal(other));
        if royal && (kind.spares_royal || shielded(square)) {
            return true;
        }
        real.is_some_and(|other| {
            let other_kind = variant.kind(other.kind);
            (other_kind.only_royal_captures && !kind.royal)
                || !kind.takes(other.kind)
                || (teleport && other_kind.warded)
                || variant.shelters(board, square, other)
                || (!royal && guarded(square, other.color))
        })
    };
    let enters = |square: Square| tile_allows(&kind.enter, board, square);
    // A square a moving piece may cross: free, on a tile it can travel over, and not a portal
    // (stepping on a portal ends the move).
    let crosses = |square: Square| {
        occupant(square).is_none()
            && tile_allows(&kind.pass, board, square)
            && variant.portal_exit(board.portal_stop(), square).is_none()
    };
    // Where a move onto `to` ends: on `to`, or through the portal there when `to` is free.
    let arrive = |rule: &CompiledRule, mode: MoveMode, to: Square| -> Option<Square> {
        // Beside the units of combined arms a piece shoots what it reaches where it cannot stand.
        if !enters(to) && !(rule.remote.is_some() && occupant(to).is_some()) {
            return None;
        }
        if variant.portal_exit(board.portal_stop(), to).is_some() {
            // A piece standing on the portal keeps the move from going through it.
            mark(to);
        }
        let (landing, found) = match occupant(to) {
            Some(found) => (to, Some(found)),
            None => match variant.portal_exit(board.portal_stop(), to) {
                // Coming back out where the piece started would be no move at all.
                Some(exit) if exit == from => return None,
                Some(exit) => (exit, occupant(exit)),
                None => (to, None),
            },
        };
        if !accepts(mode, found, piece.color) || immune(landing, false) {
            return None;
        }
        if rule.kind == MoveKind::Hop && shunned(rule, landing) {
            return None;
        }
        if rule.royal_only && !(is_phantom(landing) || found.is_some_and(|found| variant.holds_royal(found))) {
            return None;
        }
        if !variant.zone_allows(rule, piece, landing) {
            return None;
        }
        Some(landing)
    };
    // An en passant capture lands on an empty square, so it needs its own test.
    let takes_en_passant = |rule: &CompiledRule, mode: MoveMode, to: Square| match en_passant {
        Some(ep)
            if !captures_only
                && kind.en_passant
                && mode == MoveMode::Capture
                && !rule.royal_only
                && ep.target == to
                && board.get(to).is_none()
                && enters(to)
                && variant.portal_exit(board.portal_stop(), to).is_none()
                && variant.zone_allows(rule, piece, to) =>
        {
            board
                .get(ep.victim)
                .is_some_and(|victim| victim.color != piece.color && !variant.shelters(board, ep.victim, victim))
                .then_some(ep.victim)
        }
        _ => None,
    };

    // The rule sets the piece moves with, each with whether it may capture with them and, for a
    // chameleon, the only kind it may capture with them. A copying piece moves with the rules of
    // the kinds it borrows from, and sees with those and its own.
    let own: &[CompiledRule] = &kind.rules;
    let mut rule_sets: Vec<(&[CompiledRule], bool, Option<KindId>)> = Vec::new();
    match kind.copies.filter(|_| !own_rules) {
        None => rule_sets.push((own, true, None)),
        // Without a move to copy (none yet, or one it did not see) it moves with its own rules.
        Some(Copies::LastEnemyMover) => match board.borrowed(piece.color).last_enemy {
            LastEnemy::Kind(id) if variant.kind(id).may_be_copied() => {
                rule_sets.push((variant.kind(id).rules.as_slice(), true, None));
                if vision {
                    rule_sets.push((own, true, None));
                }
            }
            LastEnemy::Kind(_) | LastEnemy::Unseen | LastEnemy::NotYet => rule_sets.push((own, true, None)),
        },
        Some(Copies::EnemyKinds) => {
            for other in board
                .borrowed(piece.color)
                .enemy_kinds
                .iter()
                .map(|&id| variant.kind(id))
                .filter(|other| other.may_be_copied())
            {
                rule_sets.push((other.rules.as_slice(), true, None));
            }
            if rule_sets.is_empty() || vision {
                rule_sets.push((own, true, None));
            }
        }
        // A chameleon moves with its own rules, and takes each kind in sight the way it moves.
        Some(Copies::Victims) => {
            rule_sets.push((own, true, None));
            for &id in &board.borrowed(piece.color).enemy_kinds {
                if variant.kind(id).may_be_copied() {
                    rule_sets.push((variant.kind(id).rules.as_slice(), true, Some(id)));
                }
            }
        }
    }
    // Neighbours of its side may grant it their moves; some pieces only move with those.
    if variant.has_granters() {
        for square in variant.neighbours(from) {
            if let Some(other) = board.get(square)
                && other.color == piece.color
                && let Some(granted) = variant.kind(other.kind).grants
            {
                let rules = variant.kind(granted).rules.as_slice();
                if !rule_sets
                    .iter()
                    .any(|(set, _, only)| only.is_none() && std::ptr::eq(*set, rules))
                {
                    rule_sets.push((rules, !kind.granted_moves_only(), None));
                }
            }
        }
    }

    for (rule, may_capture, only) in rule_sets
        .iter()
        .flat_map(|&(rules, may_capture, only)| rules.iter().map(move |rule| (rule, may_capture, only)))
    {
        // A chameleon's borrowed rule only takes a piece of the kind it was borrowed from.
        let mut only_takes = |mut candidate: Candidate| {
            if rule.remote.is_some() && !enters(candidate.landing) {
                candidate.how = How::Unit {
                    unit: Unit::Whole,
                    stays: true,
                };
            }
            if let Some(prey) = only
                && !vision
            {
                let target = candidate.taken_on();
                let found = board.get(target);
                let fits = found.is_some_and(|found| found.color != piece.color && found.kind == prey)
                    || (found.is_none() && is_phantom(target) && variant.kind(prey).royal);
                if !candidate.how.captures() || !fits {
                    return false;
                }
            }
            visit(candidate)
        };
        let visit: &mut dyn FnMut(Candidate) -> bool = &mut only_takes;
        let mode = if may_capture { rule.mode } else { MoveMode::Move };
        if !may_capture && rule.mode == MoveMode::Capture {
            continue;
        }
        if (rule.only_unmoved && piece.moved) || (captures_only && mode == MoveMode::Move) {
            continue;
        }
        if rule
            .from_zone
            .is_some_and(|zone| !variant.in_zone(zone, piece.color, from))
        {
            continue;
        }
        let captures = mode != MoveMode::Move;
        match rule.kind {
            MoveKind::Teleport => {
                if vision {
                    continue;
                }
                for to in board.squares() {
                    if to == from
                        || variant.portal_exit(board.portal_stop(), to).is_some()
                        || !enters(to)
                        || !variant.zone_allows(rule, piece, to)
                    {
                        continue;
                    }
                    let target = if mode == MoveMode::Capture {
                        // An enemy piece in sight, of the right colour, that it may take.
                        occupant(to).is_some_and(|other| other.color != piece.color)
                            && (!rule.same_color || (to.file + to.rank) % 2 == (from.file + from.rank) % 2)
                            && !in_fog(to)
                            && !immune(to, true)
                            && !(rule.royal_only
                                && !(is_phantom(to)
                                    || board.get(to).is_some_and(|other| variant.kind(other.kind).royal)))
                    } else {
                        // Squares that look empty: really empty, or an enemy piece in the fog.
                        !captures_only
                            && match board.get(to) {
                                None => true,
                                Some(other) => other.color != piece.color && in_fog(to),
                            }
                    };
                    if target
                        && visit(Candidate {
                            from,
                            piece,
                            to,
                            landing: to,
                            how: How::Teleport,
                        })
                    {
                        return true;
                    }
                }
                continue;
            }
            MoveKind::Swap => {
                // A swap would show where a piece in ambush stands: neither may be one.
                if vision || captures_only || piece.hidden {
                    continue;
                }
                for (to, other) in board.pieces() {
                    if to == from
                        || other.color != piece.color
                        || other.hidden
                        || !enters(to)
                        || !tile_allows(&variant.kind(other.kind).enter, board, from)
                        || !variant.zone_allows(rule, piece, to)
                    {
                        continue;
                    }
                    if visit(Candidate {
                        from,
                        piece,
                        to,
                        landing: to,
                        how: How::Swap,
                    }) {
                        return true;
                    }
                }
                continue;
            }
            MoveKind::Edge => {
                let ring = perimeter(variant);
                let Some(start) = ring.iter().position(|&square| square == from) else {
                    continue;
                };
                let record =
                    crossed.is_some() && (variant.has_portals() || phantom.is_none_or(|target| ring.contains(&target)));
                for clockwise in [true, false] {
                    let mut index = start;
                    for _ in 1..ring.len() {
                        index = ring_next(&ring, index, clockwise);
                        let to = ring[index];
                        if let Some(landing) = arrive(rule, mode, to)
                            && visit(Candidate {
                                from,
                                piece,
                                to,
                                landing,
                                how: How::Edge { clockwise, captures },
                            })
                        {
                            return true;
                        }
                        if record {
                            mark(to);
                        }
                        if !crosses(to) {
                            break;
                        }
                    }
                }
                continue;
            }
            MoveKind::Path => {
                // Breadth first: every square is reached by a shortest way and visited once; on a round
                // board once turned and once not, for the piece goes on differently from there.
                let state = |square: Square, turned: bool| board.index(square) + usize::from(turned) * board.area();
                let mut reached = vec![false; board.area() * if seams { 2 } else { 1 }];
                for turned in [false, seams] {
                    reached[state(from, turned)] = true;
                }
                let mut frontier: Vec<(Square, bool, PathSteps, u8)> =
                    vec![(from, abroad, [(0, 0); MAX_PATH as usize], 0)];
                for _ in 0..rule.max {
                    let mut next_frontier = Vec::new();
                    for &(square, turned, steps, len) in &frontier {
                        let options: Vec<(i8, i8)> = match rule.turn {
                            Some(Turn::Fan) if len > 0 => Turn::fan(steps[0].0, steps[0].1).to_vec(),
                            _ => rule.vectors.iter().map(|&(df, dr)| frame.orient(df, dr)).collect(),
                        };
                        for (df, dr) in options {
                            let Some((to, turned)) = variant.stride(square, (df, dr), turned) else {
                                continue;
                            };
                            let index = state(to, turned);
                            if reached[index] {
                                continue;
                            }
                            reached[index] = true;
                            let mut path = steps;
                            path[usize::from(len)] = (df, dr);
                            let path_len = len + 1;
                            if let Some(landing) = arrive(rule, mode, to)
                                && visit(Candidate {
                                    from,
                                    piece,
                                    to,
                                    landing,
                                    how: How::Path {
                                        steps: path,
                                        len: path_len,
                                        captures,
                                    },
                                })
                            {
                                return true;
                            }
                            mark(to);
                            if crosses(to) {
                                next_frontier.push((to, turned, path, path_len));
                            }
                        }
                    }
                    frontier = next_frontier;
                }
                continue;
            }
            MoveKind::Leap | MoveKind::Slide | MoveKind::Bent | MoveKind::Hop | MoveKind::Jump => {}
        }
        for &(df, dr) in &rule.vectors {
            let (df, dr) = frame.orient(df, dr);
            if seams && !matches!(rule.kind, MoveKind::Bent | MoveKind::Jump) {
                // The three-kingdoms board (roadmap 19) and round boards (roadmap 41): every move goes
                // step by step over the seams, so a way may fork and turn, and on a ring come back to
                // where it began: it ends there. A recording walk marks everything it crosses. The
                // three-kingdoms board knows no other moves (`Variant::build`); bent moves and jumps
                // go by `Variant::stride`, which knows round boards (roadmap 43).
                let record = crossed.is_some();
                match rule.kind {
                    MoveKind::Leap => {
                        for (to, way, _) in seamed_leaps(variant, from, (df, dr), abroad) {
                            if rule.lame && record {
                                way.iter().for_each(|&square| mark(square));
                            }
                            if to == from || (rule.lame && !way.iter().all(|&square| crosses(square))) {
                                continue;
                            }
                            let how = match arrive(rule, mode, to) {
                                Some(landing) => Some((
                                    landing,
                                    How::Leap {
                                        vector: (df, dr),
                                        captures,
                                        lame: rule.lame,
                                    },
                                )),
                                None => takes_en_passant(rule, mode, to).map(|victim| (to, How::EnPassant { victim })),
                            };
                            if let Some((landing, how)) = how
                                && visit(Candidate {
                                    from,
                                    piece,
                                    to,
                                    landing,
                                    how,
                                })
                            {
                                return true;
                            }
                        }
                    }
                    MoveKind::Slide => {
                        let mut ways = vec![(from, abroad, 0u16)];
                        while let Some((current, turned, steps)) = ways.pop() {
                            if rule.max != 0 && steps >= u16::from(rule.max) {
                                continue;
                            }
                            for (to, _, turned) in seamed_leaps(variant, current, (df, dr), turned) {
                                if to == from {
                                    continue;
                                }
                                let landing = if steps + 1 < u16::from(rule.min) {
                                    None
                                } else {
                                    arrive(rule, mode, to)
                                };
                                if let Some(landing) = landing
                                    && visit(Candidate {
                                        from,
                                        piece,
                                        to,
                                        landing,
                                        how: How::Slide {
                                            step: (df, dr),
                                            captures,
                                            min: rule.min,
                                        },
                                    })
                                {
                                    return true;
                                }
                                if record {
                                    mark(to);
                                }
                                if crosses(to) {
                                    ways.push((to, turned, steps + 1));
                                }
                            }
                        }
                    }
                    MoveKind::Hop => {
                        // (square, turned half round, past the screen, steps past it)
                        let mut ways = vec![(from, abroad, false, 0u16)];
                        while let Some((current, turned, screened, steps)) = ways.pop() {
                            if screened && rule.max != 0 && steps >= u16::from(rule.max) {
                                continue;
                            }
                            for (next, _, turned) in seamed_leaps(variant, current, (df, dr), turned) {
                                if next == from {
                                    continue;
                                }
                                if record {
                                    mark(next);
                                }
                                if !screened {
                                    if shunned(rule, next) {
                                        continue;
                                    }
                                    if occupant(next).is_some() {
                                        ways.push((next, turned, true, 0));
                                    } else if crosses(next) {
                                        ways.push((next, turned, false, 0));
                                    }
                                    continue;
                                }
                                if let Some(landing) = arrive(rule, mode, next)
                                    && visit(Candidate {
                                        from,
                                        piece,
                                        to: next,
                                        landing,
                                        how: How::Hop {
                                            step: (df, dr),
                                            captures,
                                        },
                                    })
                                {
                                    return true;
                                }
                                if crosses(next) {
                                    ways.push((next, turned, true, steps + 1));
                                }
                            }
                        }
                    }
                    _ => {}
                }
                continue;
            }
            match rule.kind {
                MoveKind::Leap => {
                    let Some(to) = from.offset(df, dr, width, height) else {
                        continue;
                    };
                    if rule.lame
                        && crossed.is_some()
                        && (variant.has_portals() || phantom.is_none_or(|target| to == target))
                    {
                        for (x, y) in lame_path(variant.geometry(), df, dr) {
                            if let Some(square) = from.offset(x, y, width, height) {
                                mark(square);
                            }
                        }
                    }
                    if rule.lame
                        && !lame_path(variant.geometry(), df, dr)
                            .all(|(x, y)| from.offset(x, y, width, height).is_some_and(&crosses))
                    {
                        continue;
                    }
                    let how = if let Some(landing) = arrive(rule, mode, to) {
                        Some((
                            landing,
                            How::Leap {
                                vector: (df, dr),
                                captures,
                                lame: rule.lame,
                            },
                        ))
                    } else {
                        takes_en_passant(rule, mode, to).map(|victim| (to, How::EnPassant { victim }))
                    };
                    if let Some((landing, how)) = how
                        && visit(Candidate {
                            from,
                            piece,
                            to,
                            landing,
                            how,
                        })
                    {
                        return true;
                    }
                }
                MoveKind::Slide => {
                    let record = toward(from, (df, dr));
                    let mut current = from;
                    let mut steps: u16 = 0;
                    while rule.max == 0 || steps < u16::from(rule.max) {
                        let Some(to) = current.offset(df, dr, width, height) else {
                            break;
                        };
                        let how = if steps + 1 < u16::from(rule.min) {
                            // Too close: the piece may pass this square but not stop on it.
                            None
                        } else if let Some(landing) = arrive(rule, mode, to) {
                            Some((
                                landing,
                                How::Slide {
                                    step: (df, dr),
                                    captures,
                                    min: rule.min,
                                },
                            ))
                        } else {
                            takes_en_passant(rule, mode, to).map(|victim| (to, How::EnPassant { victim }))
                        };
                        if let Some((landing, how)) = how
                            && visit(Candidate {
                                from,
                                piece,
                                to,
                                landing,
                                how,
                            })
                        {
                            return true;
                        }
                        if record {
                            mark(to);
                        }
                        if !crosses(to) {
                            break;
                        }
                        current = to;
                        steps += 1;
                    }
                }
                MoveKind::Bent => {
                    let Some((corner, bend)) = variant.stride(from, (df, dr), abroad) else {
                        continue;
                    };
                    if rule.min <= 1
                        && let Some(landing) = arrive(rule, mode, corner)
                        && visit(Candidate {
                            from,
                            piece,
                            to: corner,
                            landing,
                            how: How::Leap {
                                vector: (df, dr),
                                captures,
                                lame: false,
                            },
                        })
                    {
                        return true;
                    }
                    let turns = rule.turn.map_or([None, None], |turn| turn.steps(df, dr));
                    if turns.into_iter().flatten().any(|step| toward(corner, step)) {
                        mark(corner);
                    }
                    if !crosses(corner) {
                        continue;
                    }
                    for step in turns.into_iter().flatten() {
                        let record = toward(corner, step);
                        let mut current = (corner, bend);
                        // The first leg was step one.
                        let mut steps: u16 = 1;
                        while rule.max == 0 || steps < u16::from(rule.max) {
                            let Some((to, turned)) = variant.stride(current.0, step, current.1) else {
                                break;
                            };
                            // Round a ring the way ends where it began, or bent.
                            if to == from || to == corner {
                                break;
                            }
                            if steps + 1 >= u16::from(rule.min)
                                && let Some(landing) = arrive(rule, mode, to)
                                && visit(Candidate {
                                    from,
                                    piece,
                                    to,
                                    landing,
                                    how: How::Bent {
                                        leg: (df, dr),
                                        step,
                                        captures,
                                        min: rule.min,
                                    },
                                })
                            {
                                return true;
                            }
                            if record {
                                mark(to);
                            }
                            if !crosses(to) {
                                break;
                            }
                            current = (to, turned);
                            steps += 1;
                        }
                    }
                }
                MoveKind::Hop => {
                    let record = toward(from, (df, dr));
                    // Travel to the screen: the first piece on the line.
                    let mut current = from;
                    let screen = loop {
                        let Some(next) = current.offset(df, dr, width, height) else {
                            break None;
                        };
                        if record {
                            mark(next);
                        }
                        if shunned(rule, next) {
                            break None;
                        }
                        if occupant(next).is_some() {
                            break Some(next);
                        }
                        if !crosses(next) {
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
                        if let Some(landing) = arrive(rule, mode, to)
                            && visit(Candidate {
                                from,
                                piece,
                                to,
                                landing,
                                how: How::Hop {
                                    step: (df, dr),
                                    captures,
                                },
                            })
                        {
                            return true;
                        }
                        if record {
                            mark(to);
                        }
                        if !crosses(to) {
                            break;
                        }
                        current = to;
                        steps += 1;
                    }
                }
                MoveKind::Jump => {
                    let record = toward(from, (df, dr));
                    let jump = |victim: Square| How::Jump { step: (df, dr), victim };
                    // The next square of the line; round a ring it ends where it began.
                    let stride = |(at, turned): (Square, bool)| {
                        variant.stride(at, (df, dr), turned).filter(|(next, _)| *next != from)
                    };
                    // A long leap (`multi`) goes on from `start`, an empty square right behind a
                    // piece it jumped (the first one on `first`): it may land on every empty square
                    // further along, and jump every enemy piece it meets that has an empty square
                    // right behind. Under vision it sees all of that, and the piece that stops it.
                    let long_leap =
                        |visit: &mut dyn FnMut(Candidate) -> bool, start: (Square, bool), first: Square| -> bool {
                            let candidate = |to: Square| Candidate {
                                from,
                                piece,
                                to,
                                landing: to,
                                how: jump(first),
                            };
                            let lands = |to: Square| enters(to) && variant.zone_allows(rule, piece, to);
                            let mut current = start;
                            while let Some((next, turned)) = stride(current) {
                                if record {
                                    mark(next);
                                }
                                let Some(found) = occupant(next) else {
                                    if !crosses(next) {
                                        return false;
                                    }
                                    if (vision || lands(next)) && visit(candidate(next)) {
                                        return true;
                                    }
                                    current = (next, turned);
                                    continue;
                                };
                                if vision && visit(candidate(next)) {
                                    return true;
                                }
                                let Some(behind) = stride((next, turned)) else {
                                    return false;
                                };
                                let beyond = behind.0;
                                if record {
                                    mark(beyond);
                                }
                                let jumps = found.color != piece.color
                                    && only.is_none_or(|prey| found.kind == prey)
                                    && tile_allows(&kind.pass, board, next)
                                    && variant.portal_exit(board.portal_stop(), next).is_none()
                                    && (vision || !immune(next, false))
                                    && crosses(beyond);
                                if !jumps {
                                    return false;
                                }
                                if (vision || lands(beyond)) && visit(candidate(beyond)) {
                                    return true;
                                }
                                current = behind;
                            }
                            false
                        };
                    // Over empty squares it may cross, at most `max` steps, to the first piece.
                    let mut current = (from, abroad);
                    let mut steps: u16 = 0;
                    let met = loop {
                        if rule.max != 0 && steps >= u16::from(rule.max) {
                            break None;
                        }
                        let Some((next, turned)) = stride(current) else {
                            break None;
                        };
                        steps += 1;
                        if record {
                            mark(next);
                        }
                        if occupant(next).is_some() {
                            break Some((next, turned));
                        }
                        if !crosses(next) {
                            break None;
                        }
                        // It sees the squares it travels over.
                        if vision
                            && visit(Candidate {
                                from,
                                piece,
                                to: next,
                                landing: next,
                                how: jump(next),
                            })
                        {
                            return true;
                        }
                        current = (next, turned);
                    };
                    let Some((victim, turned)) = met else {
                        continue;
                    };
                    let behind = stride((victim, turned));
                    let landing = behind.map(|(square, _)| square);
                    if record && let Some(landing) = landing {
                        mark(landing);
                    }
                    let enemy = occupant(victim).is_some_and(|found| found.color != piece.color);
                    if vision {
                        // It sees the piece it meets, and behind an enemy one the square it would
                        // land on, whatever stands there.
                        for seen in std::iter::once(victim).chain(landing.filter(|_| enemy)) {
                            if visit(Candidate {
                                from,
                                piece,
                                to: seen,
                                landing: seen,
                                how: jump(victim),
                            }) {
                                return true;
                            }
                        }
                        // A long leaper sees on along the line as far as it could go.
                        if rule.multi
                            && enemy
                            && let Some(behind) = behind
                            && crosses(behind.0)
                            && long_leap(&mut *visit, behind, victim)
                        {
                            return true;
                        }
                        continue;
                    }
                    let Some(behind) = behind else {
                        continue;
                    };
                    let landing = behind.0;
                    if rule.multi {
                        let first = enemy
                            && tile_allows(&kind.pass, board, victim)
                            && variant.portal_exit(board.portal_stop(), victim).is_none()
                            && !immune(victim, false)
                            && !rule.royal_only
                            && crosses(landing);
                        if first {
                            if enters(landing)
                                && variant.zone_allows(rule, piece, landing)
                                && visit(Candidate {
                                    from,
                                    piece,
                                    to: landing,
                                    landing,
                                    how: jump(victim),
                                })
                            {
                                return true;
                            }
                            if long_leap(&mut *visit, behind, victim) {
                                return true;
                            }
                        }
                        continue;
                    }
                    let takes = enemy
                        && tile_allows(&kind.pass, board, victim)
                        && variant.portal_exit(board.portal_stop(), victim).is_none()
                        && !immune(victim, false)
                        && (!rule.royal_only
                            || is_phantom(victim)
                            || board.get(victim).is_some_and(|found| variant.kind(found.kind).royal))
                        && occupant(landing).is_none()
                        && enters(landing)
                        && variant.portal_exit(board.portal_stop(), landing).is_none()
                        && variant.zone_allows(rule, piece, landing);
                    if takes
                        && visit(Candidate {
                            from,
                            piece,
                            to: landing,
                            landing,
                            how: jump(victim),
                        })
                    {
                        return true;
                    }
                }
                MoveKind::Teleport | MoveKind::Path | MoveKind::Edge | MoveKind::Swap => break,
            }
        }
    }

    castles(setup, from, piece, visit)
}

/// The castling moves of `piece` on `from`, if it has any.
fn castles(setup: &Walk, from: Square, piece: Piece, visit: &mut dyn FnMut(Candidate) -> bool) -> bool {
    let (variant, board) = (setup.variant, setup.board);
    let kind = variant.kind(piece.kind);
    if !kind.castling || piece.moved || setup.captures_only {
        return false;
    }
    let in_fog = |square: Square| setup.unseen.is_some_and(|unseen| unseen.contains(square));
    if variant.fischer_castling {
        for (partner_from, partner) in board.pieces() {
            if partner_from.rank == from.rank
                && partner.color == piece.color
                && !partner.moved
                && variant.kind(partner.kind).castle_partner
                && partner_from != from
                && let Some(candidate) = fischer_castle(variant, board, from, piece, partner_from)
                && !castle_path(&candidate).iter().any(|&square| in_fog(square))
                && visit(candidate)
            {
                return true;
            }
        }
    } else {
        for direction in [-1i8, 1] {
            if let Some(candidate) = castle(variant, board, kind, from, piece, direction)
                && visit(candidate)
            {
                return true;
            }
        }
    }
    false
}

/// The castling of Chess960 of the unmoved `piece` with the unmoved partner on `partner_from`: every
/// square either of them crosses or lands on is free of other pieces and an ordinary one. The
/// player names the square of the partner, which no other move of the king can mean.
fn fischer_castle(
    variant: &Variant,
    board: &Board,
    from: Square,
    piece: Piece,
    partner_from: Square,
) -> Option<Candidate> {
    let width = board.width();
    let (king_file, partner_file) = if partner_from.file > from.file {
        (width.checked_sub(2)?, width.checked_sub(3)?)
    } else {
        (2, 3)
    };
    // On a narrower board the two sides would meet.
    if width < 6 {
        return None;
    }
    let landing = Square::new(king_file, from.rank);
    let candidate = Candidate {
        from,
        piece,
        to: partner_from,
        landing,
        how: How::Castle {
            partner_from,
            partner_to: Square::new(partner_file, from.rank),
        },
    };
    castle_path(&candidate)
        .iter()
        .all(|&square| {
            board.get(square).is_none()
                && board.tile(square) == 0
                && variant.portal_exit(board.portal_stop(), square).is_none()
        })
        .then_some(candidate)
}

/// The squares the two pieces of a castling move cross or land on, the ones they start from left
/// out, those nearest to the king first. Empty for any other move.
pub(crate) fn castle_path(candidate: &Candidate) -> Vec<Square> {
    let How::Castle {
        partner_from,
        partner_to,
    } = candidate.how
    else {
        return Vec::new();
    };
    let from = candidate.from;
    let mut out: Vec<Square> = Vec::new();
    for (start, end) in [(from, candidate.landing), (partner_from, partner_to)] {
        // Along a rank, or along a file for the players at the sides of a cross.
        for file in start.file.min(end.file)..=start.file.max(end.file) {
            for rank in start.rank.min(end.rank)..=start.rank.max(end.rank) {
                let square = Square::new(file, rank);
                if square != from && square != partner_from && !out.contains(&square) {
                    out.push(square);
                }
            }
        }
    }
    out.sort_by_key(|square| square.file.abs_diff(from.file) + square.rank.abs_diff(from.rank));
    out
}

/// The castling move of the unmoved `piece` towards `direction`, if there is one: the first
/// piece met must be an unmoved partner of its colour, at least three files away, and every
/// square in between must be an ordinary one (plain tile, no portal).
fn castle(
    variant: &Variant,
    board: &Board,
    kind: &PieceKind,
    from: Square,
    piece: Piece,
    direction: i8,
) -> Option<Candidate> {
    let (width, height) = (board.width(), board.height());
    if !kind.castling {
        return None;
    }
    // Along the player's own rank: with more than two players it may be a file of the board.
    let (df, dr) = variant.orient(piece.color, direction, 0);
    let mut current = from;
    let mut distance: u8 = 0;
    loop {
        current = current.offset(df, dr, width, height)?;
        distance += 1;
        if let Some(other) = board.get(current) {
            let is_partner = other.color == piece.color && !other.moved && variant.kind(other.kind).castle_partner;
            // With fewer than two squares in between there is no room for both pieces.
            if !is_partner || distance < 3 {
                return None;
            }
            break;
        }
        if board.tile(current) != 0 || variant.portal_exit(board.portal_stop(), current).is_some() {
            return None;
        }
    }
    let crossed = from.offset(df, dr, width, height)?;
    let to = from.offset(df.saturating_mul(2), dr.saturating_mul(2), width, height)?;
    Some(Candidate {
        from,
        piece,
        to,
        landing: to,
        how: How::Castle {
            partner_from: current,
            partner_to: crossed,
        },
    })
}

/// Looks up the tile under `square` in a per-tile permission list of a piece kind.
pub(crate) fn tile_allows(permissions: &[bool], board: &Board, square: Square) -> bool {
    permissions
        .get(usize::from(board.tile(square)))
        .copied()
        .unwrap_or(true)
}

/// Whether a rule with `mode` may end on a square holding `occupant`.
fn accepts(mode: MoveMode, occupant: Option<Piece>, mover: Color) -> bool {
    match occupant {
        None => mode != MoveMode::Capture,
        Some(piece) => piece.color != mover && mode != MoveMode::Move,
    }
}
