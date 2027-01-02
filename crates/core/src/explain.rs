//! Why a piece cannot make a move (roadmap 28). A piece that is paralyzed, or an enemy piece that is
//! guarded, looks like any other on the board: the player asks and gets the rule that is in the
//! way, and the piece it comes from.
//!
//! Everything is worked out on the board the player believes in, and nothing out of its sight is
//! named: an answer never tells more than the list of legal moves does.

use serde::{Deserialize, Serialize};

use crate::ambush;
use crate::game::GameState;
use crate::movegen::{self, Unseen};
use crate::types::Square;
use crate::variant::{Variant, WinCondition};

/// The rule that keeps a piece from a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ObstacleKind {
    /// A piece next to it freezes or paralyzes it: it has no move at all.
    Frozen,
    /// It stands in mud, and only reaches the squares next to it.
    Slowed,
    /// The enemy piece is guarded by another one.
    Guarded,
    /// The enemy royal piece is shielded by another one.
    Shielded,
    /// The enemy piece stands in a sanctuary.
    Sanctuary,
    /// Only a royal piece may capture that piece.
    RoyalOnly,
    /// This piece never captures a royal piece.
    SparesRoyal,
    /// This piece never captures that kind of piece (`prey`, the ranks of banqi).
    NotPrey,
    /// Nobody captures a piece that is still covered (banqi).
    Covered,
    /// The move would leave the royal piece attacked.
    Check,
    /// The side must capture, and this does not.
    MustCapture,
    /// Another piece has to go on with the turn.
    GoOn,
    /// The trade the variant forbids (the lions of chu shogi).
    Trade,
    /// No royal piece is taken in this turn: an item made it longer (roadmap 63).
    TurnSparesRoyals,
    /// The piece has no square to go to.
    NoMove,
}

/// What is in the way of a move, and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Obstacle {
    pub kind: ObstacleKind,
    /// The square of the piece that causes it, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub by: Option<Square>,
}

impl Obstacle {
    fn new(kind: ObstacleKind) -> Obstacle {
        Obstacle { kind, by: None }
    }

    fn by(kind: ObstacleKind, square: Square) -> Obstacle {
        Obstacle { kind, by: Some(square) }
    }
}

impl GameState {
    /// Why the side to move cannot move its piece from `from` to `to`, or, without `to`, why that
    /// piece has no legal move at all. `None` when the move is legal, when the piece simply does not
    /// move that way, or when there is no such piece.
    pub fn obstacle(&self, variant: &Variant, from: Square, to: Option<Square>) -> Option<Obstacle> {
        if self.outcome.is_some() || self.is_arranging() || !self.board.contains(from) {
            return None;
        }
        let color = self.to_move;
        let believed = ambush::believed_board(variant, &self.board, color);
        let piece = believed.get(from).filter(|piece| piece.color == color)?;
        let legal = self.legal_moves(variant);
        if legal
            .iter()
            .any(|mv| mv.from == from && !mv.is_in_place() && to.is_none_or(|to| mv.to == to))
        {
            return None;
        }
        if let Some(pending) = self.pending
            && !pending.any_piece
            && pending.square != from
        {
            return Some(Obstacle::by(ObstacleKind::GoOn, pending.square));
        }
        let fog = variant
            .fog
            .then(|| Unseen::new(variant, &believed, self.en_passant, color));
        let in_fog = |square: Square| fog.as_ref().is_some_and(|fog| fog.contains(square));
        if let Some(square) = movegen::frozen_by(variant, &believed, from, piece, &in_fog) {
            return Some(Obstacle::by(ObstacleKind::Frozen, square));
        }
        // The moves of the piece before the rules that filter the list.
        let unseen = self.unseen(variant, &believed);
        let open: Vec<_> = movegen::candidates_from(variant, &believed, self.en_passant, unseen.as_ref(), from)
            .into_iter()
            .filter(|candidate| to.is_none_or(|to| candidate.to == to))
            .collect();
        if !open.is_empty() {
            if open
                .iter()
                .all(|candidate| self.turn_spares(variant, &believed, candidate))
            {
                return Some(Obstacle::new(ObstacleKind::TurnSparesRoyals));
            }
            if open.iter().any(|candidate| self.is_legal(variant, candidate)) {
                // Legal by itself, yet not in the list: another piece has to capture.
                return Some(Obstacle::new(ObstacleKind::MustCapture));
            }
            return Some(Obstacle::new(if variant.win == WinCondition::Checkmate {
                ObstacleKind::Check
            } else {
                ObstacleKind::Trade
            }));
        }
        let Some(to) = to.filter(|to| believed.contains(*to)) else {
            return Some(Obstacle::new(ObstacleKind::NoMove));
        };
        if movegen::free_reach(variant, &believed, from, false).contains(&to) {
            // Within reach, but the piece there is protected.
            let target = believed.get(to).filter(|target| target.color != color && !in_fog(to))?;
            let (mine, theirs) = (variant.kind(piece.kind), variant.kind(target.kind));
            let royal = variant.holds_royal(target);
            if royal && mine.spares_royal {
                return Some(Obstacle::new(ObstacleKind::SparesRoyal));
            }
            if royal && let Some(square) = movegen::shield_of(variant, &believed, to, color, &in_fog) {
                return Some(Obstacle::by(ObstacleKind::Shielded, square));
            }
            if variant.covered == Some(target.kind) {
                return Some(Obstacle::new(ObstacleKind::Covered));
            }
            if !mine.takes(target.kind) {
                return Some(Obstacle::new(ObstacleKind::NotPrey));
            }
            if theirs.only_royal_captures && !mine.royal {
                return Some(Obstacle::new(ObstacleKind::RoyalOnly));
            }
            if variant.shelters(&believed, to, target) {
                return Some(Obstacle::by(ObstacleKind::Sanctuary, to));
            }
            if !royal && let Some(square) = movegen::guard_of(variant, &believed, to, target.color, &in_fog) {
                return Some(Obstacle::by(ObstacleKind::Guarded, square));
            }
            return None;
        }
        // Out of reach only because of the mud it stands in.
        let slowed = variant.has_slow_tiles()
            && variant.tile_kind(believed.tile(from)).slows
            && movegen::free_reach(variant, &believed, from, true).contains(&to);
        slowed.then(|| Obstacle::by(ObstacleKind::Slowed, from))
    }
}
