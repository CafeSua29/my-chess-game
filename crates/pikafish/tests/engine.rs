//! Pikafish against the core: the same legal moves in random positions, and whole games.
//!
//! These tests need the engine (`npm run setup:pikafish` downloads it to `engines/pikafish/`).
//! Without it they pass with a message, unless `FOG_CHESS_PIKAFISH_REQUIRED` is set.

use std::collections::BTreeSet;
use std::env;

use chess_brain::arena::play_game;
use chess_brain::{Brain, RandomBrain};
use chess_core::{Choices, Color, GameState, Move, Outcome, PlacedPiece, PositionDef, Rng, Variant, view_for};
use chess_data::Catalog;
use chess_fsf::{Budget, Score};
use chess_pikafish::{PikafishBrain, PikafishSetup, Session, Strength, plays, uci_move, view_fen};

const POSITIONS: usize = 600;

fn catalog() -> Catalog {
    Catalog::load_default(None).expect("the data loads")
}

fn setup() -> Option<PikafishSetup> {
    match chess_pikafish::find_binary() {
        Some(binary) => Some(PikafishSetup { binary }),
        None if env::var_os("FOG_CHESS_PIKAFISH_REQUIRED").is_some() => {
            panic!("FOG_CHESS_PIKAFISH_REQUIRED is set but Pikafish was not found in engines/pikafish/")
        }
        None => {
            eprintln!("skipped: Pikafish not found (npm run setup:pikafish downloads it to engines/pikafish/)");
            None
        }
    }
}

fn mv(text: &str) -> Move {
    text.parse().expect("a move")
}

/// The game of the menu that starts from a position with these pieces, as `color piece square`.
fn from_position(catalog: &Catalog, mode: &str, pieces: &str) -> Result<Variant, String> {
    let words: Vec<&str> = pieces.split_whitespace().collect();
    let pieces = words
        .chunks(3)
        .map(|word| PlacedPiece {
            color: if word[0] == "w" { Color::White } else { Color::Black },
            piece: word[1].to_string(),
            square: word[2].parse().expect("a square"),
        })
        .collect();
    let position = PositionDef {
        pieces,
        to_move: Color::White,
        tiles: Vec::new(),
    };
    let choices = Choices {
        position: Some(position),
        ..Choices::default()
    };
    catalog.compose_with(mode, "xiangqi", 5, &choices)
}

/// An ending has only some of the seven pieces: it is xiangqi all the same.
#[test]
fn a_position_with_few_pieces_is_xiangqi() {
    let catalog = catalog();
    for pieces in [
        "w general e1 b general e10 w chariot a1",
        "w general d1 b general f10 w soldier e6 b advisor e9 b elephant e8",
        "w general e1 b general d10 w cannon a1 w horse b3 b advisor e9 b chariot i5",
    ] {
        let variant = from_position(&catalog, "classic", pieces).expect("the position composes");
        assert_eq!(plays(&variant), Ok(()), "{pieces}");
    }
    let guest = from_position(&catalog, "classic", "w general e1 b general e10 w queen a1");
    assert!(
        guest.is_err() || plays(&guest.unwrap()).is_err(),
        "a queen is no piece of xiangqi"
    );
    let fog = from_position(&catalog, "fog", "w general e1 b general e10 w chariot a1");
    assert!(fog.is_err() || plays(&fog.unwrap()).is_err(), "fog");
}

/// Every way of playing xiangqi on a full board is recognised, and nothing else is.
#[test]
fn only_xiangqi_is_accepted() {
    let catalog = catalog();
    let accepted: Vec<&str> = catalog
        .variants()
        .iter()
        .filter(|variant| plays(variant).is_ok())
        .map(|variant| variant.id.as_str())
        .collect();
    assert_eq!(accepted, ["xiangqi"]);
    let classic = catalog.compose("classic", "xiangqi", 5).expect("the board composes");
    assert_eq!(plays(&classic), Ok(()), "the xiangqi of the menu");
    for (mode, board) in [
        ("fog", "xiangqi"),
        ("atomic", "xiangqi"),
        ("classic", "janggi"),
        ("classic", "square-8"),
    ] {
        if let Ok(variant) = catalog.compose(mode, board, 5) {
            assert!(plays(&variant).is_err(), "{mode} on {board}");
        }
    }
}

