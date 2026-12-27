//! The second batch of pieces: moves with a minimum distance, bent moves (griffon, manticore),
//! the roguelike-inspired pieces, and the variants that ship them.

mod common;

use chess_core::{
    AmbushRules, Color, GameState, Outcome, PieceDef, Variant, ViewCell, WinReason, movegen, perft, view_for,
};
use common::{build, cell, custom_def, mv, play, sq, variant, variant_def};

/// An 8x8 position without fog, with the chess pieces and `extra` available.
fn position(extra: &[&str], setup: [&str; 8]) -> Variant {
    build(&position_def(extra, setup))
}

fn position_def(extra: &[&str], setup: [&str; 8]) -> chess_core::VariantDef {
    let mut def = custom_def(8, false, &setup);
    def.pieces = ["king", "queen", "rook", "bishop", "knight", "pawn"]
        .iter()
        .chain(extra)
        .map(|id| id.to_string())
        .collect();
    def
}

/// Like [`position`], with the ambush action for one piece a side.
fn ambush_position(extra: &[&str], setup: [&str; 8]) -> Variant {
    let mut def = position_def(extra, setup);
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    build(&def)
}

fn targets(variant: &Variant, from: &str) -> Vec<String> {
    let state = GameState::new(variant);
    let mut squares: Vec<String> = movegen::destinations_from(variant, &state.board, sq(from))
        .iter()
        .map(ToString::to_string)
        .collect();
    squares.sort();
    squares
}

#[test]
fn the_griffon_steps_diagonally_then_slides_like_a_rook() {
    // Alone on d4 it turns on c3, c5, e3 and e5 and goes on outward along the file or the rank.
    let variant = position(&["griffon"], ["7k", "8", "8", "8", "3G4", "8", "8", "7K"]);
    assert_eq!(
        targets(&variant, "d4"),
        [
            "a3", "a5", "b3", "b5", "c1", "c2", "c3", "c5", "c6", "c7", "c8", "e1", "e2", "e3", "e5", "e6", "e7", "e8",
            "f3", "f5", "g3", "g5", "h3", "h5"
        ]
    );
    // A rook on e5: taken there, and nothing behind that corner. An own pawn on c3: that corner is
    // closed. A knight on g3: taken, h3 is out of reach.
    let variant = position(&["griffon"], ["7k", "8", "8", "4r3", "3G4", "2P3n1", "8", "7K"]);
    assert_eq!(
        targets(&variant, "d4"),
        ["a5", "b5", "c5", "c6", "c7", "c8", "e1", "e2", "e3", "e5", "f3", "g3"]
    );
}

#[test]
fn the_manticore_steps_straight_then_slides_like_a_bishop() {
    let variant = position(&["manticore"], ["7k", "8", "8", "8", "3M4", "8", "8", "K7"]);
    assert_eq!(
        targets(&variant, "d4"),
        [
            "a2", "a6", "a8", "b1", "b3", "b5", "b7", "c2", "c4", "c6", "d3", "d5", "e2", "e4", "e6", "f1", "f3", "f5",
            "f7", "g2", "g6", "g8", "h1", "h7"
        ]
    );
    // An own pawn on d5 takes away that corner and the two diagonals that start there.
    let variant = position(&["manticore"], ["7k", "8", "8", "3P4", "3M4", "8", "8", "K7"]);
    assert_eq!(
        targets(&variant, "d4"),
        [
            "a2", "a6", "b1", "b3", "b5", "c2", "c4", "d3", "e2", "e4", "f1", "f3", "f5", "g2", "g6", "h1", "h7"
        ]
    );
    // Black's manticore looks the other way up the board and moves just the same.
    let variant = position(&["manticore"], ["7k", "8", "8", "8", "3m4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a2"]);
    assert_eq!(movegen::destinations_from(&variant, &state.board, sq("d4")).len(), 24);
}

