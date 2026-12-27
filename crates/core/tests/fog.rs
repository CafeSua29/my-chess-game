mod common;

use chess_core::{Color, GameState, ViewCell, revealed_view, view_for, visible_squares};
use common::{cell, count_fog, custom, mv, play, variant};

fn enemy_pieces_seen(view: &chess_core::PlayerView) -> usize {
    view.cells
        .iter()
        .filter(|cell| matches!(cell, ViewCell::Piece { color, .. } if *color != view.perspective))
        .count()
}

#[test]
fn opening_fog_hides_half_the_board() {
    let variant = variant("fog");
    let state = GameState::new(&variant);
    for color in [Color::White, Color::Black] {
        let view = view_for(&variant, &state, color);
        assert_eq!(view.cells.len(), 64);
        assert_eq!(count_fog(&view), 32, "{color} should have 32 fogged squares");
        assert_eq!(enemy_pieces_seen(&view), 0, "{color} should see no enemy piece");
    }
    // a1 is the first cell and holds a white rook; a8 is fog for White.
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.cells[0],
        ViewCell::Piece {
            color: Color::White,
            kind: "rook".to_string(),
            hidden: false
        }
    );
    assert_eq!(cell(&white, "a4"), &ViewCell::Empty);
    assert_eq!(cell(&white, "a5"), &ViewCell::Fog);
    assert_eq!(cell(&white, "a8"), &ViewCell::Fog);
}

#[test]
fn only_the_side_to_move_gets_legal_moves() {
    let variant = variant("fog");
    let mut state = GameState::new(&variant);
    assert_eq!(view_for(&variant, &state, Color::White).legal_moves.len(), 20);
    assert_eq!(view_for(&variant, &state, Color::Black).legal_moves.len(), 0);
    play(&variant, &mut state, &["e2e4"]);
    assert_eq!(view_for(&variant, &state, Color::White).legal_moves.len(), 0);
    assert_eq!(view_for(&variant, &state, Color::Black).legal_moves.len(), 20);
}

#[test]
fn fog_hides_the_opponents_last_move() {
    let variant = variant("fog");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["g1f3", "b8c6"]);

    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(black.my_last_move, Some(mv("b8c6")));
    assert_eq!(black.opponent_last_move, None);

    let white = view_for(&variant, &state, Color::White);
    assert_eq!(white.my_last_move, Some(mv("g1f3")));
    assert_eq!(white.opponent_last_move, None);
}

#[test]
fn open_board_shows_the_opponents_last_move() {
    let variant = variant("open");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["g1f3", "b8c6"]);

    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(black.opponent_last_move, Some(mv("g1f3")));
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(white.opponent_last_move, Some(mv("b8c6")));
    assert_eq!(count_fog(&white), 0);
}

#[test]
fn hidden_moves_do_not_change_the_view() {
    // After g1f3 White sees nothing beyond the fifth rank, so two different hidden replies must
    // produce exactly the same view.
    let variant = variant("fog");
    let view_after = |reply: &str| {
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["g1f3", reply]);
        view_for(&variant, &state, Color::White)
    };
    let first = view_after("a7a6");
    assert_eq!(first, view_after("h7h6"));
    assert_eq!(first, view_after("b8c6"));
    assert_eq!(enemy_pieces_seen(&first), 0);
}

#[test]
fn enemy_piece_appears_when_it_can_be_reached() {
    let variant = custom(true, &["7k", "8", "8", "n7", "8", "8", "8", "R6K"]);
    let state = GameState::new(&variant);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        cell(&white, "a5"),
        &ViewCell::Piece {
            color: Color::Black,
            kind: "knight".to_string(),
            hidden: false
        }
    );
    assert_eq!(cell(&white, "a4"), &ViewCell::Empty);
    assert_eq!(
        cell(&white, "a6"),
        &ViewCell::Fog,
        "squares behind the blocker stay fogged"
    );
    assert_eq!(cell(&white, "h8"), &ViewCell::Fog, "the black king is out of reach");
    assert_eq!(enemy_pieces_seen(&white), 1);
}

#[test]
fn pawn_vision_follows_its_moves() {
    // The square in front of a blocked pawn is fog; a diagonal is seen only when an enemy stands there.
    let variant = custom(true, &["7k", "8", "8", "8", "8", "3nn3", "4P3", "7K"]);
    let state = GameState::new(&variant);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        cell(&white, "e3"),
        &ViewCell::Fog,
        "blocked square in front of the pawn"
    );
    assert_eq!(
        cell(&white, "d3"),
        &ViewCell::Piece {
            color: Color::Black,
            kind: "knight".to_string(),
            hidden: false
        }
    );
    assert_eq!(cell(&white, "f3"), &ViewCell::Fog, "empty diagonal is not seen");
}

