//! Ambush: hiding a piece costs a move, the piece stays itself, and the opponent learns nothing
//! about it until they detect it or run into it.

mod common;

use chess_core::{
    AMBUSH_ACTION, Collision, Color, CoreError, GameState, Move, PieceDef, PlayerView, Rng, Variant, VariantDef,
    ViewCell, view_for,
};
use common::{cell, count_fog, custom_ambush, custom_def, mv, piece_defs, play, sq, variant};

fn piece(color: Color, kind: &str, hidden: bool) -> ViewCell {
    ViewCell::Piece {
        color,
        kind: kind.to_string(),
        hidden,
    }
}

fn actions(view: &PlayerView) -> Vec<String> {
    view.legal_moves
        .iter()
        .filter(|mv| mv.action.is_some())
        .map(ToString::to_string)
        .collect()
}

/// Two rooks and two kings on an open board, one hidden piece per side.
fn rooks() -> Variant {
    custom_ambush(false, 1, &["r3k3", "8", "8", "8", "8", "8", "8", "R3K3"])
}

#[test]
fn opening_of_the_ambush_variant() {
    let variant = variant("ambush-fog");
    let state = GameState::new(&variant);
    let white = view_for(&variant, &state, Color::White);
    // 16 pawn moves and 2 knight moves (the scout on g1 is boxed in), then one ambush per
    // piece that is not the king.
    assert_eq!(white.legal_moves.len(), 33);
    assert_eq!(actions(&white).len(), 15);
    assert!(
        white.legal_moves[..18].iter().all(|mv| mv.action.is_none()),
        "ambush actions come after the ordinary moves"
    );
    assert!(!actions(&white).contains(&"e1e1*ambush".to_string()));
    assert_eq!(white.legal_moves[18], Move::action(sq("a1"), AMBUSH_ACTION));
    assert_eq!(count_fog(&white), 32);
    assert_eq!(variant.info().max_hidden, 1);
}

#[test]
fn ambush_costs_a_move_and_hides_the_piece_from_the_opponent() {
    let variant = rooks();
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush"]);
    assert_eq!((state.ply, state.to_move), (1, Color::Black));
    assert!(state.board.get(sq("a1")).unwrap().hidden);

    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "a1"), &piece(Color::White, "rook", true));
    assert_eq!(white.my_last_move, Some(mv("a1a1*ambush")));

    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(cell(&black, "a1"), &ViewCell::Empty);
    assert_eq!(black.opponent_last_move, None, "the ambush itself is not announced");
    // Black's rook believes the whole file is free.
    assert!(black.legal_moves.contains(&mv("a8a1")));
}

#[test]
fn a_hidden_piece_moves_like_itself_and_stays_hidden() {
    let variant = rooks();
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush", "e8e7"]);
    // One piece per side: while the rook is hidden White has no further ambush.
    let white = view_for(&variant, &state, Color::White);
    assert!(actions(&white).is_empty());
    assert!(
        white.legal_moves.contains(&mv("a1a8")),
        "the hidden rook is still a rook"
    );

    play(&variant, &mut state, &["a1a4"]);
    assert!(state.board.get(sq("a4")).unwrap().hidden);
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(cell(&black, "a4"), &ViewCell::Empty);
    assert_eq!(cell(&black, "a1"), &ViewCell::Empty);
    assert_eq!(black.opponent_last_move, None, "a concealed piece moves unseen");
}

