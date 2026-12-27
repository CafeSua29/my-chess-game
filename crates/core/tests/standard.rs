//! Standard chess rules: castling, en passant, check, checkmate and the draw rules.

mod common;

use chess_core::{Color, CoreError, DrawReason, GameState, Outcome, ViewCell, WinReason, perft, view_for};
use common::{cell, custom, mv, play, random_game, sq, variant};

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

fn perft_from(fen: &str, depth: u32) -> u64 {
    let variant = variant("standard");
    let state = GameState::from_fen(&variant, fen).expect("test FEN is valid");
    perft(&variant, &state, depth)
}

fn moves_of(variant: &chess_core::Variant, state: &GameState) -> Vec<String> {
    state.legal_moves(variant).iter().map(ToString::to_string).collect()
}

#[test]
fn perft_of_the_standard_start_position() {
    let variant = variant("standard");
    let state = GameState::new(&variant);
    let counts: Vec<u64> = (1..=5).map(|depth| perft(&variant, &state, depth)).collect();
    assert_eq!(counts, [20, 400, 8902, 197_281, 4_865_609]);
}

#[test]
fn perft_of_kiwipete() {
    let counts: Vec<u64> = (1..=4).map(|depth| perft_from(KIWIPETE, depth)).collect();
    assert_eq!(counts, [48, 2039, 97_862, 4_085_603]);
}

#[test]
fn perft_of_other_reference_positions() {
    // Positions 3, 4 and 5 of the usual perft suite: en passant pins, promotions and castling.
    let position_3 = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
    let counts: Vec<u64> = (1..=5).map(|depth| perft_from(position_3, depth)).collect();
    assert_eq!(counts, [14, 191, 2812, 43_238, 674_624]);

    let position_4 = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
    let counts: Vec<u64> = (1..=4).map(|depth| perft_from(position_4, depth)).collect();
    assert_eq!(counts, [6, 264, 9467, 422_333]);

    let position_5 = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
    let counts: Vec<u64> = (1..=3).map(|depth| perft_from(position_5, depth)).collect();
    assert_eq!(counts, [44, 1486, 62_379]);
}

#[test]
fn fen_fields_are_read() {
    let variant = variant("standard");
    let state = GameState::from_fen(&variant, "4k3/8/8/3pP3/8/8/8/4K3 w - d6 7 12").unwrap();
    assert_eq!((state.to_move, state.ply, state.halfmove_clock), (Color::White, 22, 7));
    assert!(moves_of(&variant, &state).contains(&"e5d6".to_string()));
    // A pawn away from its starting rank has lost its two-step move.
    assert!(!moves_of(&variant, &state).contains(&"e5e7".to_string()));

    let state = GameState::from_fen(&variant, "4k3/8/8/8/8/8/4P3/4K3 b").unwrap();
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));

    // Missing castling rights remove the move; the board alone keeps nothing.
    assert_eq!(
        perft_from("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w - - 0 1", 1),
        46
    );
    assert_eq!(
        perft_from("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w Kkq - 0 1", 1),
        47
    );

    for (fen, expected) in [
        ("8/8/8/8/8/8/8 w - - 0 1", "rows"),
        ("4k3/8/8/8/8/8/8/9 w - - 0 1", "covers 9 files"),
        ("4k3/8/8/8/8/8/8/4X3 w - - 0 1", "not the symbol"),
        ("4k3/8/8/8/8/8/8/8 w - - 0 1", "White has no royal piece"),
        ("4k3/8/8/8/8/8/8/4K3 x - - 0 1", "must be w or b"),
        ("4k3/8/8/8/8/8/8/4K3 w AB - 0 1", "castling field"),
        ("4k3/8/8/8/8/8/8/4K3 w - z9 0 1", "square"),
        ("4k3/8/8/8/8/8/8/4K3 w - - x 1", "halfmove clock"),
        ("", "expected 1 to 6 fields"),
    ] {
        let error = GameState::from_fen(&variant, fen).unwrap_err().to_string();
        assert!(error.contains(expected), "'{fen}': unexpected message: {error}");
    }
}