#[test]
fn vision_does_not_depend_on_whose_turn_it_is() {
    let variant = variant("fog");
    let mut state = GameState::new(&variant);
    let before = visible_squares(&variant, &state.board, Color::Black);
    play(&variant, &mut state, &["g1f3"]);
    // Black has not moved and White's knight is still out of sight.
    assert_eq!(before, visible_squares(&variant, &state.board, Color::Black));
    assert_eq!(before.iter().filter(|seen| **seen).count(), 32);
}

#[test]
fn finished_game_reveals_the_whole_board() {
    // By capture.
    let variant = custom(true, &["4k3", "8", "8", "8", "8", "8", "8", "4RK2"]);
    let mut state = GameState::new(&variant);
    assert!(count_fog(&view_for(&variant, &state, Color::Black)) > 0);
    play(&variant, &mut state, &["e1e8"]);
    for color in [Color::White, Color::Black] {
        let view = view_for(&variant, &state, color);
        assert_eq!(count_fog(&view), 0);
        assert!(view.legal_moves.is_empty());
        assert!(view.outcome.is_some());
    }
    // The loser now also learns the move that ended the game.
    assert_eq!(
        view_for(&variant, &state, Color::Black).opponent_last_move,
        Some(mv("e1e8"))
    );

    // By resignation.
    let variant = self::variant("fog");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "e7e5"]);
    state.resign(&variant, Color::White).unwrap();
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(count_fog(&view), 0);
    assert_eq!(view.opponent_last_move, Some(mv("e7e5")));
}

#[test]
fn the_bookkeeping_of_the_enemy_stays_in_the_fog() {
    // Under fog only your own unmoved pieces are listed, and the en passant square and the
    // fifty-move count are never sent: they would tell what happened out of sight.
    let variant = variant("fog");
    let white_view_after = |reply: &str| {
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["e2e4", reply]);
        view_for(&variant, &state, Color::White)
    };
    // c5, c6, c7, f6 and g8 are all out of White's sight after e2e4.
    let quiet = white_view_after("c7c6");
    // A double step out of sight sets an en passant square that White must not learn about.
    let double = white_view_after("c7c5");
    // A knight move would tell White, through the fifty-move count, that no pawn moved.
    let knight = white_view_after("g8f6");
    assert_eq!(quiet, double);
    assert_eq!(quiet, knight);
    assert_eq!(quiet.en_passant, None);
    assert_eq!(quiet.halfmove_clock, None);
    assert_eq!(quiet.unmoved.len(), 15);
    assert!(quiet.unmoved.iter().all(|square| square.rank < 2));

    // Without fog but with ambush the bookkeeping would also give hidden moves away.
    let variant = common::custom_ambush(false, 1, &["r3k3", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "R3K3"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush", "h7h6"]);
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(black.halfmove_clock, None);
    assert_eq!(black.en_passant, None);
    assert!(black.unmoved.iter().all(|square| square.rank >= 6));
}

#[test]
fn a_revealed_view_lifts_the_fog_and_has_no_moves() {
    // For going over a game once it is over: the position of any ply, with nothing hidden.
    let variant = variant("fog");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["g1f3", "b8c6"]);
    let fogged = view_for(&variant, &state, Color::White);
    assert!(count_fog(&fogged) > 0 && !fogged.legal_moves.is_empty());
    let revealed = revealed_view(&variant, &state, Color::White);
    assert_eq!(count_fog(&revealed), 0);
    assert!(revealed.legal_moves.is_empty() && revealed.continuation.is_none());
    assert_eq!(
        cell(&revealed, "c6"),
        &ViewCell::Piece {
            color: Color::Black,
            kind: "knight".to_string(),
            hidden: false
        }
    );
    assert!(
        revealed.opponent_last_move.is_some(),
        "the last move is shown with the board"
    );
    assert_eq!(revealed.outcome, None);
    // The ordinary view is unchanged by it.
    assert_eq!(view_for(&variant, &state, Color::White), fogged);
}

/// Roadmap 41: a guess of the whole board is judged by the rules without the fog, and by nothing else
/// that differs.
#[test]
fn the_game_without_its_fog_is_the_same_game_in_the_open() {
    let fogged = variant("fantasy-fog");
    let open = fogged.without_fog();
    assert!(fogged.fog && !open.fog);
    let mut state = GameState::new(&fogged);
    for turn in 0..12 {
        let view = view_for(&open, &state, state.to_move);
        assert_eq!(count_fog(&view), 0, "turn {turn}");
        assert_eq!(view.legal_moves, state.legal_moves(&open), "turn {turn}");
        // What the mover may try in the fog is all legal in the open.
        let tried = view_for(&fogged, &state, state.to_move).legal_moves;
        assert!(tried.iter().all(|mv| view.legal_moves.contains(mv)), "turn {turn}");
        let next = tried[turn * 7 % tried.len()].clone();
        state.apply(&fogged, &next).unwrap();
        if state.outcome.is_some() {
            break;
        }
    }
}
