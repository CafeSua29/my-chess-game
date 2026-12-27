//! Difficulty levels (roadmap 06) and rebuilding a bot's memory from a saved game.

use std::path::Path;

use chess_brain::arena::{play_game, play_match};
use chess_brain::search::Limits;
use chess_brain::{
    AlphaBetaBrain, Brain, DEFAULT_LEVEL, GreedyBrain, LEVELS, alphabeta_level, create_level, has_levels,
};
use chess_core::{Color, GameState, Outcome, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

#[test]
fn levels_get_weaker_downwards() {
    assert_eq!((LEVELS, DEFAULT_LEVEL), (5, 4));
    let blunders: Vec<u32> = (1..=LEVELS).map(|level| alphabeta_level(level).1).collect();
    assert_eq!(blunders, [400, 200, 50, 0, 0]);
    // Level 4 is the bot of the earlier versions; out-of-range levels are clamped.
    assert_eq!(alphabeta_level(4).0, Limits::time(chess_brain::PLAYER_TIME));
    assert_eq!(alphabeta_level(0), alphabeta_level(1));
    assert_eq!(alphabeta_level(9), alphabeta_level(5));
    assert!(has_levels("alphabeta") && !has_levels("greedy") && !has_levels("random"));
    assert_eq!(create_level("greedy", 1, 1).unwrap().id(), "greedy");
    assert!(create_level("deep-blue", 1, 1).is_none());
}

#[test]
fn the_two_lowest_levels_play_legal_games_the_same_way_each_time() {
    let catalog = catalog();
    for id in ["open", "fog", "chaos-10"] {
        let variant = catalog.variant(id).unwrap();
        let game = |seed: u64| {
            let mut white = AlphaBetaBrain::with_level(seed, 1);
            let mut black = AlphaBetaBrain::with_level(seed + 1, 2);
            play_game(variant, &mut white, &mut black)
        };
        let first = game(5);
        assert!(first.outcome.is_some(), "{id}: the game should end");
        assert_eq!(first, game(5), "{id}: node limits make the levels deterministic");
    }
}

#[test]
fn level_two_beats_level_one() {
    let catalog = catalog();
    let variant = catalog.variant("open").unwrap();
    let mut points = 0.0;
    let games = 12;
    play_match(
        variant,
        games,
        3,
        &|seed| Box::new(AlphaBetaBrain::with_level(seed, 2)),
        &|seed| Box::new(AlphaBetaBrain::with_level(seed, 1)),
        &mut |record| {
            points += match record.outcome {
                Some(Outcome::Win { winner, .. }) if winner == record.a_color => 1.0,
                Some(Outcome::Draw { .. }) => 0.5,
                _ => 0.0,
            };
        },
    );
    let score = points / f64::from(games);
    assert!(score >= 0.75, "level 2 scored {score:.2} against level 1");
}

#[test]
fn observing_its_own_moves_rebuilds_what_the_bot_remembers() {
    // A bot plays Black in the fog; a second bot is only told the views and the moves played. Their
    // beliefs about the enemy pieces end up the same.
    let catalog = catalog();
    let variant = catalog.variant("fantasy-fog").unwrap();
    let mut player = AlphaBetaBrain::with_limits(11, Limits::nodes(3_000));
    let mut rebuilt = AlphaBetaBrain::with_limits(99, Limits::nodes(3_000));
    let mut greedy = GreedyBrain::new(4);
    let mut state = GameState::new(variant);
    let mut turns = 0;
    while state.outcome.is_none() && turns < 40 {
        let mover = state.to_move;
        let view = view_for(variant, &state, mover);
        let choice = if mover == Color::Black {
            let choice = player.choose_move(variant, &view).expect("a move");
            rebuilt.observe(variant, &view, &choice);
            choice
        } else {
            greedy.choose_move(variant, &view).expect("a move")
        };
        state.apply(variant, &choice).expect("bots play legal moves");
        turns += 1;
    }
    assert!(turns > 10);
    assert!(!player.belief().ghosts().is_empty());
    assert_eq!(player.belief().ghosts(), rebuilt.belief().ghosts());
}
