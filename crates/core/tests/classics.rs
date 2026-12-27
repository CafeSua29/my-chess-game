//! Roadmap 22: rules of old and of chess variants: draughts without a king (`capture_all`,
//! `max_capture`), Benedict chess, the counting rule of makruk, and pieces reborn as new in Circe.

mod common;

use chess_core::{
    AmbushRules, Board, Color, Count, CountingDef, DrawReason, GameState, Move, Outcome, Piece, Rng, Setup, Square,
    Variant, ViewCell, WinReason, view_for,
};
use common::{build, build_error, cell, custom_def, mv, play, sq, variant, variant_def, variant_with_setup};

fn at(variant: &Variant, state: &GameState, square: &str) -> Option<(Color, String)> {
    state
        .board
        .get(sq(square))
        .map(|piece| (piece.color, variant.kind(piece.kind).id.clone()))
}

fn texts(variant: &Variant, state: &GameState) -> Vec<String> {
    let mut texts: Vec<String> = state.legal_moves(variant).iter().map(Move::to_string).collect();
    texts.sort();
    texts
}

fn refusal(variant: &Variant, state: &GameState, text: &str) -> String {
    let mut after = state.clone();
    let error = after.apply(variant, &mv(text)).expect_err("the move is illegal");
    assert_eq!(*state, after, "a refused move changes nothing");
    error.to_string()
}

fn win(winner: Color, reason: WinReason) -> Option<Outcome> {
    Some(Outcome::Win { winner, reason })
}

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

// --- Draughts ---

/// Every position the side to move can leave after a whole turn (a chain of captures counts as
/// one move, as it does in the published numbers).
fn whole_turns(variant: &Variant, state: &GameState) -> Vec<GameState> {
    let mut done: Vec<GameState> = Vec::new();
    let mut open = vec![state.clone()];
    while let Some(state) = open.pop() {
        for mv in state.legal_moves(variant) {
            let mut next = state.clone();
            next.apply(variant, &mv).expect("a generated move");
            if next.outcome.is_none() && next.pending.is_some() {
                open.push(next);
            } else if !done.iter().any(|other| other.board == next.board) {
                done.push(next);
            }
        }
    }
    done
}

fn turns_perft(variant: &Variant, state: &GameState, depth: u32) -> u64 {
    let turns = whole_turns(variant, state);
    if depth == 1 {
        return turns.len() as u64;
    }
    turns.iter().map(|next| turns_perft(variant, next, depth - 1)).sum()
}

#[test]
fn draughts_games_branch_as_published() {
    // Published counts of the first moves: 9, 81, 658, 4265, 27117, 167140 (international), and
    // 7, 49, 302, 1469, 7361, 36768, 179740 (English).
    let international = variant("draughts-10");
    let start = GameState::new(&international);
    for (depth, nodes) in (1..).zip([9, 81, 658, 4265, 27_117]) {
        assert_eq!(turns_perft(&international, &start, depth), nodes, "depth {depth}");
    }
    let english = variant("checkers");
    let start = GameState::new(&english);
    for (depth, nodes) in (1..).zip([7, 49, 302, 1469, 7361, 36_768]) {
        assert_eq!(turns_perft(&english, &start, depth), nodes, "depth {depth}");
    }
}