#[test]
fn a_bent_move_from_a_knight_jump_or_a_long_jump() {
    // The unicorno on b1: knight jumps to a3, c3, d2, then on along the diagonal that leads away.
    let variant = position(&["unicorno"], ["7k", "8", "8", "8", "8", "8", "8", "1U5K"]);
    assert_eq!(
        targets(&variant, "b1"),
        ["a3", "c3", "d2", "d4", "e3", "e5", "f4", "f6", "g5", "g7", "h6", "h8"]
    );
    // The osprey jumps two squares (over the pawn in front of it) to b4 or d2, then slides
    // diagonally away from b2: a5 and c5-f8 from b4, e1 and e3-h6 from d2.
    let variant = position(&["osprey"], ["7k", "8", "8", "8", "8", "1P6", "1O6", "7K"]);
    assert_eq!(
        targets(&variant, "b2"),
        ["a5", "b4", "c5", "d2", "d6", "e1", "e3", "e7", "f4", "f8", "g5", "h6"]
    );
}

#[test]
fn a_minimum_distance_keeps_a_slider_off_the_nearest_squares() {
    // The archer needs two steps: it cannot take the rook next to it, which also closes the file.
    // The knight two squares away is taken, and nothing behind it.
    let variant = position(&["archer"], ["7k", "8", "8", "3r4", "3A1n2", "8", "8", "7K"]);
    assert_eq!(
        targets(&variant, "d4"),
        [
            "a1", "a4", "a7", "b2", "b4", "b6", "d1", "d2", "f2", "f4", "f6", "g1", "g7", "h8"
        ]
    );
    // The zurafa needs four steps counting its diagonal one: from d4 only the far ends are left.
    let variant = position(&["zurafa"], ["k7", "8", "8", "8", "3Z4", "8", "8", "K7"]);
    assert_eq!(targets(&variant, "d4"), ["c8", "e8", "h3", "h5"]);
    // A piece on the way stops it even though it could not have stopped there itself.
    let variant = position(&["zurafa"], ["k7", "8", "8", "6n1", "3Z4", "8", "8", "K7"]);
    assert_eq!(targets(&variant, "d4"), ["c8", "e8", "h3"]);
    let variant = position(&["zurafa"], ["k7", "8", "8", "7n", "3Z4", "8", "8", "K7"]);
    assert_eq!(targets(&variant, "d4"), ["c8", "e8", "h3", "h5"]);
}

#[test]
fn rules_with_min_and_turn_are_validated() {
    let piece = |rule: &str| {
        PieceDef::from_toml(&format!(
            "id = \"x\"\nname = \"X\"\nsymbol = \"X\"\nvalue = 1\n\n[[moves]]\n{rule}\n"
        ))
        .map(|_| ())
        .map_err(|error| error.to_string())
    };
    let rejected = |rule: &str, needle: &str| {
        let error = piece(rule).expect_err("the rule should have been rejected");
        assert!(error.contains(needle), "'{error}' does not mention '{needle}'");
    };
    assert_eq!(piece("kind = \"slide\"\nvectors = [[1, 0]]\nmin = 2\nmax = 2"), Ok(()));
    assert_eq!(
        piece("kind = \"bent\"\nvectors = [[1, 1]]\nturn = \"orthogonal\"\nmin = 4"),
        Ok(())
    );
    rejected("kind = \"leap\"\nvectors = [[1, 0]]\nmin = 2", "min only applies");
    rejected("kind = \"hop\"\nvectors = [[1, 0]]\nmin = 2", "min only applies");
    rejected("kind = \"slide\"\nvectors = [[1, 0]]\nmin = 3\nmax = 2", "above max");
    rejected("kind = \"bent\"\nvectors = [[1, 1]]", "needs turn");
    rejected(
        "kind = \"slide\"\nvectors = [[1, 1]]\nturn = \"diagonal\"",
        "only bent and path rules turn",
    );
    rejected("kind = \"bent\"\nvectors = [[1, 1]]\nturn = \"sideways\"", "sideways");
}