#[test]
fn where_a_hidden_piece_stands_does_not_change_the_opponents_view() {
    // The same game with the hidden rook going to a4, a3 or along the first rank: Black's view,
    // legal moves included, must be identical in all three.
    let variant = rooks();
    let black_view_after = |rook_move: &str| {
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["a1a1*ambush", "e8e7", rook_move]);
        view_for(&variant, &state, Color::Black)
    };
    let first = black_view_after("a1a4");
    assert_eq!(first, black_view_after("a1a3"));
    assert_eq!(first, black_view_after("a1c1"));
    assert!(first.legal_moves.contains(&mv("a8a1")));
    assert!(
        !first
            .cells
            .iter()
            .any(|cell| matches!(cell, ViewCell::Piece { color: Color::White, kind, .. } if kind == "rook"))
    );

    // Under fog the choice of the piece that hides is just as invisible, as long as Black saw
    // neither piece before (the rook on h8 looks down the h-file, away from a1 and b1).
    let fogged = custom_ambush(true, 1, &["4k2r", "8", "8", "8", "8", "8", "8", "RN2K3"]);
    let black_view_after = |action: &str| {
        let mut state = GameState::new(&fogged);
        play(&fogged, &mut state, &[action]);
        view_for(&fogged, &state, Color::Black)
    };
    assert_eq!(black_view_after("a1a1*ambush"), black_view_after("b1b1*ambush"));
    assert_eq!(black_view_after("a1a1*ambush"), black_view_after("e1d1"));
}

#[test]
fn sliding_into_a_hidden_piece_stops_short_and_reveals_it() {
    let variant = rooks();
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush", "e8e7", "a1a4"]);
    let event = state.apply(&variant, &mv("a8a1")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("a5"), Some(sq("a4"))));
    assert_eq!(event.captured, None);
    assert_eq!((state.ply, state.to_move), (4, Color::White), "the turn is used up");
    assert!(!state.board.get(sq("a4")).unwrap().hidden);

    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(black.my_last_move, Some(mv("a8a1")));
    assert_eq!(
        black.collision,
        Some(Collision {
            landed: sq("a5"),
            blocker: sq("a4")
        })
    );
    assert_eq!(cell(&black, "a5"), &piece(Color::Black, "rook", false));
    assert_eq!(cell(&black, "a4"), &piece(Color::White, "rook", false));
    assert_eq!(cell(&black, "a8"), &ViewCell::Empty);

    // White watched an ordinary rook move that ended on a5.
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(white.opponent_last_move, Some(mv("a8a5")));
    assert_eq!(white.collision, None);
}

#[test]
fn landing_on_a_hidden_piece_captures_it() {
    let variant = rooks();
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush", "e8e7", "a1a4"]);
    let event = state.apply(&variant, &mv("a8a4")).unwrap();
    assert!(event.captured.is_some_and(|captured| captured.hidden));
    assert_eq!((event.landed, event.revealed), (sq("a4"), None));
    assert_eq!(view_for(&variant, &state, Color::Black).collision, None);
    assert_eq!(state.board.get(sq("a4")).unwrap().color, Color::Black);

    // A knight jumping onto a concealed bishop takes it as well.
    let variant = custom_ambush(false, 1, &["7k", "8", "8", "8", "8", "2b5", "8", "1N5K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1g1", "c3c3*ambush"]);
    assert_eq!(cell(&view_for(&variant, &state, Color::White), "c3"), &ViewCell::Empty);
    let event = state.apply(&variant, &mv("b1c3")).unwrap();
    assert!(event.captured.is_some());
}

#[test]
fn a_pawn_push_cannot_capture_and_is_cut_short() {
    let variant = custom_ambush(false, 1, &["k7", "8", "8", "6n1", "8", "8", "4P3", "6K1"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["g1h1", "g5g5*ambush", "h1g1", "g5e4"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "e4"), &ViewCell::Empty);
    assert!(white.legal_moves.contains(&mv("e2e4")));

    let event = state.apply(&variant, &mv("e2e4")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("e3"), Some(sq("e4"))));
    assert_eq!(
        state.en_passant, None,
        "a cut-short double step leaves no en passant square"
    );
    let pawn = state.board.get(sq("e3")).unwrap();
    assert!(pawn.moved);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "e4"), &piece(Color::Black, "knight", false));
    assert_eq!(
        white.collision,
        Some(Collision {
            landed: sq("e3"),
            blocker: sq("e4")
        })
    );
}

