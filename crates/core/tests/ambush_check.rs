//! Ambush in a game that is won by checkmate (roadmap 50): check goes by what each side sees. A
//! hidden attacker gives no warning, a king left to it is taken, and a mate that something hidden
//! stands in the way of is none.

mod common;

use chess_core::{AmbushRules, Color, GameState, Outcome, Rng, Variant, ViewCell, WinReason, view_for};
use common::{cell, custom_def, mv, piece_defs, play, random_game, tile_defs};

/// A game without fog won by checkmate, where each side may hide one piece.
fn game(setup: &[&str]) -> Variant {
    let mut def = custom_def(8, false, setup);
    def.win = "checkmate".to_string();
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    Variant::build(&def, &piece_defs(), &tile_defs()).expect("test setup is valid")
}

fn won(winner: Color, reason: WinReason) -> Option<Outcome> {
    Some(Outcome::Win { winner, reason })
}

/// The state after `moves` from the start of `variant`.
fn after(variant: &Variant, moves: &[&str]) -> GameState {
    let mut state = GameState::new(variant);
    play(variant, &mut state, moves);
    state
}

#[test]
fn a_hidden_attacker_gives_no_warning() {
    let variant = game(&["4k3", "p7", "8", "8", "8", "8", "8", "R5K1"]);
    let quiet = after(&variant, &["a1a1*ambush", "a7a6", "a1d1"]);
    let check = after(&variant, &["a1a1*ambush", "a7a6", "a1e1"]);
    let black = view_for(&variant, &check, Color::Black);
    assert_eq!(black, view_for(&variant, &quiet, Color::Black));
    assert!(!black.in_check && black.legal_moves.contains(&mv("a6a5")));
    assert_eq!(cell(&black, "e1"), &ViewCell::Empty);
    // White knows what it attacks.
    assert!(view_for(&variant, &check, Color::White).in_check);
    assert!(!view_for(&variant, &quiet, Color::White).in_check);
}

#[test]
fn a_king_left_to_a_hidden_attacker_is_taken() {
    let variant = game(&["4k3", "p7", "8", "8", "8", "8", "8", "R5K1"]);
    let mut state = after(&variant, &["a1a1*ambush", "a7a6", "a1e1", "a6a5"]);
    assert_eq!(state.outcome, None);
    assert!(state.legal_moves(&variant).contains(&mv("e1e8")));
    play(&variant, &mut state, &["e1e8"]);
    assert_eq!(state.outcome, won(Color::White, WinReason::RoyalCaptured));
}

#[test]
fn taking_a_king_goes_before_answering_a_check() {
    // Black's king stands in the hidden rook's line and does not know; its queen gives check.
    let variant = game(&["1q2k3", "8", "8", "8", "8", "8", "8", "R5K1"]);
    let mut state = after(&variant, &["a1a1*ambush", "b8b7", "a1e1", "b7b6"]);
    assert!(state.in_check(&variant));
    let moves = state.legal_moves(&variant);
    assert!(moves.contains(&mv("e1e8")), "the king is there to be taken");
    assert!(!moves.contains(&mv("e1e7")), "any other move has to answer the check");
    play(&variant, &mut state, &["e1e8"]);
    assert_eq!(state.outcome, won(Color::White, WinReason::RoyalCaptured));
}

#[test]
fn nobody_hides_a_piece_while_in_check() {
    let variant = game(&["4k3", "7r", "8", "8", "8", "8", "8", "R5K1"]);
    let mut state = after(&variant, &["a1a8"]);
    let black = view_for(&variant, &state, Color::Black);
    assert!(black.in_check);
    assert!(black.legal_moves.iter().all(|mv| mv.action.is_none()));
    let error = state.apply(&variant, &mv("h7h7*ambush")).unwrap_err().to_string();
    assert!(error.contains("left in check"), "unexpected message: {error}");
    play(&variant, &mut state, &["e8e7", "a8a1"]);
    assert!(state.legal_moves(&variant).contains(&mv("h7h7*ambush")));
}

/// White's rook reaches the back rank, where Black's king has no way out.
const BACK_RANK: [&str; 8] = ["7k", "6pp", "2p1N3", "8", "8", "8", "8", "R5K1"];

#[test]
fn a_mate_is_a_mate_with_something_hidden_elsewhere() {
    let variant = game(&BACK_RANK);
    let state = after(&variant, &["e6e6*ambush", "c6c5", "e6f4", "c5c4", "a1a8"]);
    assert_eq!(state.outcome, won(Color::White, WinReason::Checkmate));
}

