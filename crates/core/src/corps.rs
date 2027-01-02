//! Combined arms (roadmap 23, Cờ Tư Lệnh): pieces that carry others, shoot without moving, shoot
//! at aircraft and become heroes.
//!
//! A carrier and the pieces it has on board share one square and are one [`Piece`] with a
//! [`Cargo`](crate::board::Cargo). A move names the **unit** that makes it: the whole stack, the
//! carrier without its load, one of the pieces on board, or two pieces out of three that leave
//! together, one carrying the other (roadmap 25). When part of a stack has moved, the others may
//! follow in the same turn, each piece once ([`Pending::deploy`]).
//!
//! In a variant with such pieces every unit walks over the board as this module says: move lists,
//! attacks and vision share it, as they share [`crate::movegen`]'s in the others. Its walk only
//! knows leaps, slides, zones, and tiles that let pieces in or keep them out.
//!
//! A piece of another game with ways of its own (roadmap 40: it hops, promotes, has a skill…) is no
//! unit. It moves with the walk of the other games and [`GameState::apply`] plays its move; only
//! when it shoots what it cannot reach (a ship at sea) does it do as the troops do.

use std::borrow::Cow;
use std::cmp::Ordering;

use crate::ambush;
use crate::board::{Board, Cargo, KindId, MAX_CARGO, Piece};
use crate::error::CoreError;
use crate::game::{FIRE_ACTION, GameState, MoveEvent, Pending, STOP_ACTION, WinReason, takes_in_sight};
use crate::movegen::{self, Candidate, How, Unseen, Walk, tile_allows};
use crate::piece::{MoveKind, MoveMode, Remote};
use crate::types::{Color, Move, Square, UNIT_SEPARATOR};
use crate::variant::{CompiledRule, Variant};

/// Which of the pieces on a square makes a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unit {
    /// Everything on the square, or the piece that stands there alone.
    Whole,
    /// The carrier, leaving its load behind.
    Carrier,
    /// A piece of this kind on board.
    Rider(KindId),
    /// Two pieces out of three: the first carries the second, the third stays behind.
    Pair(KindId, KindId),
}

// Two pieces are the only part of a stack that is a stack itself, as long as none has more than three.
const _: () = assert!(MAX_CARGO == 2);

/// What anti-air fire does to the way of an aircraft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fire {
    /// It meets none, or it is no target.
    Clear,
    /// Only fire that also covers the piece it captures: it strikes, and dies with its target.
    Exchange,
    /// It is shot down over this square, before it gets to do anything.
    Down(Square),
}

impl Variant {
    /// The value of `piece` with everything it carries, in centipawns.
    pub fn piece_value(&self, piece: Piece) -> u32 {
        piece.members().map(|kind| self.kind(kind).value).sum()
    }

    /// Whether losing every piece like `piece` loses the game: it is royal, or carries a royal piece.
    pub fn holds_vital(&self, piece: Piece) -> bool {
        // A side without a royal piece is out once it has nothing left (roadmap 45).
        if self.kingless == Some(piece.color) {
            return true;
        }
        self.is_vital(piece.kind) || piece.cargo.iter().any(|kind| self.is_vital(kind))
    }

    /// Whether `piece` is royal or carries a royal piece.
    pub fn holds_royal(&self, piece: Piece) -> bool {
        self.quick(piece.kind).royal
            || (!piece.cargo.is_empty() && piece.cargo.iter().any(|kind| self.quick(kind).royal))
    }

    /// The pieces of `kinds`, of one side, together on one square: one of them carries all the
    /// others, the one with the most room when several could. `None` when none can.
    pub fn stack(&self, color: Color, kinds: &[KindId]) -> Option<Piece> {
        if let [kind] = kinds {
            return Some(Piece {
                moved: true,
                ..Piece::new(color, *kind)
            });
        }
        let mut best: Option<(u8, Piece)> = None;
        for (index, &carrier) in kinds.iter().enumerate() {
            let kind = self.kind(carrier);
            let load: Vec<KindId> = kinds
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, &kind)| kind)
                .collect();
            let fits = load.len() <= usize::from(kind.carries)
                && load
                    .iter()
                    .all(|rider| kind.loads.get(usize::from(rider.0)).copied().unwrap_or(false));
            if fits
                && best.is_none_or(|(room, _)| kind.carries > room)
                && let Some(cargo) = Cargo::new(&load)
            {
                let piece = Piece {
                    moved: true,
                    cargo,
                    ..Piece::new(color, carrier)
                };
                best = Some((kind.carries, piece));
            }
        }
        best.map(|(_, piece)| piece)
    }

    /// `moving` and `standing`, pieces of one side, on one square of the tile `tile`: what they make
    /// together, when one can carry all the others and may stand there. Being carried, the others may
    /// be where they could not stand by themselves (troops on a ship at sea).
    fn board_stack(&self, moving: Piece, standing: Piece, tile: u8) -> Option<Piece> {
        // Nobody knows what a piece that lies face down could carry (roadmap 44).
        if moving.is_down() || standing.is_down() {
            return None;
        }
        // Most pairs of pieces do not go together: say so before anything is worked out.
        let riders = moving.cargo.len() + standing.cargo.len() + 1;
        let has_room = |kind: KindId| usize::from(self.kind(kind).carries) >= riders;
        if !moving.members().chain(standing.members()).any(has_room) {
            return None;
        }
        let kinds: Vec<KindId> = moving.members().chain(standing.members()).collect();
        self.stack(moving.color, &kinds)
            .filter(|piece| self.stands(*piece, tile))
    }

    /// Whether a sanctuary on `square` keeps `piece` from being taken: it does, unless the piece is
    /// royal or carries a royal piece (roadmap 30).
    pub fn shelters(&self, board: &Board, square: Square, piece: Piece) -> bool {
        self.has_sanctuaries() && self.tile_kind(board.tile(square)).sanctuary && !self.holds_royal(piece)
    }

    /// Whether `piece` may stand on the tile `tile`: what it carries does not matter.
    fn stands(&self, piece: Piece, tile: u8) -> bool {
        self.kind(piece.kind)
            .enter
            .get(usize::from(tile))
            .copied()
            .unwrap_or(true)
    }

    /// What is left of `piece` on the tile `tile` once `unit` has gone: `Some(None)` when nothing
    /// is, `None` when the rest cannot stay there by itself.
    fn left_behind(&self, piece: Piece, unit: Unit, tile: u8) -> Option<Option<Piece>> {
        let rest = match unit {
            Unit::Whole => return Some(None),
            Unit::Carrier => {
                let kinds: Vec<KindId> = piece.cargo.iter().collect();
                self.stack(piece.color, &kinds)
            }
            Unit::Pair(carrier, rider) => {
                let mut kinds: Vec<KindId> = piece.members().collect();
                for gone in [carrier, rider] {
                    let index = kinds.iter().position(|kind| *kind == gone)?;
                    kinds.remove(index);
                }
                self.stack(piece.color, &kinds)
            }
            Unit::Rider(kind) => Some(Piece {
                cargo: piece.cargo.without(kind),
                ..piece
            }),
        };
        rest.filter(|rest| self.stands(*rest, tile)).map(Some)
    }
}

