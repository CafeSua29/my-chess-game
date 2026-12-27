//! Plays brains against each other. The arena is the authority: it holds the [`GameState`] and
//! hands each brain only its own view.

use chess_core::{Color, GameState, Outcome, Rng, Variant, view_for};

use crate::Brain;

/// Plays one game to the end and returns the final state. A brain that returns no move or an
/// illegal one forfeits by resignation. Pieces that lie face down are always dealt the same way
/// here; [`play_match`] deals them anew.
pub fn play_game(variant: &Variant, white: &mut dyn Brain, black: &mut dyn Brain) -> GameState {
    play_game_many(variant, &mut [white, black])
}

/// [`play_game`] for any number of players: `brains` in turn order (White, Black, Red…).
pub fn play_game_many(variant: &Variant, brains: &mut [&mut dyn Brain]) -> GameState {
    play_on(variant, GameState::new(variant), brains)
}

/// [`play_game_many`] from `state` on.
fn play_on(variant: &Variant, mut state: GameState, brains: &mut [&mut dyn Brain]) -> GameState {
    while state.outcome.is_none() {
        let mover = state.to_move;
        let view = view_for(variant, &state, mover);
        let Some(brain) = brains.get_mut(mover.index()) else {
            break;
        };
        let played = brain
            .choose_move(variant, &view)
            .is_some_and(|mv| state.apply(variant, &mv).is_ok());
        if !played && state.resign(variant, mover).is_err() {
            break;
        }
    }
    state
}

/// Result of a match, counted from the point of view of brain A.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MatchResult {
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    pub total_plies: u64,
}

impl MatchResult {
    pub fn games(&self) -> u32 {
        self.wins + self.losses + self.draws
    }

    /// `(wins + draws / 2) / games`, in `0.0..=1.0`. Zero games score 0.
    pub fn score_rate(&self) -> f64 {
        match self.games() {
            0 => 0.0,
            games => (f64::from(self.wins) + f64::from(self.draws) / 2.0) / f64::from(games),
        }
    }

    pub fn average_plies(&self) -> f64 {
        match self.games() {
            0 => 0.0,
            games => self.total_plies as f64 / f64::from(games),
        }
    }
}

/// One finished game of a match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRecord {
    pub index: u32,
    /// Colour played by brain A.
    pub a_color: Color,
    pub outcome: Option<Outcome>,
    pub plies: u32,
}

/// Plays `games` games between brains built by `make_a` and `make_b`, swapping colours every game
/// (A is White in even games). With more than two players A takes each seat in turn and B every
/// other seat, so a fair share for A is one game in the number of players; where two teams play, A
/// has its partner's seat too, and a fair share is half the games. Each brain gets a fresh
/// seed per game. `on_game` sees every result.
pub fn play_match(
    variant: &Variant,
    games: u32,
    seed: u64,
    make_a: &dyn Fn(u64) -> Box<dyn Brain>,
    make_b: &dyn Fn(u64) -> Box<dyn Brain>,
    on_game: &mut dyn FnMut(&GameRecord),
) -> MatchResult {
    play_match_from(variant, games, seed, 0, make_a, make_b, on_game)
}

/// [`play_match`] where the first `opening` moves of a game are drawn at random (roadmap 32). Two
/// bots that hardly vary play nearly the same few games from the starting position, and a long
/// match then says little more than one game. Every opening is played once with A in each seat.
pub fn play_match_from(
    variant: &Variant,
    games: u32,
    seed: u64,
    opening: u32,
    make_a: &dyn Fn(u64) -> Box<dyn Brain>,
    make_b: &dyn Fn(u64) -> Box<dyn Brain>,
    on_game: &mut dyn FnMut(&GameRecord),
) -> MatchResult {
    let mut seeds = chess_core::Rng::new(seed);
    let mut result = MatchResult::default();
    // A stream of their own: without an opening the games are those of the same seed before.
    let mut openings = Rng::new(seed ^ OPENING_STREAM);
    let mut deals = Rng::new(seed ^ DEAL_STREAM);
    let mut start = GameState::new(variant);
    let players = variant.players();
    for index in 0..games {
        if index as usize % players.len() == 0 {
            // Pieces that lie face down are dealt again, the same for A in each seat (roadmap 44).
            start = if variant.facedown {
                GameState::dealt(variant, deals.next_u64())
            } else {
                GameState::new(variant)
            };
            if opening > 0 {
                start = random_opening(variant, &start, opening, &mut openings);
            }
        }
        let mut a = make_a(seeds.next_u64());
        let mut b = make_b(seeds.next_u64());
        // A sits in every seat in turn; with more than two players, B fills the other seats.
        let seat = index as usize % players.len();
        let a_color = players[seat];
        let state = if players.len() == 2 {
            if a_color == Color::White {
                play_on(variant, start.clone(), &mut [a.as_mut(), b.as_mut()])
            } else {
                play_on(variant, start.clone(), &mut [b.as_mut(), a.as_mut()])
            }
        } else {
            let mut a = Some(a);
            let mut b = Some(b);
            let mut brains: Vec<Box<dyn Brain>> = Vec::with_capacity(players.len());
            for (at, &color) in players.iter().enumerate() {
                let brain = match a.take_if(|_| at == seat) {
                    Some(a) => a,
                    None if variant.same_side(color, a_color) => make_a(seeds.next_u64()),
                    None => b.take().unwrap_or_else(|| make_b(seeds.next_u64())),
                };
                brains.push(brain);
            }
            let mut seats: Vec<&mut dyn Brain> = Vec::with_capacity(brains.len());
            for brain in &mut brains {
                seats.push(brain.as_mut());
            }
            play_on(variant, start.clone(), &mut seats)
        };
        match state.outcome {
            Some(Outcome::Win { winner, .. }) if variant.same_side(winner, a_color) => result.wins += 1,
            Some(Outcome::Win { .. }) => result.losses += 1,
            Some(Outcome::Draw { .. }) | None => result.draws += 1,
        }
        result.total_plies += u64::from(state.ply);
        on_game(&GameRecord {
            index,
            a_color,
            outcome: state.outcome,
            plies: state.ply,
        });
    }
    result
}

