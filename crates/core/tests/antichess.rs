//! Roadmap 29: losing chess (`win = "lose_all"`, the variant `antichess` and the rule `giveaway`).
//! Captures are forced, the king is an ordinary piece, and a side that loses every piece or has no
//! move left wins.

mod common;

use chess_core::{
    Board, Color, DrawReason, GameState, Move, Outcome, Piece, Setup, Variant, WinCondition, WinReason, perft,
};
use common::{build_error, mv, play, sq, variant, variant_def};

/// A board with these pieces on it, all of them moved.
fn board(variant: &Variant, pieces: &[(&str, Color, &str)]) -> Board {
    let mut board = Board::empty(variant.width, variant.height);
    for (square, color, kind) in pieces {
        let kind = variant.kind_by_id(kind).expect("a piece of the variant");
        board.set(
            sq(square),
            Some(Piece {
                moved: true,
                ..Piece::new(*color, kind)
            }),
        );
    }
    board
}

fn position(variant: &Variant, to_move: Color, pieces: &[(&str, Color, &str)]) -> GameState {
    GameState::from_setup(variant, Setup::new(board(variant, pieces), to_move)).expect("a valid position")
}

fn texts(variant: &Variant, state: &GameState) -> Vec<String> {
    let mut texts: Vec<String> = state.legal_moves(variant).iter().map(Move::to_string).collect();
    texts.sort();
    texts
}

fn win(winner: Color) -> Option<Outcome> {
    Some(Outcome::Win {
        winner,
        reason: WinReason::GaveAway,
    })
}

#[test]
fn perft_matches_the_published_numbers() {
    // The numbers of antichess as lichess and Fairy-Stockfish count them: no promotion happens this
    // early, so promoting to a king or not changes nothing yet.
    let variant = variant("antichess");
    assert_eq!(variant.win, WinCondition::LoseAll);
    let start = GameState::new(&variant);
    for (depth, nodes) in [(1, 20), (2, 400), (3, 8_067), (4, 153_299)] {
        assert_eq!(perft(&variant, &start, depth), nodes, "depth {depth}");
    }
}

#[test]
fn the_king_is_an_ordinary_piece_that_does_not_castle() {
    let variant = variant("antichess");
    let king = variant.kind_by_id("king").expect("king");
    let rook = variant.kind_by_id("rook").expect("rook");
    assert!(!variant.kind(king).royal);
    assert!(!variant.kind(king).castling);
    // An unmoved king and rook, and a black rook on the d-file: the king may step into its line,
    // as there is no check, and may not castle.
    let mut start = board(&variant, &[("d8", Color::Black, "rook"), ("a8", Color::Black, "king")]);
    start.set(sq("e1"), Some(Piece::new(Color::White, king)));
    start.set(sq("h1"), Some(Piece::new(Color::White, rook)));
    let state = GameState::from_setup(&variant, Setup::new(start, Color::White)).expect("a valid position");
    let moves = texts(&variant, &state);
    assert!(moves.contains(&"e1d1".to_string()), "{moves:?}");
    assert!(!moves.contains(&"e1g1".to_string()), "no castling: {moves:?}");
    assert!(!state.in_check(&variant));
}

#[test]
fn a_capture_must_be_played_and_any_one_will_do() {
    let variant = variant("antichess");
    let state = position(
        &variant,
        Color::White,
        &[
            ("e4", Color::White, "pawn"),
            ("d5", Color::Black, "pawn"),
            ("f5", Color::Black, "knight"),
            ("a1", Color::White, "rook"),
            ("h8", Color::Black, "king"),
        ],
    );
    assert_eq!(texts(&variant, &state), ["e4d5", "e4f5"]);
    // The king is taken like any piece, and the capture is forced.
    let state = position(
        &variant,
        Color::White,
        &[
            ("a1", Color::White, "rook"),
            ("a8", Color::Black, "king"),
            ("h2", Color::White, "pawn"),
            ("h7", Color::Black, "pawn"),
        ],
    );
    assert_eq!(texts(&variant, &state), ["a1a8"]);
    let mut after = state.clone();
    assert!(after.apply(&variant, &mv("h2h3")).is_err(), "a quiet move is refused");
}

#[test]
fn losing_every_piece_wins() {
    let variant = variant("antichess");
    // Black's king must take White's last piece: White wins.
    let mut state = position(
        &variant,
        Color::Black,
        &[("b7", Color::White, "rook"), ("a8", Color::Black, "king")],
    );
    assert_eq!(texts(&variant, &state), ["a8b7"]);
    play(&variant, &mut state, &["a8b7"]);
    assert_eq!(state.outcome, win(Color::White));
}

#[test]
fn a_side_without_a_move_wins() {
    let variant = variant("antichess");
    // After Black's king steps aside, White's only pawn is blocked: White has no move and wins.
    let mut state = position(
        &variant,
        Color::Black,
        &[
            ("e4", Color::White, "pawn"),
            ("e5", Color::Black, "pawn"),
            ("a8", Color::Black, "king"),
        ],
    );
    play(&variant, &mut state, &["a8b8"]);
    assert_eq!(state.outcome, win(Color::White));
    assert!(state.legal_moves(&variant).is_empty());
}

#[test]
fn the_draws_of_chess_stay() {
    let variant = variant("antichess");
    let mut state = position(
        &variant,
        Color::White,
        &[("a1", Color::White, "king"), ("h8", Color::Black, "king")],
    );
    play(
        &variant,
        &mut state,
        &["a1a2", "h8h7", "a2a1", "h7h8", "a1a2", "h8h7", "a2a1", "h7h8"],
    );
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Repetition
        })
    );
}

#[test]
fn rules_that_would_hide_or_undo_a_loss_are_refused() {
    for (field, what) in [
        ("fog", "fog"),
        ("drops", "[drops]"),
        ("circe", "circe"),
        ("extinction", "extinction"),
        ("checks", "checks_to_win"),
    ] {
        let mut def = variant_def("antichess");
        match field {
            "fog" => def.fog = true,
            "drops" => def.drops = Some(Default::default()),
            "circe" => def.circe = true,
            "extinction" => def.extinction = true,
            _ => def.checks_to_win = 3,
        }
        let error = build_error(&def);
        assert!(error.contains("lose_all") && error.contains(what), "{field}: {error}");
    }
}