/// The units that may move from a square where `piece` stands, each with the piece it is. `pairs`:
/// those of two pieces out of three as well.
fn units(variant: &Variant, piece: Piece, pairs: bool) -> impl Iterator<Item = (Unit, Piece)> {
    let alone = move |kind: KindId| Piece {
        kind,
        cargo: Cargo::EMPTY,
        ..piece
    };
    let mut riders: Vec<KindId> = piece.cargo.iter().collect();
    riders.dedup();
    let carrier = (!piece.cargo.is_empty()).then(|| (Unit::Carrier, alone(piece.kind)));
    let mut two: Vec<(Unit, Piece)> = Vec::new();
    if pairs && piece.cargo.len() == MAX_CARGO {
        let members: Vec<KindId> = piece.members().collect();
        for (index, &one) in members.iter().enumerate() {
            for &other in &members[index + 1..] {
                let Some(pair) = variant.stack(piece.color, &[one, other]) else {
                    continue;
                };
                let rider = if pair.kind == one { other } else { one };
                let unit = Unit::Pair(pair.kind, rider);
                // Two pieces of one kind on board make the same pairs twice.
                if two.iter().all(|(known, _)| *known != unit) {
                    two.push((unit, pair));
                }
            }
        }
    }
    std::iter::once((Unit::Whole, piece))
        .chain(carrier)
        .chain(riders.into_iter().map(move |kind| (Unit::Rider(kind), alone(kind))))
        .chain(two)
}

/// The kind of the piece that makes the move of `unit` from a square where `piece` stands: the one
/// that carries the others.
fn unit_kind(piece: Piece, unit: Unit) -> KindId {
    match unit {
        Unit::Whole | Unit::Carrier => piece.kind,
        Unit::Rider(kind) | Unit::Pair(kind, _) => kind,
    }
}

/// Whether anti-air guns with the range `[straight, diagonal]` ([`PieceKind::flak`](crate::PieceKind))
/// on `at` cover `square`.
pub fn flak_covers([straight, diagonal]: [u8; 2], at: Square, square: Square) -> bool {
    let (file, rank) = (at.file.abs_diff(square.file), at.rank.abs_diff(square.rank));
    if file == 0 || rank == 0 {
        file.max(rank) <= straight
    } else {
        file == rank && file <= diagonal
    }
}

/// The anti-air guns that may fire at aircraft of `color`: those of the enemy. Guns on board of a
/// carrier do not fire.
fn guns(variant: &Variant, board: &Board, color: Color) -> Vec<(Square, [u8; 2])> {
    if !variant.has_flak() {
        return Vec::new();
    }
    board
        .pieces()
        .filter(|(_, piece)| piece.color != color)
        .map(|(at, piece)| (at, variant.kind(piece.kind).flak))
        .filter(|(_, flak)| *flak != [0, 0])
        .collect()
}

/// What `guns` do to an aircraft that flies straight from `from` to `to` and comes down on
/// `landing` (`to`, or the other end of a portal on `to`, roadmap 30), where it captures a piece
/// or not. It may start under fire: only the squares after that count, `landing` included. Guns that
/// stand on squares of `unseen` are not known of; what is seen is only worked out when it matters.
fn fire_on_way(
    guns: &[(Square, [u8; 2])],
    unseen: Option<&Unseen>,
    from: Square,
    (to, landing): (Square, Square),
    captures: bool,
) -> Fire {
    if guns.is_empty() {
        return Fire::Clear;
    }
    let mut fire = Fire::Clear;
    let through = (landing != to).then_some(landing);
    for square in straight_way(from, to).chain(through) {
        for &(at, flak) in guns {
            if flak_covers(flak, at, square) && !unseen.is_some_and(|unseen| unseen.contains(at)) {
                // A gun that covers its target does not stop it in time: both die.
                if captures && flak_covers(flak, at, landing) {
                    fire = Fire::Exchange;
                } else {
                    return Fire::Down(square);
                }
            }
        }
    }
    fire
}

