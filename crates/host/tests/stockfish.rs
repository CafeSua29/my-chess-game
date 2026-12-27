//! Stockfish as a bot of its own: offered for chess only, playing it from the list, from the menu,
//! shuffled and at odds, and judging it.

use std::path::Path;

use chess_core::{Color, Move, PlayerView, ViewCell};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Preparation, Request, Response, StudyAt, Verdict};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn host() -> Host {
    Host::new(catalog())
}

/// A host that offers Stockfish, or `None` when it is not installed: it is downloaded only by
/// `npm run setup:stockfish`. With `FOG_CHESS_STOCKFISH_REQUIRED` set a missing binary fails.
fn host_with_stockfish() -> Option<Host> {
    let Some(binary) = chess_stockfish::find_binary() else {
        assert!(
            std::env::var_os("FOG_CHESS_STOCKFISH_REQUIRED").is_none(),
            "FOG_CHESS_STOCKFISH_REQUIRED is set but Stockfish was not found"
        );
        eprintln!("skipped: Stockfish not found");
        return None;
    };
    Some(host().with_stockfish(vec![binary]))
}

fn game(variant: &str, mode: Option<(&str, &str)>, human: Color, level: u32, seed: u32) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: mode.map(|(mode, _)| mode.to_string()),
        board: mode.map(|(_, board)| board.to_string()),
        human,
        bot: "stockfish".to_string(),
        seed,
        level,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn view_of(response: Response) -> PlayerView {
    match response {
        Response::Game { game, .. } | Response::View { game } => game.view,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn brains(host: &mut Host) -> Vec<chess_host::protocol::BrainInfo> {
    match host.handle(Request::ListBrains) {
        Response::Brains { brains } => brains,
        other => panic!("expected the bots, got {other:?}"),
    }
}

/// Plays the first legal move for the human `turns` times; the bot answers each.
fn play_on(host: &mut Host, mut view: PlayerView, turns: usize) -> PlayerView {
    for _ in 0..turns {
        assert!(view.outcome.is_none(), "the game ended early");
        view = view_of(host.handle(Request::MakeMove {
            mv: view.legal_moves[0].clone(),
            hold_bots: false,
        }));
    }
    view
}

#[test]
fn stockfish_is_listed_for_chess_and_nothing_else() {
    let Some(mut host) = host_with_stockfish() else { return };
    let brains = brains(&mut host);
    assert_eq!(brains[0].id, "alphabeta", "the default bot stays first");
    let stockfish = brains.iter().find(|brain| brain.id == "stockfish").expect("listed");
    assert!(stockfish.levels);
    assert!(!stockfish.description.is_empty() && !stockfish.description_en.is_empty());
    // Chess by its own name, and as the menu composes it, with the pieces in place or shuffled.
    assert_eq!(
        stockfish.variants.as_deref().unwrap(),
        ["standard", "classic-square-8", "classic_shuffle-square-8"]
    );
    for variant in ["fog", "open", "xiangqi", "atomic", "capablanca", "crazyhouse", "horde"] {
        let message = error_of(host.handle(game(variant, None, Color::White, 1, 5)));
        assert!(
            message.contains(&format!("stockfish cannot play '{variant}'")),
            "{message}"
        );
    }
    // Neither does it play chess with something added, or on another board.
    for mode in [
        ("classic+fog", "square-8"),
        ("classic", "square-10"),
        ("classic+atomic", "square-8"),
    ] {
        let message = error_of(host.handle(game("", Some(mode), Color::White, 1, 5)));
        assert!(message.contains("stockfish cannot play"), "{mode:?}: {message}");
    }
}

/// Without the engine nothing changes: the bot is not offered, and asking for it is an error.
#[test]
fn a_host_without_stockfish_does_not_offer_it() {
    let nowhere = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-such-stockfish");
    for mut host in [host(), host().with_stockfish(vec![nowhere])] {
        assert!(brains(&mut host).iter().all(|brain| brain.id != "stockfish"));
        error_of(host.handle(game("standard", None, Color::White, 1, 5)));
        // The host goes on as before.
        let mut other = game("standard", None, Color::White, 1, 5);
        if let Request::NewGame { bot, .. } = &mut other {
            *bot = "random".to_string();
        }
        assert_eq!(view_of(host.handle(other)).legal_moves.len(), 20);
    }
}

#[test]
fn stockfish_plays_chess_from_the_list_from_the_menu_and_shuffled() {
    let Some(mut host) = host_with_stockfish() else { return };
    // The bot is White and has moved before the human sees the board.
    let view = view_of(host.handle(game("standard", None, Color::Black, 2, 5)));
    assert_eq!((view.ply, view.to_move), (1, Color::Black));
    let view = play_on(&mut host, view, 3);
    assert_eq!((view.ply, view.to_move), (7, Color::Black));

    let view = view_of(host.handle(game("", Some(("classic", "square-8")), Color::White, 1, 5)));
    assert_eq!(view.variant, "classic-square-8");
    let view = play_on(&mut host, view, 3);
    assert_eq!((view.ply, view.to_move), (6, Color::White));

    // Chess960: several ways the back rank can stand, each played for a while.
    for seed in [1, 2, 3, 4] {
        let view = view_of(host.handle(game("", Some(("classic+shuffle", "square-8")), Color::White, 3, seed)));
        assert_eq!(view.variant, "classic_shuffle-square-8");
        let view = play_on(&mut host, view, 4);
        assert_eq!((view.ply, view.to_move), (8, Color::White), "seed {seed}");
    }
}

/// The bot gives a rook and a knight: the rook's side cannot castle any more, which the engine is told.
#[test]
fn stockfish_plays_at_odds() {
    let Some(mut host) = host_with_stockfish() else { return };
    let mut odds = game("standard", None, Color::White, 3, 5);
    if let Request::NewGame { prepare, .. } = &mut odds {
        *prepare = Some(Preparation {
            handicap: ["a8", "b8"].iter().map(|square| square.parse().unwrap()).collect(),
            ..Preparation::default()
        });
    }
    let view = view_of(host.handle(odds));
    assert_eq!(
        view.cells
            .iter()
            .filter(|cell| matches!(cell, ViewCell::Piece { .. }))
            .count(),
        30
    );
    let view = play_on(&mut host, view, 4);
    assert_eq!((view.ply, view.to_move), (8, Color::White));
}

/// It judges chess, and nothing else.
#[test]
fn stockfish_judges_a_game_of_chess() {
    let Some(mut host) = host_with_stockfish() else { return };
    let mut analysis = |variant: &str, moves: &str| {
        view_of(host.handle(Request::ImportGame {
            text: format!("[VariantId \"{variant}\"]\n\n{moves} *\n"),
            human: None,
            bot: "random".to_string(),
            seed: 1,
            level: 1,
        }));
        match host.handle(Request::AnalyzeGame { from: 1, count: 50 }) {
            Response::Analysis { turns, by, .. } => (turns, by),
            other => panic!("expected an analysis, got {other:?}"),
        }
    };
    // White leaves the queen where the knight takes it.
    let (turns, by) = analysis("standard", "1. e4 e5 2. Qh5 Nf6 3. Qg5 Nxe4 4. Qxd8+ Kxd8");
    assert_eq!((turns.len(), by.as_str()), (8, "stockfish"));
    assert_eq!(turns[0].verdict, Verdict::Best, "{:?}", turns[0]);
    assert_eq!(
        turns[7].verdict,
        Verdict::Best,
        "the only way to take back: {:?}",
        turns[7]
    );
    // Twice the same game, twice the same verdicts.
    let (again, _) = analysis("standard", "1. e4 e5 2. Qh5 Nf6 3. Qg5 Nxe4 4. Qxd8+ Kxd8");
    assert_eq!(format!("{turns:?}"), format!("{again:?}"));
    assert_ne!(analysis("xiangqi", "1. h3e3 h10g8").1, "stockfish");
    assert_ne!(analysis("atomic", "1. e4 e5").1, "stockfish");
}

#[test]
fn stockfish_weighs_the_moves_of_a_studied_position() {
    let Some(mut host) = host_with_stockfish() else { return };
    let at = |moves: &str| StudyAt {
        variant: "standard".to_string(),
        fen: None,
        moves: moves
            .split_whitespace()
            .map(|text| Move::parse(text).unwrap())
            .collect(),
    };
    let mut lines = |at: StudyAt, count: u32| match host.handle(Request::StudyLines { at, count }) {
        Response::Lines { lines, by } => (lines, by),
        other => panic!("expected lines, got {other:?}"),
    };
    let (best, by) = lines(at("e2e4 e7e5"), 4);
    assert_eq!((best.len(), by.as_str()), (4, "stockfish"));
    assert!(best.windows(2).all(|pair| pair[0].score >= pair[1].score));
    assert!(best.iter().all(|line| !line.moves.is_empty()));
    // The scholar's mate is there to be given, and counted as one move.
    let (best, _) = lines(at("e2e4 e7e5 f1c4 b8c6 d1h5 g8f6"), 1);
    assert_eq!(best[0].moves[0].mv, Move::parse("h5f7").unwrap());
    assert_eq!((best[0].score, best[0].mate), (10_000, Some(1)));
    // Another game is not its business.
    let xiangqi = StudyAt {
        variant: "xiangqi".to_string(),
        fen: None,
        moves: Vec::new(),
    };
    assert_ne!(lines(xiangqi, 1).1, "stockfish");
}
