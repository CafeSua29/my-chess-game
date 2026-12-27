//! Roadmap 21: the new skills of the legion pieces (`approaches`, `coordinates`, `pushes`,
//! `cloaks`, `copies = "victims"`, long leaps with `multi`) and the new rules of a variant
//! (`andernach`, `circe`, `moves_by_side`, `progressive`, `checks_to_win`), with the proofs that
//! the fog keeps its secrets.

mod common;

use std::collections::BTreeMap;

use chess_core::{Color, GameState, Outcome, Rng, Square, Variant, VariantDef, ViewCell, WinReason, view_for};
use common::{build, build_error, cell, custom_def, mv, piece_defs, play, sq, variant, variant_def};

/// Every piece of the tests with its letter.
const PIECES: [(&str, &str); 19] = [
    ("advancer", "A"),
    ("bishop", "B"),
    ("coordinator", "C"),
    ("behemoth", "E"),
    ("guardian", "G"),
    ("chameleon", "H"),
    ("immobilizer", "I"),
    ("king", "K"),
    ("long_leaper", "L"),
    ("mistweaver", "M"),
    ("knight", "N"),
    ("pawn", "P"),
    ("queen", "Q"),
    ("rook", "R"),
    ("smoke_rider", "S"),
    ("titan", "T"),
    ("withdrawer", "W"),
    ("pincer", "X"),
    ("undying", "Y"),
];

/// Pieces that hide their neighbours need fog: without it they are left out.
const CLOAKING: [&str; 2] = ["mistweaver", "smoke_rider"];

fn legion_def(fog: bool, setup: &[&str]) -> VariantDef {
    let pieces = PIECES.iter().filter(|(id, _)| fog || !CLOAKING.contains(id));
    VariantDef {
        id: "legion".to_string(),
        name: "Legion".to_string(),
        description: "Test position".to_string(),
        width: 8,
        height: u8::try_from(setup.len()).expect("test setups are small"),
        pieces: pieces.clone().map(|(id, _)| id.to_string()).collect(),
        symbols: pieces
            .map(|(id, letter)| (id.to_string(), letter.to_string()))
            .collect::<BTreeMap<_, _>>(),
        fog,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: setup.iter().map(|row| row.to_string()).collect(),
        ..VariantDef::default()
    }
}

/// An 8-file position with the pieces of [`PIECES`], rows from rank 8 down.
fn legion(fog: bool, setup: &[&str]) -> Variant {
    build(&legion_def(fog, setup))
}

fn rows(setup: &[&str]) -> Vec<String> {
    setup.iter().map(|row| row.to_string()).collect()
}

/// The kind and colour of the piece on `square`.
fn at(variant: &Variant, state: &GameState, square: &str) -> Option<(Color, String)> {
    state
        .board
        .get(sq(square))
        .map(|piece| (piece.color, variant.kind(piece.kind).id.clone()))
}

fn white(id: &str) -> Option<(Color, String)> {
    Some((Color::White, id.to_string()))
}

fn black(id: &str) -> Option<(Color, String)> {
    Some((Color::Black, id.to_string()))
}

/// The squares the piece on `from` may move to, sorted; actions left out.
fn moves_from(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut moves: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from) && mv.action.is_none())
        .map(|mv| mv.to.to_string())
        .collect();
    moves.sort();
    moves.dedup();
    moves
}

fn has(moves: &[String], square: &str) -> bool {
    moves.iter().any(|to| to == square)
}

fn wins(state: &GameState, winner: Color, reason: WinReason) -> bool {
    state.outcome == Some(Outcome::Win { winner, reason })
}

// --- Advancing ---

#[test]
fn the_advancer_takes_the_piece_right_in_front_of_where_it_stops() {
    // Advancer d4; a black rook on d7 and a knight on g7.
    let variant = legion(false, &["4k3", "3r2n1", "8", "8", "3A4", "8", "8", "K7"]);
    let state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d4");
    assert!(
        has(&reach, "d6") && !has(&reach, "d7"),
        "it never captures by landing: {reach:?}"
    );
    // Stopping short of the square in front of the rook takes nothing.
    let mut short = state.clone();
    play(&variant, &mut short, &["d4d5"]);
    assert_eq!(at(&variant, &short, "d7"), black("rook"));
    // Straight up to d6: the rook in front is taken.
    let mut up = state.clone();
    let event = up.apply(&variant, &mv("d4d6")).unwrap();
    assert_eq!(at(&variant, &up, "d7"), None);
    assert_eq!(event.captured, None);
    assert_eq!(event.destroyed.len(), 1);
    assert_eq!(event.destroyed[0].0, sq("d7"));
    // Diagonally to f6: the knight on g7 is taken.
    let mut diagonal = state;
    play(&variant, &mut diagonal, &["d4f6"]);
    assert_eq!(at(&variant, &diagonal, "g7"), None);
    assert_eq!(at(&variant, &diagonal, "d7"), black("rook"));
}