/// The squares from `from` (left out) to `to`, when they lie on one straight line; otherwise only `to`.
fn straight_way(from: Square, to: Square) -> impl Iterator<Item = Square> {
    let (files, ranks) = (from.file.abs_diff(to.file), from.rank.abs_diff(to.rank));
    let steps = files.max(ranks);
    let straight = files == 0 || ranks == 0 || files == ranks;
    let along = |start: u8, end: u8, step: u8| match start.cmp(&end) {
        Ordering::Less => start + step,
        Ordering::Equal => start,
        Ordering::Greater => start - step,
    };
    let first = if straight { 1 } else { steps };
    (first..=steps).map(move |step| {
        // The last step is `to` itself, on a straight line or not.
        if step == steps {
            return to;
        }
        Square {
            file: along(from.file, to.file, step),
            rank: along(from.rank, to.rank, step),
        }
    })
}

/// What the true anti-air guns of `board` do to the aircraft of `candidate`.
pub(crate) fn fire_at(variant: &Variant, board: &Board, candidate: &Candidate) -> Fire {
    let piece = candidate.piece;
    if !variant.kind(piece.kind).airborne {
        return Fire::Clear;
    }
    fire_on_way(
        &guns(variant, board, piece.color),
        None,
        candidate.from,
        (candidate.to, candidate.landing),
        candidate.takes(board),
    )
}

/// Whether the enemy guns of `board` shoot the aircraft that plays `mv` down on its way, before it has
/// done anything. For the bots, who guess where the guns are.
pub fn is_shot_down(variant: &Variant, board: &Board, mv: &Move) -> bool {
    let Some(stack) = board.get(mv.from).filter(|_| variant.has_flak() && !mv.is_in_place()) else {
        return false;
    };
    // The carrier of a unit is named first.
    let mover = match mv.unit_ids().next() {
        Some(carrier) => variant.kind_by_id(carrier),
        None => Some(stack.kind),
    };
    if !mover.is_some_and(|kind| variant.kind(kind).airborne) {
        return false;
    }
    let landing = match board.get(mv.to) {
        Some(_) => mv.to,
        None => variant.portal_exit(board.portal_stop(), mv.to).unwrap_or(mv.to),
    };
    let captures = board.get(landing).is_some_and(|piece| piece.color != stack.color);
    let guns = guns(variant, board, stack.color);
    matches!(
        fire_on_way(&guns, None, mv.from, (mv.to, landing), captures),
        Fire::Down(_)
    )
}

/// What becomes of a unit move chosen on the believed board once it meets the truth.
#[derive(Debug, Clone, Copy)]
enum Met {
    /// It happens: as chosen, or taking a concealed piece where it lands.
    Plays(Candidate),
    /// A concealed piece, which shows now, stopped it: the unit made the shorter move `at`, or
    /// stayed where it was.
    Stops { at: Option<Candidate>, blocker: Square },
}

/// Whether the piece on `from` is one of another game with ways of its own, no unit (roadmap 40).
pub(crate) fn goes_its_own_way(variant: &Variant, board: &Board, from: Square) -> bool {
    board.get(from).is_some_and(|piece| variant.kind(piece.kind).own_ways)
}

/// The walker of the units of combined arms; see [`crate::movegen::walk`].
pub(crate) fn walk(setup: &Walk, from: Square, piece: Piece, visit: &mut dyn FnMut(Candidate) -> bool) -> bool {
    let in_fog = |square: Square| setup.unseen.is_some_and(|unseen| unseen.contains(square));
    if !setup.vision && movegen::frozen_by(setup.variant, setup.board, from, piece, &in_fog).is_some() {
        return false;
    }
    let tile = setup.board.tile(from);
    let slowed = setup.variant.has_slow_tiles() && setup.variant.tile_kind(tile).slows;
    // Two pieces that leave together see what the one that carries the other sees.
    for (unit, mover) in units(setup.variant, piece, !setup.vision) {
        // Vision does not ask whether the others could stay: the unit sees all the same.
        let leaves = setup.vision || setup.variant.left_behind(piece, unit, tile).is_some();
        // Shots of a stack are fired by its members: the turn then goes on with the others.
        let shoots = mover.cargo.is_empty();
        let way = UnitWalk {
            setup,
            from,
            unit,
            mover,
            leaves,
            shoots,
            slowed,
            guns: if setup.variant.kind(mover.kind).airborne && !setup.vision {
                guns(setup.variant, setup.board, piece.color)
            } else {
                Vec::new()
            },
        };
        if way.run(visit) {
            return true;
        }
    }
    false
}

/// The walk of one unit.
struct UnitWalk<'a> {
    setup: &'a Walk<'a>,
    from: Square,
    unit: Unit,
    /// The unit as the piece that would stand on the square it moves to.
    mover: Piece,
    /// The others can stay behind.
    leaves: bool,
    shoots: bool,
    /// It stands in mud.
    slowed: bool,
    guns: Vec<(Square, [u8; 2])>,
}