#[test]
fn the_trebuchet_rolls_sideways_and_is_flung_along_its_file() {
    // On d4: over its own pawn on d5 and onto the rook on d6 or beyond; sideways two squares, or
    // as far as the knight on c4.
    let variant = position(&["trebuchet"], ["7k", "8", "3r4", "3P4", "2nT4", "8", "8", "7K"]);
    assert_eq!(
        targets(&variant, "d4"),
        ["c4", "d1", "d2", "d3", "d6", "d7", "d8", "e4", "f4"]
    );
}

#[test]
fn the_sentinel_only_moves_to_capture() {
    let variant = position(&["sentinel"], ["7k", "8", "8", "8", "3S4", "8", "8", "7K"]);
    assert!(targets(&variant, "d4").is_empty());
    // A rook up the file, a knight a knight's jump away, a pawn on the next diagonal square.
    let variant = position(&["sentinel"], ["7k", "3r4", "4n3", "2p5", "3S4", "8", "8", "7K"]);
    assert_eq!(targets(&variant, "d4"), ["c5", "d7", "e6"]);

    // In the fog it sees what it could take and nothing else: not even the squares on the way.
    let mut def = position_def(&["sentinel"], ["7k", "3r4", "8", "8", "3S4", "8", "8", "7K"]);
    def.fog = true;
    let variant = build(&def);
    let view = view_for(&variant, &GameState::new(&variant), Color::White);
    assert_eq!(
        cell(&view, "d7"),
        &ViewCell::Piece {
            color: Color::Black,
            kind: "rook".to_string(),
            hidden: false
        }
    );
    for square in ["d5", "d6", "d8", "e5", "c3", "h8"] {
        assert_eq!(cell(&view, square), &ViewCell::Fog, "{square}");
    }
}

#[test]
fn the_marcher_always_has_two_steps_and_becomes_a_queen() {
    let mut def = position_def(&["marcher"], ["4k3", "8", "8", "8", "3p4", "8", "4M3", "4K3"]);
    def.win = "checkmate".to_string();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4"]);
    // No en passant against a marcher: the pawn on d4 only has its pushes (it has not moved yet
    // in this position, so it may go two squares).
    let replies: Vec<String> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("d4"))
        .map(ToString::to_string)
        .collect();
    assert_eq!(replies, ["d4d3", "d4d2"]);
    // Two steps again, though it has moved.
    play(&variant, &mut state, &["e8d8", "e4e6", "d8c8", "e6e7", "c8b8"]);
    let last: Vec<String> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("e7"))
        .map(ToString::to_string)
        .collect();
    // Straight on, or diagonally forward without capturing.
    assert_eq!(last, ["e7e8=queen", "e7f8=queen", "e7d8=queen"]);
}

#[test]
fn the_warlord_is_royal_and_jumps_out_of_trouble() {
    // Boxed in by its own pawns it still has the knight jumps.
    let mut def = position_def(&["warlord"], ["4k3", "8", "8", "8", "8", "8", "PP6", "WP5r"]);
    def.win = "checkmate".to_string();
    let variant = build(&def);
    let state = GameState::new(&variant);
    assert!(variant.kind(variant.kind_by_id("warlord").unwrap()).royal);
    let mut moves: Vec<String> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("a1"))
        .map(ToString::to_string)
        .collect();
    moves.sort();
    assert_eq!(moves, ["a1b3", "a1c2"]);
    // With the rook on the second rank instead, c2 would leave the warlord in check.
    def.setup = ["4k3", "8", "8", "8", "8", "8", "PP5r", "WP6"]
        .map(String::from)
        .to_vec();
    let checked = build(&def);
    let moves: Vec<String> = GameState::new(&checked)
        .legal_moves(&checked)
        .iter()
        .filter(|mv| mv.from == sq("a1"))
        .map(ToString::to_string)
        .collect();
    assert_eq!(moves, ["a1b3"]);

    // Where the royal piece is captured, taking the warlord wins.
    def.win = "capture_royal".to_string();
    def.setup = ["4k3", "8", "8", "8", "8", "8", "7r", "W7"].map(String::from).to_vec();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1c2"]);
    let event = state.apply(&variant, &mv("h2c2")).unwrap();
    assert_eq!(variant.kind(event.captured.unwrap().kind).id, "warlord");
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::RoyalCaptured
        })
    );
}

