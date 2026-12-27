//! Two teams at two tables (bughouse, roadmap 48). What a player takes goes to the partner at the other
//! table, and what the opponent takes goes to the partner of the opponent, so the two of a team have to
//! play together: they tell each other what they need ([`Call`]), and `alphabeta` looks for the wins that
//! take moves of both. Everything looked at here is in sight of all four players.

use std::time::Instant;

use chess_core::{Color, GameState, Move, Piece, PlayerView, Variant, movegen};

use crate::mate::{MateSolver, OutOfNodes};
use crate::position::{Position, view_board};
use crate::search::{Limits, MATE, SearchResult};

/// What a player asks its partner for, by the ids of kinds of piece.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Call {
    /// Pieces it needs in hand: the partner had better take one.
    pub wants: Vec<String>,
    /// Pieces the partner had better not lose: they would go to the opponent of the one who asks.
    pub keep: Vec<String>,
}

impl Call {
    pub fn is_empty(&self) -> bool {
        self.wants.is_empty() && self.keep.is_empty()
    }
}

/// What a piece the partner asked for is worth to a bot beyond its value: about two pawns, as a pawn taken
/// counts twice here, once gone from this table and once in the partner's hand.
pub const WANTED: i32 = 400;
/// The same for a piece the partner asked it not to lose: more than a rook is worth above a knight.
pub const TO_KEEP: i32 = 600;

/// What the player of `view` needs from its partner, as far as it can be told for certain: the pieces that
/// win its table by force, or save it, and those that would do so for its opponent. Nothing in a game
/// without partners.
pub fn needs(variant: &Variant, view: &PlayerView) -> Call {
    let me = view.perspective;
    let Some((rival, whole)) = variant.rival(me).zip(whole_position(variant, view)) else {
        return Call::default();
    };
    let table = whole.at_table(variant, variant.table(me));
    let mut judge = Table {
        variant,
        held: Vec::new(),
    };
    let base = judge.verdict(&table);
    let mut decisive = |holder: Color| -> Vec<String> {
        let mut found = Vec::new();
        for (index, kind) in variant.kinds().iter().enumerate().filter(|(_, kind)| !kind.royal) {
            let mut armed = table.clone();
            let hand = &mut armed.hands[holder.index()];
            hand.resize(variant.kinds().len(), 0);
            hand[index] = hand[index].saturating_add(1);
            let matters = match judge.verdict(&armed) {
                None => base.is_some_and(|winner| winner != holder),
                winner => winner == Some(holder) && winner != base,
            };
            if matters {
                found.push(kind.id.clone());
            }
        }
        found
    };
    Call {
        wants: decisive(me),
        keep: decisive(rival),
    }
}

/// Both tables as `view` shows them.
pub(crate) fn whole_position(variant: &Variant, view: &PlayerView) -> Option<GameState> {
    view_board(variant, view)
        .and_then(|board| Position::whole(variant, view, board))
        .ok()
}

/// The longest win of both partners looked for, in moves of theirs.
const TOGETHER: u32 = 4;

/// A win of the two partners by force within [`TOGETHER`] moves of theirs, among `moves` of the side to
/// move: a capture at one table and the drop at the other, as neither of them can find it alone.
pub(crate) fn win_together(
    variant: &Variant,
    whole: &GameState,
    moves: &[Move],
    limits: Limits,
) -> Option<SearchResult> {
    let mut solver = MateSolver::new(variant, limits.nodes).checks_only();
    if let Some(time) = limits.time {
        solver = solver.until(Instant::now() + time);
    }
    for turns in 1..=TOGETHER {
        match solver.first(whole, turns) {
            Ok(None) => {}
            Ok(Some(mv)) => {
                return moves.contains(&mv).then(|| SearchResult {
                    best: Some(mv),
                    score: MATE - i32::try_from(2 * turns - 1).unwrap_or(0),
                    depth: 2 * turns - 1,
                    nodes: solver.nodes(),
                });
            }
            Err(OutOfNodes) => return None,
        }
    }
    None
}