impl UnitWalk<'_> {
    fn run(&self, visit: &mut dyn FnMut(Candidate) -> bool) -> bool {
        let &Walk {
            variant,
            board,
            captures_only,
            ..
        } = self.setup;
        let kind = variant.kind(self.mover.kind);
        let frame = variant.frame(self.mover.color);
        let (width, height) = (board.width(), board.height());
        for rule in &kind.rules {
            if (captures_only && rule.mode == MoveMode::Move)
                // Two royal pieces only face each other when both stand on their own.
                || (rule.royal_only && matches!(self.unit, Unit::Rider(_)))
                || rule
                    .from_zone
                    .is_some_and(|zone| !variant.in_zone(zone, self.mover.color, self.from))
            {
                continue;
            }
            for &(df, dr) in &rule.vectors {
                let (df, dr) = frame.orient(df, dr);
                if rule.kind == MoveKind::Leap {
                    let Some(to) = self.from.offset(df, dr, width, height) else {
                        continue;
                    };
                    // A rule that may shoot instead asks whether it could have gone there.
                    let travels = rule.remote.is_none()
                        || straight_way(self.from, to)
                            .all(|square| square == to || tile_allows(&kind.pass, board, square));
                    if self.reach(rule, to, travels, visit) {
                        return true;
                    }
                    continue;
                }
                let mut current = self.from;
                let mut steps: u16 = 0;
                let mut travels = true;
                while rule.max == 0 || steps < u16::from(rule.max) {
                    let Some(to) = current.offset(df, dr, width, height) else {
                        break;
                    };
                    if self.reach(rule, to, travels, visit) {
                        return true;
                    }
                    if self.blocks(rule, to) {
                        break;
                    }
                    // Stepping on a portal ends the way (roadmap 30); shots fly over it.
                    if !tile_allows(&kind.pass, board, to) || self.is_portal(to) {
                        // Only shots go on from here.
                        travels = false;
                        if rule.remote.is_none() {
                            break;
                        }
                    }
                    current = to;
                    steps += 1;
                }
            }
        }
        false
    }

    /// True when `square` is free and the end of a portal: a unit stepping on it comes out at the
    /// other end.
    fn is_portal(&self, square: Square) -> bool {
        let board = self.setup.board;
        board.get(square).is_none()
            && !self.is_phantom(square)
            && self.setup.variant.portal_exit(board.portal_stop(), square).is_some()
    }

    /// Whether the unit may still travel to `to`: a unit stuck in mud only goes next door
    /// (roadmap 30); farther, it only shoots.
    fn may_go(&self, to: Square) -> bool {
        !self.slowed || (self.from.file.abs_diff(to.file) <= 1 && self.from.rank.abs_diff(to.rank) <= 1)
    }

    /// True when the square is empty and stands for a royal enemy piece (attack tests).
    fn is_phantom(&self, square: Square) -> bool {
        self.setup.phantom == Some(square) && self.setup.board.get(square).is_none()
    }

    /// Whether what stands on `square` ends a slide of `rule`.
    fn blocks(&self, rule: &CompiledRule, square: Square) -> bool {
        match self.setup.board.get(square) {
            Some(piece) => rule.blocking_kinds[usize::from(piece.kind.0)],
            None => self.is_phantom(square) && self.royal_kind_in(&rule.blocking_kinds),
        }
    }

    /// Whether a royal kind of the variant is in `kinds`.
    fn royal_kind_in(&self, kinds: &[bool]) -> bool {
        self.setup
            .variant
            .kinds()
            .iter()
            .zip(kinds)
            .any(|(kind, inside)| kind.royal && *inside)
    }

    /// Hands `visit` what the unit may do with `rule` on `to`. `travels`: the tiles on the way let it
    /// through, so that it may go there and not only shoot. A unit that goes onto a free portal comes
    /// out at its other end, and does there what it would have done on `to` (roadmap 30); shots aim at
    /// `to` itself.
    fn reach(&self, rule: &CompiledRule, to: Square, travels: bool, visit: &mut dyn FnMut(Candidate) -> bool) -> bool {
        let &Walk {
            variant,
            board,
            captures_only,
            vision,
            ..
        } = self.setup;
        let color = self.mover.color;
        let travels = travels && self.may_go(to);
        // A unit may only step on a portal where it could stand.
        let exit = if travels && self.is_portal(to) && variant.stands(self.mover, board.tile(to)) {
            variant.portal_exit(board.portal_stop(), to)
        } else {
            None
        };
        // Coming back out where the unit started would be no move at all.
        if exit == Some(self.from) {
            return false;
        }
        let landing = exit.unwrap_or(to);
        if !variant.zone_allows(rule, self.mover, landing) {
            return false;
        }
        let tile = board.tile(landing);
        let candidate = |stays: bool| Candidate {
            from: self.from,
            piece: self.mover,
            to,
            landing: if stays { to } else { landing },
            how: How::Unit { unit: self.unit, stays },
        };
        let goes = travels && self.leaves && variant.stands(self.mover, tile);
        let captured = match board.get(landing) {
            Some(other) if other.color == color => {
                // Its own side: one takes the other on board.
                return rule.mode != MoveMode::Capture
                    && !captures_only
                    && !vision
                    && travels
                    && self.leaves
                    && variant.board_stack(self.mover, other, tile).is_some()
                    && self.fire(to, landing, false) == Fire::Clear
                    && visit(candidate(false));
            }
            Some(other) => Some(other),
            None if self.is_phantom(landing) => None,
            None => {
                return rule.mode != MoveMode::Capture
                    && !captures_only
                    && goes
                    && self.fire(to, landing, false) == Fire::Clear
                    && visit(candidate(false));
            }
        };
        if rule.mode == MoveMode::Move {
            return false;
        }
        // Vision ignores what the rule may not take: the piece is in reach all the same.
        let allowed = vision
            || match captured {
                Some(other) => {
                    rule.target_kinds[usize::from(other.kind.0)]
                        && (!rule.royal_only || variant.kind(other.kind).royal)
                        && !variant.shelters(board, landing, other)
                        && !self.is_protected(landing, other)
                }
                None => self.royal_kind_in(&rule.target_kinds) && !self.is_shielded(landing),
            };
        if !allowed {
            return false;
        }
        let fire = self.fire(to, landing, true);
        if matches!(fire, Fire::Down(_)) {
            return false;
        }
        let barred = !(travels && variant.stands(self.mover, tile));
        let fires = self.shoots
            && exit.is_none()
            && match rule.remote {
                None => false,
                Some(Remote::WhenBarred) => barred,
                // Bombing and staying come to the same when the aircraft dies either way.
                Some(Remote::Optional) => !(goes && fire == Fire::Exchange),
            };
        (goes && visit(candidate(false))) || (fires && visit(candidate(true)))
    }

    /// Whether a piece of another game keeps the enemy piece `other` on `square` from being taken, as
    /// far as the unit knows (roadmap 40).
    fn is_protected(&self, square: Square, other: Piece) -> bool {
        let variant = self.setup.variant;
        if variant.kind(other.kind).only_royal_captures && !variant.kind(self.mover.kind).royal {
            return true;
        }
        if variant.holds_royal(other) {
            return self.is_shielded(square);
        }
        let in_fog = |square: Square| self.setup.unseen.is_some_and(|unseen| unseen.contains(square));
        movegen::guard_of(variant, self.setup.board, square, other.color, &in_fog).is_some()
    }

    /// Whether a royal enemy piece on `square` is out of reach because a piece shields it.
    fn is_shielded(&self, square: Square) -> bool {
        let in_fog = |square: Square| self.setup.unseen.is_some_and(|unseen| unseen.contains(square));
        movegen::shield_of(self.setup.variant, self.setup.board, square, self.mover.color, &in_fog).is_some()
    }

    fn fire(&self, to: Square, landing: Square, captures: bool) -> Fire {
        fire_on_way(&self.guns, self.setup.unseen, self.from, (to, landing), captures)
    }
}

