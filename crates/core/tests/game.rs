mod common;

use chess_core::{Color, CoreError, DrawReason, GameState, Move, Outcome, Rng, VariantDef, WinReason};
use common::{custom, custom_def, mv, piece_defs, play, random_game, sq, variant};

#[test]
fn capturing_the_king_wins() {
    let variant = custom(false, &["4k3", "8", "8", "8", "8", "8", "8", "4RK2"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("e1e8")).unwrap();
    assert!(event.captured.is_some());
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured
        })
    );
    assert!(state.legal_moves(&variant).is_empty());
    assert_eq!(state.apply(&variant, &mv("e8e7")), Err(CoreError::GameOver));
    assert_eq!(state.resign(&variant, Color::Black), Err(CoreError::GameOver));
}

#[test]
fn king_may_step_onto_an_attacked_square() {
    // The black rook on a2 covers the whole second rank; there is no check, so e1e2 is legal.
    let variant = custom(false, &["7k", "8", "8", "8", "8", "8", "r7", "4K3"]);
    let mut state = GameState::new(&variant);
    assert!(state.legal_moves(&variant).contains(&mv("e1e2")));
    state.apply(&variant, &mv("e1e2")).unwrap();
    assert!(state.outcome.is_none());
    // And Black may take it.
    state.apply(&variant, &mv("a2e2")).unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::RoyalCaptured
        })
    );
}

#[test]
fn black_cannot_move_first_and_bad_moves_are_rejected() {
    let variant = variant("fog");
    let mut state = GameState::new(&variant);
    for text in ["e7e5", "e2e5", "e3e4", "e1e2", "a1a8", "e2e4=queen"] {
        let result = state.apply(&variant, &mv(text));
        assert!(
            matches!(result, Err(CoreError::IllegalMove(_))),
            "{text} should be illegal, got {result:?}"
        );
    }
    assert_eq!(state.ply, 0);
    assert_eq!(state.to_move, Color::White);
    assert!(state.history.is_empty());

    play(&variant, &mut state, &["e2e4"]);
    assert_eq!((state.ply, state.to_move), (1, Color::Black));
    assert!(state.apply(&variant, &mv("d2d4")).is_err(), "White cannot move twice");
}

#[test]
fn moved_flag_is_set_on_the_first_move() {
    let variant = variant("open");
    let mut state = GameState::new(&variant);
    assert!(!state.board.get(sq("g1")).unwrap().moved);
    play(&variant, &mut state, &["g1f3"]);
    assert!(state.board.get(sq("f3")).unwrap().moved);
    assert!(!state.board.get(sq("b1")).unwrap().moved);
}

#[test]
fn resignation_gives_the_win_to_the_other_side() {
    let variant = variant("fog");
    let mut state = GameState::new(&variant);
    state.resign(&variant, Color::White).unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Resignation
        })
    );
    assert!(state.legal_moves(&variant).is_empty());
}

#[test]
fn random_games_between_two_kings_end() {
    let variant = custom(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    for seed in 0..20 {
        let state = random_game(&variant, seed);
        match state.outcome {
            Some(Outcome::Draw {
                reason: DrawReason::MoveLimit,
            }) => assert_eq!(state.ply, 300),
            Some(Outcome::Win {
                reason: WinReason::RoyalCaptured,
                ..
            }) => assert!(state.ply < 300),
            other => panic!("seed {seed}: unexpected outcome {other:?}"),
        }
    }
}

#[test]
fn move_limit_draws_the_game() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.max_plies = 2;
    let variant = chess_core::Variant::build(&def, &piece_defs(), &common::tile_defs()).unwrap();
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1e2"]);
    assert!(state.outcome.is_none());
    play(&variant, &mut state, &["e8e7"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::MoveLimit
        })
    );
}

#[test]
fn side_without_moves_draws() {
    // Black is boxed in by its own pieces: the king on a1 is surrounded by pawns, and every pawn
    // is blocked by a friendly piece or already on its last rank. After any white move Black has
    // nothing to play.
    let variant = custom(false, &["8", "8", "8", "8", "8", "p7", "pp5K", "kp6"]);
    let mut state = GameState::new(&variant);
    assert!(state.outcome.is_none());
    play(&variant, &mut state, &["h2h3"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::NoMoves
        })
    );
}

#[test]
fn same_seed_gives_the_same_game() {
    let variant = variant("fantasy-fog");
    let moves_of = |seed: u64| -> Vec<String> {
        random_game(&variant, seed)
            .history
            .iter()
            .map(|event| event.mv.to_string())
            .collect()
    };
    let first = moves_of(2026);
    assert!(!first.is_empty());
    assert_eq!(first, moves_of(2026));
    assert_ne!(first, moves_of(2027));
}

#[test]
fn unknown_win_condition_and_checkmate_under_fog_are_refused() {
    let text = |win: &str, fog: bool| {
        format!(
            r#"
id = "std"
name = "Standard"
description = "d"
width = 8
height = 1
pieces = ["king"]
fog = {fog}
win = "{win}"
setup = ["k6K"]
"#
        )
    };
    let build = |win: &str, fog: bool| {
        let def = VariantDef::from_toml(&text(win, fog)).unwrap();
        chess_core::Variant::build(&def, &piece_defs(), &common::tile_defs())
    };
    assert!(build("checkmate", false).is_ok());
    assert!(build("capture_royal", true).is_ok());
    let error = build("checkmate", true).unwrap_err().to_string();
    assert!(
        error.contains("cannot be combined with fog"),
        "unexpected message: {error}"
    );
    let error = build("atomic", false).unwrap_err().to_string();
    assert!(error.contains("unknown win condition"), "unexpected message: {error}");
}

