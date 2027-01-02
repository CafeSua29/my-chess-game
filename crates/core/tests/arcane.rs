//! Roadmap 20: the new skills of the arcane pieces (`withdraws`, `pinches`, `paralyzes`, `guards`,
//! `converts`, `perishes`, `stealth`) and the new rules of a variant (`stalemate_loses`,
//! `extinction`, `moves_per_turn`, `rifle`), with the proofs that the fog keeps its secrets.

mod common;

use std::collections::BTreeMap;

use chess_core::{
    Collision, Color, Continuation, DrawReason, GameState, Outcome, PieceDef, Rng, Square, Variant, VariantDef,
    ViewCell, WinReason, view_for,
};
use common::{build, build_error, cell, custom_def, mv, piece_defs, play, sq, variant, variant_def};

/// Every piece of the tests with its letter.
const PIECES: [(&str, &str); 21] = [
    ("aegis", "A"),
    ("bishop", "B"),
    ("charmer", "C"),
    ("warden", "D"),
    ("enchanter", "E"),
    ("guardian", "G"),
    ("harbinger", "H"),
    ("immobilizer", "I"),
    ("jailer", "J"),
    ("king", "K"),
    ("lurker", "L"),
    ("mesmer", "M"),
    ("knight", "N"),
    ("pawn", "P"),
    ("queen", "Q"),
    ("rook", "R"),
    ("duelist", "U"),
    ("withdrawer", "W"),
    ("pincer", "X"),
    ("undying", "Y"),
    ("zealot", "Z"),
];

/// Stealthy pieces need fog: without it they are left out.
const STEALTHY: [&str; 2] = ["lurker", "mesmer"];