#[test]
fn castling_moves_the_rook_too() {
    let variant = variant("standard");
    let mut state = GameState::new(&variant);
    assert!(!moves_of(&variant, &state).contains(&"e1g1".to_string()));
    play(
        &variant,
        &mut state,
        &["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "f8c5", "e1g1"],
    );
    let kind_on = |state: &GameState, square: &str| {
        state
            .board
            .get(sq(square))
            .map(|piece| variant.kind(piece.kind).id.clone())
    };
    assert_eq!(kind_on(&state, "g1").as_deref(), Some("king"));
    assert_eq!(kind_on(&state, "f1").as_deref(), Some("rook"));
    assert_eq!(kind_on(&state, "e1"), None);
    assert_eq!(kind_on(&state, "h1"), None);
    assert!(state.board.get(sq("f1")).unwrap().moved);

    // Queenside, from Kiwipete: the rook jumps to d1.
    let mut state = GameState::from_fen(&variant, KIWIPETE).unwrap();
    play(&variant, &mut state, &["e1c1"]);
    assert_eq!(kind_on(&state, "c1").as_deref(), Some("king"));
    assert_eq!(kind_on(&state, "d1").as_deref(), Some("rook"));
    assert_eq!(kind_on(&state, "a1"), None);
    // Black may still castle either way.
    let moves = moves_of(&variant, &state);
    assert!(moves.contains(&"e8g8".to_string()) && moves.contains(&"e8c8".to_string()));
}

#[test]
fn castling_rights_are_lost_by_moving() {
    let variant = variant("standard");
    let mut state = GameState::from_fen(&variant, "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    // The h-rook leaves and comes back: kingside is gone, queenside stays.
    play(&variant, &mut state, &["h1h2", "a8a7", "h2h1", "a7a8"]);
    let moves = moves_of(&variant, &state);
    assert!(!moves.contains(&"e1g1".to_string()));
    assert!(moves.contains(&"e1c1".to_string()));
    // After the king moves nothing is left.
    play(&variant, &mut state, &["e1e2", "h8h7", "e2e1", "h7h8"]);
    let moves = moves_of(&variant, &state);
    assert!(!moves.contains(&"e1g1".to_string()) && !moves.contains(&"e1c1".to_string()));
}

#[test]
fn castling_needs_safe_squares_only_under_checkmate() {
    let standard = variant("standard");
    for (fen, why) in [
        ("4kr2/8/8/8/8/8/8/4K2R w K - 0 1", "through check"),
        ("4r1k1/8/8/8/8/8/8/4K2R w K - 0 1", "out of check"),
        ("6r1/4k3/8/8/8/8/8/4K2R w K - 0 1", "into check"),
    ] {
        let mut state = GameState::from_fen(&standard, fen).unwrap();
        assert!(
            !moves_of(&standard, &state).contains(&"e1g1".to_string()),
            "castling {why}"
        );
        let error = state.apply(&standard, &mv("e1g1")).unwrap_err().to_string();
        assert!(
            error.contains("castling"),
            "castling {why}: unexpected message: {error}"
        );
    }
    // An attacked rook or b-file square does not matter.
    let state = GameState::from_fen(&standard, "1r2k2r/8/8/8/8/8/8/R3K2R w KQ - 0 1").unwrap();
    let moves = moves_of(&standard, &state);
    assert!(moves.contains(&"e1c1".to_string()) && moves.contains(&"e1g1".to_string()));

    // Under capture_royal there is no check, so the same castling is allowed.
    let open = custom(false, &["4kr2", "8", "8", "8", "8", "8", "8", "4K2R"]);
    let mut state = GameState::new(&open);
    assert!(moves_of(&open, &state).contains(&"e1g1".to_string()));
    play(&open, &mut state, &["e1g1"]);
    assert!(state.board.get(sq("f1")).is_some() && state.board.get(sq("h1")).is_none());
}

#[test]
fn castling_is_blocked_by_pieces_in_between() {
    let variant = variant("standard");
    let state = GameState::from_fen(&variant, "4k3/8/8/8/8/8/8/RN2K1NR w KQ - 0 1").unwrap();
    let moves = moves_of(&variant, &state);
    assert!(!moves.contains(&"e1g1".to_string()) && !moves.contains(&"e1c1".to_string()));
}

#[test]
fn en_passant_lasts_one_ply() {
    let variant = variant("standard");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "a7a6", "e4e5", "d7d5"]);
    assert!(moves_of(&variant, &state).contains(&"e5d6".to_string()));
    // f7f5 was not played, so there is nothing to take on f6.
    assert!(!moves_of(&variant, &state).contains(&"e5f6".to_string()));

    let mut taken = state.clone();
    let event = taken.apply(&variant, &mv("e5d6")).unwrap();
    assert!(event.captured.is_some());
    assert!(
        taken.board.get(sq("d5")).is_none(),
        "the captured pawn leaves the board"
    );
    assert!(taken.board.get(sq("d6")).is_some());

    // One move later the chance is gone.
    play(&variant, &mut state, &["a2a3", "a6a5"]);
    assert!(!moves_of(&variant, &state).contains(&"e5d6".to_string()));
    assert!(matches!(
        state.apply(&variant, &mv("e5d6")),
        Err(CoreError::IllegalMove(_))
    ));
}