#[test]
fn a_game_can_start_from_any_sane_board() {
    let variant = common::variant("standard");
    let start = GameState::new(&variant);
    let copy = GameState::from_board(&variant, start.board.clone(), Color::White, None, 0, 0, None).unwrap();
    assert_eq!(copy.legal_moves(&variant), start.legal_moves(&variant));
    // The ply decides where the move limit and the terrain schedule stand.
    let later = GameState::from_board(&variant, start.board.clone(), Color::Black, None, 7, 41, None).unwrap();
    assert_eq!((later.ply, later.to_move, later.halfmove_clock), (41, Color::Black, 7));

    let error = |board: chess_core::Board| {
        GameState::from_board(&variant, board, Color::White, None, 0, 0, None)
            .unwrap_err()
            .to_string()
    };
    assert!(error(chess_core::Board::empty(9, 8)).contains("9x8"));
    let mut no_black_king = start.board.clone();
    no_black_king.set(common::sq("e8"), None);
    assert!(error(no_black_king).contains("Black has no royal piece"));
    let mut bad_tile = start.board.clone();
    bad_tile.set_tile(common::sq("d4"), 3);
    assert!(error(bad_tile).contains("tile"));
}

#[test]
fn mobility_counts_every_move_on_the_board() {
    let variant = common::variant("standard");
    let state = GameState::new(&variant);
    // Each pawn: one square by its one-step rule and two by its two-step rule, which overlap and
    // are both counted. Then the four knight moves.
    assert_eq!(
        chess_core::movegen::mobility(&variant, &state.board, Color::White),
        8 + 16 + 4
    );
    let king_alone = common::custom(false, &["4k3", "8", "8", "8", "3K4", "8", "8", "8"]);
    let board = GameState::new(&king_alone).board;
    assert_eq!(chess_core::movegen::mobility(&king_alone, &board, Color::White), 8);
}

#[test]
fn threats_lists_the_moves_that_attack_a_square() {
    // The queen on h1 stands behind her own king on h4: a king move off the h-file opens the file
    // to h8, a move along it keeps it closed. The queen herself reaches h8 from a1 and from a8.
    let variant = common::custom(false, &["7k", "8", "8", "8", "7K", "8", "8", "7Q"]);
    let board = variant.initial_board();
    let (moves, threats) = chess_core::movegen::threats(&variant, &board, Color::White, sq("h8"));
    assert_eq!(moves, 16 + 5);
    let mut threats: Vec<String> = threats.iter().map(|(from, to)| format!("{from}{to}")).collect();
    threats.sort();
    assert_eq!(threats, ["h1a1", "h1a8", "h4g3", "h4g4", "h4g5"]);
    // None of the three moves of the black king attacks h1.
    assert_eq!(
        chess_core::movegen::threats(&variant, &board, Color::Black, sq("h1")),
        (3, Vec::new())
    );
}

#[test]
fn a_move_can_be_played_on_a_bare_board() {
    let variant = variant("standard");
    let mut board = variant.initial_board();
    let play_on = |board: &mut chess_core::Board, text: &str| chess_core::movegen::play(&variant, board, &mv(text));
    // The side to move does not matter on a bare board.
    assert_eq!(play_on(&mut board, "e2e4").unwrap(), None);
    assert_eq!(play_on(&mut board, "d7d5").unwrap(), None);
    let pawn = board.get(sq("e4")).unwrap();
    assert!(pawn.moved);
    let taken = play_on(&mut board, "e4d5").unwrap().unwrap();
    assert_eq!(
        (taken.color, variant.kind(taken.kind).id.as_str()),
        (Color::Black, "pawn")
    );
    assert_eq!(board.get(sq("d5")), Some(pawn));
    assert_eq!(board.get(sq("e4")), None);
    // Refused: a blocked rook, an action, a promotion the move does not have.
    let before = board.clone();
    assert!(play_on(&mut board, "a1a5").is_err());
    assert!(play_on(&mut board, "b1b1*ambush").is_err());
    assert!(play_on(&mut board, "g1f3=queen").is_err());
    assert_eq!(board, before);
}

/// `moves_to_try` is the list a search asks for: it leaves out the look at every move for check.
/// Whatever of it `apply` accepts is exactly the list of legal moves, in the same order.
#[test]
fn the_moves_to_try_are_the_legal_moves_and_those_apply_refuses() {
    let mut refused = 0;
    for id in [
        "standard",
        "xiangqi",
        "shogi",
        "crazyhouse",
        "janggi",
        "knightmate",
        "three-check",
        "makruk",
        "open",
        "checkers",
        "antichess",
        "fog",
    ] {
        let variant = variant(id);
        let mut rng = Rng::new(50);
        for _ in 0..3 {
            let mut state = GameState::lined_up(&variant);
            for _ in 0..60 {
                let legal = state.legal_moves(&variant);
                if state.outcome.is_some() || legal.is_empty() {
                    break;
                }
                let tried = state.moves_to_try(&variant);
                let accepted: Vec<Move> = tried
                    .iter()
                    .filter(|mv| state.clone().apply(&variant, mv).is_ok())
                    .cloned()
                    .collect();
                assert_eq!(accepted, legal, "{id} at ply {}", state.ply);
                refused += tried.len() - legal.len();
                // Where a capture is forced, which moves are legal decides the list.
                if variant.forced_capture {
                    assert_eq!(tried, legal, "{id}");
                }
                let mv = legal[rng.index(legal.len())].clone();
                state.apply(&variant, &mv).expect("a legal move");
            }
        }
    }
    assert!(
        refused > 50,
        "only {refused} moves were refused: the test saw too few checks"
    );
}