fn arcane_def(fog: bool, setup: &[&str]) -> VariantDef {
    let pieces = PIECES.iter().filter(|(id, _)| fog || !STEALTHY.contains(id));
    VariantDef {
        id: "arcane".to_string(),
        name: "Arcane".to_string(),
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
fn arcane(fog: bool, setup: &[&str]) -> Variant {
    build(&arcane_def(fog, setup))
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

fn white_wins(state: &GameState, reason: WinReason) -> bool {
    state.outcome
        == Some(Outcome::Win {
            winner: Color::White,
            reason,
        })
}

// --- Withdrawing ---

#[test]
fn the_withdrawer_takes_the_piece_it_moves_away_from() {
    let variant = arcane(false, &["4k3", "8", "8", "3r4", "3W4", "8", "8", "K7"]);
    let state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d4");
    // It never captures by landing.
    assert!(
        has(&reach, "d1") && has(&reach, "a4") && !has(&reach, "d5"),
        "{reach:?}"
    );
    // Sideways is not away from the rook.
    let mut sideways = state.clone();
    play(&variant, &mut sideways, &["d4a4"]);
    assert_eq!(at(&variant, &sideways, "d5"), black("rook"));
    // Straight down, away from it: the rook behind is taken.
    let mut away = state;
    away.halfmove_clock = 7;
    let event = away.apply(&variant, &mv("d4d1")).unwrap();
    assert_eq!(at(&variant, &away, "d5"), None);
    assert_eq!(at(&variant, &away, "d1"), white("withdrawer"));
    assert_eq!(event.captured, None);
    assert_eq!(event.destroyed.len(), 1);
    assert_eq!(event.destroyed[0].0, sq("d5"));
    assert_eq!(away.halfmove_clock, 0, "a capture resets the fifty-move count");
}

#[test]
fn a_withdrawal_respects_protection_and_may_take_the_king() {
    // A guardian next to the rook, or an undying piece: nothing is taken.
    for setup in [
        ["4k3", "8", "4g3", "3r4", "3W4", "8", "8", "K7"],
        ["4k3", "8", "8", "3y4", "3W4", "8", "8", "K7"],
    ] {
        let variant = arcane(false, &setup);
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["d4d1"]);
        assert!(at(&variant, &state, "d5").is_some(), "{setup:?}");
    }
    let variant = arcane(false, &["8", "8", "8", "3k4", "3W4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d1"]);
    assert!(white_wins(&state, WinReason::RoyalCaptured), "{:?}", state.outcome);
}

// --- Pinching ---

#[test]
fn the_pincer_takes_what_it_sandwiches_against_its_own_pieces() {
    // Pincer a4. Black pawn e4 with a white rook behind it, black knight d5 under a white
    // bishop, black pawn d3 with nothing behind it.
    let variant = arcane(false, &["4k3", "8", "3B4", "3n4", "X3pR2", "3p4", "8", "K7"]);
    let mut state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "a4");
    assert!(
        has(&reach, "d4") && !has(&reach, "e4"),
        "it never captures by landing: {reach:?}"
    );
    let event = state.apply(&variant, &mv("a4d4")).unwrap();
    assert_eq!(at(&variant, &state, "e4"), None);
    assert_eq!(at(&variant, &state, "d5"), None);
    assert_eq!(at(&variant, &state, "d3"), black("pawn"));
    let mut taken: Vec<Square> = event.destroyed.iter().map(|(square, _)| *square).collect();
    taken.sort_by_key(|square| (square.rank, square.file));
    assert_eq!(taken, [sq("e4"), sq("d5")]);
}

#[test]
fn the_jailer_captures_like_a_rook_and_pinches_where_it_lands() {
    // It takes the pawn on d5, then the knight on e5 is caught against the white rook on f5.
    let variant = arcane(false, &["4k3", "8", "8", "3pnR2", "8", "8", "8", "K2J4"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d1d5")).unwrap();
    assert!(event.captured.is_some());
    assert_eq!(at(&variant, &state, "d5"), white("jailer"));
    assert_eq!(at(&variant, &state, "e5"), None);
}

// --- Paralysis ---

#[test]
fn the_immobilizer_stops_only_the_enemy_pieces_next_to_it() {
    let variant = arcane(false, &["4k3", "8", "5n2", "3r4", "3IR3", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    // Its own rook moves; it never captures.
    assert!(!moves_from(&variant, &state, "e4").is_empty());
    let immobilizer = moves_from(&variant, &state, "d4");
    assert!(has(&immobilizer, "a4") && !has(&immobilizer, "d5"), "{immobilizer:?}");
    play(&variant, &mut state, &["a1a2"]);
    assert!(moves_from(&variant, &state, "d5").is_empty());
    assert!(!moves_from(&variant, &state, "f6").is_empty());
}

#[test]
fn a_paralyzing_piece_in_the_fog_stops_a_move_without_warning() {
    // The black warden on e5 or h5: a knight on d4 sees neither square.
    let on = |row: &str| arcane(true, &["7k", "8", "8", row, "3N4", "8", "8", "K7"]);
    let (near, far) = (on("4d3"), on("7d"));
    let view = view_for(&near, &GameState::new(&near), Color::White);
    assert_eq!(view, view_for(&far, &GameState::new(&far), Color::White));
    assert_eq!(cell(&view, "e5"), &ViewCell::Fog);
    assert!(view.legal_moves.contains(&mv("d4f3")));
    let mut state = GameState::new(&near);
    let event = state.apply(&near, &mv("d4f3")).unwrap();
    assert_eq!(
        (event.landed, event.revealed, event.captured),
        (sq("d4"), Some(sq("e5")), None)
    );
    assert_eq!(
        view_for(&near, &state, Color::White).collision,
        Some(Collision {
            landed: sq("d4"),
            blocker: sq("e5")
        })
    );
    let mut state = GameState::new(&far);
    play(&far, &mut state, &["d4f3"]);
    assert_eq!(at(&far, &state, "f3"), white("knight"));
}

// --- Guarding ---

#[test]
fn the_guardian_keeps_its_neighbours_but_not_itself_or_the_king_from_capture() {
    let variant = arcane(false, &["4k3", "8", "4g3", "3r4", "8", "8", "8", "K2QR3"]);
    let state = GameState::new(&variant);
    let queen = moves_from(&variant, &state, "d1");
    assert!(has(&queen, "d4") && !has(&queen, "d5"), "{queen:?}");
    assert!(
        has(&moves_from(&variant, &state, "e1"), "e6"),
        "the guardian itself may be taken"
    );
    let royal = arcane(false, &["8", "8", "4g3", "3k4", "8", "8", "8", "K2Q4"]);
    assert!(has(&moves_from(&royal, &GameState::new(&royal), "d1"), "d5"));
    // The aegis guards two king steps around it.
    let aegis = arcane(false, &["4k3", "5a2", "8", "3r4", "8", "8", "8", "K2Q4"]);
    assert!(!has(&moves_from(&aegis, &GameState::new(&aegis), "d1"), "d5"));
}

#[test]
fn a_guardian_in_the_fog_stops_the_capture_and_shows_itself() {
    let near = arcane(true, &["4k3", "8", "4g3", "3r4", "8", "8", "8", "K2Q4"]);
    let far = arcane(true, &["4k2g", "8", "8", "3r4", "8", "8", "8", "K2Q4"]);
    let view = view_for(&near, &GameState::new(&near), Color::White);
    assert_eq!(view, view_for(&far, &GameState::new(&far), Color::White));
    assert!(view.legal_moves.contains(&mv("d1d5")));
    let mut state = GameState::new(&near);
    let event = state.apply(&near, &mv("d1d5")).unwrap();
    assert_eq!(
        (event.landed, event.revealed, event.captured),
        (sq("d1"), Some(sq("e6")), None)
    );
    assert_eq!(at(&near, &state, "d5"), black("rook"));
    let mut state = GameState::new(&far);
    play(&far, &mut state, &["d1d5"]);
    assert_eq!(at(&far, &state, "d5"), white("queen"));
}

// --- Converting and perishing ---

#[test]
fn the_charmer_wins_over_what_it_captures() {
    let variant = arcane(false, &["4k3", "8", "8", "3n4", "3C4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d5"]);
    assert_eq!(at(&variant, &state, "d5"), white("charmer"));
    assert_eq!(at(&variant, &state, "d4"), white("knight"));
    // A king is taken as ever.
    let variant = arcane(false, &["8", "8", "8", "3k4", "3C4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d5"]);
    assert!(white_wins(&state, WinReason::RoyalCaptured));
    // A zealot explodes instead of joining, and the blast kills the charmer.
    let variant = arcane(false, &["4k3", "8", "8", "3z4", "3C4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d5"]);
    assert_eq!((at(&variant, &state, "d4"), at(&variant, &state, "d5")), (None, None));
}

#[test]
fn the_duelist_and_the_harbinger_die_after_capturing() {
    let variant = arcane(false, &["4k3", "8", "8", "3r4", "8", "8", "8", "K2U4"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d1d5"]);
    assert_eq!((at(&variant, &state, "d1"), at(&variant, &state, "d5")), (None, None));
    // The harbinger on c1 takes any piece on a square of its colour, never the king on d8.
    let variant = arcane(false, &["3k4", "8", "8", "4r3", "8", "8", "8", "K1H5"]);
    let mut state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "c1");
    assert!(has(&reach, "e5") && !has(&reach, "d8"), "{reach:?}");
    play(&variant, &mut state, &["c1e5"]);
    assert_eq!((at(&variant, &state, "c1"), at(&variant, &state, "e5")), (None, None));
}

// --- Stealth ---

#[test]
fn a_stealthy_piece_is_hidden_until_a_piece_stands_next_to_it() {
    let near = arcane(true, &["4k3", "8", "8", "8", "R4l2", "8", "8", "K7"]);
    let far = arcane(true, &["4k2l", "8", "8", "8", "R7", "8", "8", "K7"]);
    let view = view_for(&near, &GameState::new(&near), Color::White);
    assert_eq!(view, view_for(&far, &GameState::new(&far), Color::White));
    assert_eq!(
        cell(&view, "f4"),
        &ViewCell::Empty,
        "the rook sees the square, not the lurker"
    );
    assert!(view.legal_moves.contains(&mv("a4h4")));
    // The rook runs into it and stops next to it, which detects it.
    let mut state = GameState::new(&near);
    let event = state.apply(&near, &mv("a4h4")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("e4"), Some(sq("f4"))));
    assert!(matches!(
        cell(&view_for(&near, &state, Color::White), "f4"),
        ViewCell::Piece { .. }
    ));
    let mut state = GameState::new(&far);
    play(&far, &mut state, &["a4h4"]);
    assert_eq!(at(&far, &state, "h4"), white("rook"));
}

#[test]
fn stealth_needs_fog_and_a_piece_that_is_not_royal() {
    let mut def = arcane_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "K7"]);
    def.pieces.push("lurker".to_string());
    def.symbols.insert("lurker".to_string(), "L".to_string());
    let error = build_error(&def);
    assert!(error.contains("needs fog"), "{error}");
    let lurker = piece_defs().into_iter().find(|def| def.id == "lurker").unwrap();
    let mut royal: PieceDef = lurker;
    royal.royal = true;
    assert!(royal.validate().is_err());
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

#[test]
fn random_games_with_stealthy_pieces_keep_the_secrets() {
    let variant = variant("shadows-fog");
    for seed in 0..4 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        let mut steps = 0;
        while state.outcome.is_none() && steps < 300 {
            steps += 1;
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, viewer);
                assert_eq!(view.opponent_last_move, None, "played in the fog");
                for (square, piece) in state.board.pieces() {
                    let kind = variant.kind(piece.kind);
                    if (piece.hidden || (kind.stealth && !kind.royal))
                        && piece.color != viewer
                        && !detected(&variant, &state, square, viewer)
                    {
                        assert!(
                            !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                            "seed {seed}: {viewer} sees the stealthy piece on {square}"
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
}

// --- No move left ---

#[test]
fn having_no_move_loses_where_the_variant_says_so() {
    // Queen g5 to g6 leaves the black king on h8 without a move, not in check.
    let setup = ["7k", "5K2", "8", "6Q1", "8", "8", "8", "8"];
    let mut def = custom_def(8, false, &setup);
    def.win = "checkmate".to_string();
    let drawn = build(&def);
    let mut state = GameState::new(&drawn);
    play(&drawn, &mut state, &["g5g6"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::NoMoves
        })
    );
    def.stalemate_loses = true;
    let lost = build(&def);
    let mut state = GameState::new(&lost);
    play(&lost, &mut state, &["g5g6"]);
    assert!(white_wins(&state, WinReason::Stalemate), "{:?}", state.outcome);
    for id in ["xiangqi", "xiangqi-fog", "shogi-lite", "shatranj"] {
        assert!(variant(id).stalemate_loses, "{id}");
    }
    assert!(!variant("standard").stalemate_loses);
}

// --- Extinction ---

#[test]
fn losing_every_piece_of_a_kind_loses_under_extinction() {
    let mut def = custom_def(8, false, &["4k1n1", "8", "8", "8", "8", "8", "P7", "4K1R1"]);
    def.extinction = true;
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["g1g8"]);
    assert!(white_wins(&state, WinReason::Extinction), "{:?}", state.outcome);
    // Promoting the last pawn leaves no pawn: the side that promoted loses.
    let mut def = custom_def(8, false, &["4k3", "P7", "8", "8", "8", "8", "8", "4K3"]);
    def.extinction = true;
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a7a8=queen"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Extinction
        })
    );
    // A piece that turns into another kind after each move would die out by itself.
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.extinction = true;
    def.pieces.push("shifter_rook".to_string());
    def.pieces.push("shifter_bishop".to_string());
    def.symbols.insert("shifter_rook".to_string(), "X".to_string());
    def.symbols.insert("shifter_bishop".to_string(), "Y".to_string());
    let error = build_error(&def);
    assert!(error.contains("extinction"), "{error}");
}

// --- Two moves a turn ---

#[test]
fn a_marseillais_turn_is_two_moves_with_any_pieces() {
    let variant = variant("marseillais");
    let mut state = GameState::new(&variant);
    // White's first turn is a single move.
    play(&variant, &mut state, &["e2e4"]);
    assert_eq!((state.to_move, state.ply, state.pending), (Color::Black, 1, None));
    play(&variant, &mut state, &["e7e5"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));
    let view = view_for(&variant, &state, Color::Black);
    assert_eq!(
        view.continuation,
        Some(Continuation {
            square: sq("e5"),
            moves_left: 1,
            may_stop: false,
            chain: false,
            any_piece: true,
            struck: Vec::new(),
            deploy: false,
            again: None,
            duck: false,
            spares_royals: false,
            spent: Vec::new(),
        })
    );
    assert_eq!(view_for(&variant, &state, Color::White).continuation, None);
    // Any piece may play the second move, and it cannot be skipped.
    assert!(view.legal_moves.contains(&mv("g8f6")) && view.legal_moves.contains(&mv("d7d5")));
    assert!(view.legal_moves.iter().all(|mv| mv.action.is_none()));
    assert!(state.clone().apply(&variant, &mv("e8e8*stop")).is_err());
    play(&variant, &mut state, &["d7d5"]);
    assert_eq!((state.to_move, state.ply, state.pending), (Color::White, 2, None));
    // Now White has two moves too.
    play(&variant, &mut state, &["d2d4"]);
    assert_eq!(state.to_move, Color::White);
    play(&variant, &mut state, &["g1f3"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 3));
}

#[test]
fn the_second_move_of_a_turn_may_take_the_king() {
    let mut def = variant_def("marseillais");
    def.setup = ["k7", "8", "8", "8", "8", "8", "8", "4K2R"]
        .iter()
        .map(|row| row.to_string())
        .collect();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h7", "a8b8", "b8c8", "h7h8"]);
    assert_eq!(state.outcome, None);
    play(&variant, &mut state, &["h8c8"]);
    assert!(white_wins(&state, WinReason::RoyalCaptured), "{:?}", state.outcome);
    assert_eq!(state.pending, None);
}

#[test]
fn several_moves_a_turn_need_capture_royal_and_two_players() {
    let mut def = variant_def("marseillais");
    def.win = "checkmate".to_string();
    assert!(build_error(&def).contains("capture_royal"));
    let mut def = variant_def("marseillais");
    def.moves_per_turn = 9;
    assert!(build_error(&def).contains("moves_per_turn"));
}

// --- Rifle ---

#[test]
fn in_rifle_chess_a_capturing_piece_stays_where_it_was() {
    let mut def = custom_def(8, false, &["r3k3", "1P6", "8", "n7", "8", "8", "8", "R3K3"]);
    def.rifle = true;
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1a5")).unwrap();
    assert_eq!(event.landed, sq("a1"));
    assert_eq!(at(&variant, &state, "a1"), white("rook"));
    assert_eq!(at(&variant, &state, "a5"), None);
    play(&variant, &mut state, &["e8f8"]);
    // A pawn that shoots onto the last rank does not promote; one that moves there does.
    let moves: Vec<String> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("b7"))
        .map(ToString::to_string)
        .collect();
    assert!(moves.contains(&"b7a8".to_string()), "{moves:?}");
    assert!(!moves.iter().any(|mv| mv.starts_with("b7a8=")), "{moves:?}");
    assert!(moves.contains(&"b7b8=queen".to_string()), "{moves:?}");
    play(&variant, &mut state, &["b7a8"]);
    assert_eq!(at(&variant, &state, "b7"), white("pawn"));
    assert_eq!(at(&variant, &state, "a8"), None);
    assert!(variant_def("rifle").rifle);
}

#[test]
fn rifle_chess_still_knows_check() {
    // The white rook on e1 "shoots" along the file: the black king may not stay on it.
    let variant = variant("rifle");
    let mut def = variant_def("rifle");
    def.setup = ["4k3", "8", "8", "8", "8", "8", "8", "K3R3"]
        .iter()
        .map(|row| row.to_string())
        .collect();
    let check = build(&def);
    let mut state = GameState::new(&check);
    play(&check, &mut state, &["a1a2"]);
    let king = moves_from(&check, &state, "e8");
    assert!(!has(&king, "e7") && has(&king, "d8"), "{king:?}");
    assert_eq!(GameState::new(&variant).legal_moves(&variant).len(), 20);
}
