//! A match of two games for points (roadmap 27), the tournament form of "Tổng lực" (Cờ Tư Lệnh): the
//! players swap colours after the first game, and the points of both games decide.

use chess_core::{GameState, PlayerView, Variant};
use serde::{Deserialize, Serialize};

use crate::protocol::SeriesView;

/// How many games a match has.
pub const GAMES: u32 = 2;

/// Where a match stands when one of its games starts. Written in saved games.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Series {
    /// The game being played, from 1.
    game: u32,
    /// The points White and Black of this game bring from the games before.
    earlier: [u32; 2],
}

impl Series {
    pub fn new() -> Series {
        Series {
            game: 1,
            earlier: [0, 0],
        }
    }

    /// Whether `variant` can be played as a match, and this is a game of one (a save may say
    /// anything).
    pub fn check(&self, variant: &Variant) -> Result<(), String> {
        if !variant.scores_captures() || variant.players().len() != 2 {
            return Err(format!(
                "a match of {GAMES} games is decided by the points of the pieces taken, and '{}' does not count them",
                variant.id
            ));
        }
        if !(1..=GAMES).contains(&self.game) {
            return Err(format!("a match has {GAMES} games, there is no game {}", self.game));
        }
        Ok(())
    }

    /// The match once this game has brought White and Black the points `scored`: the next game, with
    /// the colours swapped. `None` when this was the last one.
    pub fn next(&self, scored: [u32; 2]) -> Option<Series> {
        let [white, black] = self.with(scored);
        (self.game < GAMES).then(|| Series {
            game: self.game + 1,
            earlier: [black, white],
        })
    }

    /// What a player of the last game is told of the games before ([`PlayerView::earlier_points`]):
    /// the points White and Black of this game brought from them. Empty in an earlier game, which
    /// does not decide the match by itself.
    pub fn earlier_points(&self) -> Vec<u32> {
        if self.game == GAMES {
            self.earlier.to_vec()
        } else {
            Vec::new()
        }
    }

    fn with(&self, scored: [u32; 2]) -> [u32; 2] {
        [
            self.earlier[0].saturating_add(scored[0]),
            self.earlier[1].saturating_add(scored[1]),
        ]
    }

    /// The match as the player who is shown `view` of the current game `state` may know it: while
    /// the game runs, with the points of that view only.
    pub fn view(&self, variant: &Variant, state: &GameState, view: &PlayerView) -> SeriesView {
        let over = state.outcome.is_some();
        let scored = if over {
            state.match_points(variant)
        } else {
            <[u32; 2]>::try_from(view.points.as_slice()).unwrap_or_default()
        };
        let total = self.with(scored);
        let decided = over && self.game == GAMES;
        SeriesView {
            game: self.game,
            games: GAMES,
            earlier: self.earlier.to_vec(),
            total: total.to_vec(),
            decided,
            winner: if decided && total[0] != total[1] {
                let side = usize::from(total[1] > total[0]);
                variant.players().get(side).copied()
            } else {
                None
            },
        }
    }
}
