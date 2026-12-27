//! Bots that see the whole game: the hidden level "Unfair" (roadmap 14).
//!
//! **A [`Seer`] is not a [`Brain`](crate::Brain).** It receives the full [`GameState`], fog and
//! ambush included, so it knows where every enemy piece stands. Only the host may create one, only
//! for a game against the person at this computer, and never for an online room. The interface
//! does not tell the player: the user asked for that level to stay a secret. It still plays only
//! moves from the list its own side is allowed (the list built on the board that side believes
//! in), so the host accepts its moves like any other.

use std::time::Duration;

use chess_core::{GameState, Move, Rng, Variant};

use crate::search::{Limits, search};

/// How long the seeing bot thinks about each move.
pub const SEER_TIME: Duration = Duration::from_millis(1_500);

/// A bot that decides from the full game state. See the module documentation for who may use it.
pub trait Seer: Send {
    fn id(&self) -> &'static str;

    /// Picks one of `state.legal_moves(variant)` for the side to move, or `None` when there is none.
    fn choose_move(&mut self, variant: &Variant, state: &GameState) -> Option<Move>;
}

/// The alpha-beta search run on the real position instead of on guesses of what the fog hides.
pub struct SeeingSearch {
    rng: Rng,
    limits: Limits,
}

impl SeeingSearch {
    pub fn new(seed: u64) -> SeeingSearch {
        SeeingSearch::with_limits(seed, Limits::time(SEER_TIME))
    }

    pub fn with_limits(seed: u64, limits: Limits) -> SeeingSearch {
        SeeingSearch {
            rng: Rng::new(seed),
            limits,
        }
    }
}

impl Seer for SeeingSearch {
    fn id(&self) -> &'static str {
        "alphabeta"
    }

    fn choose_move(&mut self, variant: &Variant, state: &GameState) -> Option<Move> {
        let mut moves = state.legal_moves(variant);
        if moves.is_empty() {
            return None;
        }
        // Equal moves are searched in an order drawn from the seed, so that games vary.
        for index in (1..moves.len()).rev() {
            moves.swap(index, self.rng.index(index + 1));
        }
        if state.is_arranging() {
            return moves.into_iter().next();
        }
        let result = search(variant, state, &moves, &[], self.limits);
        result.best.or_else(|| moves.first().cloned())
    }
}
