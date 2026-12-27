use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use chess_brain::arena::{play_game, play_game_many, play_match, play_match_from};
use chess_brain::search::Limits;
use chess_brain::{AVAILABLE, AlphaBetaBrain, Brain, GreedyBrain, RandomBrain, create};
use chess_core::{AmbushRules, Color, GameState, Move, Variant, VariantDef, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// The pieces of the test positions: chess plus the three original pieces. Not the whole
/// catalog, whose letters clash.
const TEST_PIECES: [&str; 9] = [
    "pawn", "knight", "bishop", "rook", "queen", "king", "dragon", "mage", "scout",
];

/// An 8x8 position with the chess pieces and the three original ones.
fn position(catalog: &Catalog, fog: bool, setup: &[&str]) -> Variant {
    let def = VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        width: 8,
        height: 8,
        pieces: TEST_PIECES.iter().map(|id| id.to_string()).collect(),
        fog,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: setup.iter().map(|row| row.to_string()).collect(),
        ambush: None,
        ..VariantDef::default()
    };
    Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("test setup is valid")
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

#[test]
fn every_listed_brain_can_be_created() {
    for (id, description) in AVAILABLE {
        let brain = create(id, 1).unwrap_or_else(|| panic!("brain '{id}' is listed but cannot be created"));
        assert_eq!(brain.id(), *id);
        assert!(!description.is_empty());
    }
    assert!(create("stockfish", 1).is_none());
}

#[test]
fn random_brain_plays_legal_moves_and_is_deterministic() {
    let catalog = catalog();
    let variant = catalog.variant("fantasy-fog").unwrap();
    let state = GameState::new(variant);
    let view = view_for(variant, &state, Color::White);

    let picks = |seed: u64| -> Vec<Move> {
        let mut brain = RandomBrain::new(seed);
        (0..10).map(|_| brain.choose_move(variant, &view).unwrap()).collect()
    };
    let first = picks(5);
    assert!(first.iter().all(|mv| view.legal_moves.contains(mv)));
    assert_eq!(first, picks(5));
    assert_ne!(first, picks(6));
}

#[test]
fn brains_return_nothing_without_legal_moves() {
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let state = GameState::new(variant);
    // It is White's turn, so Black's view has no legal moves.
    let view = view_for(variant, &state, Color::Black);
    assert!(RandomBrain::new(1).choose_move(variant, &view).is_none());
    assert!(GreedyBrain::new(1).choose_move(variant, &view).is_none());
}

#[test]
fn greedy_takes_the_king_over_the_queen() {
    let catalog = catalog();
    // The rook on e1 can take the queen on a1 or the king on e8.
    let variant = position(&catalog, false, &["4k3", "8", "8", "8", "8", "8", "8", "q3R2K"]);
    let state = GameState::new(&variant);
    let view = view_for(&variant, &state, Color::White);
    for seed in 0..20 {
        assert_eq!(GreedyBrain::new(seed).choose_move(&variant, &view), Some(mv("e1e8")));
    }
}

#[test]
fn greedy_takes_the_most_valuable_piece() {
    let catalog = catalog();
    // The rook on e4 can take a pawn (e6), a knight (a4) or a dragon (h4).
    let variant = position(&catalog, false, &["k7", "8", "4p3", "8", "n3R2d", "8", "8", "4K3"]);
    let state = GameState::new(&variant);
    let view = view_for(&variant, &state, Color::White);
    for seed in 0..20 {
        assert_eq!(GreedyBrain::new(seed).choose_move(&variant, &view), Some(mv("e4h4")));
    }
}

#[test]
fn greedy_prefers_the_best_promotion() {
    let catalog = catalog();
    let variant = position(&catalog, false, &["k7", "4P3", "8", "8", "8", "8", "8", "7K"]);
    let state = GameState::new(&variant);
    let view = view_for(&variant, &state, Color::White);
    for seed in 0..20 {
        assert_eq!(
            GreedyBrain::new(seed).choose_move(&variant, &view),
            Some(mv("e7e8=queen"))
        );
    }
}

#[test]
fn greedy_cannot_use_what_the_fog_hides() {
    let catalog = catalog();
    // The black queen on a8 is hidden behind the black pawn on a7; White's rook only sees up to a7.
    let variant = position(&catalog, true, &["q6k", "p7", "8", "8", "8", "8", "8", "R6K"]);
    let state = GameState::new(&variant);
    let view = view_for(&variant, &state, Color::White);
    for seed in 0..20 {
        assert_eq!(GreedyBrain::new(seed).choose_move(&variant, &view), Some(mv("a1a7")));
    }
}

#[test]
fn brains_cannot_tell_where_a_hidden_piece_stands() {
    let catalog = catalog();
    let def = VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        width: 8,
        height: 8,
        pieces: TEST_PIECES.iter().map(|id| id.to_string()).collect(),
        fog: false,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: ["r3k3", "8", "8", "8", "8", "8", "8", "R3K3"]
            .iter()
            .map(|row| row.to_string())
            .collect(),
        ambush: Some(AmbushRules { max_hidden: 1 }),
        ..VariantDef::default()
    };
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("test setup is valid");
    // White hides the rook, then moves it somewhere Black cannot see.
    let black_view_after = |rook_move: &str| {
        let mut state = GameState::new(&variant);
        for text in ["a1a1*ambush", "e8e7", rook_move] {
            state.apply(&variant, &mv(text)).unwrap();
        }
        view_for(&variant, &state, Color::Black)
    };
    let views = ["a1a4", "a1a3", "a1c1"].map(black_view_after);
    for seed in 0..20 {
        let greedy = views
            .each_ref()
            .map(|view| GreedyBrain::new(seed).choose_move(&variant, view));
        assert!(greedy[0].is_some());
        assert!(greedy.iter().all(|pick| pick == &greedy[0]), "greedy, seed {seed}");
        let random = views
            .each_ref()
            .map(|view| RandomBrain::new(seed).choose_move(&variant, view));
        assert!(random.iter().all(|pick| pick == &random[0]), "random, seed {seed}");
    }
    for seed in 0..4 {
        let alphabeta = views
            .each_ref()
            .map(|view| AlphaBetaBrain::with_limits(seed, Limits::nodes(3_000)).choose_move(&variant, view));
        assert!(alphabeta[0].is_some());
        assert!(
            alphabeta.iter().all(|pick| pick == &alphabeta[0]),
            "alphabeta, seed {seed}"
        );
    }
}

