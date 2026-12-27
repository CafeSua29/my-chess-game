use chess_core::{
    Color, LIFT_ACTION, Move, PASS_ACTION, Piece, PlayerView, PointsCount, Rng, Square, Variant, ViewCell,
    WinCondition, movegen,
};

use crate::Brain;
use crate::duck;
use crate::facedown;
use crate::partner::{Call, WANTED};
use crate::sight::visible_board;

/// Score for capturing a royal piece: far above any material gain.
pub const ROYAL_VALUE: u64 = 1_000_000;

/// Takes the most valuable piece it can see, adds the value of a promotion, reaches a goal when it
/// can, and breaks ties at random. Under benedict it turns the most valuable pieces.
pub struct GreedyBrain {
    rng: Rng,
    /// What its partner needs, where two teams play. It does not look at what it loses.
    wanted: Vec<String>,
}

impl GreedyBrain {
    pub fn new(seed: u64) -> GreedyBrain {
        GreedyBrain {
            rng: Rng::new(seed),
            wanted: Vec::new(),
        }
    }
}

/// Value of a piece kind for the greedy score. Unknown ids score nothing.
fn kind_value(variant: &Variant, id: &str) -> u64 {
    variant.kind_by_id(id).map_or(0, |kind_id| {
        let kind = variant.kind(kind_id);
        if kind.royal { ROYAL_VALUE } else { u64::from(kind.value) }
    })
}

/// What `mv` gains according to the view: the visible piece it captures plus the promotion piece,
/// or the game when it brings a piece into its goal. A move onto a free portal square captures on
/// the other end of the portal. Actions and drops gain nothing, but for a pass that ends the game
/// in favour of the side that is ahead on points, and two pawns lifted off the board (roadmap 43).
pub fn score(variant: &Variant, view: &PlayerView, mv: &Move) -> u64 {
    if mv.action.as_deref() == Some(LIFT_ACTION) {
        return variant.lifted_kinds().map(|kind| u64::from(kind.value)).sum();
    }
    if mv.is_in_place() {
        return if passing_wins(variant, view, mv) == Some(true) {
            ROYAL_VALUE
        } else {
            0
        };
    }
    if variant.benedict {
        return turned_value(variant, view, mv);
    }
    if variant.win == WinCondition::LoseAll {
        return offered(variant, view, mv);
    }
    let cell = |square: Square| {
        view.cells
            .get(usize::from(square.rank) * usize::from(view.width) + usize::from(square.file))
    };
    let enemy = |square: Square| match cell(square) {
        // With all it carries (roadmap 23).
        Some(ViewCell::Piece { color, .. }) if *color != view.perspective && facedown::lies(view, square) => {
            u64::from(facedown::average(variant, view, *color))
        }
        Some(ViewCell::Piece { color, kind, .. }) if *color != view.perspective => {
            let aboard = view.carried.iter().filter(|carried| carried.square == square);
            kind_value(variant, kind)
                + aboard
                    .flat_map(|carried| &carried.pieces)
                    .map(|kind| kind_value(variant, kind))
                    .sum::<u64>()
        }
        _ => 0,
    };
    let capture = match (cell(mv.to), portal_exit(variant, view, mv.to)) {
        (Some(ViewCell::Empty), Some(exit)) => enemy(exit),
        // A jump takes the piece it goes over, a long leap all of them.
        (Some(ViewCell::Empty), None) => match cell(mv.from) {
            Some(ViewCell::Piece { kind, .. }) => variant.kind_by_id(kind).map_or(0, |kind| {
                movegen::jumped_squares(variant, Piece::new(view.perspective, kind), mv.from, mv.to)
                    .into_iter()
                    .map(enemy)
                    .sum()
            }),
            _ => 0,
        },
        _ => enemy(mv.to),
    };
    let promotion = mv.promotion.as_deref().map_or(0, |id| kind_value(variant, id));
    let reaches_goal = match cell(mv.from) {
        Some(ViewCell::Piece { kind, .. }) => variant.kind_by_id(kind).is_some_and(|kind| {
            let landing = portal_exit(variant, view, mv.to).unwrap_or(mv.to);
            variant.goal_distance(view.perspective, kind, landing) == Some(0)
        }),
        _ => false,
    };
    capture + promotion + if reaches_goal { ROYAL_VALUE } else { 0 }
}

/// Where a piece that moves onto `square` comes out now, when that is a portal.
fn portal_exit(variant: &Variant, view: &PlayerView, square: Square) -> Option<Square> {
    variant.portal_exit(variant.portal_stop(view.ply), square)
}