#[test]
fn the_capture_that_takes_the_most_pieces_must_be_played() {
    let variant = variant("draughts-10");
    let state = position(
        &variant,
        Color::White,
        &[
            ("e5", Color::White, "draughts_man"),
            // One to the left, two in a row to the right.
            ("d6", Color::Black, "draughts_man"),
            ("f6", Color::Black, "draughts_man"),
            ("h8", Color::Black, "draughts_man"),
            ("a9", Color::Black, "draughts_man"),
        ],
    );
    assert_eq!(texts(&variant, &state), ["e5g7"]);
    assert!(refusal(&variant, &state, "e5c7").contains("takes more pieces"));
    let mut state = state;
    play(&variant, &mut state, &["e5g7"]);
    assert_eq!(state.struck, [sq("f6")]);
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(
        view.continuation.map(|go| (go.chain, go.struck)),
        Some((true, vec![sq("f6")]))
    );
    play(&variant, &mut state, &["g7i9"]);
    assert!(state.struck.is_empty() && state.to_move == Color::Black);
    // A flying king takes two in one line with one leap; it counts them both.
    let state = position(
        &variant,
        Color::White,
        &[
            ("a1", Color::White, "flying_king"),
            ("c3", Color::Black, "draughts_man"),
            ("f6", Color::Black, "draughts_man"),
            ("j10", Color::Black, "draughts_man"),
        ],
    );
    let mut state = state;
    let moves = texts(&variant, &state);
    assert!(
        moves.contains(&"a1g7".to_string()) && moves.contains(&"a1d4".to_string()) && moves.len() == 5,
        "{moves:?}"
    );
    play(&variant, &mut state, &["a1h8"]);
    assert_eq!(state.board.pieces().count(), 2, "both are gone");
}

#[test]
fn a_piece_taken_in_a_chain_is_in_the_way_until_the_chain_is_over() {
    // The king takes c5, b8 and f8, and would go back over c5 if the piece were gone already.
    let variant = variant("draughts-10");
    let mut state = position(
        &variant,
        Color::White,
        &[
            ("c3", Color::White, "draughts_man"),
            ("d4", Color::Black, "draughts_man"),
            ("d6", Color::Black, "draughts_man"),
            ("b6", Color::Black, "draughts_man"),
            ("b4", Color::Black, "draughts_man"),
            ("j10", Color::Black, "draughts_man"),
        ],
    );
    play(&variant, &mut state, &["c3e5", "e5c7", "c7a5", "a5c3"]);
    assert_eq!(state.to_move, Color::Black, "round the square once, not twice");
    assert_eq!(state.board.pieces().count(), 2);
}

#[test]
fn a_man_only_becomes_a_king_where_its_move_ends() {
    let international = variant("draughts-10");
    // It jumps onto the last rank and back out of it: still a man.
    let mut state = position(
        &international,
        Color::White,
        &[
            ("d8", Color::White, "draughts_man"),
            ("e9", Color::Black, "draughts_man"),
            ("g9", Color::Black, "draughts_man"),
            ("a1", Color::Black, "flying_king"),
        ],
    );
    assert_eq!(
        texts(&international, &state),
        ["d8f10"],
        "no choice of piece on the way"
    );
    play(&international, &mut state, &["d8f10", "f10h8"]);
    assert_eq!(
        at(&international, &state, "h8"),
        Some((Color::White, "draughts_man".to_string()))
    );
    // In checkers the crowned man stops there.
    let english = variant("checkers");
    let mut state = position(
        &english,
        Color::White,
        &[
            ("c6", Color::White, "english_man"),
            ("d7", Color::Black, "english_man"),
            ("f7", Color::Black, "english_man"),
        ],
    );
    play(&english, &mut state, &["c6e8=english_king"]);
    assert_eq!(state.to_move, Color::Black);
    assert_eq!(
        at(&english, &state, "e8"),
        Some((Color::White, "english_king".to_string()))
    );
}

