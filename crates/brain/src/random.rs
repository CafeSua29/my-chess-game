use chess_core::{Move, PlayerView, Rng, Variant};

use crate::Brain;

/// Plays a uniformly random legal move.
pub struct RandomBrain {
    rng: Rng,
}

impl RandomBrain {
    pub fn new(seed: u64) -> RandomBrain {
        RandomBrain { rng: Rng::new(seed) }
    }
}

impl Brain for RandomBrain {
    fn id(&self) -> &'static str {
        "random"
    }

    fn choose_move(&mut self, _variant: &Variant, view: &PlayerView) -> Option<Move> {
        if view.legal_moves.is_empty() {
            return None;
        }
        Some(view.legal_moves[self.rng.index(view.legal_moves.len())].clone())
    }
}