/// Whether the pass `mv` wins the game: the other side has just passed, so the pieces left decide
/// it (janggi). `None` when `mv` is no pass, or does not end a game that goes by the pieces left.
fn passing_wins(variant: &Variant, view: &PlayerView, mv: &Move) -> Option<bool> {
    if !view.passed || mv.action.as_deref() != Some(PASS_ACTION) {
        return None;
    }
    let rules = variant
        .points
        .as_ref()
        .filter(|rules| rules.counts == PointsCount::Kept)?;
    let &[white, black] = view.points.as_slice() else {
        return None;
    };
    let (white, black) = (
        10 * u64::from(white),
        10 * u64::from(black) + u64::from(rules.second_tenths),
    );
    Some(match view.perspective {
        Color::White => white > black,
        _ => black > white,
    })
}

/// Whether `mv` throws its piece away for less than it is worth: it ends on a trap.
fn wasted_on_a_trap(variant: &Variant, view: &PlayerView, mv: &Move) -> bool {
    if mv.is_in_place() {
        return false;
    }
    let landing = portal_exit(variant, view, mv.to).unwrap_or(mv.to);
    let index = |square: Square| usize::from(square.rank) * usize::from(view.width) + usize::from(square.file);
    let trap = view
        .tiles
        .get(index(landing))
        .is_some_and(|&tile| variant.tile_kind(tile).fatal);
    trap && match view.cells.get(index(mv.from)) {
        Some(ViewCell::Piece { kind, .. }) => variant.kind_by_id(kind).is_some_and(|kind| {
            let kind = variant.kind(kind);
            !kind.royal && !kind.bomb_proof && u64::from(kind.value) >= score(variant, view, mv)
        }),
        _ => false,
    }
}

/// In losing chess (roadmap 29): 1 when the piece of `mv` ends where an enemy piece in sight can
/// take it, which the enemy will then have to do; 0 otherwise.
fn offered(variant: &Variant, view: &PlayerView, mv: &Move) -> u64 {
    let mut board = visible_board(variant, view);
    if movegen::play(variant, &mut board, mv).is_err() {
        return 0;
    }
    let landing = portal_exit(variant, view, mv.to).unwrap_or(mv.to);
    let enemy = view.perspective.opposite();
    u64::from(board.get(landing).is_some() && movegen::is_attacked(variant, &board, landing, enemy))
}

/// Under benedict: the value of the pieces in sight that the piece of `mv` attacks from its new
/// square, which is what the move turns.
fn turned_value(variant: &Variant, view: &PlayerView, mv: &Move) -> u64 {
    let mut board = visible_board(variant, view);
    if movegen::play(variant, &mut board, mv).is_err() {
        return 0;
    }
    let landing = portal_exit(variant, view, mv.to).unwrap_or(mv.to);
    movegen::destinations_from(variant, &board, landing)
        .into_iter()
        .filter_map(|square| board.get(square))
        .filter(|piece| piece.color != view.perspective)
        .map(|piece| {
            let kind = variant.kind(piece.kind);
            if kind.royal { ROYAL_VALUE } else { u64::from(kind.value) }
        })
        .sum()
}

impl Brain for GreedyBrain {
    fn id(&self) -> &'static str {
        "greedy"
    }

    fn choose_move(&mut self, variant: &Variant, view: &PlayerView) -> Option<Move> {
        if view.continuation.as_ref().is_some_and(|turn| turn.duck) {
            let board = visible_board(variant, view);
            return duck::places(variant, &board, view.perspective, &view.legal_moves, 1).pop();
        }
        let mut moves: Vec<&Move> = view
            .legal_moves
            .iter()
            .filter(|mv| !wasted_on_a_trap(variant, view, mv) && passing_wins(variant, view, mv) != Some(false))
            .collect();
        if moves.is_empty() {
            moves = view.legal_moves.iter().collect();
        }
        let worth = |mv: &Move| score(variant, view, mv) + self.asked_for(view, mv);
        let best = moves.iter().map(|mv| worth(mv)).max()?;
        let candidates: Vec<&Move> = moves.into_iter().filter(|mv| worth(mv) == best).collect();
        Some(candidates[self.rng.index(candidates.len())].clone())
    }

    fn hear(&mut self, call: &Call) {
        self.wanted.clone_from(&call.wants);
    }
}

impl GreedyBrain {
    /// What `mv` is worth more because it takes a piece the partner needs.
    fn asked_for(&self, view: &PlayerView, mv: &Move) -> u64 {
        if self.wanted.is_empty() || mv.is_in_place() {
            return 0;
        }
        let index = usize::from(mv.to.rank) * usize::from(view.width) + usize::from(mv.to.file);
        // A promoted piece goes over as what it was.
        let promoted = view.promoted.iter().find(|promoted| promoted.square == mv.to);
        match view.cells.get(index) {
            Some(ViewCell::Piece { color, kind, .. })
                if *color != view.perspective
                    && self.wanted.contains(promoted.map_or(kind, |promoted| &promoted.from)) =>
            {
                u64::try_from(WANTED).unwrap_or(0)
            }
            _ => 0,
        }
    }
}