/// The move that plays `candidate`.
pub(crate) fn to_move(variant: &Variant, candidate: &Candidate) -> Move {
    let mut mv = Move::new(candidate.from, candidate.to);
    if let How::Unit { unit, stays } = candidate.how {
        // The lone carrier is named as well: without a name the whole stack goes.
        if unit != Unit::Whole {
            let ids: Vec<&str> = candidate
                .piece
                .members()
                .map(|kind| variant.kind(kind).id.as_str())
                .collect();
            mv.unit = Some(ids.join(UNIT_SEPARATOR));
        }
        if stays {
            mv.action = Some(FIRE_ACTION.to_string());
        }
    }
    mv
}

/// Carries out `candidate` on `board`, anti-air fire aside, and returns the piece it took with all
/// that was on board.
pub(crate) fn execute(variant: &Variant, board: &mut Board, candidate: &Candidate) -> Option<Piece> {
    let How::Unit { unit, stays } = candidate.how else {
        return None;
    };
    let standing = board.get(candidate.landing);
    let stack = board.get(candidate.from)?;
    let mut mover = candidate.piece;
    mover.moved = true;
    // A unit keeps the ambush of the stack it leaves, and gives it away when it takes a piece
    // (roadmap 30).
    let takes = standing.is_some_and(|other| other.color != mover.color);
    mover.hidden = stack.hidden && !takes;
    if stays {
        board.set(candidate.landing, None);
        if takes {
            board.set(candidate.from, Some(Piece { hidden: false, ..stack }));
        }
        return standing;
    }
    let rest = variant
        .left_behind(stack, unit, board.tile(candidate.from))
        .unwrap_or_default()
        .map(|rest| Piece {
            hidden: stack.hidden,
            ..rest
        });
    board.set(candidate.from, rest);
    match standing {
        Some(own) if own.color == mover.color => {
            // Going on board shows the stack unless both were in ambush.
            let together = variant
                .board_stack(mover, own, board.tile(candidate.landing))
                .unwrap_or(mover);
            let hidden = mover.hidden && own.hidden;
            board.set(candidate.landing, Some(Piece { hidden, ..together }));
            None
        }
        _ => {
            board.set(candidate.landing, Some(mover));
            // A unit that breaks the tile it ends on breaks it (roadmap 30).
            let tile = board.tile(candidate.landing);
            if variant
                .kind(mover.kind)
                .breaks
                .get(usize::from(tile))
                .copied()
                .unwrap_or(false)
            {
                board.set_tile(candidate.landing, variant.bare(tile));
            }
            standing
        }
    }
}

/// Carries out `candidate` as `fire` lets it: an aircraft shot down on its way does nothing more, one
/// that its target takes along captures it and is gone. Returns the piece taken.
fn execute_under(fire: Fire, variant: &Variant, board: &mut Board, candidate: &Candidate) -> Option<Piece> {
    let stays = matches!(candidate.how, How::Unit { stays: true, .. });
    match fire {
        Fire::Clear => execute(variant, board, candidate),
        Fire::Down(_) => {
            crash(variant, board, candidate);
            None
        }
        Fire::Exchange => {
            let taken = execute(variant, board, candidate);
            if stays {
                crash(variant, board, candidate);
            } else {
                board.set(candidate.landing, None);
            }
            taken
        }
    }
}

/// [`execute`] under the anti-air fire of the guns on `board`.
pub(crate) fn play(variant: &Variant, board: &mut Board, candidate: &Candidate) -> Option<Piece> {
    execute_under(fire_at(variant, board, candidate), variant, board, candidate)
}

/// Removes the aircraft of `candidate` from the square it started from: it was shot down on its way.
fn crash(variant: &Variant, board: &mut Board, candidate: &Candidate) {
    if let (How::Unit { unit, .. }, Some(stack)) = (candidate.how, board.get(candidate.from)) {
        let rest = variant
            .left_behind(stack, unit, board.tile(candidate.from))
            .unwrap_or_default()
            .map(|rest| Piece {
                hidden: stack.hidden,
                ..rest
            });
        board.set(candidate.from, rest);
    }
}

/// How many pieces of `kind` are among `kinds`.
fn count(kinds: impl Iterator<Item = KindId>, kind: KindId) -> usize {
    kinds.filter(|other| *other == kind).count()
}