#[test]
fn a_draughts_game_ends_when_a_side_has_no_piece_or_no_move() {
    let variant = variant("checkers");
    let mut state = position(
        &variant,
        Color::White,
        &[("c3", Color::White, "english_man"), ("d4", Color::Black, "english_man")],
    );
    play(&variant, &mut state, &["c3e5"]);
    assert_eq!(state.outcome, win(Color::White, WinReason::AllCaptured));
    // Black's only man is stopped by two of White's: Black cannot move and loses.
    let mut state = position(
        &variant,
        Color::White,
        &[
            ("a5", Color::Black, "english_man"),
            ("b4", Color::White, "english_man"),
            ("c1", Color::White, "english_man"),
            ("b2", Color::White, "english_man"),
            ("d2", Color::White, "english_man"),
        ],
    );
    play(&variant, &mut state, &["d2c3"]);
    assert_eq!(state.outcome, win(Color::White, WinReason::Stalemate));
    // Kings walking about end by repetition, since nobody makes progress.
    let mut state = position(
        &variant,
        Color::White,
        &[
            ("a1", Color::White, "english_king"),
            ("h8", Color::Black, "english_king"),
        ],
    );
    for _ in 0..2 {
        play(&variant, &mut state, &["a1b2", "h8g7", "b2a1", "g7h8"]);
    }
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Repetition
        })
    );
}

#[test]
fn capture_all_and_max_capture_refuse_what_they_do_not_go_with() {
    let mut def = variant_def("checkers");
    def.fog = true;
    assert!(build_error(&def).contains("fog"));
    let mut def = variant_def("open");
    def.win = "capture_all".to_string();
    assert!(build_error(&def).contains("'king' is royal"));
    let mut def = variant_def("checkers");
    def.setup = ["1m1m1m1m", "8", "8", "8", "8", "8", "8", "8"]
        .map(str::to_string)
        .to_vec();
    let error = build_error(&def);
    assert!(error.contains("has no piece in the setup"), "{error}");
    let mut def = variant_def("checkers-10");
    def.max_capture = true;
    build(&def);
    def.chain_captures = false;
    assert!(build_error(&def).contains("chain_captures"));
    let mut def = variant_def("checkers-10");
    def.max_capture = true;
    def.fog = true;
    assert!(build_error(&def).contains("max_capture"));
}

// --- Benedict ---

fn benedict(fog: bool, setup: &[&str]) -> Variant {
    let mut def = custom_def(8, fog, setup);
    def.benedict = true;
    build(&def)
}

#[test]
fn in_benedict_chess_a_moved_piece_turns_what_it_attacks() {
    let variant = benedict(false, &["4k3", "8", "8", "r2p3n", "8", "8", "8", "3RK3"]);
    let mut state = GameState::new(&variant);
    // The rook may come next to the pawn, not take it.
    assert!(!texts(&variant, &state).contains(&"d1d5".to_string()));
    assert!(refusal(&variant, &state, "d1d5").contains("nothing is captured"));
    let event = state.apply(&variant, &mv("d1d4")).expect("a legal move");
    let turned: Vec<Square> = event.turned.iter().map(|(square, _)| *square).collect();
    assert_eq!(turned, [sq("d5")]);
    assert_eq!(at(&variant, &state, "d5"), Some((Color::White, "pawn".to_string())));
    assert_eq!(state.board.pieces().count(), 6, "nothing left the board");
    // Black sees where a piece of its own changed sides.
    assert_eq!(view_for(&variant, &state, Color::Black).lost, [sq("d5")]);
    // The turned pawn turned nothing, and Black's rook gets it back along the rank.
    play(&variant, &mut state, &["a5b5"]);
    assert_eq!(at(&variant, &state, "d5"), Some((Color::Black, "pawn".to_string())));
}

#[test]
fn turning_the_king_wins_a_game_of_benedict() {
    let variant = variant("benedict");
    let mut state = GameState::new(&variant);
    // No pawn attacks anything on its way, and the queen's check is the end of the game.
    play(&variant, &mut state, &["e2e3", "f7f6", "d1h5"]);
    assert_eq!(at(&variant, &state, "e8"), Some((Color::White, "king".to_string())));
    assert_eq!(state.outcome, win(Color::White, WinReason::RoyalCaptured));
}

