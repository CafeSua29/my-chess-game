//! Stockfish against the core: the same legal moves in random positions, and whole games.
//!
//! The tests that run the engine need it (`npm run setup:stockfish` downloads it to
//! `engines/stockfish/`). Without it they pass with a message, unless `FOG_CHESS_STOCKFISH_REQUIRED`
//! is set.

use std::collections::BTreeSet;
use std::env;

use chess_brain::arena::play_game;
use chess_brain::{Brain, RandomBrain};
use chess_core::{Choices, Color, GameState, Outcome, PlacedPiece, PositionDef, Rng, Variant, view_for};
use chess_data::Catalog;
use chess_fsf::{Budget, Score};
use chess_stockfish::{Session, StockfishBrain, StockfishSetup, Strength, find_move, plays, uci_move, view_fen};

const POSITIONS: usize = 600;

fn catalog() -> Catalog {
    Catalog::load_default(None).expect("the data loads")
}

fn setup() -> Option<StockfishSetup> {
    match chess_stockfish::find_binary() {
        Some(binary) => Some(StockfishSetup { binary }),
        None if env::var_os("FOG_CHESS_STOCKFISH_REQUIRED").is_some() => {
            panic!("FOG_CHESS_STOCKFISH_REQUIRED is set but Stockfish was not found in engines/stockfish/")
        }
        None => {
            eprintln!("skipped: Stockfish not found (npm run setup:stockfish downloads it to engines/stockfish/)");
            None
        }
    }
}

/// The choices of a game that starts from a position with these pieces, as `color piece square`.
fn position(pieces: &str) -> Choices {
    let words: Vec<&str> = pieces.split_whitespace().collect();
    let pieces = words
        .chunks(3)
        .map(|word| PlacedPiece {
            color: if word[0] == "w" { Color::White } else { Color::Black },
            piece: word[1].to_string(),
            square: word[2].parse().expect("a square"),
        })
        .collect();
    Choices {
        position: Some(PositionDef {
            pieces,
            to_move: Color::White,
            tiles: Vec::new(),
        }),
        ..Choices::default()
    }
}

/// Every way of playing chess on its board is recognised, and nothing else is.
#[test]
fn only_chess_is_accepted() {
    let catalog = catalog();
    let accepted: Vec<&str> = catalog
        .variants()
        .iter()
        .filter(|variant| plays(variant).is_ok())
        .map(|variant| variant.id.as_str())
        .collect();
    assert_eq!(accepted, ["standard"]);
    let classic = catalog.compose("classic", "square-8", 5).expect("the board composes");
    assert_eq!(plays(&classic), Ok(()), "the chess of the menu");
    let shuffled = catalog.compose("classic+shuffle", "square-8", 5).expect("it composes");
    assert_eq!(plays(&shuffled), Ok(()), "Chess960");
    for (mode, board) in [
        ("fog", "square-8"),
        ("classic+atomic", "square-8"),
        ("classic+checks", "square-8"),
        ("custom", "square-8"),
        ("classic", "square-10"),
        ("classic", "xiangqi"),
        ("classic", "capablanca"),
    ] {
        if let Ok(variant) = catalog.compose(mode, board, 5) {
            assert!(plays(&variant).is_err(), "{mode} on {board}");
        }
    }
    // An ending has only some of the six pieces, anywhere on the board: it is chess all the same.
    for pieces in [
        "w king g1 b king c8 w rook a1 b rook h8",
        "w king e4 b king e6 w pawn e2",
        "w king a1 b king h8 w queen d4 b knight f6 b bishop c8",
    ] {
        let variant = catalog
            .compose_with("classic", "square-8", 5, &position(pieces))
            .expect("the position composes");
        assert_eq!(plays(&variant), Ok(()), "{pieces}");
    }
}