#[test]
fn the_new_variants_open_as_counted() {
    // Counted independently of the engine, see docs/dev/testing.md.
    for (id, expected) in [
        ("shatranj", [16, 256, 4176]),
        ("makruk", [23, 529, 12_012]),
        ("courier", [20, 400, 8500]),
        ("bestiary-12", [85, 7145, 637_659]),
    ] {
        let variant = variant(id);
        let state = GameState::new(&variant);
        for (depth, nodes) in (1..).zip(expected) {
            assert_eq!(perft(&variant, &state, depth), nodes, "{id} at depth {depth}");
        }
    }
    // mythic-fog: 60 displacements (each marcher has its two pushes and one or two diagonal
    // steps), and one ambush for each of the 24 pieces that are not royal.
    let variant = variant("mythic-fog");
    let moves = GameState::new(&variant).legal_moves(&variant);
    assert_eq!(moves.len(), 84);
    assert_eq!(moves.iter().filter(|mv| mv.action.is_some()).count(), 24);
    // Without the ambush action the tree can be counted by hand-written code.
    let mut def = variant_def("mythic-fog");
    def.ambush = None;
    let variant = build(&def);
    let state = GameState::new(&variant);
    for (depth, nodes) in [(1, 60), (2, 3597), (3, 223_034)] {
        assert_eq!(perft(&variant, &state, depth), nodes, "mythic-fog at depth {depth}");
    }
}

#[test]
fn old_pawns_promote_as_their_games_say() {
    // Shatranj: one step only, and a ferz on the last rank.
    let mut def = variant_def("shatranj");
    def.setup = ["4k3", "P7", "8", "8", "8", "8", "1P6", "4K3"]
        .map(String::from)
        .to_vec();
    let variant = build(&def);
    let state = GameState::new(&variant);
    let moves: Vec<String> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from != sq("e1"))
        .map(ToString::to_string)
        .collect();
    assert_eq!(moves, ["b2b3", "a7a8=ferz"]);

    // Makruk: a bia entering the sixth rank may become a met, and does not have to.
    let mut def = variant_def("makruk");
    def.setup = ["4k3", "8", "8", "P7", "8", "8", "8", "4K3"].map(String::from).to_vec();
    let variant = build(&def);
    let state = GameState::new(&variant);
    let moves: Vec<String> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("a5"))
        .map(ToString::to_string)
        .collect();
    assert_eq!(moves, ["a5a6", "a5a6=ferz"]);
    // Neither game has castling: the shah and the rukh never moved, and still.
    let variant = common::variant_with_setup("shatranj", &["4k3", "8", "8", "8", "8", "8", "8", "R3K2R"]);
    let state = GameState::new(&variant);
    assert!(!state.legal_moves(&variant).contains(&mv("e1g1")));
    assert!(!state.legal_moves(&variant).contains(&mv("e1c1")));
}