#[test]
fn an_advance_respects_protection_and_may_take_the_king() {
    // A guardian next to the rook, or an undying piece: nothing is taken.
    for setup in [
        ["4k3", "2gr4", "8", "8", "3A4", "8", "8", "K7"],
        ["4k3", "3y4", "8", "8", "3A4", "8", "8", "K7"],
    ] {
        let variant = legion(false, &setup);
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["d4d6"]);
        assert!(at(&variant, &state, "d7").is_some(), "{setup:?}");
    }
    let variant = legion(false, &["8", "3k4", "8", "8", "3A4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d6"]);
    assert!(
        wins(&state, Color::White, WinReason::RoyalCaptured),
        "{:?}",
        state.outcome
    );
}

// --- Coordinating ---

#[test]
fn the_coordinator_takes_on_the_corners_of_its_rectangle_with_the_king() {
    // Coordinator c3, white king e1; a black bishop on c1 and a knight on e6.
    let variant = legion(false, &["k7", "8", "4n3", "8", "8", "2C5", "8", "2b1K3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("c3c6")).unwrap();
    assert_eq!(at(&variant, &state, "c1"), None);
    assert_eq!(at(&variant, &state, "e6"), None);
    assert_eq!(at(&variant, &state, "c6"), white("coordinator"));
    let mut taken: Vec<Square> = event.destroyed.iter().map(|(square, _)| *square).collect();
    taken.sort_by_key(|square| (square.rank, square.file));
    assert_eq!(taken, [sq("c1"), sq("e6")]);
    // A move elsewhere leaves them alone: c3 to b3 makes the corners b1 and e3.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["c3b3"]);
    assert_eq!(
        (at(&variant, &state, "c1"), at(&variant, &state, "e6")),
        (black("bishop"), black("knight"))
    );
}

// --- Pushing ---

#[test]
fn the_behemoth_pushes_back_what_it_captures_when_there_is_room() {
    let variant = legion(false, &["4k3", "8", "8", "r7", "8", "8", "8", "E3K3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1a5")).unwrap();
    assert_eq!(at(&variant, &state, "a5"), white("behemoth"));
    assert_eq!(at(&variant, &state, "a6"), black("rook"), "pushed one square on");
    assert!(
        event
            .pushed
            .iter()
            .any(|push| push.from == sq("a5") && push.to == Some(sq("a6")))
    );
    assert!(event.destroyed.is_empty());

    // No room behind (a piece, or the edge of the board): the piece dies.
    for setup in [
        ["4k3", "8", "p7", "r7", "8", "8", "8", "E3K3"],
        ["r3k3", "8", "8", "8", "8", "8", "8", "E3K3"],
    ] {
        let variant = legion(false, &setup);
        let mut state = GameState::new(&variant);
        let target = if setup[0].starts_with('r') { "a1a8" } else { "a1a5" };
        play(&variant, &mut state, &[target]);
        let rooks = state
            .board
            .pieces()
            .filter(|(_, piece)| variant.kind(piece.kind).id == "rook")
            .count();
        assert_eq!(rooks, 0, "{setup:?}");
    }
    // A royal piece is never pushed: it is captured.
    let variant = legion(false, &["4k3", "8", "8", "8", "8", "8", "8", "K3T3"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1e8"]);
    assert!(
        wins(&state, Color::White, WinReason::RoyalCaptured),
        "{:?}",
        state.outcome
    );
}

#[test]
fn a_piece_pushed_by_the_warhorse_needs_a_straight_step() {
    // A black warhorse on d3, a black rook on c2, a white warhorse on c1.
    let mut def = legion_def(false, &["4k3", "8", "8", "8", "8", "3o4", "2r5", "K1O5"]);
    def.pieces.push("warhorse".to_string());
    def.symbols.insert("warhorse".to_string(), "O".to_string());
    let variant = build(&def);
    // A knight's leap onto d3: no push, the piece there dies.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["c1d3"]);
    assert_eq!(at(&variant, &state, "d3"), white("warhorse"));
    let black_horses = state
        .board
        .pieces()
        .filter(|(_, piece)| piece.color == Color::Black && variant.kind(piece.kind).id == "warhorse")
        .count();
    assert_eq!(black_horses, 0);
    // A step up onto c2: the rook goes on to c3.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["c1c2"]);
    assert_eq!(at(&variant, &state, "c3"), black("rook"));
}

// --- Long leaps ---

#[test]
fn the_long_leaper_jumps_every_enemy_piece_with_room_behind_it() {
    // Long leaper d1; a black knight on d4 and a pawn on d6.
    let variant = legion(false, &["4k3", "8", "3p4", "8", "3n4", "8", "8", "K2L4"]);
    let state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d1");
    for square in ["d2", "d3", "d5", "d7", "d8"] {
        assert!(has(&reach, square), "{square}: {reach:?}");
    }
    assert!(!has(&reach, "d4") && !has(&reach, "d6"), "{reach:?}");
    let mut far = state.clone();
    let event = far.apply(&variant, &mv("d1d8")).unwrap();
    assert_eq!(event.captured_on, Some(sq("d4")));
    assert_eq!((at(&variant, &far, "d4"), at(&variant, &far, "d6")), (None, None));
    assert_eq!(at(&variant, &far, "d8"), white("long_leaper"));
    // Landing between them takes only the first.
    let mut near = state;
    play(&variant, &mut near, &["d1d5"]);
    assert_eq!(at(&variant, &near, "d6"), black("pawn"));

    // Two pieces side by side cannot be jumped, nor can one of its own side.
    let variant = legion(false, &["4k3", "8", "8", "3p4", "3n4", "8", "8", "K2L4"]);
    let reach = moves_from(&variant, &GameState::new(&variant), "d1");
    assert!(!has(&reach, "d6") && !has(&reach, "d5"), "{reach:?}");
    let variant = legion(false, &["4k3", "8", "8", "8", "3N4", "8", "8", "K2L4"]);
    let reach = moves_from(&variant, &GameState::new(&variant), "d1");
    assert!(!has(&reach, "d5"), "{reach:?}");
    // A guarded piece stops the leap there.
    let variant = legion(false, &["4k3", "8", "3p4", "4g3", "3n4", "8", "8", "K2L4"]);
    let reach = moves_from(&variant, &GameState::new(&variant), "d1");
    assert!(has(&reach, "d3") && !has(&reach, "d5"), "{reach:?}");
}

// --- The chameleon ---

#[test]
fn the_chameleon_takes_each_piece_the_way_that_piece_takes() {
    // Chameleon d4; a black knight on c6 and a rook on e6.
    let variant = legion(false, &["4k3", "8", "2n1r3", "8", "3H4", "8", "8", "K7"]);
    let state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d4");
    assert!(has(&reach, "c6"), "like a knight onto the knight: {reach:?}");
    assert!(!has(&reach, "e6"), "a rook could not reach e6: {reach:?}");
    // A rook straight ahead it takes like a rook.
    let variant = legion(false, &["4k3", "3r4", "8", "8", "3H4", "8", "8", "K7"]);
    let reach = moves_from(&variant, &GameState::new(&variant), "d4");
    assert!(has(&reach, "d7"), "{reach:?}");

    // A withdrawer it takes by withdrawing; a rook it does not.
    for (enemy, taken) in [("w", true), ("r", false)] {
        let row = format!("3{enemy}4");
        let variant = legion(false, &["4k3", "8", "8", &row, "3H4", "8", "8", "K7"]);
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["d4d1"]);
        assert_eq!(at(&variant, &state, "d5").is_none(), taken, "{enemy}");
    }
    // A long leaper it takes by leaping over it.
    let variant = legion(false, &["4k3", "8", "8", "3l4", "8", "8", "8", "K2H4"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d1d7"]);
    assert_eq!(at(&variant, &state, "d5"), None);
    // A coordinator it takes from the corner of its rectangle with its king.
    let variant = legion(false, &["4k3", "8", "8", "8", "c7", "8", "3H4", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d2d4"]);
    assert_eq!(
        at(&variant, &state, "a4"),
        None,
        "a4 is a corner of the rectangle d4-a1"
    );
}

#[test]
fn the_chameleon_and_the_immobilizer_freeze_each_other() {
    let variant = legion(false, &["4k3", "8", "8", "3i4", "3H4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    assert!(moves_from(&variant, &state, "d4").is_empty());
    play(&variant, &mut state, &["a1a2"]);
    assert!(moves_from(&variant, &state, "d5").is_empty());
}

// --- Smoke ---

#[test]
fn a_piece_next_to_a_friendly_smoke_caster_is_hidden_in_the_fog() {
    // A black mistweaver on d5 hides the knight on e5 from the rook on h5, which sees the square.
    let near = legion(true, &["4k3", "8", "8", "3mn2R", "8", "8", "8", "3QK3"]);
    let far = legion(true, &["n3k3", "8", "8", "3m3R", "8", "8", "8", "3QK3"]);
    let view = view_for(&near, &GameState::new(&near), Color::White);
    assert_eq!(view, view_for(&far, &GameState::new(&far), Color::White));
    assert_eq!(cell(&view, "e5"), &ViewCell::Empty);
    assert!(
        matches!(cell(&view, "d5"), ViewCell::Piece { .. }),
        "the smoke-caster itself shows"
    );
    assert!(view.legal_moves.contains(&mv("h5d5")));
    // The rook runs into the knight, stops next to it and finds it.
    let mut state = GameState::new(&near);
    let event = state.apply(&near, &mv("h5d5")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("f5"), Some(sq("e5"))));
    // Landing on it captures it.
    let mut state = GameState::new(&near);
    play(&near, &mut state, &["h5e5"]);
    assert_eq!(at(&near, &state, "e5"), white("rook"));

    // Black sees its own pieces; a royal piece and the enemy's pieces get no cover.
    let mixed = legion(true, &["8", "8", "8", "3mkR2", "8", "8", "8", "3QK3"]);
    let view = view_for(&mixed, &GameState::new(&mixed), Color::White);
    assert!(matches!(cell(&view, "e5"), ViewCell::Piece { .. }), "the king shows");
    let black_view = view_for(&mixed, &GameState::new(&mixed), Color::Black);
    assert!(
        matches!(cell(&black_view, "f5"), ViewCell::Piece { .. }),
        "white is not covered by black smoke"
    );
}

#[test]
fn smoke_needs_fog() {
    let mut def = legion_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "K7"]);
    def.pieces.push("mistweaver".to_string());
    def.symbols.insert("mistweaver".to_string(), "M".to_string());
    let error = build_error(&def);
    assert!(error.contains("cloaks") && error.contains("needs fog"), "{error}");
}

/// True when some piece of `viewer` stands close enough to `square` to detect what is there.
fn detected(variant: &Variant, state: &GameState, square: Square, viewer: Color) -> bool {
    state.board.pieces().any(|(at, piece)| {
        let range = variant.kind(piece.kind).detect;
        piece.color == viewer
            && range > 0
            && at.file.abs_diff(square.file) <= range
            && at.rank.abs_diff(square.rank) <= range
    })
}

/// True when a piece of the side of the piece on `square` that hides its neighbours stands next
/// to it.
fn cloaked(variant: &Variant, state: &GameState, square: Square) -> bool {
    let Some(piece) = state.board.get(square) else {
        return false;
    };
    !variant.kind(piece.kind).royal
        && state.board.pieces().any(|(other, friend)| {
            other != square
                && friend.color == piece.color
                && other.file.abs_diff(square.file) <= 1
                && other.rank.abs_diff(square.rank) <= 1
                && variant.kind(friend.kind).cloaks
        })
}

#[test]
fn random_smoke_games_keep_the_secrets() {
    let variant = variant("smoke-fog");
    let mut covered = 0;
    for seed in 0..6 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        let mut steps = 0;
        while state.outcome.is_none() && steps < 300 {
            steps += 1;
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, viewer);
                assert_eq!(view.opponent_last_move, None, "played in the fog");
                for (square, piece) in state.board.pieces() {
                    if piece.color != viewer
                        && cloaked(&variant, &state, square)
                        && !detected(&variant, &state, square, viewer)
                    {
                        covered += 1;
                        assert!(
                            !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                            "seed {seed}: {viewer} sees the covered piece on {square}"
                        );
                    }
                }
            }
            let moves = view_for(&variant, &state, state.to_move).legal_moves;
            assert_eq!(moves, state.legal_moves(&variant));
            let choice = moves[rng.index(moves.len())].clone();
            state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
        }
    }
    assert!(covered > 100, "the smoke covered only {covered} pieces");
}

// --- Validation ---

#[test]
fn the_capturing_skills_need_capture_royal_and_long_leaps_need_a_jump() {
    for (id, skill) in [
        ("advancer", "approaches"),
        ("coordinator", "coordinates"),
        ("behemoth", "pushes"),
        ("long_leaper", "multi"),
        ("chameleon", "copies"),
    ] {
        let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
        def.win = "checkmate".to_string();
        def.pieces.push(id.to_string());
        def.symbols.insert(id.to_string(), "Z".to_string());
        def.symbols.insert("dragon".to_string(), "Y".to_string());
        let error = build_error(&def);
        assert!(
            error.contains(skill) && error.contains("capture_royal"),
            "{id}: {error}"
        );
    }
    let leaper = piece_defs().into_iter().find(|def| def.id == "long_leaper").unwrap();
    let mut slide = leaper.clone();
    slide.moves[0].multi = true;
    assert!(slide.validate().unwrap_err().to_string().contains("only jump rules"));
    let mut short = leaper;
    short.moves[1].max = 2;
    assert!(short.validate().unwrap_err().to_string().contains("max = 0"));
    // An immobile piece cannot push.
    let mut immobile = piece_defs().into_iter().find(|def| def.id == "behemoth").unwrap();
    immobile.immobile = true;
    immobile.moves.clear();
    assert!(immobile.validate().unwrap_err().to_string().contains("pushes"));
}

// --- Andernach ---

#[test]
fn in_andernach_chess_a_capturing_piece_changes_sides() {
    let mut def = variant_def("andernach");
    def.setup = rows(&["7k", "8", "8", "8", "R3n3", "8", "8", "3K4"]);
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a4e4"]);
    assert_eq!(at(&variant, &state, "e4"), black("rook"));
    assert_eq!(state.to_move, Color::Black);
    // The king never changes sides.
    let mut def = variant_def("andernach");
    def.setup = rows(&["7k", "8", "8", "8", "8", "8", "3n4", "3K4"]);
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d1d2"]);
    assert_eq!(at(&variant, &state, "d2"), white("king"));
}

#[test]
fn an_andernach_capture_that_would_check_the_own_king_is_illegal() {
    // Taking the knight on e4 makes the rook black, on the king's file.
    let mut def = variant_def("andernach");
    def.setup = rows(&["7k", "8", "8", "8", "R3n3", "8", "8", "4K3"]);
    let variant = build(&def);
    let state = GameState::new(&variant);
    let moves = state.legal_moves(&variant);
    assert!(!moves.contains(&mv("a4e4")), "{moves:?}");
    assert!(moves.contains(&mv("a4b4")));
    // Standard chess on the same position allows it.
    let mut def = variant_def("standard");
    def.setup = rows(&["7k", "8", "8", "8", "R3n3", "8", "8", "4K3"]);
    let standard = build(&def);
    assert!(GameState::new(&standard).legal_moves(&standard).contains(&mv("a4e4")));
}

// --- Circe ---

#[test]
fn in_circe_chess_a_captured_piece_comes_back_on_its_starting_square() {
    let variant = variant("circe");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "d7d5", "e4d5"]);
    assert_eq!(at(&variant, &state, "d7"), black("pawn"), "a pawn on its own file");
    assert_eq!(at(&variant, &state, "d5"), white("pawn"));
    // A knight goes back to the nearer of the two knight squares, g8 for f6.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "g8f6", "e4e5", "a7a6", "e5f6"]);
    assert_eq!(at(&variant, &state, "g8"), black("knight"));
    assert_eq!(at(&variant, &state, "f6"), white("pawn"));
    // Its square taken, the piece is gone for good.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "g8f6", "e4e5", "h8g8", "e5f6"]);
    assert_eq!(at(&variant, &state, "g8"), black("rook"));
    let knights = state
        .board
        .pieces()
        .filter(|(_, piece)| piece.color == Color::Black && variant.kind(piece.kind).id == "knight")
        .count();
    assert_eq!(knights, 1);
    // The king is never reborn.
    let mut def = variant_def("circe");
    def.setup = rows(&["4k3", "8", "8", "8", "8", "8", "8", "4R2K"]);
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1e8"]);
    assert!(
        wins(&state, Color::White, WinReason::RoyalCaptured),
        "{:?}",
        state.outcome
    );
}

#[test]
fn circe_needs_capture_royal() {
    let mut def = variant_def("circe");
    def.win = "checkmate".to_string();
    assert!(build_error(&def).contains("circe"));
}

// --- Turns of several moves ---

#[test]
fn in_monster_chess_white_moves_twice_from_the_first_turn() {
    let variant = variant("monster");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4"]);
    assert_eq!((state.to_move, state.ply), (Color::White, 0));
    play(&variant, &mut state, &["d2d4"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));
    play(&variant, &mut state, &["e7e5"]);
    assert_eq!((state.to_move, state.ply), (Color::White, 2));
    assert_eq!(
        (
            variant.moves_in_turn(Color::White, 0),
            variant.moves_in_turn(Color::Black, 1)
        ),
        (2, 1)
    );
    // Both sides' numbers are checked.
    let mut def = variant_def("monster");
    def.moves_by_side = vec![2, 4];
    assert!(build_error(&def).contains("moves_by_side"));
    let mut def = variant_def("monster");
    def.moves_per_turn = 2;
    assert!(build_error(&def).contains("pick one"));
}

#[test]
fn a_progressive_turn_has_one_move_more_than_the_one_before() {
    let variant = variant("progressive");
    let counts: Vec<u8> = (0..8)
        .map(|ply| {
            let color = if ply % 2 == 0 { Color::White } else { Color::Black };
            variant.moves_in_turn(color, ply)
        })
        .collect();
    assert_eq!(counts, [1, 2, 3, 4, 5, 5, 5, 5]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));
    play(&variant, &mut state, &["e7e5", "d7d6"]);
    assert_eq!((state.to_move, state.ply), (Color::White, 2));
    play(&variant, &mut state, &["d2d4", "g1f3"]);
    assert_eq!(state.to_move, Color::White, "the third move is still to come");
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(view.continuation.map(|turn| turn.moves_left), Some(1));
    play(&variant, &mut state, &["f1c4"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 3));
    for progressive in [1, 9] {
        let mut def = variant_def("progressive");
        def.progressive = progressive;
        assert!(build_error(&def).contains("progressive"), "{progressive}");
    }
}