#[test]
fn en_passant_under_fog_shows_both_squares() {
    let variant = variant("fog");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "a7a6", "e4e5", "d7d5"]);
    let white = view_for(&variant, &state, Color::White);
    assert!(white.legal_moves.contains(&mv("e5d6")));
    assert_eq!(cell(&white, "d6"), &ViewCell::Empty);
    assert_eq!(
        cell(&white, "d5"),
        &ViewCell::Piece {
            color: Color::Black,
            kind: "pawn".to_string(),
            hidden: false
        }
    );
    // Without the double step the neighbouring pawn stays in the fog.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "d7d6", "e4e5", "d6d5"]);
    let white = view_for(&variant, &state, Color::White);
    assert!(!white.legal_moves.contains(&mv("e5d6")));
    assert_eq!(cell(&white, "d5"), &ViewCell::Fog);
}

#[test]
fn fools_mate_is_checkmate() {
    let variant = variant("standard");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["f2f3", "e7e5", "g2g4", "d8h4"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Checkmate
        })
    );
    assert!(state.legal_moves(&variant).is_empty());
}

#[test]
fn check_restricts_the_legal_moves() {
    let variant = variant("standard");
    // The rook on e2 gives check: the king may step aside or take it, nothing else.
    let mut state = GameState::from_fen(&variant, "4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap();
    assert!(state.in_check(&variant));
    assert!(view_for(&variant, &state, Color::White).in_check);
    let mut moves = moves_of(&variant, &state);
    moves.sort();
    assert_eq!(moves, ["e1d1", "e1e2", "e1f1"]);
    let error = state.apply(&variant, &mv("e1d2")).unwrap_err().to_string();
    assert!(error.contains("in check"), "unexpected message: {error}");

    // A pinned bishop cannot move at all.
    let state = GameState::from_fen(&variant, "4k3/4r3/8/8/8/8/4B3/4K3 w - - 0 1").unwrap();
    assert!(!state.in_check(&variant));
    let mut moves = moves_of(&variant, &state);
    moves.sort();
    assert_eq!(moves, ["e1d1", "e1d2", "e1f1", "e1f2"]);

    // capture_royal has no check at all.
    let open = custom(false, &["4k3", "8", "8", "8", "8", "8", "4r3", "4K3"]);
    let state = GameState::new(&open);
    assert!(!state.in_check(&open));
    assert_eq!(state.legal_moves(&open).len(), 5);
}

#[test]
fn stalemate_is_a_draw() {
    let variant = variant("standard");
    let state = GameState::from_fen(&variant, "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::NoMoves
        })
    );
    // Reached by a move.
    let mut state = GameState::from_fen(&variant, "7k/8/6K1/5Q2/8/8/8/8 w - - 0 1").unwrap();
    play(&variant, &mut state, &["f5f7"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::NoMoves
        })
    );
}