/// Whether `candidate` may go on with the turn in which the stack on `pending.square` is being
/// deployed: any of its pieces that have not moved yet, alone or together.
pub(crate) fn may_deploy(board: &Board, pending: &Pending, candidate: &Candidate) -> bool {
    let How::Unit { unit, .. } = candidate.how else {
        return false;
    };
    let Some(stack) = board.get(pending.square) else {
        return false;
    };
    let going: Vec<KindId> = match unit {
        Unit::Whole => stack.members().collect(),
        Unit::Carrier => vec![stack.kind],
        Unit::Rider(kind) => vec![kind],
        Unit::Pair(carrier, rider) => vec![carrier, rider],
    };
    going.iter().all(|&kind| {
        let spent = count(pending.spent.iter().copied().flatten(), kind);
        count(stack.members(), kind) >= spent + count(going.iter().copied(), kind)
    })
}

impl GameState {
    /// Plays `mv` in a variant with combined arms; see [`GameState::apply`].
    pub(crate) fn apply_unit_move(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        if mv.promotion.is_some() {
            return Err(illegal("that promotion is not available"));
        }
        // The move is chosen on the board the mover believes in, then meets the truth: a piece in
        // ambush or under cover may stand in its way (roadmap 30).
        let (candidate, met) = {
            let believed = ambush::believed_board(variant, &self.board, self.to_move);
            let unseen = self.unseen(variant, &believed);
            let candidate = movegen::candidates_from(variant, &believed, None, unseen.as_ref(), mv.from)
                .into_iter()
                .find(|candidate| candidate.to == mv.to && to_move(variant, candidate) == *mv)
                .ok_or_else(|| {
                    illegal(match (&mv.unit, mv.is_fire()) {
                        (_, true) => "the piece cannot fire there from where it stands",
                        (Some(_), _) => "that piece cannot leave the others to go there",
                        (None, _) => "the piece cannot move there",
                    })
                })?;
            if let Some(pending) = &self.pending
                && !may_deploy(&self.board, pending, &candidate)
            {
                return Err(illegal(&format!(
                    "the turn is not over: only the pieces on {0} that have not moved yet may go on, or stop with {0}{0}*{STOP_ACTION}",
                    pending.square
                )));
            }
            if variant.forced_capture {
                let fog = variant.fog.then(|| Unseen::new(variant, &believed, None, self.to_move));
                if !takes_in_sight(&believed, fog.as_ref(), &candidate)
                    && self.capture_forced(variant, &believed, unseen.as_ref())
                {
                    return Err(illegal(
                        "capturing is forced in this variant, and a capture is available",
                    ));
                }
            }
            let met = match &believed {
                Cow::Borrowed(_) => Met::Plays(candidate),
                Cow::Owned(believed) => self.meet_truth(variant, believed, unseen.as_ref(), &candidate, mv),
            };
            // A piece the mover could not see may freeze the unit, or keep its target from being taken.
            let met = match met {
                Met::Plays(actual) => match self.aura_blocker(variant, &actual) {
                    Some(blocker) => Met::Stops { at: None, blocker },
                    None => met,
                },
                Met::Stops { .. } => met,
            };
            (candidate, met)
        };
        let stack = self.board.get(mv.from).unwrap_or(candidate.piece);
        let opponent = stack.color.opposite();
        let secret_before = ambush::is_concealed(variant, &self.board, mv.from, stack, opponent);
        let (candidate, revealed) = match met {
            Met::Plays(actual) => (actual, None),
            Met::Stops {
                at: Some(short),
                blocker,
            } => (short, Some(blocker)),
            Met::Stops { at: None, blocker } => {
                // The unit stays where it is, and what stopped it shows; the turn is over.
                self.set_hidden(blocker, false);
                self.halfmove_clock += 1;
                let event = MoveEvent {
                    landed: mv.from,
                    revealed: Some(blocker),
                    secret: secret_before,
                    ..MoveEvent::new(mv.clone(), stack.color, candidate.piece.kind)
                };
                return Ok(self.end_step(variant, event, None));
            }
        };
        if let Some(blocker) = revealed {
            self.set_hidden(blocker, false);
        }
        let How::Unit { unit, stays } = candidate.how else {
            return Err(illegal("the piece cannot move there"));
        };
        let piece = candidate.piece;
        let boarded = self
            .board
            .get(candidate.landing)
            .is_some_and(|other| other.color == piece.color);
        // Guns the mover could not see fire as well, and give themselves away.
        let fire = fire_at(variant, &self.board, &candidate);
        self.unmask_guns(variant, &candidate, fire);
        // An aircraft that bombs from a rock comes back to its load; when it does not, the load, which
        // cannot stay there by itself, is lost with it.
        let stranded = unit == Unit::Carrier
            && fire != Fire::Clear
            && variant
                .left_behind(stack, unit, self.board.tile(candidate.from))
                .is_none();
        let captured = execute_under(fire, variant, &mut self.board, &candidate).map(Piece::fallen);
        let shot_down = match fire {
            Fire::Clear => None,
            Fire::Exchange => Some(candidate.landing),
            Fire::Down(square) => Some(square),
        };
        let mut destroyed: Vec<(Square, Piece)> = shot_down.iter().map(|&square| (square, piece.fallen())).collect();
        // Who took a piece that lay face down saw it; who lost an aircraft to a gun is not told more.
        if let Some(victim) = captured {
            self.bury(victim, Some(piece.color));
        }
        for (_, wreck) in &destroyed {
            self.bury(*wreck, None);
        }
        if stranded {
            let alone = |kind: KindId| Piece {
                kind,
                cargo: Cargo::EMPTY,
                ..stack
            };
            destroyed.extend(stack.cargo.iter().map(|kind| (candidate.from, alone(kind))));
        }
        let landed = if stays || matches!(fire, Fire::Down(_)) {
            mv.from
        } else {
            candidate.landing
        };
        // The unit has moved, or fired: if it lay face down it is what it really is from here on.
        let turned_up = (piece.is_down() && shot_down.is_none())
            .then(|| self.turn_up(variant, landed))
            .flatten()
            .map(|(real, _)| real);
        // What the map does to a unit that went somewhere (roadmap 30): the ground it left may give
        // way, and the one it stands on now may swallow it, change, flip the gates or blow up.
        let mut pushed = Vec::new();
        let mut trapped = false;
        let mut blasts: Vec<(Square, u8, bool)> = Vec::new();
        if landed != mv.from {
            if self.board.get(mv.from).is_none()
                && let Some(rest) = variant.tile_kind(self.board.tile(mv.from)).crumbles_to
            {
                self.board.set_tile(mv.from, rest);
            }
            if self.board.get(landed).is_some_and(|there| there.color == piece.color) {
                trapped = self.springs_trap(variant, landed, piece.color);
                let (_, mut pushes) = self.tile_effects(variant, landed, piece.color);
                pushed.append(&mut pushes);
                let bomb = variant.tile_kind(self.board.tile(landed)).explodes;
                if bomb > 0 {
                    blasts.push((landed, bomb, true));
                }
            }
        }
        // A piece of another game may take its captor along, blow up or come back (roadmap 40). One
        // that shot it from afar is only hurt by the blast.
        let victims: Vec<(Square, Piece)> = captured.iter().map(|&victim| (candidate.landing, victim)).collect();
        let settles = |piece: Piece| {
            let kind = variant.kind(piece.kind);
            kind.kills_captor || kind.explodes > 0 || kind.comes_back()
        };
        if trapped || !blasts.is_empty() || captured.is_some_and(settles) {
            let captor_at = if stays { candidate.landing } else { landed };
            destroyed.extend(self.settle(variant, &victims, captor_at, &blasts, trapped));
        }
        for piece in captured.iter().chain(destroyed.iter().map(|(_, piece)| piece)) {
            self.score(variant, *piece);
        }
        if captured.is_some() || !destroyed.is_empty() {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }
        // Running into a concealed piece ends the turn.
        let next = if revealed.is_none() {
            self.deploy_next(stack, unit, mv.from, stays && fire == Fire::Clear)
        } else {
            None
        };
        let secret = secret_before
            || self.board.get(landed).is_some_and(|placed| {
                placed.color == piece.color && ambush::is_concealed(variant, &self.board, landed, placed, opponent)
            });
        Ok(self.end_step(
            variant,
            MoveEvent {
                captured,
                captured_on: captured.map(|_| candidate.landing),
                landed,
                revealed,
                secret,
                destroyed,
                shot_down,
                boarded,
                cargo: piece.cargo,
                pushed,
                turned_up,
                ..MoveEvent::new(mv.clone(), piece.color, piece.kind)
            },
            next,
        ))
    }