#[test]
fn greedy_breaks_ties_at_random_but_reproducibly() {
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let state = GameState::new(variant);
    let view = view_for(variant, &state, Color::White);
    let pick = |seed: u64| GreedyBrain::new(seed).choose_move(variant, &view).unwrap();
    assert_eq!(pick(11), pick(11));
    let distinct: std::collections::HashSet<Move> = (0..40).map(pick).collect();
    assert!(
        distinct.len() > 5,
        "20 equal opening moves should not collapse to {}",
        distinct.len()
    );
}

#[test]
fn arena_games_finish_and_are_reproducible() {
    let catalog = catalog();
    let variant = catalog.variant("fantasy-fog").unwrap();
    let game = |seed: u64| {
        let mut white = GreedyBrain::new(seed);
        let mut black = RandomBrain::new(seed + 1);
        play_game(variant, &mut white, &mut black)
    };
    let first = game(3);
    assert!(first.outcome.is_some());
    assert_eq!(first, game(3));
}

#[test]
fn greedy_beats_random_on_fog() {
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
    let random = |seed: u64| -> Box<dyn Brain> { Box::new(RandomBrain::new(seed)) };
    let result = play_match(variant, 200, 1, &greedy, &random, &mut |_| {});
    assert_eq!(result.games(), 200);
    assert!(
        result.score_rate() >= 0.95,
        "greedy scored only {:.3}: {result:?}",
        result.score_rate()
    );
}

/// With three players A takes each seat in turn and B the other two: greedy wins far more than
/// its share of a third against random.
#[test]
fn a_match_of_three_puts_a_in_every_seat() {
    let catalog = catalog();
    let variant = catalog.variant("three-kingdoms-fog").unwrap();
    let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
    let random = |seed: u64| -> Box<dyn Brain> { Box::new(RandomBrain::new(seed)) };
    let mut seats = Vec::new();
    let result = play_match(variant, 12, 1, &greedy, &random, &mut |record| {
        seats.push(record.a_color)
    });
    assert_eq!(result.games(), 12);
    assert_eq!(&seats[..3], variant.players());
    assert_eq!(seats[..3], seats[3..6]);
    assert!(result.wins >= 8, "greedy won only {result:?}");
}

/// Roadmap 32: the first moves of a match can be drawn at random. The same seed gives the same
/// games, and without an opening the games are those of `play_match`.
#[test]
fn a_match_can_start_from_random_openings() {
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
    let games = |opening: u32| {
        let mut records = Vec::new();
        play_match_from(variant, 6, 9, opening, &greedy, &greedy, &mut |record| {
            records.push(record.clone())
        });
        records
    };
    assert_eq!(games(6), games(6));
    assert_ne!(games(6), games(0));
    let mut plain = Vec::new();
    play_match(variant, 6, 9, &greedy, &greedy, &mut |record| {
        plain.push(record.clone())
    });
    assert_eq!(games(0), plain);
}