/// Plays random games and compares the legal moves at every position.
#[test]
fn the_engine_and_the_core_agree_on_legal_moves() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").expect("xiangqi");
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let mut rng = Rng::new(0x9A17);
    let (mut compared, mut checks) = (0, 0);
    while compared < POSITIONS {
        let mut state = GameState::new(variant);
        while state.outcome.is_none() && compared < POSITIONS {
            let view = view_for(variant, &state, state.to_move);
            let fen = view_fen(&view).expect("fen");
            let ours: BTreeSet<String> = view.legal_moves.iter().map(|mv| uci_move(mv).expect("uci")).collect();
            let theirs: BTreeSet<String> = session.engine().legal_moves(&fen).expect("perft").into_iter().collect();
            assert_eq!(ours, theirs, "{fen}");
            compared += 1;
            checks += usize::from(view.in_check);
            let mv = view.legal_moves[rng.index(view.legal_moves.len())].clone();
            state.apply(variant, &mv).expect("a legal move applies");
        }
    }
    assert!(checks > 10, "only {checks} of the positions are checks");
}

#[test]
fn every_level_plays_whole_games() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let xiangqi = catalog.variant("xiangqi").expect("xiangqi");
    let play = |variant: &Variant, mut brain: PikafishBrain, seed: u64| {
        brain.prepare(variant).expect("the engine starts");
        let state = play_game(variant, &mut brain, &mut RandomBrain::new(seed));
        assert_eq!(brain.id(), "pikafish");
        assert!(!brain.fell_back(), "the engine played every move");
        state.outcome.expect("the game ended")
    };
    // The top levels think by the clock: a few nodes stand in for them.
    for level in 1..=3 {
        let outcome = play(xiangqi, PikafishBrain::with_level(setup.clone(), 7, level), 2);
        if level > 1 {
            assert!(
                matches!(
                    outcome,
                    Outcome::Win {
                        winner: Color::White,
                        ..
                    }
                ),
                "level {level}: {outcome:?}"
            );
        }
    }
    let full = || PikafishBrain::new(setup.clone(), 1, Strength::full(Budget::Nodes(2_000)));
    let horses = ["b1", "h1"].map(|square| square.parse().expect("a square"));
    let handicap = xiangqi.clone().with_handicap(&horses).expect("two horses are given");
    let classic = catalog.compose("classic", "xiangqi", 5).expect("the board composes");
    for variant in [&handicap, &classic] {
        let outcome = play(variant, full(), 3);
        assert!(
            matches!(
                outcome,
                Outcome::Win {
                    winner: Color::White,
                    ..
                }
            ),
            "{outcome:?}"
        );
    }
}

/// The engine is told the whole game, so it knows what has been repeated.
#[test]
fn the_game_is_followed_move_by_move() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").expect("xiangqi");
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let mut rng = Rng::new(3);
    let strength = Strength::full(Budget::Nodes(500));
    let mut state = GameState::new(variant);
    let mut played = Vec::new();
    for reply in ["h10g8", "b10c8", "i10h10"] {
        let view = view_for(variant, &state, state.to_move);
        let chosen = session.choose(&view, strength, &mut rng).unwrap().expect("a move");
        state.apply(variant, &chosen).expect("legal");
        played.push(uci_move(&chosen).unwrap());
        // Asking again in the same position changes nothing: the game goes on from there.
        state.apply(variant, &mv(reply)).expect("legal");
        played.push(uci_move(&mv(reply)).unwrap());
    }
    let view = view_for(variant, &state, state.to_move);
    session.choose(&view, strength, &mut rng).unwrap().expect("a move");
    let (root, moves) = session.game();
    assert!(root.starts_with("rnbakabnr/9/1c5c1/"), "{root}");
    assert_eq!(moves[..played.len()], played[..]);
    assert_eq!(moves.len(), played.len() + 1);

    // A position that does not follow (a move taken back) starts a game of its own.
    let elsewhere = GameState::from_fen(variant, "4g4/9/9/9/9/9/9/9/R8/3G5 w - - 0 1").expect("valid");
    let view = view_for(variant, &elsewhere, elsewhere.to_move);
    session.choose(&view, strength, &mut rng).unwrap().expect("a move");
    let (root, moves) = session.game();
    assert!(root.starts_with("4k4/9/"), "{root}");
    assert_eq!(moves.len(), 1);
}

