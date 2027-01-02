//! The boards by what the bonuses of [`crate::synergy`] can be on them (roadmap 56).

use serde::{Deserialize, Serialize};

use crate::choices::crosses_seams;
use crate::piece::{MoveMode, MoveRule, PieceDef, Remote};
use crate::players::Geometry;

/// The boards by what a bonus can be on them (roadmap 56): a step on squares is none on hexagons, and
/// the troops of Cờ Tư Lệnh have no skills. A race or class may have tiers of its own on each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Ground {
    /// Boards of squares and round ones.
    Square,
    Hexagon,
    /// Cờ Tam Quốc: three halves joined at the river.
    Kingdoms,
    /// Cờ Tư Lệnh: combined arms.
    Commander,
}

impl Ground {
    pub const ALL: [Ground; 4] = [Ground::Square, Ground::Hexagon, Ground::Kingdoms, Ground::Commander];

    /// The ground a game is played on: `geometry`, and whether its pieces fight with combined arms.
    pub(crate) fn of(geometry: Geometry, combined_arms: bool) -> Ground {
        match geometry {
            _ if combined_arms => Ground::Commander,
            Geometry::Hex => Ground::Hexagon,
            Geometry::Kingdoms => Ground::Kingdoms,
            Geometry::Square | Geometry::Round => Ground::Square,
        }
    }

    /// Whether `piece` is one that stands on this ground.
    pub fn has(self, piece: &PieceDef) -> bool {
        piece.is_hexagonal() == (self == Ground::Hexagon)
            && (self == Ground::Commander || !is_troop(piece))
            && self.takes(piece, piece)
    }

    /// Whether `piece`, made out of `source`, may stand where `source` stands on this ground.
    pub(crate) fn takes(self, source: &PieceDef, piece: &PieceDef) -> bool {
        match self {
            Ground::Square => true,
            Ground::Hexagon => !piece.coordinates,
            Ground::Kingdoms => crosses_seams(piece),
            Ground::Commander if is_troop(source) => piece.beyond_combined_arms().is_none(),
            Ground::Commander => piece.may_enlist(),
        }
    }

    /// `rule` as `piece` learns it here: a troop shoots what stands where it cannot go, like with its
    /// own rules. A piece of another game gets that when it is enlisted.
    pub(crate) fn taught(self, piece: &PieceDef, rule: &MoveRule) -> MoveRule {
        let mut rule = rule.clone();
        if self == Ground::Commander && is_troop(piece) && rule.mode != MoveMode::Move {
            rule.remote = Some(Remote::WhenBarred);
        }
        rule
    }
}

/// Whether `piece` is one of the troops of Cờ Tư Lệnh, not a piece of another game beside them.
pub(crate) fn is_troop(piece: &PieceDef) -> bool {
    piece.combined_arms().is_some()
}