#[test]
fn greedy_captures_through_a_portal() {
    let catalog = catalog();
    // The rook on a1 can take a pawn on h1, or go through the portal on a6 and take the queen
    // that stands on its other end, h3.
    let mut def = VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        width: 8,
        height: 8,
        pieces: TEST_PIECES.iter().map(|id| id.to_string()).collect(),
        fog: true,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: ["4k3", "8", "8", "8", "8", "7q", "4K3", "R6p"]
            .map(String::from)
            .to_vec(),
        ..VariantDef::default()
    };
    def.portals = vec![["a6".to_string(), "h3".to_string()]];
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).unwrap();
    let state = GameState::new(&variant);
    let view = view_for(&variant, &state, Color::White);
    for seed in 0..20 {
        assert_eq!(GreedyBrain::new(seed).choose_move(&variant, &view), Some(mv("a1a6")));
    }
    // A portal plugged by a pawn is an ordinary capture of that pawn: the knight on h1 is worth
    // more, and the queen behind the portal is out of reach.
    def.setup = ["4k3", "8", "p7", "8", "8", "7q", "4K3", "R6n"]
        .map(String::from)
        .to_vec();
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).unwrap();
    let view = view_for(&variant, &GameState::new(&variant), Color::White);
    for seed in 0..20 {
        assert_eq!(GreedyBrain::new(seed).choose_move(&variant, &view), Some(mv("a1h1")));
    }
}

/// Roadmap 21: the checks given so far come with the view, and the last one wins over a queen.
#[test]
fn alphabeta_gives_the_winning_check_over_a_capture() {
    let catalog = catalog();
    let def = VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        width: 8,
        height: 8,
        pieces: TEST_PIECES.iter().map(|id| id.to_string()).collect(),
        fog: false,
        win: "checkmate".to_string(),
        max_plies: 0,
        setup: ["4k3", "8", "8", "8", "8", "8", "1q6", "Q3K3"]
            .map(String::from)
            .to_vec(),
        checks_to_win: 3,
        ..VariantDef::default()
    };
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).unwrap();
    let mut state = GameState::new(&variant);
    state.checks = [2, 0];
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(view.checks, [2, 0]);
    for seed in 0..4 {
        let choice = AlphaBetaBrain::with_limits(seed, Limits::nodes(2_000))
            .choose_move(&variant, &view)
            .expect("a move");
        let mut after = state.clone();
        after.apply(&variant, &choice).unwrap();
        assert_eq!(
            after.outcome,
            Some(chess_core::Outcome::Win {
                winner: Color::White,
                reason: chess_core::WinReason::Checks
            }),
            "seed {seed}: {choice}"
        );
    }
}

/// Every shipped variant is played to the end, several at the same time: one after the other took
/// minutes.
#[test]
fn bots_finish_a_game_on_every_shipped_variant() {
    let catalog = catalog();
    assert_eq!(catalog.variants().len(), 89);
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get().min(8));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(variant) = catalog.variants().get(next.fetch_add(1, Ordering::Relaxed)) {
                    bots_finish_a_game_of(variant);
                }
            });
        }
    });
}

fn bots_finish_a_game_of(variant: &Variant) {
    // One bot a player: the first one greedy, the others random (Cờ Tam Quốc has three).
    let game = |first: &mut dyn Brain, seed: u64| {
        let mut others: Vec<RandomBrain> = (1..variant.players().len() as u64)
            .map(|index| RandomBrain::new(seed + index))
            .collect();
        let mut brains: Vec<&mut dyn Brain> = vec![first];
        brains.extend(others.iter_mut().map(|brain| brain as &mut dyn Brain));
        play_game_many(variant, &mut brains)
    };
    let record = game(&mut GreedyBrain::new(7), 7);
    assert!(record.outcome.is_some(), "{}: the game did not end", variant.id);
    assert_eq!(record, game(&mut GreedyBrain::new(7), 7), "{}", variant.id);
    let mut white = RandomBrain::new(9);
    let mut black = AlphaBetaBrain::with_limits(10, Limits::nodes(1_000));
    let mut others: Vec<RandomBrain> = (2..variant.players().len() as u64).map(RandomBrain::new).collect();
    let mut brains: Vec<&mut dyn Brain> = vec![&mut white, &mut black];
    brains.extend(others.iter_mut().map(|brain| brain as &mut dyn Brain));
    let record = play_game_many(variant, &mut brains);
    assert!(record.outcome.is_some(), "{}: the game did not end", variant.id);
    assert!(
        !matches!(
            record.outcome,
            Some(chess_core::Outcome::Win {
                reason: chess_core::WinReason::Resignation,
                ..
            })
        ),
        "{}: a bot played an illegal move",
        variant.id
    );
}