#[test]
fn a_mate_that_a_hidden_piece_stands_in_the_way_of_is_none() {
    let variant = game(&BACK_RANK);
    // The knight White hid stands between its own rook and the king.
    let mut state = after(&variant, &["e6e6*ambush", "c6c5", "e6d8", "c5c4", "a1a8"]);
    assert_eq!(state.outcome, None);
    let black = view_for(&variant, &state, Color::Black);
    assert!(black.in_check, "it looks like a check");
    assert_eq!(cell(&black, "d8"), &ViewCell::Empty);
    // Nothing holds Black's moves back: the player has to find out.
    let moves: Vec<String> = black.legal_moves.iter().map(ToString::to_string).collect();
    for wanted in ["c4c3", "h8g8", "g7g6", "h7h5", "c4c4*ambush"] {
        assert!(moves.iter().any(|mv| mv == wanted), "{wanted} is missing in {moves:?}");
    }
    for choice in &black.legal_moves {
        let mut next = state.clone();
        next.apply(&variant, choice)
            .unwrap_or_else(|error| panic!("{choice} was offered but refused: {error}"));
        assert_eq!(next.outcome, None, "after {choice}");
    }
    // The knight steps out of the line, and the check is a real one.
    play(&variant, &mut state, &["c4c3", "d8e6"]);
    assert_eq!(state.outcome, won(Color::White, WinReason::Checkmate));
}

#[test]
fn a_king_does_not_castle_through_an_attack_it_sees_but_may_through_a_hidden_one() {
    let variant = game(&["4k2r", "p7", "8", "8", "8", "8", "8", "R3K3"]);
    let seen = after(&variant, &["a1a2", "a7a6", "a2f2"]);
    assert!(!seen.legal_moves(&variant).contains(&mv("e8g8")));
    let mut hidden = after(&variant, &["a1a1*ambush", "a7a6", "a1a2", "a6a5", "a2f2"]);
    assert!(hidden.legal_moves(&variant).contains(&mv("e8g8")));
    play(&variant, &mut hidden, &["e8g8"]);
    assert_eq!(hidden.outcome, None);
}

/// Every position: what a player is shown does not depend on where something is hidden from them,
/// but for the one that would be mated without it.
#[test]
fn random_games_tell_nothing_of_what_is_hidden() {
    let variant = game(&["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"]);
    let (mut taken, mut mates, mut compared) = (0, 0, 0);
    for seed in 0..24 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() {
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, viewer);
                let mut other = state.clone();
                for (square, piece) in state.board.pieces() {
                    let seen = &view.cells[state.board.index(square)];
                    if piece.color != viewer && *seen == ViewCell::Empty {
                        other.board.set(square, None);
                    }
                }
                if other.board == state.board {
                    continue;
                }
                let bare = view_for(&variant, &other, viewer);
                if other.to_move == viewer && bare.legal_moves.is_empty() {
                    continue;
                }
                assert_eq!(view, bare, "seed {seed}, ply {}: {viewer}", state.ply);
                compared += 1;
            }
            let moves = state.legal_moves(&variant);
            // Hidden pieces are what this is about: a hiding move is taken whenever there is one.
            let hiding: Vec<_> = moves.iter().filter(|mv| mv.action.is_some()).collect();
            let choice = if hiding.is_empty() {
                moves[rng.index(moves.len())].clone()
            } else {
                hiding[rng.index(hiding.len())].clone()
            };
            state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
        }
        match state.outcome {
            Some(Outcome::Win {
                reason: WinReason::RoyalCaptured,
                ..
            }) => taken += 1,
            Some(Outcome::Win {
                reason: WinReason::Checkmate,
                ..
            }) => mates += 1,
            _ => {}
        }
    }
    assert!(compared > 1000 && taken > 0 && mates > 0, "{compared} {taken} {mates}");
}

#[test]
fn without_a_hidden_piece_it_is_the_game_it_was() {
    let setup = ["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"];
    let ambush = game(&setup);
    let mut def = custom_def(8, false, &setup);
    def.win = "checkmate".to_string();
    let plain = Variant::build(&def, &piece_defs(), &tile_defs()).expect("test setup is valid");
    for seed in 0..10 {
        let played = random_game(&plain, seed);
        let (mut one, mut two) = (GameState::new(&plain), GameState::new(&ambush));
        for event in &played.history {
            let mut moves = two.legal_moves(&ambush);
            moves.retain(|mv| mv.action.is_none());
            assert_eq!(moves, one.legal_moves(&plain), "seed {seed}, ply {}", one.ply);
            assert_eq!(one.in_check(&plain), two.in_check(&ambush));
            one.apply(&plain, &event.mv).expect("it was played");
            two.apply(&ambush, &event.mv).expect("it is legal here too");
        }
        if matches!(one.outcome, Some(Outcome::Win { .. })) {
            assert_eq!(one.outcome, two.outcome, "seed {seed}");
        }
    }
}

#[test]
fn rules_that_would_tell_of_a_hidden_piece_are_refused() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.win = "checkmate".to_string();
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    def.no_checks = true;
    let error = Variant::build(&def, &piece_defs(), &tile_defs())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("no_checks does not go with [ambush]"),
        "unexpected message: {error}"
    );
}