    /// What becomes of `candidate`, chosen on `believed`, on the true board (roadmap 30): it is
    /// played as it is, taking a concealed piece where it lands if it may; or it stops on the last
    /// square before the first concealed piece in its way that it may stop on, or where it stands
    /// when there is none, or when it fires.
    fn meet_truth(
        &self,
        variant: &Variant,
        believed: &Board,
        unseen: Option<&Unseen>,
        candidate: &Candidate,
        mv: &Move,
    ) -> Met {
        let truth = movegen::candidates_from(variant, &self.board, None, unseen, candidate.from);
        if let Some(real) = truth
            .iter()
            .find(|real| real.to == candidate.to && to_move(variant, real) == *mv)
        {
            return Met::Plays(*real);
        }
        let concealed = |square: Square| {
            believed.get(square).is_none()
                && self
                    .board
                    .get(square)
                    .is_some_and(|piece| piece.color != candidate.piece.color)
        };
        let way: Vec<Square> = straight_way(candidate.from, candidate.to).collect();
        let beyond = (candidate.landing != candidate.to).then_some(candidate.landing);
        if goes_its_own_way(variant, believed, candidate.from) {
            // Its way may turn or hop: what stops the shot is the first concealed piece, the closest
            // ones first, with which it could not be fired.
            let mut known = believed.clone();
            let mut hidden: Vec<Square> = self.board.squares().filter(|&square| concealed(square)).collect();
            hidden.sort_by_key(|&square| variant.apart(square, candidate.from));
            for square in hidden {
                known.set(square, self.board.get(square));
                let open = movegen::candidates_from(variant, &known, None, unseen, candidate.from);
                if !open.iter().any(|open| open.to == candidate.to && open.fires()) {
                    return Met::Stops {
                        at: None,
                        blocker: square,
                    };
                }
            }
            return Met::Plays(*candidate);
        }
        let Some(blocker) = way.iter().copied().chain(beyond).find(|&square| concealed(square)) else {
            // Nothing concealed in the way: the guns it could not see are what met it.
            return Met::Plays(*candidate);
        };
        let How::Unit { unit, stays } = candidate.how else {
            return Met::Stops { at: None, blocker };
        };
        if stays {
            return Met::Stops { at: None, blocker };
        }
        let at = way
            .iter()
            .take_while(|&&square| square != blocker)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .find_map(|&square| {
                truth
                    .iter()
                    .find(|real| {
                        real.to == square
                            && real.landing == square
                            && real.how == How::Unit { unit, stays: false }
                            && self.board.get(square).is_none()
                    })
                    .copied()
            });
        Met::Stops { at, blocker }
    }

