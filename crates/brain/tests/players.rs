//! Bots in games of more than two players (roadmap 15): every bot plays legal moves through the
//! whole game, the paranoid search beats random players, and under fog the bot plays on guesses of
//! where the pieces of each opponent are (roadmap 35), drawn from its own views only.

use std::path::Path;

use chess_brain::arena::{play_game_many, play_match_from};
use chess_brain::belief::Beliefs;
use chess_brain::search::Limits;
use chess_brain::seer::{SeeingSearch, Seer};
use chess_brain::{AlphaBetaBrain, Brain, GreedyBrain, RandomBrain};
use chess_core::{Color, GameState, Outcome, Rng, Square, Variant, ViewCell, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn composed(mode: &str, board: &str, seed: u64) -> Variant {
    catalog().compose(mode, board, seed).expect("the mode fits the board")
}

#[test]
fn the_paranoid_search_beats_three_random_players() {
    let variant = composed("classic", "cross-12", 1);
    let mut wins = 0;
    for seed in 0..4 {
        let mut search = AlphaBetaBrain::with_limits(seed, Limits::nodes(300));
        let mut others: Vec<RandomBrain> = (1..4).map(|n| RandomBrain::new(seed * 10 + n)).collect();
        let [a, b, c] = &mut others[..] else { unreachable!() };
        let state = play_game_many(&variant, &mut [&mut search, a, b, c]);
        if matches!(
            state.outcome,
            Some(Outcome::Win {
                winner: Color::White,
                ..
            })
        ) {
            wins += 1;
        }
    }
    assert!(wins >= 3, "the search won {wins} of 4 games against random players");
}

#[test]
fn every_bot_plays_legal_moves_with_six_players_in_the_fog() {
    let variant = composed("fog", "hex-13-6", 2);
    for seed in 0..2 {
        let mut search = AlphaBetaBrain::with_limits(seed, Limits::nodes(200));
        let mut greedy = GreedyBrain::new(seed);
        let mut random = RandomBrain::new(seed);
        let mut search_2 = AlphaBetaBrain::with_limits(seed + 1, Limits::nodes(200));
        let mut greedy_2 = GreedyBrain::new(seed + 1);
        let mut random_2 = RandomBrain::new(seed + 1);
        let brains: [&mut dyn Brain; 6] = [
            &mut search,
            &mut greedy,
            &mut random,
            &mut search_2,
            &mut greedy_2,
            &mut random_2,
        ];
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() {
            let mover = state.to_move;
            let view = view_for(&variant, &state, mover);
            let mv = brains[mover.index()]
                .choose_move(&variant, &view)
                .expect("a player to move has a move");
            assert!(view.legal_moves.contains(&mv), "{mover} played {mv}, not in its list");
            state.apply(&variant, &mv).expect("a move from the list is accepted");
        }
    }
}

#[test]
fn the_seer_plays_games_of_four_in_the_fog() {
    let variant = composed("fog", "cross-12", 3);
    let mut seer = SeeingSearch::with_limits(5, Limits::nodes(200));
    let mut others: Vec<RandomBrain> = (1..4).map(RandomBrain::new).collect();
    let mut state = GameState::new(&variant);
    while state.outcome.is_none() {
        let mover = state.to_move;
        let mv = if mover == Color::White {
            seer.choose_move(&variant, &state).expect("a move")
        } else {
            let view = view_for(&variant, &state, mover);
            others[mover.index() - 1].choose_move(&variant, &view).expect("a move")
        };
        assert!(state.legal_moves(&variant).contains(&mv), "{mover} played {mv}");
        state.apply(&variant, &mv).expect("legal");
    }
}

/// The guesses are judged on several threads: with a node limit the game must still be the same.
#[test]
fn among_three_in_the_fog_alphabeta_with_a_node_limit_is_reproducible() {
    let catalog = catalog();
    let variant = catalog.variant("three-kingdoms-fog").unwrap();
    let game = |seed: u64| {
        let mut search = AlphaBetaBrain::with_limits(seed, Limits::nodes(1_000));
        let mut greedy = GreedyBrain::new(seed + 1);
        let mut random = RandomBrain::new(seed + 2);
        play_game_many(variant, &mut [&mut search, &mut greedy, &mut random])
    };
    let first = game(3);
    assert!(first.outcome.is_some());
    assert_eq!(first, game(3));
    assert_ne!(first.history, game(4).history);
}

/// Two games in which the two opponents move differently, but out of the bot's sight: fed the same
/// views, the bot must play the same moves.
#[test]
fn among_three_in_the_fog_alphabeta_only_knows_what_its_views_tell() {
    let catalog = catalog();
    let variant = catalog.variant("three-kingdoms-fog").unwrap();
    // One random turn of each opponent; `None` when that ended the game.
    let answer = |game: &GameState, rng: &mut Rng| -> Option<GameState> {
        let mut game = game.clone();
        while game.outcome.is_none() && game.to_move != Color::White {
            let moves = game.legal_moves(variant);
            game.apply(variant, &moves[rng.index(moves.len())]).unwrap();
        }
        game.outcome.is_none().then_some(game)
    };
    let mut apart = 0;
    for seed in 0..8 {
        let mut rng = Rng::new(seed);
        let mut bots = [0, 1].map(|_| AlphaBetaBrain::with_limits(seed, Limits::nodes(1_600)));
        let mut games = [GameState::new(variant), GameState::new(variant)];
        for turn in 0..8 {
            let views = games.each_ref().map(|game| view_for(variant, game, Color::White));
            assert_eq!(views[0], views[1], "seed {seed}, turn {turn}");
            let first = bots[0].choose_move(variant, &views[0]).unwrap();
            let second = bots[1].choose_move(variant, &views[1]).unwrap();
            assert_eq!(first, second, "seed {seed}, turn {turn}");
            for game in &mut games {
                game.apply(variant, &first).unwrap();
            }
            if games.iter().any(|game| game.outcome.is_some()) {
                break;
            }
            let Some(after) = answer(&games[0], &mut rng) else {
                break;
            };
            let view = view_for(variant, &after, Color::White);
            let other = (0..200)
                .filter_map(|_| answer(&games[1], &mut rng))
                .find(|other| other.board != after.board && view_for(variant, other, Color::White) == view);
            let Some(other) = other else { break };
            games = [after, other];
            apart += 1;
        }
    }
    assert!(apart >= 12, "only {apart} turns were told apart");
}

/// A guess of the whole board never contradicts what is in sight, and at the start, when everyone
/// stands where the variant puts them, it is the board itself.
#[test]
fn guesses_of_three_opponents_agree_with_what_is_in_sight() {
    let catalog = catalog();
    let kingdoms = catalog.variant("three-kingdoms-fog").unwrap().clone();
    let cross = composed("fog", "cross-12", 5);
    let hexagon = composed("fog", "hex-11-3", 5);
    for variant in [&kingdoms, &cross, &hexagon] {
        let mut rng = Rng::new(9);
        let mut state = GameState::new(variant);
        let mut beliefs = Beliefs::new();
        let me = Color::White;
        while state.outcome.is_none() && state.ply < 90 {
            let moves = state.legal_moves(variant);
            let mv = moves[rng.index(moves.len())].clone();
            if state.to_move == me {
                let view = view_for(variant, &state, me);
                beliefs.update(variant, &view);
                let mut sight = state.board.clone();
                for square in state.board.squares() {
                    if view.cells[state.board.index(square)] == ViewCell::Fog {
                        sight.set(square, None);
                    }
                }
                for guess in beliefs.draw(variant, &view, &sight, 6, &mut rng) {
                    for square in guess.squares() {
                        let seen = match &view.cells[guess.index(square)] {
                            ViewCell::Fog => continue,
                            ViewCell::Empty => None,
                            ViewCell::Piece { color, kind, .. } => Some((*color, kind.as_str())),
                        };
                        let guessed = guess
                            .get(square)
                            .map(|piece| (piece.color, variant.kind(piece.kind).id.as_str()));
                        assert_eq!(guessed, seen, "{}, ply {}, {square}", variant.id, state.ply);
                    }
                    if state.ply == 0 {
                        let stands = |square: Square| guess.get(square).map(|piece| (piece.color, piece.kind));
                        for (square, piece) in state.board.pieces() {
                            assert_eq!(
                                stands(square),
                                Some((piece.color, piece.kind)),
                                "{}: {square}",
                                variant.id
                            );
                        }
                    }
                }
                beliefs.chose(variant, &view, &mv);
            }
            state.apply(variant, &mv).unwrap();
        }
    }
}

/// Alone against two `greedy` a third of the points is an even share; the measured share is above
/// half (docs/rules/bots.md).
#[test]
fn among_three_in_the_fog_alphabeta_beats_two_greedy_players() {
    let catalog = catalog();
    let variant = catalog.variant("three-kingdoms-fog").unwrap();
    let search = |seed: u64| -> Box<dyn Brain> { Box::new(AlphaBetaBrain::with_limits(seed, Limits::nodes(2_000))) };
    let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
    let result = play_match_from(variant, 12, 1, 6, &search, &greedy, &mut |_| {});
    assert!(result.wins >= 5, "alphabeta won only {result:?}");
}