#[test]
fn a_piece_that_detects_nothing_can_be_stopped_where_it_stands() {
    // Shipped pieces all notice a hidden neighbour, so their first step is never blocked
    // unseen. A piece with detect = 0 can walk straight into one.
    let mut pieces = piece_defs();
    pieces.iter_mut().find(|piece| piece.id == "pawn").unwrap().detect = 0;
    let mut def = custom_def(8, false, &["7k", "8", "8", "8", "8", "7r", "4P3", "K7"]);
    def.ambush = Some(chess_core::AmbushRules { max_hidden: 1 });
    let variant = Variant::build(&def, &pieces, &common::tile_defs()).unwrap();
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1b1", "h3h3*ambush", "b1a1", "h3e3"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "e3"), &ViewCell::Empty);
    assert!(white.legal_moves.contains(&mv("e2e3")));
    assert!(white.legal_moves.contains(&mv("e2e4")));

    let event = state.apply(&variant, &mv("e2e4")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("e2"), Some(sq("e3"))));
    assert!(
        !state.board.get(sq("e2")).unwrap().moved,
        "the pawn never left its square"
    );
    assert_eq!((state.ply, state.to_move), (5, Color::Black));
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "e3"), &piece(Color::Black, "rook", false));
    assert_eq!(
        white.collision,
        Some(Collision {
            landed: sq("e2"),
            blocker: sq("e3")
        })
    );
}

#[test]
fn castling_into_a_hidden_piece_does_not_happen() {
    let variant = custom_ambush(false, 1, &["4k3", "8", "8", "8", "8", "1n6", "7P", "R3K3"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h2h3", "b3b3*ambush", "h3h4", "b3c1"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        cell(&white, "c1"),
        &ViewCell::Empty,
        "c1 is two squares from both white pieces"
    );
    assert!(white.legal_moves.contains(&mv("e1c1")));

    let event = state.apply(&variant, &mv("e1c1")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("e1"), Some(sq("c1"))));
    let king = state.board.get(sq("e1")).unwrap();
    let rook = state.board.get(sq("a1")).unwrap();
    assert!(
        !king.moved && !rook.moved,
        "nothing moved, so the right to castle remains"
    );
    assert_eq!(state.to_move, Color::Black);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.collision,
        Some(Collision {
            landed: sq("e1"),
            blocker: sq("c1")
        })
    );
    assert_eq!(cell(&white, "c1"), &piece(Color::Black, "knight", false));
    // Black saw no piece move.
    assert_eq!(view_for(&variant, &state, Color::Black).opponent_last_move, None);
}

#[test]
fn neighbours_detect_a_hidden_piece_and_scouts_see_further() {
    let variant = custom_ambush(false, 1, &["r6k", "8", "8", "8", "8", "8", "8", "R6K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1g1", "a8a8*ambush", "a1a6", "h8g8"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "a8"), &ViewCell::Empty, "two squares away is too far");
    assert!(white.legal_moves.contains(&mv("a6a8")));

    play(&variant, &mut state, &["a6a7", "g8h8"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "a8"), &piece(Color::Black, "rook", true));
    assert!(white.legal_moves.contains(&mv("a7a8")));

    // Stepping away loses sight of it again: the piece is still in ambush.
    play(&variant, &mut state, &["a7a2", "h8g8"]);
    assert_eq!(cell(&view_for(&variant, &state, Color::White), "a8"), &ViewCell::Empty);

    let variant = custom_ambush(false, 1, &["r6k", "8", "8", "8", "8", "8", "8", "S6K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a3", "a8a8*ambush", "a3a5", "h8g8"]);
    assert_eq!(cell(&view_for(&variant, &state, Color::White), "a8"), &ViewCell::Empty);
    play(&variant, &mut state, &["a5a6", "g8h8"]);
    assert_eq!(
        cell(&view_for(&variant, &state, Color::White), "a8"),
        &piece(Color::Black, "rook", true),
        "a scout notices it from two squares away"
    );
}