#[test]
fn fifty_moves_without_progress_draw() {
    let variant = variant("standard");
    let mut state = GameState::from_fen(&variant, "4k3/8/8/8/8/8/4P3/R3K3 w - - 97 60").unwrap();
    play(&variant, &mut state, &["a1a2", "e8d8"]);
    assert_eq!((state.halfmove_clock, state.outcome), (99, None));
    // A pawn move resets the clock, a piece move reaches the limit.
    let mut by_pawn = state.clone();
    play(&variant, &mut by_pawn, &["e2e3"]);
    assert_eq!((by_pawn.halfmove_clock, by_pawn.outcome), (0, None));
    play(&variant, &mut state, &["a2a1"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::FiftyMoves
        })
    );
}

/// Roadmap 35: the game is over when no moves at all could lead to a mate.
#[test]
fn too_few_pieces_to_mate_draw() {
    let variant = variant("standard");
    let material = Some(Outcome::Draw {
        reason: DrawReason::Material,
    });
    // The king takes the last pawn.
    for (fen, mv, ends) in [
        ("4k3/8/8/8/8/8/3pK3/8 w - - 0 1", "e2d2", true),
        ("4k3/8/8/8/8/8/3pK3/6N1 w - - 0 1", "e2d2", true),
        ("4k3/8/8/8/8/8/3pK3/6B1 w - - 0 1", "e2d2", true),
        ("2b1k3/8/8/8/8/8/3pK3/8 w - - 0 1", "e2d2", true),
        // Bishops on c8 and f1 stand on light squares, on c8 and c1 on both colours.
        ("2b1k3/8/8/8/8/8/3pK3/5B2 w - - 0 1", "e2d2", true),
        ("2b1k3/8/8/8/8/8/3pK3/2B5 w - - 0 1", "e2d2", false),
        ("1n2k3/8/8/8/8/8/3pK3/6N1 w - - 0 1", "e2d2", false),
        ("4k3/8/8/8/8/8/3pK3/5NN1 w - - 0 1", "e2d2", false),
        ("4k3/8/8/8/8/8/3pK3/7R w - - 0 1", "e2d2", false),
        ("4k3/7p/8/8/8/8/3pK3/8 w - - 0 1", "e2d2", false),
    ] {
        let mut state = GameState::from_fen(&variant, fen).unwrap();
        play(&variant, &mut state, &[mv]);
        assert_eq!(state.outcome, material.filter(|_| ends), "{fen}");
        assert_eq!(state.legal_moves(&variant).is_empty(), ends, "{fen}");
        // A game saved before that rule goes on.
        let old = variant.clone().with_old_rules();
        let mut state = GameState::from_fen(&old, fen).unwrap();
        play(&old, &mut state, &[mv]);
        assert_eq!(state.outcome, None, "{fen}");
    }
    // Time runs out against a bare king: a draw, whatever the other side has left.
    let queen = GameState::from_fen(&variant, "4k3/8/8/8/8/8/3QK3/8 w - - 0 1").unwrap();
    let mut state = queen.clone();
    state.time_out(&variant, Color::White).unwrap();
    assert_eq!(state.outcome, material);
    let mut state = queen;
    state.time_out(&variant, Color::Black).unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Timeout
        })
    );
}

