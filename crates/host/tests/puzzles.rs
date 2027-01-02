//! Roadmap 28 on the host: puzzles beside the game, the position in FEN, and the openings and
//! endings the app knows by heart.

use std::path::Path;

use chess_core::{Color, Move, PositionDef, Square};
use chess_data::Catalog;
use chess_host::protocol::{Preparation, PuzzleState, PuzzleView, Request, Response, Snapshot};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn host() -> Host {
    Host::new(catalog())
}

fn mv(text: &str) -> Move {
    Move::parse(text).expect("a move")
}

fn new_game(variant: &str) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
        human: Color::White,
        bot: "random".to_string(),
        seed: 5,
        level: 1,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn get(variant: Option<&str>, rating: Option<u32>, skip: &[String], seed: u32) -> Request {
    Request::GetPuzzle {
        variant: variant.map(ToString::to_string),
        rating,
        skip: skip.to_vec(),
        seed,
        gain: None,
        theme: None,
    }
}

fn puzzle(response: Response) -> PuzzleView {
    match response {
        Response::Puzzle { puzzle, .. } | Response::PuzzleBoard { puzzle } => puzzle,
        other => panic!("expected a puzzle, got {other:?}"),
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn hint(host: &mut Host) -> Move {
    match host.handle(Request::PuzzleHint) {
        Response::Best { mv: Some(mv), .. } => mv,
        other => panic!("expected a move, got {other:?}"),
    }
}

#[test]
fn puzzles_are_picked_by_variant_and_rating() {
    let mut host = host();
    let Response::Puzzles { sets } = host.handle(Request::ListPuzzles) else {
        panic!("expected the sets")
    };
    assert!(
        sets.iter().any(|set| set.variant == "standard" && set.count >= 100),
        "{sets:?}"
    );
    assert!(
        sets.iter()
            .all(|set| set.easiest <= set.hardest && !set.name.is_empty())
    );

    let easy = puzzle(host.handle(get(Some("xiangqi"), Some(300), &[], 1)));
    let hard = puzzle(host.handle(get(Some("xiangqi"), Some(3000), &[], 1)));
    assert_eq!((easy.variant.as_str(), hard.variant.as_str()), ("xiangqi", "xiangqi"));
    assert!(easy.rating < hard.rating, "{} and {}", easy.rating, hard.rating);
    // The same question has the same answer; a puzzle to skip does not come back.
    assert_eq!(puzzle(host.handle(get(Some("xiangqi"), Some(300), &[], 1))).id, easy.id);
    for seed in 0..20 {
        assert_ne!(
            puzzle(host.handle(get(Some("xiangqi"), Some(300), std::slice::from_ref(&easy.id), seed))).id,
            easy.id
        );
    }
    assert!(error_of(host.handle(get(Some("fog"), None, &[], 1))).contains("no such puzzles"));
}

/// Roadmap 61: a position of a shipped game is asked for by its theme and says which game it is of.
#[test]
fn a_puzzle_of_a_shipped_game_tells_the_game() {
    let mut host = host();
    for seed in 0..10 {
        let found = puzzle(host.handle(Request::GetPuzzle {
            variant: Some("xiangqi".to_string()),
            rating: None,
            skip: Vec::new(),
            seed,
            gain: None,
            theme: Some("master".to_string()),
        }));
        assert!(found.themes.iter().any(|theme| theme == "master"), "{found:?}");
        assert!(found.source.is_some_and(|source| source.contains(" – ")));
    }
    assert_eq!(puzzle(host.handle(get(Some("standard"), None, &[], 1))).source, None);
}

/// The hints lead through every kind of puzzle, with an answer of the other side after each move.
#[test]
fn a_puzzle_is_solved_move_by_move() {
    let mut host = host();
    for variant in [
        "standard",
        "xiangqi",
        "shogi",
        "minishogi",
        "racing-kings",
        "horde",
        "banqi",
        "bughouse",
    ] {
        for (rating, seed) in [(400, 2), (1500, 3), (2500, 4)] {
            let mut now = puzzle(host.handle(get(Some(variant), Some(rating), &[], seed)));
            assert_eq!((now.state, now.found), (PuzzleState::Solving, 0));
            assert_eq!(now.board.view.perspective, now.solver, "the solver is to move");
            for found in 1..=now.mate {
                let next = hint(&mut host);
                now = puzzle(host.handle(Request::PuzzleMove { mv: next }));
                assert_eq!(now.found, found, "{}", now.id);
            }
            assert_eq!(now.state, PuzzleState::Solved, "{}", now.id);
            assert!(error_of(host.handle(Request::PuzzleHint)).contains("solved"));
            assert!(error_of(host.handle(Request::PuzzleMove { mv: mv("a1a2") })).contains("solved"));
        }
    }
}

/// In duck chess a turn is a move and then the duck: each is judged on its own, and the other side
/// answers once both are done (roadmap 46).
#[test]
fn a_puzzle_with_the_duck_goes_in_steps() {
    let mut host = host();
    let (seed, start) = (0..40)
        .map(|seed| (seed, puzzle(host.handle(get(Some("duck"), Some(1500), &[], seed)))))
        .find(|(_, puzzle)| puzzle.mate == 2)
        .expect("a puzzle of two turns");
    let ducks = |now: &PuzzleView| {
        now.board
            .view
            .continuation
            .as_ref()
            .is_some_and(|continuation| continuation.duck)
    };
    let next = hint(&mut host);
    assert!(!next.is_in_place(), "a turn starts with a piece");
    let half = puzzle(host.handle(Request::PuzzleMove { mv: next }));
    assert_eq!((half.state, half.found), (PuzzleState::Solving, 0));
    assert!(ducks(&half), "the duck is still to be placed");
    assert_eq!(half.board.view.to_move, start.solver);

    // The duck in a place that lets the other side out: only the duck is taken back.
    let right = hint(&mut host);
    let wrong = half
        .board
        .view
        .legal_moves
        .iter()
        .filter(|other| **other != right)
        .find_map(|other| {
            let after = puzzle(host.handle(Request::PuzzleMove { mv: other.clone() }));
            if after.state == PuzzleState::Wrong {
                return Some(after);
            }
            // That square will do as well: back to the start.
            assert_eq!(
                puzzle(host.handle(get(Some("duck"), Some(1500), &[], seed))).id,
                start.id
            );
            let next = hint(&mut host);
            host.handle(Request::PuzzleMove { mv: next });
            None
        });
    let wrong = wrong.expect("not every square will do");
    assert_eq!(wrong.board.view.cells, half.board.view.cells);
    assert!(ducks(&wrong) && wrong.found == 0);

    // The right one, and the other side has moved and placed the duck too.
    let now = puzzle(host.handle(Request::PuzzleMove { mv: right }));
    assert_eq!((now.state, now.found), (PuzzleState::Solving, 1));
    assert!(!ducks(&now) && now.board.view.to_move == now.solver);
    assert_eq!(
        now.board.moves.len(),
        4,
        "a move and the duck of each: {:?}",
        now.board.moves
    );
    let last = hint(&mut host);
    let done = puzzle(host.handle(Request::PuzzleMove { mv: last }));
    assert_eq!((done.state, done.found), (PuzzleState::Solved, 2));
}

/// In bughouse the player moves for both partners, and is done once a king cannot be saved: nobody has
/// to wait until it is taken (roadmap 48).
#[test]
fn a_puzzle_of_bughouse_is_played_for_both_partners() {
    let mut host = host();
    let start = (0..40)
        .map(|seed| puzzle(host.handle(get(Some("bughouse"), Some(1800), &[], seed))))
        .find(|puzzle| puzzle.mate == 2 && puzzle.themes.iter().any(|theme| theme == "partner"))
        .expect("a puzzle for two partners");
    let partner = match start.solver {
        Color::White => Color::Red,
        Color::Red => Color::White,
        Color::Black => Color::Blue,
        _ => Color::Black,
    };
    let take = hint(&mut host);
    assert!(!take.is_drop());
    let now = puzzle(host.handle(Request::PuzzleMove { mv: take }));
    assert_eq!((now.state, now.found), (PuzzleState::Solving, 1));
    // One of the others has moved, and it is the turn of the partner, with the piece just taken.
    assert_eq!((now.solver, now.board.view.to_move), (start.solver, partner));
    let drop = hint(&mut host);
    assert!(drop.is_drop() && now.board.view.legal_moves.contains(&drop), "{drop}");
    // Any other move of the partner is taken back.
    let other = now.board.view.legal_moves.iter().find(|mv| !mv.is_drop()).cloned();
    let wrong = puzzle(host.handle(Request::PuzzleMove {
        mv: other.expect("another move"),
    }));
    assert_eq!((wrong.state, wrong.found), (PuzzleState::Wrong, 1));
    let done = puzzle(host.handle(Request::PuzzleMove { mv: drop }));
    assert_eq!((done.state, done.found), (PuzzleState::Solved, 2));
}

#[test]
fn a_wrong_move_is_taken_back() {
    let mut host = host();
    assert!(error_of(host.handle(Request::PuzzleHint)).contains("puzzle"));
    let start = puzzle(host.handle(get(Some("standard"), Some(1800), &[], 9)));
    let right = hint(&mut host);
    let wrong = start
        .board
        .view
        .legal_moves
        .iter()
        .find(|other| **other != right)
        .expect("another move")
        .clone();
    let after = puzzle(host.handle(Request::PuzzleMove { mv: wrong }));
    assert_eq!((after.state, after.found), (PuzzleState::Wrong, 0));
    assert_eq!(after.board.view.cells, start.board.view.cells);
    // Nothing is lost: the right move still goes.
    let after = puzzle(host.handle(Request::PuzzleMove { mv: right }));
    assert_eq!(after.found, 1);
    assert!(after.state != PuzzleState::Wrong);
    // Not a move at all.
    assert!(!error_of(host.handle(get(Some("nowhere"), None, &[], 1))).is_empty());
}

/// Roadmap 49: what a wrong move leads to, without playing it in the puzzle.
#[test]
fn a_wrong_move_is_explained() {
    let mut host = host();
    let tried = |host: &mut Host, mv: Move| match host.handle(Request::PuzzleTry { mv }) {
        Response::Tried { tried, .. } => tried,
        other => panic!("expected a judgement, got {other:?}"),
    };
    assert!(error_of(host.handle(Request::PuzzleTry { mv: mv("e2e4") })).contains("puzzle"));
    // The side to move is behind in both, so that any other move loses.
    for (variant, id, rating, wrong) in [
        ("standard", "standard-a35639d0", 560, "h2h3"),
        ("xiangqi", "xiangqi-3a95eba3", 660, "a7a6"),
    ] {
        let drawn = |seed| puzzle(host.handle(get(Some(variant), Some(rating), &[], seed)));
        assert!((0..500).map(drawn).any(|puzzle| puzzle.id == id), "{id} is not drawn");
        let right = hint(&mut host);
        let tried = tried(&mut host, mv(wrong));
        assert!(
            tried.points < 20 && tried.score < tried.best.score,
            "{variant}: {tried:?}"
        );
        assert_eq!(tried.best.moves[0].mv, right, "{variant}");
        assert!(tried.reply.is_some_and(|reply| !reply.moves.is_empty()), "{variant}");
        assert!(error_of(host.handle(Request::PuzzleTry { mv: mv("a1a1") })).contains("a1a1"));
        // The puzzle has not moved.
        let after = puzzle(host.handle(Request::PuzzleMove { mv: right }));
        assert_eq!(after.state, PuzzleState::Solved, "{variant}");
    }
    let guest = host
        .handle_from(Client::Peer(1), Request::PuzzleTry { mv: mv("e2e4") })
        .0;
    assert!(error_of(guest).contains("not allowed"));
}

#[test]
fn a_puzzle_leaves_the_game_alone_and_is_not_for_guests() {
    let mut host = host();
    let before = snapshot(host.handle(new_game("standard")));
    puzzle(host.handle(get(None, None, &[], 3)));
    let first = hint(&mut host);
    host.handle(Request::PuzzleMove { mv: first });
    let after = snapshot(host.handle(Request::GetView));
    assert_eq!(before.view.cells, after.view.cells);
    assert_eq!(before.moves.len(), after.moves.len());

    let by_id = Request::OpenPuzzle { id: "x".to_string() };
    for request in [
        Request::ListPuzzles,
        get(None, None, &[], 1),
        by_id,
        Request::PuzzleHint,
    ] {
        assert!(error_of(host.handle_from(Client::Peer(1), request).0).contains("not allowed"));
    }
}

/// Roadmap 65: a puzzle that went wrong is solved again, whatever the seed would draw.
#[test]
fn a_puzzle_is_opened_again_by_its_id() {
    let mut host = host();
    let first = puzzle(host.handle(get(None, None, &[], 7)));
    let other = puzzle(host.handle(get(None, None, std::slice::from_ref(&first.id), 7)));
    assert_ne!(other.id, first.id);
    let again = puzzle(host.handle(Request::OpenPuzzle { id: first.id.clone() }));
    assert_eq!(again, first);
    let solution = hint(&mut host);
    assert!(error_of(host.handle(Request::OpenPuzzle { id: "nothing".into() })).contains("no puzzle 'nothing'"));
    assert_eq!(hint(&mut host), solution, "the one on the board stays");
}

/// A position in FEN tells everything on the board, so it is told only where the analysis is open:
/// in open games, and after a game with hidden pieces.
#[test]
fn the_fen_of_a_hidden_game_is_kept_until_it_ends() {
    let mut host = host();
    snapshot(host.handle(new_game("standard")));
    host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: true,
    });
    let fen = |host: &mut Host, turn: Option<u32>| match host.handle(Request::GetFen { turn }) {
        Response::Fen { fen } => fen,
        other => panic!("expected a FEN, got {other:?}"),
    };
    assert_eq!(
        fen(&mut host, Some(0)),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    );
    assert_eq!(
        fen(&mut host, Some(1)),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    assert_eq!(fen(&mut host, None), fen(&mut host, Some(1)));
    assert!(error_of(host.handle(Request::GetFen { turn: Some(7) })).contains("no turn 7"));

    for hidden in ["fog", "ambush-fog"] {
        snapshot(host.handle(new_game(hidden)));
        for turn in [None, Some(0)] {
            let message = error_of(host.handle(Request::GetFen { turn }));
            assert!(message.contains("once the game is over"), "{hidden}: {message}");
            assert!(!message.contains('/'), "{hidden}: {message}");
        }
        host.handle(Request::Resign);
        assert!(fen(&mut host, None).contains(" w "), "{hidden}");
    }
}

fn app_source(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../app/src/renderer/src")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The arguments of every `drill('…')` of the source. Prettier may spread one call over several lines.
fn drill_calls(source: &str) -> Vec<&str> {
    source
        .split("\n  drill(")
        .skip(1)
        .map(|rest| rest.split("\n];").next().unwrap_or(rest))
        .collect()
}

/// The text of every string literal of `call` in single quotes.
fn literals(call: &str) -> Vec<&str> {
    call.split('\'').skip(1).step_by(2).collect()
}

fn pieces(color: Color, text: &str) -> Vec<chess_core::PlacedPiece> {
    let words: Vec<&str> = text.split(' ').collect();
    words
        .chunks(2)
        .map(|pair| chess_core::PlacedPiece {
            square: Square::parse(pair[1]).expect("a square"),
            color,
            piece: pair[0].to_string(),
        })
        .collect()
}

/// Every ending the app offers is a position the host starts from, with the player to do something.
#[test]
fn the_endings_of_the_app_can_be_played() {
    let mut host = host();
    let source = app_source("features/club/drills.ts");
    let calls = drill_calls(&source);
    assert!(calls.len() >= 10, "only {} endings were read", calls.len());
    for call in calls {
        let words = literals(call);
        let [id, game, white, black] = words[..4] else {
            panic!("cannot read {call}")
        };
        let color = |field: &str| {
            if call.contains(&format!("{field}: 'Black'")) {
                Color::Black
            } else {
                Color::White
            }
        };
        let mut placed = pieces(Color::White, white);
        placed.extend(pieces(Color::Black, black));
        let count = placed.len();
        let response = host.handle(Request::NewGame {
            variant: String::new(),
            mode: Some("classic".to_string()),
            board: Some(if game == "chess" { "square-8" } else { "xiangqi" }.to_string()),
            human: color("color"),
            bot: "random".to_string(),
            seed: 1,
            level: 1,
            clock: None,
            people: None,
            bots: None,
            series: false,
            prepare: Some(Preparation {
                position: Some(PositionDef {
                    pieces: placed,
                    to_move: color("first"),
                    tiles: Vec::new(),
                }),
                ..Preparation::default()
            }),
        });
        let game = match response {
            Response::Game { game, .. } => game,
            other => panic!("{id}: {other:?}"),
        };
        let shown = game
            .view
            .cells
            .iter()
            .filter(|cell| matches!(cell, chess_core::ViewCell::Piece { .. }))
            .count();
        assert_eq!(shown, count, "{id}");
        assert!(!game.view.legal_moves.is_empty(), "{id}: the player has no move");
        assert!(!game.view.in_check || color("color") == color("first"), "{id}");
    }
}