#[test]
fn a_hidden_piece_is_transparent_under_fog() {
    // Without ambush White sees the knight on a5 and nothing behind it.
    let variant = custom_ambush(true, 1, &["7k", "8", "8", "n7", "8", "8", "8", "R6K"]);
    let mut state = GameState::new(&variant);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "a5"), &piece(Color::Black, "knight", false));
    assert_eq!(cell(&white, "a6"), &ViewCell::Fog);

    // Once it hides, the file looks open all the way: fog behind it would give it away.
    play(&variant, &mut state, &["h1g1", "a5a5*ambush"]);
    let white = view_for(&variant, &state, Color::White);
    for square in ["a5", "a6", "a7", "a8"] {
        assert_eq!(cell(&white, square), &ViewCell::Empty, "{square}");
    }
    assert!(white.legal_moves.contains(&mv("a1a8")));
    assert_eq!(white.opponent_last_move, None);

    play(&variant, &mut state, &["a1a8"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "a4"), &piece(Color::White, "rook", false));
    assert_eq!(cell(&white, "a5"), &piece(Color::Black, "knight", false));
    assert_eq!(cell(&white, "a6"), &ViewCell::Fog);
}

#[test]
fn capturing_ends_the_ambush() {
    let variant = custom_ambush(false, 1, &["r6k", "8", "8", "8", "8", "8", "8", "R6K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush", "h8g8", "a1a8"]);
    assert!(!state.board.get(sq("a8")).unwrap().hidden);
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(cell(&black, "a8"), &piece(Color::White, "rook", false));
    assert_eq!(
        black.opponent_last_move, None,
        "where the piece came from stays unknown"
    );
    // With nothing in ambush any more, White may hide a piece again.
    play(&variant, &mut state, &["g8h8"]);
    assert_eq!(actions(&view_for(&variant, &state, Color::White)), ["a8a8*ambush"]);
}