#[test]
fn a_concealed_piece_stops_a_benedict_move_that_would_take_it() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "3n4", "8", "8", "8", "3RK3"]);
    def.benedict = true;
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    let variant = build(&def);
    let mut state = GameState::from_setup(&variant, Setup::new(variant.initial_board(), Color::Black)).expect("valid");
    play(&variant, &mut state, &["d5d5*ambush"]);
    assert!(
        texts(&variant, &state).contains(&"d1d5".to_string()),
        "White sees nothing there"
    );
    let event = state.apply(&variant, &mv("d1d5")).expect("it is tried");
    assert_eq!((event.landed, event.revealed), (sq("d1"), Some(sq("d5"))));
    assert!(event.turned.is_empty() && event.captured.is_none());
    assert_eq!(at(&variant, &state, "d5"), Some((Color::Black, "knight".to_string())));
    let view = view_for(&variant, &state, Color::White);
    assert!(matches!(cell(&view, "d5"), ViewCell::Piece { .. }));
}

#[test]
fn random_benedict_games_never_take_a_piece() {
    for fog in [false, true] {
        let mut def = variant_def("benedict");
        def.fog = fog;
        let variant = build(&def);
        let mut turned = 0;
        for seed in 0..10 {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            while state.outcome.is_none() {
                let moves = view_for(&variant, &state, state.to_move).legal_moves;
                let choice = moves[rng.index(moves.len())].clone();
                let event = state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
                assert_eq!(event.captured, None);
                assert_eq!(state.board.pieces().count(), 32);
                turned += event.turned.len();
            }
        }
        assert!(turned > 20, "only {turned} pieces turned");
    }
}

#[test]
fn benedict_refuses_the_rules_about_captures() {
    let base = || {
        let mut def = variant_def("open");
        def.benedict = true;
        def
    };
    build(&base());
    let mut def = base();
    def.win = "checkmate".to_string();
    assert!(build_error(&def).contains("capture_royal"));
    let mut def = base();
    def.atomic = 1;
    assert!(build_error(&def).contains("atomic"));
    let mut def = base();
    def.forced_capture = true;
    assert!(build_error(&def).contains("forced_capture"));
    let mut def = base();
    def.circe = true;
    assert!(build_error(&def).contains("circe"));
    let mut def = base();
    def.drops = Some(chess_core::DropDef::default());
    assert!(build_error(&def).contains("[drops]"));
}

// --- The counting rule of makruk ---

#[test]
fn the_weaker_side_counts_once_the_pawns_are_gone() {
    let variant = variant("makruk");
    assert_eq!(GameState::new(&variant).count, None, "there are pawns");
    let white = Color::White;
    let black = Color::Black;
    // Material: White has a rook more.
    let mut state = position(
        &variant,
        white,
        &[
            ("a1", white, "shah"),
            ("b1", white, "rukh"),
            ("h8", black, "shah"),
            ("g8", black, "knight"),
        ],
    );
    let count = |state: &GameState| {
        state
            .count
            .map(|count| (count.color, count.count, count.limit, count.bare))
    };
    assert_eq!(count(&state), Some((black, 0, 64, false)));
    play(&variant, &mut state, &["b1c1"]);
    assert_eq!(count(&state), Some((black, 0, 64, false)), "White's moves do not count");
    play(&variant, &mut state, &["g8e7"]);
    assert_eq!(count(&state), Some((black, 1, 64, false)));
    let view = view_for(&variant, &state, white);
    assert_eq!(
        view.count,
        Some(Count {
            color: black,
            count: 1,
            limit: 64,
            bare: false
        })
    );
    // The knight falls: the bare king counts from the three pieces left, up to 16 against a rook.
    play(&variant, &mut state, &["c1c7", "h8g8", "c7e7"]);
    assert_eq!(count(&state), Some((black, 3, 16, true)));
    for step in 4..=16 {
        // The rook stands still far away, the kings walk.
        let (king, back) = if step % 2 == 0 {
            ("g8h8", "a1a2")
        } else {
            ("h8g8", "a2a1")
        };
        // Walking in a circle is also a repetition, so the third rook square breaks it up.
        play(&variant, &mut state, &[king]);
        assert_eq!(count(&state), Some((black, step, 16, true)));
        if state.outcome.is_some() {
            break;
        }
        let rook = [
            "e7e6", "e6e5", "e5e4", "e4e3", "e3d3", "d3d4", "d4d5", "d5d6", "d6c6", "c6c5", "c5c4", "c4c3", "c3b3",
        ];
        let _ = back;
        play(&variant, &mut state, &[rook[usize::try_from(step - 4).expect("small")]]);
        assert_eq!(state.outcome, None, "move {step} of 16");
    }
    play(&variant, &mut state, &["h8g8"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Counting
        }),
        "the seventeenth move"
    );
}