// --- Three checks ---

#[test]
fn the_third_check_wins_and_the_count_is_public() {
    let mut def = variant_def("three-check");
    def.setup = rows(&["4k3", "8", "8", "8", "8", "8", "8", "Q3K3"]);
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a4"]);
    assert_eq!(state.checks, [1, 0]);
    play(&variant, &mut state, &["e8f8", "a4a8"]);
    assert_eq!(state.checks, [2, 0]);
    for viewer in [Color::White, Color::Black] {
        assert_eq!(view_for(&variant, &state, viewer).checks, [2, 0]);
    }
    play(&variant, &mut state, &["f8g7"]);
    assert_eq!(state.outcome, None);
    play(&variant, &mut state, &["a8a1"]);
    assert!(wins(&state, Color::White, WinReason::Checks), "{:?}", state.outcome);
    // Without the rule nothing is counted, and the view says nothing.
    let standard = common::variant("standard");
    let state = GameState::new(&standard);
    assert!(view_for(&standard, &state, Color::White).checks.is_empty());
}

#[test]
fn counted_checks_need_a_game_without_fog() {
    let mut def = variant_def("three-check");
    def.fog = true;
    def.win = "capture_royal".to_string();
    assert!(build_error(&def).contains("checks_to_win"));
    let mut def = variant_def("three-check");
    def.checks_to_win = 12;
    assert!(build_error(&def).contains("checks_to_win"));
}

// --- The shipped variants ---

#[test]
fn the_new_variants_start_as_their_rules_say() {
    let ultima = variant("ultima");
    let state = GameState::new(&ultima);
    assert_eq!(at(&ultima, &state, "a1"), white("coordinator"));
    assert_eq!(at(&ultima, &state, "h8"), black("immobilizer"));
    // No piece of Ultima captures by landing: nothing is attacked at the start.
    assert!(state.legal_moves(&ultima).len() > 20);
    for (id, check) in [
        ("andernach", variant("andernach").andernach),
        ("circe", variant("circe").circe),
        ("monster", variant("monster").moves_by_side == Some([2, 1])),
        ("progressive", variant("progressive").progressive == 5),
        ("three-check", variant("three-check").checks_to_win == 3),
    ] {
        assert!(check, "{id}");
    }
    let legion = variant("legion-10");
    assert_eq!((legion.width, legion.height), (10, 10));
    let smoke = variant("smoke-fog");
    assert!(smoke.fog && smoke.has_cover());
}