#[test]
fn a_position_is_always_judged_the_same() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").expect("xiangqi");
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
        judge(Some(
            "rheagaehr/9/1c5c1/s1s1s1s1s/9/9/S1S1S1S1S/1C5C1/9/RHEAGAEHR b - - 0 1"
        ))
    );

    // A mate in one is seen as such.
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let state = GameState::from_fen(variant, "3g5/R8/9/9/9/9/9/9/8R/4G4 w - - 0 1").expect("valid");
    let lines = session
        .judge(&view_for(variant, &state, state.to_move), 5_000, 1)
        .expect("judged");
    assert_eq!(lines[0].score, Score::Mate(1));
}

#[test]
fn a_broken_engine_leaves_the_game_to_alphabeta() {
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").expect("xiangqi");
    let missing = PikafishSetup {
        binary: "no/such/folder/pikafish".into(),
    };
    let mut brain = PikafishBrain::with_level(missing, 1, 1);
    assert!(brain.prepare(variant).is_err());
    let state = GameState::new(variant);
    let view = view_for(variant, &state, state.to_move);
    assert!(brain.choose_move(variant, &view).is_some());
    assert!(brain.fell_back());
}

/// The editor of positions can set up what no game leads to; the engine would stop running there.
#[test]
fn a_position_no_game_leads_to_is_refused_and_the_engine_goes_on() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").expect("xiangqi");
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let mut judge = |fen: &str| {
        let state = GameState::from_fen(variant, fen).expect("valid");
        session.judge(&view_for(variant, &state, state.to_move), 2_000, 1)
    };
    for fen in [
        "3g5/9/9/9/9/9/9/8R/8a/4G4 w - - 0 1",
        "3g5/9/9/9/9/9/9/RRR6/9/4G4 w - - 0 1",
        "3g5/9/9/9/9/9/S8/9/S8/4G4 w - - 0 1",
        "3g5/9/9/1e7/9/9/9/9/9/4G4 w - - 0 1",
    ] {
        judge(fen).expect_err(fen);
    }
    judge("3g5/9/9/9/9/9/S8/9/9/4G4 w - - 0 1").expect("a position of a game");
}

/// An advisor outside its palace: the engine stops when it reads this.
const STOPS: &str = "3k5/9/9/9/9/9/9/8R/8a/4K4 w - - 0 1";

/// An engine that stops in the middle of a game is started again, and the game goes on.
#[test]
fn an_engine_that_stopped_is_started_again() {
    let Some(setup) = setup() else { return };
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").expect("xiangqi");
    let mut session = Session::start(&setup, variant).expect("the engine starts");
    let state = GameState::new(variant);
    let view = view_for(variant, &state, state.to_move);
    session.engine().legal_moves(STOPS).expect_err("it stops");
    assert_eq!(session.judge(&view, 2_000, 2).expect("judged").len(), 2);
    session.engine().legal_moves(STOPS).expect_err("it stops");
    let strength = Strength::full(chess_fsf::Budget::Nodes(500));
    let mut rng = chess_core::Rng::new(1);
    session.choose(&view, strength, &mut rng).unwrap().expect("a move");
}