/// What a view says of castling and of the pawns is what the engine reads.
#[test]
fn the_view_becomes_a_fen_of_chess() {
    let catalog = catalog();
    let standard = catalog.variant("standard").expect("standard");
    let fen_of = |variant: &Variant, state: &GameState| view_fen(variant, &view_for(variant, state, state.to_move));
    let start = GameState::new(standard);
    assert_eq!(
        fen_of(standard, &start).as_deref(),
        Ok("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
    );
    let mut state = start;
    for mv in ["e2e4", "a7a6", "e4e5", "d7d5"] {
        state.apply(standard, &mv.parse().expect("a move")).expect("legal");
    }
    assert_eq!(
        fen_of(standard, &state).as_deref(),
        Ok("rnbqkbnr/1pp1pppp/p7/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3")
    );
    for mv in ["e1e2", "e8d7"] {
        state.apply(standard, &mv.parse().expect("a move")).expect("legal");
    }
    let fen = fen_of(standard, &state).expect("a position of chess");
    assert!(fen.ends_with(" w - - 2 4"), "{fen}");

    // Chess960 names the rooks by their files.
    let shuffled = catalog.compose("classic+shuffle", "square-8", 5).expect("it composes");
    let fen = fen_of(&shuffled, &GameState::new(&shuffled)).expect("a position of Chess960");
    let castling = fen.split(' ').nth(2).expect("the castling field");
    assert_eq!(castling.len(), 4, "{fen}");
    assert!(
        castling
            .chars()
            .all(|file| file.is_ascii_alphabetic() && !"KQkq".contains(file)),
        "{fen}"
    );

    // A game from a position: only pieces on the squares chess starts them on have not moved.
    let choices = position("w king g1 b king c8 w rook a1 b rook h8 w pawn e2 b pawn e4");
    let ending = catalog
        .compose_with("classic", "square-8", 5, &choices)
        .expect("the position composes");
    let home = catalog.compose("classic", "square-8", 5).expect("the board composes");
    let placed = choices.position.as_ref().expect("a position");
    let start = chess_core::position_start(&ending, placed, &home).expect("the position starts");
    assert_eq!(
        fen_of(&ending, &start).as_deref(),
        Ok("2k4r/8/8/8/4p3/8/4P3/R5K1 w - - 0 1")
    );
}

/// Plays random games and compares the legal moves at every position.
#[test]
fn the_engine_and_the_core_agree_on_legal_moves() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let standard = catalog.variant("standard").expect("standard").clone();
    let shuffled: Vec<Variant> = (1..=4)
        .map(|seed| {
            catalog
                .compose("classic+shuffle", "square-8", seed)
                .expect("it composes")
        })
        .collect();
    let mut rng = Rng::new(0x5F19);
    let (mut checks, mut castled) = (0, 0);
    for (variant, positions) in
        std::iter::once((&standard, POSITIONS)).chain(shuffled.iter().map(|variant| (variant, 150)))
    {
        let mut session = Session::start(&setup, variant).expect("the engine starts");
        let mut compared = 0;
        while compared < positions {
            let mut state = GameState::new(variant);
            while state.outcome.is_none() && compared < positions {
                let view = view_for(variant, &state, state.to_move);
                let fen = view_fen(variant, &view).expect("fen");
                let ours: BTreeSet<String> = view.legal_moves.iter().map(|mv| uci_move(mv).expect("uci")).collect();
                let theirs: BTreeSet<String> = session.engine().legal_moves(&fen).expect("perft").into_iter().collect();
                assert_eq!(ours, theirs, "{} at {fen}", variant.id);
                assert_eq!(
                    ours.len(),
                    view.legal_moves.len(),
                    "two moves are written alike at {fen}"
                );
                compared += 1;
                checks += usize::from(view.in_check);
                castled += usize::from(fen.split(' ').nth(2) == Some("-"));
                let mv = view.legal_moves[rng.index(view.legal_moves.len())].clone();
                state.apply(variant, &mv).expect("a legal move applies");
            }
        }
    }
    assert!(checks > 10, "only {checks} of the positions are checks");
    assert!(castled > 10, "the castling rights were hardly ever gone: {castled}");
}

#[test]
fn every_level_plays_whole_games() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let standard = catalog.variant("standard").expect("standard");
    let play = |variant: &Variant, mut brain: StockfishBrain, seed: u64| {
        brain.prepare(variant).expect("the engine starts");
        let state = play_game(variant, &mut brain, &mut RandomBrain::new(seed));
        assert_eq!(brain.id(), "stockfish");
        assert!(!brain.fell_back(), "the engine played every move");
        state.outcome.expect("the game ended")
    };
    let white_won = |outcome: &Outcome| {
        matches!(
            outcome,
            Outcome::Win {
                winner: Color::White,
                ..
            }
        )
    };
    // The top levels think by the clock: a few nodes stand in for them.
    for level in 1..=3 {
        let outcome = play(standard, StockfishBrain::with_level(setup.clone(), 7, level), 2);
        assert!(white_won(&outcome), "level {level}: {outcome:?}");
    }
    let full = || StockfishBrain::new(setup.clone(), 1, Strength::full(Budget::Nodes(2_000)));
    let knights = ["b1", "g1"].map(|square| square.parse().expect("a square"));
    let handicap = standard.clone().with_handicap(&knights).expect("two knights are given");
    let classic = catalog.compose("classic", "square-8", 5).expect("the board composes");
    let shuffled = catalog.compose("classic+shuffle", "square-8", 5).expect("it composes");
    for variant in [&handicap, &classic, &shuffled] {
        let outcome = play(variant, full(), 3);
        assert!(white_won(&outcome), "{}: {outcome:?}", variant.id);
    }
}