/// What one more piece of every kind is worth at the other table, beyond its value: in the hand of our
/// partner, and in that of the partner of our opponent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FarTable {
    /// Their places in [`GameState::hands`].
    holders: [usize; 2],
    /// What they hold now.
    held: [Vec<u8>; 2],
    extra: [Vec<i32>; 2],
}

impl FarTable {
    /// What the partner of `me` asked for in the game `whole`; `None` when that is nothing.
    pub(crate) fn asked(variant: &Variant, whole: &GameState, me: Color, call: &Call) -> Option<FarTable> {
        let partner = variant.partner(me).filter(|_| !call.is_empty())?;
        let holders = [partner.index(), variant.rival(partner)?.index()];
        let worth = |asked: &[String], worth: i32| -> Vec<i32> {
            let kinds = variant.kinds().iter();
            kinds
                .map(|kind| if asked.contains(&kind.id) { worth } else { 0 })
                .collect()
        };
        Some(FarTable {
            holders,
            held: holders.map(|holder| whole.hands[holder].clone()),
            extra: [worth(&call.wants, WANTED), worth(&call.keep, TO_KEEP)],
        })
    }

    /// What the pieces taken since are worth beyond their values, for the side the bot is on.
    pub(crate) fn swing(&self, state: &GameState) -> i32 {
        let gained = |side: usize| -> i32 {
            let hand = &state.hands[self.holders[side]];
            let held = &self.held[side];
            hand.iter()
                .zip(&self.extra[side])
                .enumerate()
                .filter(|&(kind, (&count, _))| count > held.get(kind).copied().unwrap_or(0))
                .map(|(_, (_, &extra))| extra)
                .sum()
        };
        gained(0) - gained(1)
    }
}

/// Plays one table out a few plies, by the threat to take the king alone.
struct Table<'a> {
    variant: &'a Variant,
    /// The moves that last kept a king from falling: they often do it again.
    held: Vec<Move>,
}

impl Table<'_> {
    /// Whether the side to move takes the king now, or attacks it so that it falls next.
    fn wins_next(&mut self, state: &GameState) -> bool {
        let us = state.to_move;
        let Some(them) = self.variant.rival(us) else {
            return false;
        };
        let Some((king, _)) = state
            .board
            .pieces()
            .find(|(_, piece)| piece.color == them && self.variant.holds_royal(*piece))
        else {
            return false;
        };
        if movegen::is_attacked(self.variant, &state.board, king, us) {
            return true;
        }
        for mv in state.legal_moves(self.variant) {
            let mut board = state.board.clone();
            if mv.is_drop() {
                let Some(kind) = mv.promotion.as_ref().and_then(|id| self.variant.kind_by_id(id)) else {
                    continue;
                };
                board.set(mv.to, Some(Piece::new(us, kind)));
            } else if movegen::play(self.variant, &mut board, &mv).is_err() {
                continue;
            }
            if !movegen::is_attacked(self.variant, &board, king, us) {
                continue;
            }
            let mut next = state.clone();
            if next.apply(self.variant, &mv).is_ok() && next.to_move == them && next.royal_falls(self.variant) {
                return true;
            }
        }
        false
    }

    fn turned(state: &GameState, to_move: Color) -> GameState {
        let mut turned = state.clone();
        turned.to_move = to_move;
        turned.en_passant = None;
        turned
    }

    /// Who wins by force within a move each.
    fn verdict(&mut self, state: &GameState) -> Option<Color> {
        let mover = state.to_move;
        let other = self.variant.rival(mover)?;
        if self.wins_next(state) {
            return Some(mover);
        }
        if !self.wins_next(&Table::turned(state, other)) {
            return None;
        }
        let mut moves = state.legal_moves(self.variant);
        for held in &self.held {
            if let Some(index) = moves.iter().position(|mv| mv == held) {
                moves[..=index].rotate_right(1);
            }
        }
        for mv in moves {
            let mut next = state.clone();
            if next.apply(self.variant, &mv).is_err() {
                continue;
            }
            if next.to_move == other && !self.wins_next(&next) {
                self.held.retain(|held| *held != mv);
                self.held.push(mv);
                return None;
            }
        }
        Some(other)
    }
}