    /// Shows the concealed guns that fired at the aircraft of `candidate`.
    fn unmask_guns(&mut self, variant: &Variant, candidate: &Candidate, fire: Fire) {
        let hit = match fire {
            Fire::Clear => return,
            Fire::Exchange => candidate.landing,
            Fire::Down(square) => square,
        };
        let fired: Vec<Square> = guns(variant, &self.board, candidate.piece.color)
            .into_iter()
            .filter(|&(at, flak)| flak_covers(flak, at, hit))
            .map(|(at, _)| at)
            .collect();
        for at in fired {
            self.set_hidden(at, false);
        }
    }

    /// Under `[points]`: `piece` is lost with all it carried, which is worth points to the enemy.
    pub(crate) fn score(&mut self, variant: &Variant, piece: Piece) {
        if let Some(rules) = &variant.points {
            let points = &mut self.points[piece.color.opposite().index()];
            *points = points.saturating_add(rules.worth(piece));
        }
    }

    /// The rest of the turn once `unit` of `stack` has moved from `from`: the others may follow.
    /// `back`: it only fired, and is still there. `stack` is what stood there before.
    fn deploy_next(&self, stack: Piece, unit: Unit, from: Square, back: bool) -> Option<Pending> {
        if unit == Unit::Whole && self.pending.is_none() {
            return None;
        }
        let rest = self.board.get(from).filter(|rest| rest.color == stack.color)?;
        let mut spent = self.pending.map_or([None; MAX_CARGO + 1], |pending| pending.spent);
        if back && let Some(slot) = spent.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(unit_kind(stack, unit));
        }
        let left = rest
            .cargo
            .len()
            .saturating_add(1)
            .saturating_sub(spent.iter().flatten().count());
        (left > 0).then_some(Pending {
            square: from,
            moves_left: u8::try_from(left).unwrap_or(u8::MAX),
            may_stop: true,
            chain: false,
            any_piece: false,
            deploy: true,
            spent,
            again: None,
            duck: false,
            spares_royals: false,
        })
    }

    /// Makes heroes at the end of a turn of `mover`: its pieces that attack the enemy royal piece,
    /// as far as it can tell, and the last non-royal piece a side has left. Pieces on board count.
    /// Returns each with its square and its new kind.
    pub(crate) fn award_heroes(&mut self, variant: &Variant, mover: Color) -> Vec<(Square, KindId)> {
        if !variant.has_heroes() {
            return Vec::new();
        }
        let mut heroes: Vec<(Square, KindId)> = Vec::new();
        {
            // What the mover can tell: its believed board, without the pieces concealed from it.
            let believed = ambush::believed_board(variant, &self.board, mover);
            let unseen = self.unseen_by(variant, &believed, mover);
            let targets: Vec<Square> = believed
                .pieces()
                .filter(|(_, piece)| piece.color != mover && variant.holds_royal(*piece))
                .map(|(square, _)| square)
                .collect();
            let setup = Walk {
                captures_only: true,
                ..Walk::moves(variant, &believed, None, unseen.as_ref())
            };
            // A piece that lies face down is nobody's hero: its cover is not what it is.
            let known = |piece: &Piece| piece.color == mover && !piece.is_down();
            for (square, piece) in believed.pieces().filter(|(_, piece)| known(piece)) {
                if piece.members().all(|kind| variant.kind(kind).hero.is_none())
                    || !targets
                        .iter()
                        .any(|&target| movegen::may_capture_at(variant, &believed, square, piece, target))
                {
                    continue;
                }
                walk(&setup, square, piece, &mut |candidate| {
                    if targets.contains(&candidate.taken_on())
                        && let How::Unit { unit, .. } = candidate.how
                        && !heroes.contains(&(square, unit_kind(piece, unit)))
                    {
                        heroes.push((square, unit_kind(piece, unit)));
                    }
                    false
                });
            }
        }
        for &color in variant.players() {
            let mut left = self
                .board
                .pieces()
                .filter(|(_, piece)| piece.color == color)
                .flat_map(|(square, piece)| piece.members().map(move |kind| (square, kind)))
                .filter(|(_, kind)| !variant.kind(*kind).royal);
            if let (Some(last), None) = (left.next(), left.next())
                && !heroes.contains(&last)
            {
                heroes.push(last);
            }
        }
        let mut made = Vec::new();
        for (square, kind) in heroes {
            let Some(hero) = variant.kind(kind).hero else {
                continue;
            };
            let Some(piece) = self.board.get(square).filter(|piece| !piece.is_down()) else {
                continue;
            };
            // Pieces of one kind on one square attack alike: they all become heroes.
            let raised = |member: KindId| if member == kind { hero } else { member };
            let cargo: Vec<KindId> = piece.cargo.iter().map(raised).collect();
            self.board.set(
                square,
                Some(Piece {
                    kind: raised(piece.kind),
                    cargo: Cargo::new(&cargo).unwrap_or(piece.cargo),
                    ..piece
                }),
            );
            for _ in 0..count(piece.members(), kind) {
                made.push((square, hero));
            }
        }
        made
    }

    /// The side that has no piece left of one of the groups it must not lose (`[[losses]]`), the
    /// opponent of `mover` first.
    pub(crate) fn lost_group(&self, variant: &Variant, mover: Color) -> Option<(Color, WinReason)> {
        if variant.losses().is_empty() {
            return None;
        }
        [mover.opposite(), mover]
            .into_iter()
            .find(|&color| {
                variant.losses().iter().any(|group| {
                    !self.board.pieces().any(|(_, piece)| {
                        piece.color == color && piece.real_members().any(|kind| group[usize::from(kind.0)])
                    })
                })
            })
            .map(|color| (color, WinReason::GroupLost))
    }
}