/// Mixed into the seed of a match for its openings.
const OPENING_STREAM: u64 = 0x6f70_656e_696e_6773;

/// Mixed into the seed of a match for what lies under the pieces face down in its games.
const DEAL_STREAM: u64 = 0x6465_616c_7300_0044;

/// The game after `moves` random moves from `start`, not over yet. After twenty tries that all
/// ended the game, `start` itself.
fn random_opening(variant: &Variant, start: &GameState, moves: u32, rng: &mut Rng) -> GameState {
    for _ in 0..20 {
        let mut state = start.clone();
        for _ in 0..moves {
            let legal = state.legal_moves(variant);
            if state.outcome.is_some()
                || legal.is_empty()
                || state.apply(variant, &legal[rng.index(legal.len())]).is_err()
            {
                break;
            }
        }
        if state.outcome.is_none() {
            return state;
        }
    }
    start.clone()
}

/// The score a player is expected to make against another one rated `gap` Elo points below.
fn expected(gap: f64) -> f64 {
    1.0 / (1.0 + 10f64.powf(-gap / 400.0))
}

/// The rating that explains `games` best (the maximum likelihood under the Elo model), with half
/// the width of its 95% interval. Each game is the opponent's rating and the score made against it:
/// 1, 0.5 or 0. `None` when every game was won or every game lost: any rating high or low enough
/// explains that.
pub fn performance(games: &[(f64, f64)]) -> Option<(f64, f64)> {
    let score: f64 = games.iter().map(|(_, score)| score).sum();
    if score <= 0.0 || score >= games.len() as f64 {
        return None;
    }
    let (mut low, mut high) = (-10_000.0, 10_000.0);
    for _ in 0..100 {
        let middle = f64::midpoint(low, high);
        let made: f64 = games.iter().map(|(rating, _)| expected(middle - rating)).sum();
        if made < score {
            low = middle;
        } else {
            high = middle;
        }
    }
    let rating = f64::midpoint(low, high);
    // The spread of the scores themselves: a draw says more than a win and a loss.
    let slope = std::f64::consts::LN_10 / 400.0;
    let (mut spread, mut steepness) = (0.0, 0.0);
    for (opponent, score) in games {
        let made = expected(rating - opponent);
        spread += (score - made).powi(2);
        steepness += slope * made * (1.0 - made);
    }
    Some((rating, 1.96 * spread.sqrt() / steepness))
}

#[cfg(test)]
mod tests {
    use super::performance;

    #[test]
    fn a_performance_rating_follows_the_elo_model() {
        // Even against 1500: 1500. Three points of four: 191 points more.
        let even: Vec<(f64, f64)> = (0..100).map(|game| (1500.0, f64::from(game % 2))).collect();
        let (rating, margin) = performance(&even).unwrap();
        assert!((rating - 1500.0).abs() < 0.01, "{rating}");
        assert!((60.0..80.0).contains(&margin), "{margin}");
        let better: Vec<(f64, f64)> = (0..100)
            .map(|game| (1500.0, f64::from(u8::from(game % 4 != 0))))
            .collect();
        let (rating, _) = performance(&better).unwrap();
        assert!((rating - 1690.8).abs() < 0.1, "{rating}");
        // Draws only: the same rating, with less doubt than wins and losses leave.
        let drawn = vec![(1500.0, 0.5); 100];
        let (rating, margin) = performance(&drawn).unwrap();
        assert!((rating - 1500.0).abs() < 0.01 && margin < 1.0, "{rating} {margin}");
        // Opponents of several strengths count together.
        let mixed = [(1000.0, 1.0), (2000.0, 0.0)];
        assert!((performance(&mixed).unwrap().0 - 1500.0).abs() < 0.01);
    }

    #[test]
    fn nothing_but_wins_or_losses_gives_no_rating() {
        assert_eq!(performance(&[(1500.0, 1.0); 5]), None);
        assert_eq!(performance(&[(1500.0, 0.0); 5]), None);
        assert_eq!(performance(&[]), None);
    }
}
