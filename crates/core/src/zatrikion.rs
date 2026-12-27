//! The two rules of Byzantine chess (zatrikion) that shatranj has not (roadmap 43).
//!
//! `bare_king`: a side left with nothing but its royal piece loses, unless it can leave the other
//! side as bare with its very next turn, which draws. `blocked_pair`: two pawns of one side that ran
//! into each other from the two ways round stand there for good, so the other side may lift both off
//! the board before it moves; that costs it nothing.

use crate::error::CoreError;
use crate::game::{DrawReason, GameState, LIFT_ACTION, MoveEvent, Outcome, Pending, WinReason};
use crate::types::{Color, Move, Square};
use crate::variant::Variant;

impl GameState {
    /// Whether `color` has nothing left but royal pieces.
    fn stands_bare(&self, variant: &Variant, color: Color) -> bool {
        self.board
            .pieces()
            .filter(|(_, piece)| piece.color == color)
            .all(|(_, piece)| variant.holds_royal(piece))
    }

    /// Under `bare_king`: how the game ends after a turn of `mover` that left a side bare.
    pub(crate) fn bare_outcome(&self, variant: &Variant, mover: Color) -> Option<Outcome> {
        if !variant.bare_king {
            return None;
        }
        let other = mover.opposite();
        let won = |winner: Color| Outcome::Win {
            winner,
            reason: WinReason::BareKing,
        };
        match (self.stands_bare(variant, mover), self.stands_bare(variant, other)) {
            (false, false) => None,
            (true, true) => Some(Outcome::Draw {
                reason: DrawReason::BareKings,
            }),
            // It was bare before its turn, and did not leave the other side bare as well.
            (true, false) => Some(won(other)),
            (false, true) => (!self.may_bare_too(variant)).then_some(won(mover)),
        }
    }

    /// Whether the side to move, bare itself, can leave the other side bare in the turn that begins
    /// or goes on.
    fn may_bare_too(&self, variant: &Variant) -> bool {
        self.legal_moves(variant).iter().any(|mv| {
            let mut next = self.clone();
            if next.apply(variant, mv).is_err() {
                return false;
            }
            match next.outcome {
                Some(outcome) => matches!(
                    outcome,
                    Outcome::Draw {
                        reason: DrawReason::BareKings
                    }
                ),
                // Pawns were lifted: the move is still to come.
                None => next.to_move == self.to_move && next.may_bare_too(variant),
            }
        })
    }

    /// The squares of the enemy pawns that block each other: that of the first kind of `blocked_pair`,
    /// then that of the second.
    fn blocked_pairs(&self, variant: &Variant) -> Vec<(Square, Square)> {
        let Some(pair) = variant.blocked_pair else {
            return Vec::new();
        };
        let enemy = |square: Square, kind| {
            self.board
                .get(square)
                .is_some_and(|piece| piece.color != self.to_move && piece.kind == kind && !piece.is_down())
        };
        self.board
            .pieces()
            .filter(|&(square, _)| enemy(square, pair.kinds[0]))
            .filter_map(|(square, piece)| {
                let (df, dr) = variant.orient(piece.color, pair.step.0, pair.step.1);
                let (ahead, _) = variant.stride(square, (df, dr), variant.abroad(piece.color, square))?;
                enemy(ahead, pair.kinds[1]).then_some((square, ahead))
            })
            .collect()
    }

    /// Whether pawns may be lifted now: before the side to move moves, not in the middle of its turn
    /// unless it has lifted others.
    fn may_lift(&self) -> bool {
        self.pending.is_none_or(|pending| pending.any_piece)
    }

    /// The game with the pawns on `pair` gone and the same side still to move.
    fn without(&self, pair: (Square, Square)) -> GameState {
        let mut next = self.clone();
        for square in [pair.0, pair.1] {
            next.board.set(square, None);
            if next.en_passant.is_some_and(|ep| ep.victim == square) {
                next.en_passant = None;
            }
        }
        next.halfmove_clock = 0;
        next.pending = Some(Pending {
            square: pair.0,
            any_piece: true,
            ..Pending::default()
        });
        next
    }

    /// Under `blocked_pair`: the pairs of enemy pawns the side to move may lift. It must have a move
    /// left afterwards.
    fn lifts(&self, variant: &Variant) -> Vec<(Square, Square)> {
        if variant.blocked_pair.is_none() || !self.may_lift() {
            return Vec::new();
        }
        let mut pairs = self.blocked_pairs(variant);
        pairs.retain(|&pair| self.without(pair).can_go_on(variant));
        pairs
    }

    /// Whether the side to move, which has just lifted pawns, has a move, at once or after lifting
    /// more.
    fn can_go_on(&self, variant: &Variant) -> bool {
        self.pending.is_some_and(|pending| self.has_move_from(variant, pending))
    }

    /// The actions that lift a pair of pawns, each on the square of the first one.
    pub(crate) fn lift_actions(&self, variant: &Variant) -> Vec<Move> {
        self.lifts(variant)
            .into_iter()
            .map(|(square, _)| Move::action(square, LIFT_ACTION))
            .collect()
    }

    pub(crate) fn has_lift(&self, variant: &Variant) -> bool {
        !self.lifts(variant).is_empty()
    }

    /// Lifts the pawns of the other side that `mv` names. The turn goes on: the side still moves.
    pub(crate) fn apply_lift(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        if variant.blocked_pair.is_none() {
            return Err(illegal("no pawns are lifted off the board in this variant"));
        }
        if mv.to != mv.from || mv.promotion.is_some() || mv.unit.is_some() {
            return Err(illegal(
                "lifting two pawns names the square of the first one twice, like i1i1*lift",
            ));
        }
        let Some(pair) = self.lifts(variant).into_iter().find(|pair| pair.0 == mv.from) else {
            return Err(illegal(
                "only two pawns of the other side that block each other are lifted, by a side that can still move then",
            ));
        };
        let destroyed: Vec<_> = [pair.0, pair.1]
            .into_iter()
            .filter_map(|square| self.board.get(square).map(|piece| (square, piece)))
            .collect();
        let kind = destroyed[0].1.kind;
        *self = self.without(pair);
        let next = self.pending;
        let event = MoveEvent {
            destroyed,
            ..MoveEvent::new(mv.clone(), self.to_move, kind)
        };
        Ok(self.end_step(variant, event, next))
    }
}