/// Where pieces come back, vanish or change sides, or something else ends the game, a king and a
/// knight may still win.
#[test]
fn only_plain_chess_is_drawn_for_want_of_pieces() {
    for id in [
        "crazyhouse",
        "three-check",
        "circe",
        "atomic",
        "extinction",
        "andernach",
        "rifle",
        "progressive",
        "hill",
        "makruk",
        "xiangqi",
        "fog",
        "labyrinth-12",
    ] {
        let variant = common::variant(id);
        let mut board = variant.initial_board();
        let squares: Vec<_> = board
            .pieces()
            .filter(|(_, piece)| !variant.kind(piece.kind).royal)
            .map(|(square, _)| square)
            .collect();
        for square in squares {
            board.set(square, None);
        }
        assert!(!variant.is_dead(&board), "{id}");
    }
}

#[test]
fn third_repetition_draws() {
    let variant = variant("standard");
    let mut state = GameState::new(&variant);
    play(
        &variant,
        &mut state,
        &["g1f3", "g8f6", "f3g1", "f6g8", "g1f3", "g8f6", "f3g1"],
    );
    assert_eq!(state.outcome, None, "the start position has only occurred twice");
    play(&variant, &mut state, &["f6g8"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Repetition
        })
    );

    // Losing a castling right makes it a different position: after the rook has gone out and
    // come back twice, the placement of the start has occurred three times but only twice
    // without the right to castle.
    let mut state = GameState::from_fen(&variant, "4k3/8/8/8/8/8/8/4K2R w K - 0 1").unwrap();
    play(
        &variant,
        &mut state,
        &["h1h2", "e8d8", "h2h1", "d8e8", "h1h2", "e8d8", "h2h1", "d8e8"],
    );
    assert_eq!(state.outcome, None);
    // The position after h1h2 now occurs for the third time (plies 1, 5 and 9).
    play(&variant, &mut state, &["h1h2"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Repetition
        })
    );
}

#[test]
fn random_standard_games_end_by_the_rules() {
    let variant = variant("standard");
    for seed in 0..12 {
        let state = random_game(&variant, seed);
        match state.outcome {
            Some(Outcome::Win {
                reason: WinReason::Checkmate,
                ..
            })
            | Some(Outcome::Draw {
                reason: DrawReason::NoMoves | DrawReason::FiftyMoves | DrawReason::Repetition | DrawReason::Material,
            }) => {}
            other => panic!("seed {seed}: unexpected outcome {other:?}"),
        }
        // No king is ever captured.
        let kings = state
            .board
            .pieces()
            .filter(|(_, piece)| variant.kind(piece.kind).royal)
            .count();
        assert_eq!(kings, 2, "seed {seed}");
    }
}

#[test]
fn the_view_carries_the_public_bookkeeping() {
    // Without fog and ambush both players saw every move, so the first-move rights, the en
    // passant square and the fifty-move count are public.
    let variant = variant("standard");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "a7a6", "e4e5", "d7d5"]);
    for color in [Color::White, Color::Black] {
        let view = view_for(&variant, &state, color);
        assert_eq!(
            view.unmoved.len(),
            32 - 3,
            "{color}: every piece but the three pawns that moved"
        );
        assert!(view.unmoved.contains(&sq("e1")) && view.unmoved.contains(&sq("h8")));
        assert!(!view.unmoved.contains(&sq("e5")) && !view.unmoved.contains(&sq("d5")));
        assert_eq!(
            view.en_passant.map(|ep| (ep.target, ep.victim)),
            Some((sq("d6"), sq("d5")))
        );
        assert_eq!(view.halfmove_clock, Some(0));
    }
    play(&variant, &mut state, &["g1f3", "b8c6"]);
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(view.en_passant, None);
    assert_eq!(view.halfmove_clock, Some(2));
    assert!(!view.unmoved.contains(&sq("f3")) && !view.unmoved.contains(&sq("c6")));
}

#[test]
fn a_draw_by_agreement_ends_the_game() {
    let variant = variant("standard");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4"]);
    state.agree_draw(&variant).unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Agreement
        })
    );
    assert!(state.legal_moves(&variant).is_empty() || state.apply(&variant, &mv("e7e5")).is_err());
    assert!(matches!(state.agree_draw(&variant), Err(CoreError::GameOver)));
}