#[test]
fn the_limit_follows_the_strongest_pieces() {
    let variant = variant("makruk");
    let limit = |pieces: &[&str]| {
        let squares = ["a1", "b1", "c1", "d1"];
        let mut all = vec![("h8", Color::Black, "shah"), ("a4", Color::White, "shah")];
        all.extend(
            pieces
                .iter()
                .zip(squares)
                .map(|(piece, square)| (square, Color::White, *piece)),
        );
        let count = position(&variant, Color::White, &all)
            .count
            .expect("Black has a bare king");
        assert!(count.bare && count.color == Color::Black);
        (count.count, count.limit)
    };
    assert_eq!(limit(&["rukh", "rukh"]), (4, 8));
    assert_eq!(limit(&["rukh", "khon", "khon"]), (5, 16));
    assert_eq!(limit(&["khon", "khon"]), (4, 22));
    assert_eq!(limit(&["khon", "knight", "knight"]), (5, 32));
    assert_eq!(limit(&["khon"]), (3, 44));
    assert_eq!(limit(&["knight"]), (3, 64));
    assert_eq!(limit(&["ferz", "ferz"]), (4, 64));
}

#[test]
fn counting_refuses_what_it_does_not_go_with() {
    let mut def = variant_def("makruk");
    def.win = "capture_royal".to_string();
    assert!(build_error(&def).contains("[counting]"));
    let mut def = variant_def("makruk");
    def.counting = Some(CountingDef::default());
    assert!(build_error(&def).contains("at least 1"));
    let mut def = variant_def("makruk");
    if let Some(counting) = &mut def.counting {
        counting.pieces.insert("wizard".to_string(), [1, 1]);
    }
    assert!(build_error(&def).contains("'wizard'"));
}

// --- Circe ---

#[test]
fn a_piece_reborn_in_circe_chess_is_as_good_as_new() {
    let variant = variant_with_setup("circe", &["4k3", "8", "8", "8", "8", "5b2", "4P3", "4K2R"]);
    let mut state = GameState::new(&variant);
    // The bishop takes the pawn, which comes back at once, unmoved... on the square of the bishop:
    // taken, so it is gone. The rook taken in its corner stays dead the same way.
    play(&variant, &mut state, &["h1h5", "f3h5"]);
    assert_eq!(at(&variant, &state, "h1"), Some((Color::White, "rook".to_string())));
    assert!(!state.board.get(sq("h1")).expect("the rook").moved);
    // It castles with the king that never moved.
    play(&variant, &mut state, &["e1g1"]);
    assert_eq!(at(&variant, &state, "f1"), Some((Color::White, "rook".to_string())));
    // A pawn reborn on its square may advance two squares again.
    let circe = common::variant("circe");
    let mut state = GameState::new(&circe);
    play(&circe, &mut state, &["e2e4", "d7d5", "e4d5", "a7a6", "a2a3"]);
    assert_eq!(at(&circe, &state, "d7"), Some((Color::Black, "pawn".to_string())));
    assert!(
        refusal(&circe, &state, "d7d5").contains("cannot move there"),
        "the way is shut"
    );
    play(&circe, &mut state, &["c7c6", "d5c6", "d7d5"]);
}