#[test]
fn bad_actions_are_rejected() {
    let plain = variant("fog");
    let mut state = GameState::new(&plain);
    let error = state.apply(&plain, &mv("a1a1*ambush")).unwrap_err().to_string();
    assert!(error.contains("no ambush"), "unexpected message: {error}");
    assert!(state.legal_moves(&plain).iter().all(|mv| mv.action.is_none()));

    let variant = custom_ambush(false, 1, &["r3k3", "8", "8", "8", "8", "8", "7P", "R3K3"]);
    let mut state = GameState::new(&variant);
    for (text, expected) in [
        ("e1e1*ambush", "royal"),
        ("a1a1*fireball", "unknown action"),
        ("a1a2*ambush", "same square"),
        ("a1a1=queen*ambush", "same square"),
        ("a8a8*ambush", "not yours"),
        ("c3c3*ambush", "no piece"),
    ] {
        match state.apply(&variant, &mv(text)) {
            Err(CoreError::IllegalMove(message)) => {
                assert!(message.contains(expected), "{text}: unexpected message: {message}");
            }
            other => panic!("{text} should be illegal, got {other:?}"),
        }
    }
    assert_eq!(state.ply, 0);

    play(&variant, &mut state, &["a1a1*ambush", "e8e7"]);
    let error = state.apply(&variant, &mv("a1a1*ambush")).unwrap_err().to_string();
    assert!(error.contains("already in ambush"), "unexpected message: {error}");
    let error = state.apply(&variant, &mv("h2h2*ambush")).unwrap_err().to_string();
    assert!(error.contains("already have 1"), "unexpected message: {error}");

    // Two pieces may hide when the variant says so.
    let variant = custom_ambush(false, 2, &["r3k3", "8", "8", "8", "8", "8", "7P", "R3K3"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush", "e8e7", "h2h2*ambush", "e7e8"]);
    assert!(actions(&view_for(&variant, &state, Color::White)).is_empty());
}

#[test]
fn ambush_data_is_validated() {
    let pieces = piece_defs();
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.ambush = Some(chess_core::AmbushRules { max_hidden: 0 });
    let error = Variant::build(&def, &pieces, &common::tile_defs())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("max_hidden must be at least 1"),
        "unexpected message: {error}"
    );

    def.ambush = Some(chess_core::AmbushRules { max_hidden: 1 });
    def.win = "checkmate".to_string();
    let error = Variant::build(&def, &pieces, &common::tile_defs())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("[ambush] cannot be combined"),
        "unexpected message: {error}"
    );

    let text = r#"
id = "x"
name = "X"
description = "d"
width = 8
height = 1
pieces = ["king"]
fog = false
win = "capture_royal"
setup = ["k6K"]

[ambush]
max_hidden = 1
radius = 3
"#;
    assert!(matches!(VariantDef::from_toml(text), Err(CoreError::Parse { .. })));

    let scout = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/pieces/scout.toml"));
    assert_eq!(PieceDef::from_toml(scout).unwrap().detect, 2);
    let error = PieceDef::from_toml(&scout.replace("detect = 2", "detect = 17"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("detect = 17"), "unexpected message: {error}");
    assert_eq!(pieces.iter().find(|piece| piece.id == "rook").unwrap().detect, 1);
}

#[test]
fn a_finished_game_shows_the_hidden_pieces() {
    let variant = rooks();
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a1*ambush", "e8e7"]);
    state.resign(&variant, Color::White).unwrap();
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(cell(&black, "a1"), &piece(Color::White, "rook", true));
}

/// True when `viewer` has a piece within its detection range of `target`.
fn detected(variant: &Variant, state: &GameState, target: chess_core::Square, viewer: Color) -> bool {
    state.board.pieces().any(|(square, piece)| {
        let range = variant.kind(piece.kind).detect;
        piece.color == viewer
            && square.file.abs_diff(target.file) <= range
            && square.rank.abs_diff(target.rank) <= range
    })
}

#[test]
fn random_ambush_games_never_show_a_concealed_piece() {
    let variant = variant("ambush-fog");
    let (mut ambushes, mut collisions) = (0, 0);
    for seed in 0..40 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() {
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, viewer);
                assert_eq!(view.opponent_last_move, None);
                for (square, piece) in state.board.pieces() {
                    let concealed =
                        piece.hidden && piece.color != viewer && !detected(&variant, &state, square, viewer);
                    if concealed {
                        let seen = &view.cells[state.board.index(square)];
                        assert!(
                            !matches!(seen, ViewCell::Piece { .. }),
                            "seed {seed}, ply {}: {viewer} sees the concealed piece on {square}",
                            state.ply
                        );
                    }
                }
            }
            // Every move offered to the side to move is accepted, whatever the truth is.
            let moves = view_for(&variant, &state, state.to_move).legal_moves;
            assert_eq!(moves, state.legal_moves(&variant));
            let choice = moves[rng.index(moves.len())].clone();
            let event = state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
            ambushes += usize::from(choice.action.is_some());
            collisions += usize::from(event.revealed.is_some());
        }
        // The end of the game lifts fog and ambush alike.
        assert_eq!(count_fog(&view_for(&variant, &state, Color::White)), 0);
    }
    assert!(ambushes > 0, "the random games should use the ambush action");
    assert!(collisions > 0, "the random games should run into hidden pieces");
}

#[test]
fn same_seed_gives_the_same_ambush_game() {
    let variant = variant("ambush-fog");
    let moves_of = |seed: u64| -> Vec<String> {
        common::random_game(&variant, seed)
            .history
            .iter()
            .map(|event| format!("{}>{}", event.mv, event.landed))
            .collect()
    };
    let first = moves_of(7);
    assert!(!first.is_empty());
    assert_eq!(first, moves_of(7));
    assert_ne!(first, moves_of(8));
}
