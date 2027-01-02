//! The table of a league (roadmap 60): a run whose fights are the rounds of a round robin against
//! the rivals its mode names. The player meets one rival a round; the others meet each other, and
//! what comes of that is drawn from the seed of the run.

use serde::{Deserialize, Serialize};

use chess_core::Rng;

use crate::run::Fought;
use crate::world::World;

/// Points for a game won; a draw is one.
const WIN: u32 = 3;
/// How often, in percent, two rivals draw.
const DRAWS: u32 = 25;

/// One line of the table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    /// The enemy; empty: the player.
    pub foe: String,
    pub won: u8,
    pub drawn: u8,
    pub lost: u8,
}

impl Standing {
    pub fn points(&self) -> u32 {
        u32::from(self.won) * WIN + u32::from(self.drawn)
    }

    fn played(&self) -> usize {
        usize::from(self.won) + usize::from(self.drawn) + usize::from(self.lost)
    }

    fn count(&mut self, result: Fought) {
        match result {
            Fought::Won => self.won += 1,
            Fought::Drawn => self.drawn += 1,
            Fought::Lost => self.lost += 1,
        }
    }
}

/// The table before the first round: the player, then `rivals`.
pub fn table(rivals: Vec<String>) -> Vec<Standing> {
    std::iter::once(String::new())
        .chain(rivals)
        .map(|foe| Standing {
            foe,
            won: 0,
            drawn: 0,
            lost: 0,
        })
        .collect()
}

/// The player leads the table; level on points, the player comes first.
pub fn leads(table: &[Standing]) -> bool {
    let points = |player: bool| {
        table
            .iter()
            .filter(|standing| standing.foe.is_empty() == player)
            .map(Standing::points)
            .max()
            .unwrap_or(0)
    };
    points(true) >= points(false)
}

/// The table by points, the highest first; level on points, the player comes first, then the
/// rivals in the order they are met.
pub fn ranked(table: &[Standing]) -> Vec<&Standing> {
    let mut lines: Vec<&Standing> = table.iter().collect();
    lines.sort_by_key(|standing| std::cmp::Reverse(standing.points()));
    lines
}

/// A round is over: the player's game against `foe` ended with `result`, and the other rivals met
/// each other. The stronger of two wins more often.
pub fn play_round(world: &World, table: &mut [Standing], foe: &str, result: Fought, rng: &mut Rng) {
    let round = table.first().map_or(0, Standing::played);
    let theirs = result.reversed();
    let mut others: Vec<usize> = Vec::new();
    for (at, standing) in table.iter_mut().enumerate() {
        if standing.foe.is_empty() {
            standing.count(result);
        } else if standing.foe == foe {
            standing.count(theirs);
        } else {
            others.push(at);
        }
    }
    // Other pairs every round.
    if !others.is_empty() {
        let turn = round % others.len();
        others.rotate_left(turn);
    }
    let strength = |at: usize| world.data.foe(&table[at].foe).map_or(100, |foe| foe.budget);
    let games: Vec<(usize, usize, Fought)> = (0..others.len() / 2)
        .map(|pair| {
            let (first, second) = (others[pair], others[others.len() - 1 - pair]);
            let (ours, theirs) = (strength(first), strength(second));
            let result = if rng.below(100) < DRAWS {
                Fought::Drawn
            } else if rng.below(ours + theirs) < ours {
                Fought::Won
            } else {
                Fought::Lost
            };
            (first, second, result)
        })
        .collect();
    for (first, second, result) in games {
        table[first].count(result);
        table[second].count(result.reversed());
    }
}