#[test]
fn a_hidden_piece_stops_a_bent_move() {
    // The osprey on b2 jumps to b4 and slides on to d6. The rook on b4 is in ambush, two squares
    // away: the osprey cannot land its jump and stays where it is.
    let variant = ambush_position(&["osprey"], ["7k", "8", "8", "8", "1r6", "8", "1O6", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2", "b4b4*ambush"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "b4"), &ViewCell::Empty);
    assert!(white.legal_moves.contains(&mv("b2d6")));
    let event = state.apply(&variant, &mv("b2d6")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("b2"), Some(sq("b4"))));
    assert!(!state.board.get(sq("b2")).unwrap().moved);

    // The griffon on b2 turns on c3 and runs up the c-file to c8. The rook hidden on c6 stops it
    // on c5.
    let variant = ambush_position(&["griffon"], ["7k", "8", "2r5", "8", "8", "8", "1G6", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2", "c6c6*ambush"]);
    let white = view_for(&variant, &state, Color::White);
    assert!(white.legal_moves.contains(&mv("b2c8")));
    let event = state.apply(&variant, &mv("b2c8")).unwrap();
    assert_eq!(
        (event.landed, event.captured, event.revealed),
        (sq("c5"), None, Some(sq("c6")))
    );
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.collision.map(|collision| (collision.landed, collision.blocker)),
        Some((sq("c5"), sq("c6")))
    );

    // Aimed at the hidden rook itself, the same move simply takes it.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2", "c6c6*ambush"]);
    let event = state.apply(&variant, &mv("b2c6")).unwrap();
    assert_eq!(event.landed, sq("c6"));
    assert_eq!(variant.kind(event.captured.unwrap().kind).id, "rook");
}

#[test]
fn a_blocked_mover_never_stops_short_of_its_minimum() {
    // The zurafa on b2 goes c3, c4, c5 and may stop from c6 on. The rook hidden on c5 bars the
    // way before that: the zurafa does not move.
    let variant = ambush_position(&["zurafa"], ["7k", "8", "8", "2r5", "8", "8", "1Z6", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2", "c5c5*ambush"]);
    assert!(
        view_for(&variant, &state, Color::White)
            .legal_moves
            .contains(&mv("b2c7"))
    );
    let event = state.apply(&variant, &mv("b2c7")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("b2"), Some(sq("c5"))));

    // Hidden on c7 instead, it lets the zurafa reach c6, its fourth step.
    let variant = ambush_position(&["zurafa"], ["7k", "2r5", "8", "8", "8", "8", "1Z6", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2", "c7c7*ambush"]);
    let event = state.apply(&variant, &mv("b2c8")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("c6"), Some(sq("c7"))));

    // The archer on a4 aims at f4. A knight hidden on c4 leaves it only b4, which is too close.
    let variant = ambush_position(&["archer"], ["7k", "8", "8", "8", "A1n5", "8", "8", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2", "c4c4*ambush"]);
    let event = state.apply(&variant, &mv("a4f4")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("a4"), Some(sq("c4"))));
    // Hidden on e4, it stops the archer on d4.
    let variant = ambush_position(&["archer"], ["7k", "8", "8", "8", "A3n3", "8", "8", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["h1h2", "e4e4*ambush"]);
    let event = state.apply(&variant, &mv("a4f4")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("d4"), Some(sq("e4"))));
}

#[test]
fn the_fog_of_the_mythic_variant_does_not_leak() {
    let variant = variant("mythic-fog");
    let state = GameState::new(&variant);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(white.legal_moves, state.legal_moves(&variant));
    // The trebuchet can be flung to any square of the a-file, so it sees that file: the marcher
    // on a8 is the one black piece in sight at the start.
    let seen: Vec<usize> = white
        .cells
        .iter()
        .enumerate()
        .filter(|(_, cell)| {
            matches!(
                cell,
                ViewCell::Piece {
                    color: Color::Black,
                    ..
                }
            )
        })
        .map(|(index, _)| index)
        .collect();
    assert_eq!(seen, [state.board.index(sq("a8"))]);
    assert_eq!(cell(&white, "a10"), &ViewCell::Empty);
    assert_eq!(cell(&white, "b10"), &ViewCell::Fog);
    // Four different replies made out of White's sight: White's view must be identical.
    let white_view_after = |reply: &str| {
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["e3e4", reply]);
        view_for(&variant, &state, Color::White)
    };
    let first = white_view_after("h8h7");
    assert_eq!(first, white_view_after("j8j6"));
    assert_eq!(first, white_view_after("j10j9"));
    assert_eq!(first, white_view_after("f10f10*ambush"));
    assert_eq!(first.opponent_last_move, None);
}