/// The engine is told the whole game, so it knows what has been repeated.
#[test]
fn the_game_is_followed_move_by_move() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("standard").expect("standard");
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let budget = Budget::Nodes(500);
    let mut state = GameState::new(variant);
    let mut played = Vec::new();
    for _ in 0..3 {
        let view = view_for(variant, &state, state.to_move);
        let chosen = session.choose(&view, budget).unwrap().expect("a move");
        state.apply(variant, &chosen).expect("legal");
        played.push(uci_move(&chosen).unwrap());
        let reply = state.legal_moves(variant)[0].clone();
        state.apply(variant, &reply).expect("legal");
        played.push(uci_move(&reply).unwrap());
    }
    let view = view_for(variant, &state, state.to_move);
    session.choose(&view, budget).unwrap().expect("a move");
    let (root, moves) = session.game();
    assert_eq!(root, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(moves[..played.len()], played[..]);
    assert_eq!(moves.len(), played.len() + 1);

    // A position that does not follow (a move taken back) starts a game of its own.
    let elsewhere = GameState::from_fen(variant, "4k3/8/8/8/8/8/8/R3K3 w - - 0 1").expect("valid");
    let view = view_for(variant, &elsewhere, elsewhere.to_move);
    session.choose(&view, budget).unwrap().expect("a move");
    let (root, moves) = session.game();
    assert!(root.starts_with("4k3/8/"), "{root}");
    assert_eq!(moves.len(), 1);
}

#[test]
fn a_position_is_always_judged_the_same() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("standard").expect("standard");
    let judge = |before: Option<&str>| {
        let mut session = Session::start(&setup, variant).expect("the engine starts");
        if let Some(fen) = before {
            let state = GameState::from_fen(variant, fen).expect("valid");
            session
                .judge(&view_for(variant, &state, state.to_move), 20_000, 1)
                .expect("judged");
        }
        let state = GameState::new(variant);
        session
            .judge(&view_for(variant, &state, state.to_move), 20_000, 5)
            .expect("judged")
    };
    let first = judge(None);
    assert_eq!(first.len(), 5);
    let mut starts: Vec<&String> = first.iter().map(|line| &line.moves[0]).collect();
    starts.dedup();
    assert_eq!(starts.len(), 5, "five different moves");
    assert_eq!(
        first,
        judge(Some("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"))
    );

    // A mate in one is seen as such, and its move is one of ours.
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let state = GameState::from_fen(variant, "6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1").expect("valid");
    let view = view_for(variant, &state, state.to_move);
    let lines = session.judge(&view, 5_000, 1).expect("judged");
    assert_eq!(lines[0].score, Score::Mate(1));
    assert_eq!(
        find_move(&view, &lines[0].moves[0]).map(|mv| mv.to_string()).as_deref(),
        Some("a1a8")
    );
}

#[test]
fn a_broken_engine_leaves_the_game_to_alphabeta() {
    let catalog = catalog();
    let variant = catalog.variant("standard").expect("standard");
    let missing = StockfishSetup {
        binary: "no/such/folder/stockfish".into(),
    };
    let mut brain = StockfishBrain::with_level(missing, 1, 1);
    assert!(brain.prepare(variant).is_err());
    let state = GameState::new(variant);
    let view = view_for(variant, &state, state.to_move);
    assert!(brain.choose_move(variant, &view).is_some());
    assert!(brain.fell_back());
}

/// The editor of positions can set up what the engine cannot be told; it would stop running there.
#[test]
fn a_position_the_engine_cannot_take_is_refused_and_the_engine_goes_on() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("standard").expect("standard");
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let mut judge = |fen: &str| {
        let state = GameState::from_fen(variant, fen).expect("valid");
        session.judge(&view_for(variant, &state, state.to_move), 2_000, 1)
    };
    // A pawn on the last rank.
    judge("P3k3/8/8/8/8/8/8/4K3 w - - 0 1").expect_err("a pawn on the last rank");
    judge("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").expect("a position of a game");
}

/// No king at all: the engine stops when it reads this.
const STOPS: &str = "8/8/8/8/8/8/8/8 w - - 0 1";

/// An engine that stops in the middle of a game is started again, and the game goes on.
#[test]
fn an_engine_that_stopped_is_started_again() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("standard").expect("standard");
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let state = GameState::new(variant);
    let view = view_for(variant, &state, state.to_move);
    session.engine().legal_moves(STOPS).expect_err("it stops");
    assert_eq!(session.judge(&view, 2_000, 2).expect("judged").len(), 2);
    session.engine().legal_moves(STOPS).expect_err("it stops");
    session.choose(&view, Budget::Nodes(500)).unwrap().expect("a move");
}
