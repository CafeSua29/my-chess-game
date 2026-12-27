//! The map under the pieces: tiles that block or stop them, portals, and terrain that changes
//! during the game.

mod common;

use chess_core::{
    AmbushRules, Board, Color, DrawReason, GameState, Outcome, Piece, Rng, Square, TileDef, Variant, VariantDef,
    ViewCell, WinReason, movegen, perft, view_for,
};
use common::{
    VARIANT_IDS, build, build_error, cell, count_fog, custom_def, mv, play, random_game, sq, tile_defs, variant,
};

const KINGS_ONLY: [&str; 8] = ["4k3", "8", "8", "8", "8", "8", "8", "4K3"];

/// A variant with every shipped tile and no map, for placing tiles by hand.
fn terrain() -> Variant {
    let mut def = custom_def(8, false, &KINGS_ONLY);
    def.tiles = ["rock", "water", "wall", "chasm"].map(String::from).to_vec();
    build(&def)
}

/// An empty 8x8 board with one white piece on d4 and one tile.
fn lone_piece(variant: &Variant, piece: &str, square: &str, tile: &str) -> Board {
    let mut board = Board::empty(8, 8);
    board.set(
        sq("d4"),
        Some(Piece::new(Color::White, variant.kind_by_id(piece).unwrap())),
    );
    board.set_tile(sq(square), variant.tile_by_id(tile).unwrap());
    board
}

fn count(variant: &Variant, board: &Board, from: &str) -> usize {
    movegen::moves_from(variant, board, sq(from)).len()
}

fn targets(variant: &Variant, board: &Board, from: &str) -> Vec<String> {
    let mut squares: Vec<String> = movegen::destinations_from(variant, board, sq(from))
        .iter()
        .map(ToString::to_string)
        .collect();
    squares.sort();
    squares
}

#[test]
fn rocks_block_sliders_but_not_flyers() {
    let variant = terrain();
    // A rook on d4 has 14 moves on an empty board; a rock on d6 takes d6, d7 and d8 away.
    assert_eq!(count(&variant, &lone_piece(&variant, "rook", "d6", "rock"), "d4"), 11);
    // The dragon flies: it crosses the rock and may land on it. Queen 27 + knight 8.
    let board = lone_piece(&variant, "dragon", "d6", "rock");
    assert_eq!(count(&variant, &board, "d4"), 35);
    assert!(targets(&variant, &board, "d4").contains(&"d6".to_string()));
    // The mage phases through a rock on its diagonal but cannot stop on it: 21 - 1.
    let board = lone_piece(&variant, "mage", "f6", "rock");
    assert_eq!(count(&variant, &board, "d4"), 20);
    let reached = targets(&variant, &board, "d4");
    assert!(!reached.contains(&"f6".to_string()));
    assert!(reached.contains(&"g7".to_string()) && reached.contains(&"h8".to_string()));
    // A knight jumps over rocks as over pieces, but cannot land on one.
    assert_eq!(count(&variant, &lone_piece(&variant, "knight", "d5", "rock"), "d4"), 8);
    assert_eq!(count(&variant, &lone_piece(&variant, "knight", "e6", "rock"), "d4"), 7);
    // The scout is special but neither flies nor phases: a rock next to it costs d5 and d6.
    assert_eq!(count(&variant, &lone_piece(&variant, "scout", "d5", "rock"), "d4"), 14);
}

#[test]
fn a_pawn_is_blocked_by_a_rock_in_front() {
    let variant = terrain();
    let pawn = Piece::new(Color::White, variant.kind_by_id("pawn").unwrap());
    let rock = variant.tile_by_id("rock").unwrap();
    let mut board = Board::empty(8, 8);
    board.set(sq("d2"), Some(pawn));
    board.set_tile(sq("d3"), rock);
    assert_eq!(count(&variant, &board, "d2"), 0);
    // With the rock one square further the double step is gone, the single step stays.
    board.set_tile(sq("d3"), 0);
    board.set_tile(sq("d4"), rock);
    assert_eq!(targets(&variant, &board, "d2"), ["d3"]);
}

#[test]
fn water_wall_and_chasm() {
    let variant = terrain();
    // Water: anyone wades in, but the slide ends there. d5, d6 and no further.
    let board = lone_piece(&variant, "rook", "d6", "water");
    assert_eq!(count(&variant, &board, "d4"), 12);
    assert!(targets(&variant, &board, "d4").contains(&"d6".to_string()));
    assert_eq!(
        count(&variant, &lone_piece(&variant, "dragon", "d6", "water"), "d4"),
        35
    );
    // A wall stops everything, the dragon included: no d6, d7, d8.
    assert_eq!(count(&variant, &lone_piece(&variant, "rook", "d6", "wall"), "d4"), 11);
    assert_eq!(count(&variant, &lone_piece(&variant, "dragon", "d6", "wall"), "d4"), 32);
    assert_eq!(count(&variant, &lone_piece(&variant, "knight", "e6", "wall"), "d4"), 7);
    // A chasm cannot be stood in but is slid across: only d6 is lost.
    let board = lone_piece(&variant, "rook", "d6", "chasm");
    assert_eq!(count(&variant, &board, "d4"), 13);
    assert!(targets(&variant, &board, "d4").contains(&"d8".to_string()));
}

/// Kings on e1/e8, a white rook on a1 and a portal a6 <-> h3. `extra` replaces rows of the setup.
fn portal_variant(fog: bool, setup: &[&str; 8], portals: &[[&str; 2]]) -> Variant {
    let mut def = custom_def(8, fog, setup);
    def.portals = portals.iter().map(|ends| ends.map(String::from)).collect();
    build(&def)
}

const ROOK_AND_KINGS: [&str; 8] = ["4k3", "8", "8", "8", "8", "8", "8", "R3K3"];

#[test]
fn a_portal_moves_the_piece_to_its_other_end() {
    let variant = portal_variant(false, &ROOK_AND_KINGS, &[["a6", "h3"]]);
    let mut state = GameState::new(&variant);
    // Up the file to the portal (5 squares, nothing beyond it) and three squares along the rank.
    assert_eq!(
        targets(&variant, &state.board, "a1"),
        ["a2", "a3", "a4", "a5", "a6", "b1", "c1", "d1"]
    );
    let event = state.apply(&variant, &mv("a1a6")).unwrap();
    assert_eq!(event.landed, sq("h3"));
    assert!(state.board.get(sq("a6")).is_none());
    assert_eq!(variant.kind(state.board.get(sq("h3")).unwrap().kind).id, "rook");
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        (white.my_last_move.clone(), white.my_last_landing),
        (Some(mv("a1a6")), Some(sq("h3")))
    );
    // The opponent watched the rook travel.
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(black.opponent_last_move, Some(mv("a1h3")));
    // The piece now stands on a portal end and is not pulled back: it moves normally.
    play(&variant, &mut state, &["e8d8"]);
    assert!(targets(&variant, &state.board, "h3").contains(&"h4".to_string()));
}

#[test]
fn what_stands_on_the_exit_decides_the_move() {
    // An own piece on the exit: the portal is closed for the rook.
    let variant = portal_variant(false, &["4k3", "8", "8", "8", "8", "7P", "8", "R3K3"], &[["a6", "h3"]]);
    let state = GameState::new(&variant);
    assert_eq!(
        targets(&variant, &state.board, "a1"),
        ["a2", "a3", "a4", "a5", "b1", "c1", "d1"]
    );

    // An enemy piece on the exit is captured through the portal.
    let variant = portal_variant(false, &["4k3", "8", "8", "8", "8", "7n", "8", "R3K3"], &[["a6", "h3"]]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1a6")).unwrap();
    assert_eq!(event.landed, sq("h3"));
    assert_eq!(variant.kind(event.captured.unwrap().kind).id, "knight");

    // A pawn push cannot capture, so it does not go through onto an enemy piece; a pawn capture
    // onto the empty portal does.
    let variant = portal_variant(false, &["4k3", "8", "8", "PP6", "8", "7n", "8", "4K3"], &[["a6", "h3"]]);
    let state = GameState::new(&variant);
    assert!(targets(&variant, &state.board, "a5").is_empty());
    // (b7 is the first-move double step: a pawn of a custom setup has not moved yet.)
    assert_eq!(targets(&variant, &state.board, "b5"), ["a6", "b6", "b7"]);
    let mut state = state;
    let event = state.apply(&variant, &mv("b5a6")).unwrap();
    assert_eq!((event.landed, event.captured.is_some()), (sq("h3"), true));
}

#[test]
fn a_piece_on_a_portal_plugs_it() {
    // The black rook stands on the a6 end: it is captured there, and the capturer stays on a6.
    let variant = portal_variant(false, &["4k3", "8", "r7", "8", "8", "8", "8", "R3K3"], &[["a6", "h3"]]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1a6")).unwrap();
    assert_eq!((event.landed, event.captured.is_some()), (sq("a6"), true));
    assert!(state.board.get(sq("h3")).is_none());
}

#[test]
fn a_portal_never_brings_a_piece_back_to_its_square() {
    // Both ends on the a-file: from a3 the rook reaches a4 and a5; a6 would drop it on a3 again.
    let variant = portal_variant(false, &["4k3", "8", "8", "8", "8", "R7", "8", "4K3"], &[["a6", "a3"]]);
    let state = GameState::new(&variant);
    assert_eq!(
        targets(&variant, &state.board, "a3"),
        ["a1", "a2", "a4", "a5", "b3", "c3", "d3", "e3", "f3", "g3", "h3"]
    );
}

#[test]
fn a_pawn_promotes_where_the_portal_drops_it() {
    let variant = portal_variant(false, &["4k3", "8", "8", "P7", "8", "8", "8", "4K3"], &[["a6", "h8"]]);
    let mut state = GameState::new(&variant);
    let moves: Vec<String> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("a5"))
        .map(ToString::to_string)
        .collect();
    assert_eq!(moves, ["a5a6=queen", "a5a6=rook", "a5a6=bishop", "a5a6=knight"]);
    assert!(
        state.apply(&variant, &mv("a5a6")).is_err(),
        "the promotion piece is required"
    );
    state.apply(&variant, &mv("a5a6=knight")).unwrap();
    assert_eq!(variant.kind(state.board.get(sq("h8")).unwrap().kind).id, "knight");
    // A pawn that left through a portal leaves no en passant square.
    assert_eq!(state.en_passant, None);
}

#[test]
fn castling_needs_ordinary_squares() {
    let castles = |variant: &Variant| GameState::new(variant).legal_moves(variant).contains(&mv("e1c1"));
    assert!(castles(&portal_variant(false, &ROOK_AND_KINGS, &[["a6", "h3"]])));
    assert!(!castles(&portal_variant(false, &ROOK_AND_KINGS, &[["c1", "h3"]])));
    let mut def = custom_def(8, false, &ROOK_AND_KINGS);
    def.tiles = vec!["water".to_string()];
    def.map = ["8", "8", "8", "8", "8", "8", "8", "1~6"].map(String::from).to_vec();
    assert!(!castles(&build(&def)));
}

#[test]
fn fog_shows_both_ends_of_a_portal_and_never_hides_the_map() {
    let mut def = custom_def(8, true, &["4k3", "8", "8", "8", "8", "8", "8", "R3K3"]);
    def.tiles = vec!["rock".to_string()];
    def.map = ["8", "3#4", "8", "8", "8", "8", "8", "8"].map(String::from).to_vec();
    def.portals = vec![["a6".to_string(), "h3".to_string()]];
    let variant = build(&def);
    let state = GameState::new(&variant);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "a6"), &ViewCell::Empty);
    assert_eq!(
        cell(&white, "h3"),
        &ViewCell::Empty,
        "the exit is seen through the portal"
    );
    assert_eq!(cell(&white, "a7"), &ViewCell::Fog, "nothing is seen beyond the portal");
    assert_eq!(cell(&white, "h4"), &ViewCell::Fog);
    // The rock on d7 is in the fog for White, and both sides are told about it all the same.
    assert_eq!(cell(&white, "d7"), &ViewCell::Fog);
    let rock = variant.tile_by_id("rock").unwrap();
    let black = view_for(&variant, &state, Color::Black);
    for view in [&white, &black] {
        assert_eq!(view.tiles[state.board.index(sq("d7"))], rock);
        assert_eq!(view.tiles.iter().filter(|tile| **tile != 0).count(), 1);
    }
    assert_eq!(variant.info().portals.len(), 1);
}

#[test]
fn hidden_moves_do_not_change_the_view_on_a_map() {
    // Three different replies made out of White's sight: White's view must be identical.
    let variant = variant("rocks-fog");
    let white_view_after = |reply: &str| {
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["g2g3", reply]);
        view_for(&variant, &state, Color::White)
    };
    let first = white_view_after("b7b6");
    assert_eq!(first, white_view_after("g7g6"));
    assert_eq!(first, white_view_after("b8a6"));
    assert_eq!(first.opponent_last_move, None);
}

#[test]
fn opening_moves_of_the_map_variants() {
    // Counted by hand, see docs/dev/testing.md.
    for (id, expected) in [
        ("rocks-fog", 20),
        ("river-10", 28),
        ("quake-fog", 20),
        ("mega-16", 54),
        ("wild-12", 81),
    ] {
        let variant = variant(id);
        let state = GameState::new(&variant);
        assert_eq!(state.legal_moves(&variant).len(), expected, "opening moves of {id}");
    }
    // wild-12: 54 displacements and one ambush for each of the 27 pieces that are not the king.
    let variant = variant("wild-12");
    let moves = GameState::new(&variant).legal_moves(&variant);
    assert_eq!(moves.iter().filter(|mv| mv.action.is_some()).count(), 27);
    // The a-pawn's double step goes through the portal on a5.
    assert!(moves.contains(&mv("a3a5")));
}

#[test]
fn perft_on_the_map_variants() {
    // Checked against an independent implementation (docs/dev/testing.md).
    for (id, expected) in [
        ("rocks-fog", [20, 399, 9984]),
        ("river-10", [28, 784, 25_719]),
        ("quake-fog", [20, 400, 8902]),
    ] {
        let variant = variant(id);
        let state = GameState::new(&variant);
        for (depth, nodes) in (1u32..).zip(expected) {
            assert_eq!(perft(&variant, &state, depth), nodes, "{id} depth {depth}");
        }
    }
}

#[test]
fn the_ground_rises_and_pushes_the_pieces_away() {
    let variant = variant("quake-fog");
    let mut state = GameState::new(&variant);
    let rock = variant.tile_by_id("rock").unwrap();
    assert!(state.board.tiles().iter().all(|tile| *tile == 0));
    assert_eq!(view_for(&variant, &state, Color::White).next_terrain_change, Some(12));

    play(
        &variant,
        &mut state,
        &[
            "e2e4", "e7e5", "d2d4", "d7d5", "g1f3", "g8f6", "f3g1", "f6g8", "g1f3", "g8f6", "f3g1",
        ],
    );
    assert!(
        state.board.tiles().iter().all(|tile| *tile == 0),
        "nothing happens before ply 12"
    );
    let event = state.apply(&variant, &mv("f6g8")).unwrap();
    assert_eq!(state.ply, 12);
    for square in ["d4", "e4", "d5", "e5"] {
        assert_eq!(state.board.tile(sq(square)), rock, "{square}");
        assert!(state.board.get(sq(square)).is_none(), "{square} was cleared");
    }
    // Each pawn falls back to the nearest free square on its own side.
    let pushes: Vec<(String, String)> = event
        .pushed
        .iter()
        .map(|push| (push.from.to_string(), push.to.unwrap().to_string()))
        .collect();
    assert_eq!(
        pushes,
        [("d4", "c3"), ("e4", "d3"), ("d5", "e6"), ("e5", "f6")].map(|(from, to)| (from.to_string(), to.to_string()))
    );
    for (square, color) in [
        ("c3", Color::White),
        ("d3", Color::White),
        ("e6", Color::Black),
        ("f6", Color::Black),
    ] {
        let pawn = state.board.get(sq(square)).unwrap();
        assert_eq!((pawn.color, pawn.moved), (color, true), "{square}");
    }
    // Both sides are told about the map, and when it changes next.
    let white = view_for(&variant, &state, Color::White);
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(white.tiles, black.tiles);
    assert_eq!(white.tiles.iter().filter(|tile| **tile == rock).count(), 4);
    assert_eq!(
        (white.next_terrain_change, black.next_terrain_change),
        (Some(24), Some(24))
    );
    // The rocks now stop sliders: the queen on d1 goes no further than d2 on her file.
    let queen: Vec<String> = movegen::destinations_from(&variant, &state.board, sq("d1"))
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(queen.contains(&"d2".to_string()) && !queen.contains(&"d4".to_string()));

    // Twelve plies later the ground sinks back.
    play(
        &variant,
        &mut state,
        &[
            "g1f3", "g8h6", "f3g1", "h6g8", "g1f3", "g8h6", "f3g1", "h6g8", "g1f3", "g8h6", "f3g1", "h6g8",
        ],
    );
    assert_eq!(state.ply, 24);
    assert!(state.board.tiles().iter().all(|tile| *tile == 0));
    assert_eq!(variant.tiles_at(24), state.board.tiles());
    assert_eq!(variant.tiles_at(35), state.board.tiles());
    assert_eq!(variant.tiles_at(36).iter().filter(|tile| **tile == rock).count(), 4);
}

#[test]
fn a_position_given_by_fen_stands_on_the_map_of_its_ply() {
    let variant = variant("quake-fog");
    let rock = variant.tile_by_id("rock").unwrap();
    // Move 7, White to move: ply 12, the centre is up.
    let state = GameState::from_fen(&variant, "4k3/8/8/8/8/8/8/4K3 w - - 0 7").unwrap();
    assert_eq!(state.ply, 12);
    assert_eq!(state.board.tile(sq("d4")), rock);
    // Move 13: ply 24, it is down again.
    let state = GameState::from_fen(&variant, "4k3/8/8/8/8/8/8/4K3 w - - 0 13").unwrap();
    assert_eq!(state.board.tile(sq("d4")), 0);
    // A piece cannot be put on a rock.
    let error = GameState::from_fen(&variant, "4k3/8/8/8/3Q4/8/8/4K3 w - - 0 7")
        .unwrap_err()
        .to_string();
    assert!(error.contains("cannot enter"), "unexpected message: {error}");
    assert!(GameState::from_fen(&variant, "4k3/8/8/8/3Q4/8/8/4K3 w - - 0 1").is_ok());
}

#[test]
fn a_move_is_judged_on_the_map_the_opponent_gets() {
    // The rock on e4 shields the white king from the rook, and it disappears after White's move:
    // staying on the e-file would leave the king in check.
    let mut def = custom_def(8, false, &["4r2k", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.win = "checkmate".to_string();
    def.tiles = vec!["rock".to_string()];
    def.map = ["8", "8", "8", "8", "4#3", "8", "8", "8"].map(String::from).to_vec();
    def.events = vec![chess_core::EventDef {
        at_ply: Some(1),
        every: None,
        first: None,
        set: vec![["e4".to_string(), "plain".to_string()]],
    }];
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    assert!(!state.in_check(&variant));
    let mut moves: Vec<String> = state.legal_moves(&variant).iter().map(ToString::to_string).collect();
    moves.sort();
    assert_eq!(moves, ["e1d1", "e1d2", "e1f1", "e1f2"]);
    assert!(state.apply(&variant, &mv("e1e2")).is_err());
    play(&variant, &mut state, &["e1d1"]);
    assert_eq!(state.board.tile(sq("e4")), 0);
    assert!(state.legal_moves(&variant).contains(&mv("e8e1")));
}

fn ambush_portal(setup: &[&str; 8]) -> Variant {
    let mut def = custom_def(8, false, setup);
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    def.portals = vec![["a6".to_string(), "h3".to_string()]];
    build(&def)
}

#[test]
fn a_hidden_piece_on_a_portal_is_captured_there() {
    // The black knight hides, then jumps onto h3 and comes out on a6, where it plugs the portal.
    let variant = ambush_portal(&["4k3", "8", "8", "6n1", "8", "8", "8", "R3K3"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1d1", "g5g5*ambush", "d1e1", "g5h3"]);
    assert!(state.board.get(sq("a6")).unwrap().hidden);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "a6"), &ViewCell::Empty);
    assert!(white.legal_moves.contains(&mv("a1a6")));

    // White expects to come out on h3; the rook takes the knight on a6 and stays there.
    let event = state.apply(&variant, &mv("a1a6")).unwrap();
    assert_eq!(
        (event.landed, event.captured.is_some(), event.revealed),
        (sq("a6"), true, None)
    );
    assert!(state.board.get(sq("h3")).is_none());
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(white.my_last_landing, Some(sq("a6")));
    assert_eq!(white.collision, None);
}

#[test]
fn a_hidden_piece_on_the_exit_stops_what_cannot_capture() {
    // The knight jumps onto a6 and comes out on h3, far from every white piece.
    let setup = ["1n2k3", "8", "8", "P7", "8", "8", "8", "R3K3"];
    let hide = ["e1d1", "b8b8*ambush", "d1e1", "b8a6"];

    // A rook captures it through the portal like any piece.
    let variant = ambush_portal(&setup);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &hide);
    assert!(state.board.get(sq("h3")).unwrap().hidden);
    play(&variant, &mut state, &["a5a6", "e8d8"]);
    // The pawn push was refused by the hidden knight on the exit: nothing moved, it is revealed.
    assert!(state.board.get(sq("a5")).is_some());
    assert!(!state.board.get(sq("h3")).unwrap().hidden);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.collision.map(|collision| (collision.landed, collision.blocker)),
        Some((sq("a5"), sq("h3")))
    );
    assert_eq!(white.my_last_landing, Some(sq("a5")));

    let variant = ambush_portal(&["1n2k3", "8", "8", "8", "8", "8", "8", "R3K3"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &hide);
    let event = state.apply(&variant, &mv("a1a6")).unwrap();
    assert_eq!((event.landed, event.captured.is_some()), (sq("h3"), true));
}

fn detected(variant: &Variant, state: &GameState, target: Square, viewer: Color) -> bool {
    state.board.pieces().any(|(square, piece)| {
        let range = variant.kind(piece.kind).detect;
        piece.color == viewer
            && range > 0
            && square.file.abs_diff(target.file) <= range
            && square.rank.abs_diff(target.rank) <= range
    })
}

#[test]
fn random_games_keep_the_map_and_the_secrets_intact() {
    for id in [
        "rocks-fog",
        "river-10",
        "quake-fog",
        "wild-12",
        "mega-16",
        "xiangqi-fog",
        "mythic-fog",
    ] {
        let variant = variant(id);
        let (seeds, plies) = if id == "mega-16" { (2, 120) } else { (6, 400) };
        for seed in 0..seeds {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            while state.outcome.is_none() && state.ply < plies {
                // The map is the one the schedule says, whatever was played.
                assert_eq!(
                    state.board.tiles(),
                    variant.tiles_at(state.ply),
                    "{id} seed {seed} ply {}",
                    state.ply
                );
                for (square, piece) in state.board.pieces() {
                    let kind = variant.kind(piece.kind);
                    assert!(
                        variant.tile_kind(state.board.tile(square)).lets_in(&kind.tags),
                        "{id} seed {seed}: {} stands on a closed square {square}",
                        kind.id
                    );
                }
                for viewer in [Color::White, Color::Black] {
                    let view = view_for(&variant, &state, viewer);
                    assert_eq!(view.tiles, state.board.tiles());
                    assert_eq!(view.opponent_last_move, None, "{id} is played in the fog");
                    for (square, piece) in state.board.pieces() {
                        if piece.hidden && piece.color != viewer && !detected(&variant, &state, square, viewer) {
                            assert!(
                                !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                                "{id} seed {seed}: {viewer} sees the concealed piece on {square}"
                            );
                        }
                    }
                }
                let moves = view_for(&variant, &state, state.to_move).legal_moves;
                assert_eq!(moves, state.legal_moves(&variant));
                let choice = moves[rng.index(moves.len())].clone();
                state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("{id} seed {seed}: {choice} was offered but refused: {error}"));
            }
        }
    }
}

#[test]
fn every_shipped_variant_plays_to_the_end_and_is_reproducible() {
    for id in VARIANT_IDS {
        // The two largest boards are covered by the bounded test above.
        if matches!(
            id,
            "mega-16"
                | "wild-12"
                | "standard"
                | "xiangqi"
                | "shogi-lite"
                | "capablanca"
                | "shatranj"
                | "makruk"
                | "courier"
                | "hill"
                | "sanctum-10"
                | "beasts-10"
                | "knightmate"
                | "rifle"
                | "andernach"
                | "three-check"
                | "crazyhouse"
                | "shogi"
                | "minishogi"
                | "janggi"
                | "scattered"
                | "scattered-gates"
                | "circular"
                | "byzantine"
                | "standard-facedown"
                | "xiangqi-facedown"
        ) {
            continue;
        }
        let variant = variant(id);
        let first = random_game(&variant, 11);
        let outcome = first.outcome.expect("the game ended");
        assert!(
            matches!(
                outcome,
                Outcome::Win {
                    reason: WinReason::RoyalCaptured
                        | WinReason::Goal
                        | WinReason::Extinction
                        | WinReason::AllCaptured
                        | WinReason::GroupLost
                        | WinReason::Points
                        | WinReason::Stalemate,
                    ..
                } | Outcome::Draw {
                    reason: DrawReason::MoveLimit | DrawReason::NoMoves | DrawReason::Repetition
                }
            ),
            "{id}: {outcome:?}"
        );
        let on_points = matches!(
            outcome,
            Outcome::Win {
                reason: WinReason::Points,
                ..
            }
        );
        assert!(!on_points || variant.points.is_some(), "{id}: {outcome:?}");
        assert_eq!(count_fog(&view_for(&variant, &first, Color::White)), 0);
        let again = random_game(&variant, 11);
        assert_eq!(first.history, again.history, "{id}");
        assert_eq!(first.board, again.board, "{id}");
    }
}

#[test]
fn bad_maps_are_rejected() {
    let base = || {
        let mut def = custom_def(8, false, &KINGS_ONLY);
        def.tiles = vec!["rock".to_string(), "water".to_string()];
        def
    };
    let rows = |rows: [&str; 8]| rows.map(String::from).to_vec();
    let check = |change: &dyn Fn(&mut VariantDef), expected: &str| {
        let mut def = base();
        change(&mut def);
        let error = build_error(&def);
        assert!(error.contains(expected), "expected '{expected}', got: {error}");
    };

    check(&|def| def.tiles.push("lava".to_string()), "unknown tile 'lava'");
    check(&|def| def.tiles.push("rock".to_string()), "listed more than once");
    check(&|def| def.tiles.push("plain".to_string()), "must not list 'plain'");
    check(&|def| def.map = vec!["8".to_string(); 7], "map has 7 rows, expected 8");
    check(
        &|def| def.map = rows(["8", "8", "8", "3##4", "8", "8", "8", "8"]),
        "covers 9 files, expected 8",
    );
    check(
        &|def| def.map = rows(["8", "8", "8", "3=4", "8", "8", "8", "8"]),
        "not the symbol of any tile",
    );
    // Pieces must be able to stand where the setup puts them.
    check(
        &|def| def.map = rows(["8", "8", "8", "8", "8", "8", "8", "4#3"]),
        "setup puts the White king on e1, a 'rock' tile it cannot enter",
    );

    let portals =
        |pairs: &[[&str; 2]]| -> Vec<[String; 2]> { pairs.iter().map(|pair| pair.map(String::from)).collect() };
    check(&|def| def.portals = portals(&[["a6", "i3"]]), "portal 1");
    check(&|def| def.portals = portals(&[["a6", "a9"]]), "outside the 8x8 board");
    check(&|def| def.portals = portals(&[["a6", "a6"]]), "joins a6 to itself");
    check(
        &|def| def.portals = portals(&[["a6", "h3"], ["h3", "c4"]]),
        "h3 already belongs to another portal",
    );
    check(
        &|def| {
            def.map = rows(["8", "8", "#7", "8", "8", "8", "8", "8"]);
            def.portals = portals(&[["a6", "h3"]]);
        },
        "a6 is a 'rock' tile, a portal needs a plain square",
    );

    let event = |at_ply, every, first, set: &[[&str; 2]]| chess_core::EventDef {
        at_ply,
        every,
        first,
        set: set.iter().map(|pair| pair.map(String::from)).collect(),
    };
    check(
        &|def| def.events = vec![event(None, None, None, &[["d4", "rock"]])],
        "needs at_ply or every",
    );
    check(
        &|def| def.events = vec![event(Some(3), Some(4), None, &[["d4", "rock"]])],
        "both at_ply and every",
    );
    check(
        &|def| def.events = vec![event(Some(3), None, Some(2), &[["d4", "rock"]])],
        "first only goes with every",
    );
    check(
        &|def| def.events = vec![event(Some(0), None, None, &[["d4", "rock"]])],
        "at least 1",
    );
    check(
        &|def| def.events = vec![event(Some(3), None, None, &[])],
        "changes no square",
    );
    check(
        &|def| def.events = vec![event(Some(3), None, None, &[["d4", "lava"]])],
        "uses the tile 'lava'",
    );
    check(
        &|def| def.events = vec![event(Some(3), None, None, &[["d9", "rock"]])],
        "outside the 8x8 board",
    );
    check(
        &|def| def.events = vec![event(Some(3), None, None, &[["d4", "rock"], ["d4", "plain"]])],
        "changes d4 more than once",
    );
    check(
        &|def| {
            def.portals = portals(&[["a6", "h3"]]);
            def.events = vec![event(Some(3), None, None, &[["h3", "rock"]])];
        },
        "changes h3, which is a portal end",
    );

    // Unknown keys are refused by the parser, like everywhere else.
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

[[events]]
at_ply = 3
set = [["d1", "plain"]]
move_portal = ["a1", "b1"]
"#;
    assert!(VariantDef::from_toml(text).is_err());
}

#[test]
fn tile_files_are_validated() {
    let rock = common::TILE_FILES[0];
    let tile = TileDef::from_toml(rock).unwrap();
    assert_eq!((tile.id.as_str(), tile.symbol.as_str()), ("rock", "#"));
    assert_eq!(tile_defs().len(), 29);

    for (change, expected) in [
        (("symbol = \"#\"", "symbol = \"R\""), "not a letter"),
        (("symbol = \"#\"", "symbol = \"7\""), "not a letter"),
        (("symbol = \"#\"", "symbol = \".\""), "reserved"),
        (("symbol = \"#\"", "symbol = \"##\""), "exactly one"),
        (("id = \"rock\"", "id = \"plain\""), "built-in"),
        (("enter = \"tags\"", "enter = \"none\""), "enter_tags is only read"),
        (
            ("enter_tags = [\"flying\"]", "enter_tags = []"),
            "needs a non-empty enter_tags",
        ),
        (
            (
                "pass_tags = [\"flying\", \"phasing\"]",
                "pass_tags = [\"flying\", \"flying\"]",
            ),
            "more than once",
        ),
    ] {
        let error = TileDef::from_toml(&rock.replace(change.0, change.1))
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{change:?}: unexpected message: {error}");
    }
    assert!(
        TileDef::from_toml(&format!("{rock}\nstop = true\n")).is_err(),
        "unknown field"
    );
}

#[test]
fn lame_leapers_and_hoppers_on_a_map() {
    // The xiangqi pieces on a board with a rock: a rock on the horse's leg blocks it like a
    // piece, but a rock is not a screen for the cannon.
    let mut def = common::variant_def("xiangqi");
    def.tiles = vec!["rock".to_string()];
    let variant = build(&def);
    let rock = variant.tile_by_id("rock").unwrap();
    let place = |pieces: &[(&str, Color, &str)], rocks: &[&str]| {
        let mut board = Board::empty(9, 10);
        for (square, color, id) in pieces {
            board.set(sq(square), Some(Piece::new(*color, variant.kind_by_id(id).unwrap())));
        }
        for square in rocks {
            board.set_tile(sq(square), rock);
        }
        board
    };
    let board = place(&[("e5", Color::White, "horse")], &["e6"]);
    assert_eq!(targets(&variant, &board, "e5"), ["c4", "c6", "d3", "f3", "g4", "g6"]);
    // A rock where the horse would land only costs that square.
    let board = place(&[("e5", Color::White, "horse")], &["f7"]);
    assert_eq!(count(&variant, &board, "e5"), 7);
    // The cannon stops in front of the rock and cannot use it to capture the chariot behind.
    let board = place(
        &[("e2", Color::White, "cannon"), ("e8", Color::Black, "chariot")],
        &["e5"],
    );
    let reached = targets(&variant, &board, "e2");
    assert!(reached.contains(&"e4".to_string()));
    assert!(!reached.contains(&"e5".to_string()) && !reached.contains(&"e8".to_string()));
    // With a piece as the screen in front of the rock, the shot still ends at the rock.
    let board = place(
        &[
            ("e2", Color::White, "cannon"),
            ("e3", Color::White, "soldier"),
            ("e8", Color::Black, "chariot"),
        ],
        &["e5"],
    );
    assert!(!targets(&variant, &board, "e2").contains(&"e8".to_string()));
    let board = place(
        &[
            ("e2", Color::White, "cannon"),
            ("e3", Color::White, "soldier"),
            ("e8", Color::Black, "chariot"),
        ],
        &[],
    );
    assert!(targets(&variant, &board, "e2").contains(&"e8".to_string()));
}

#[test]
fn bad_zones_are_rejected() {
    let zone = |id: &str, squares: &[&str]| chess_core::ZoneDef {
        id: id.to_string(),
        squares: squares.iter().map(|square| square.to_string()).collect(),
        shared: false,
    };
    let check = |zones: Vec<chess_core::ZoneDef>, expected: &str| {
        let mut def = custom_def(8, false, &KINGS_ONLY);
        def.zones = zones;
        let error = build_error(&def);
        assert!(error.contains(expected), "expected '{expected}', got: {error}");
    };
    check(vec![zone("Palace", &["d1:f3"])], "zone id 'Palace'");
    check(
        vec![zone("palace", &["d1:f3"]), zone("palace", &["a1"])],
        "defined more than once",
    );
    check(vec![zone("palace", &[])], "has no squares");
    check(vec![zone("palace", &["d1:f9"])], "zone 'palace': \"d1:f9\"");
    check(vec![zone("palace", &["z1"])], "zone 'palace': \"z1\"");

    // A piece that needs a zone the variant does not define.
    let mut def = common::variant_def("xiangqi");
    def.zones.retain(|zone| zone.id != "palace");
    let error = build_error(&def);
    assert!(
        error.contains("the zone 'palace', which this variant does not define"),
        "unexpected message: {error}"
    );
    let mut def = common::variant_def("shogi-lite");
    def.zones.clear();
    assert!(build_error(&def).contains("promotes in the zone 'promotion_zone'"));

    // A zone is mirrored for Black, and corners may come in any order.
    let mut def = custom_def(8, false, &KINGS_ONLY);
    def.zones = vec![zone("corner", &["b2:a1", "h1"])];
    let variant = build(&def);
    let info = variant.info();
    let names = |squares: &[chess_core::Square]| squares.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(names(&info.zones[0].squares[0]), ["a1", "b1", "h1", "a2", "b2"]);
    assert_eq!(names(&info.zones[0].squares[1]), ["a7", "b7", "a8", "b8", "h8"]);
    assert_eq!(info.zones[0].squares.len(), 2, "one set of squares per player");
}

#[test]
fn a_blocked_slide_stops_on_the_last_square_it_may_stand_on() {
    // The rook slides over the chasm on c4 and d4 towards g4; the knight on e4 is in ambush.
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "R3n3", "8", "8", "4K3"]);
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    def.tiles = vec!["chasm".to_string()];
    def.map = ["8", "8", "8", "8", "2^^4", "8", "8", "8"].map(String::from).to_vec();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1d1", "e4e4*ambush"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "e4"), &ViewCell::Empty);
    assert!(white.legal_moves.contains(&mv("a4g4")));
    assert!(!white.legal_moves.contains(&mv("a4c4")), "nobody stands in a chasm");

    let event = state.apply(&variant, &mv("a4g4")).unwrap();
    // Not d4 or c4: the rook cannot stop over the chasm.
    assert_eq!((event.landed, event.revealed), (sq("b4"), Some(sq("e4"))));
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.collision.map(|collision| (collision.landed, collision.blocker)),
        Some((sq("b4"), sq("e4")))
    );
    assert_eq!(white.my_last_landing, Some(sq("b4")));
}

/// Xiangqi pieces without fog, with the ambush action.
fn xiangqi_ambush(setup: [&str; 10]) -> Variant {
    let mut def = common::variant_def("xiangqi-fog");
    def.fog = false;
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    def.setup = setup.map(String::from).to_vec();
    build(&def)
}

#[test]
fn a_hidden_piece_on_the_line_of_fire_stops_the_cannon() {
    // The cannon on b3 aims at the chariot on b10 over the soldier on b7. The horse on b9 hides:
    // there are now two pieces in the way, which White cannot know.
    let variant = xiangqi_ambush(["1r3g3", "1h7", "9", "1s7", "9", "9", "9", "1C7", "9", "3G5"]);
    let mut state = GameState::new(&variant);
    assert!(!state.legal_moves(&variant).contains(&mv("b3b10")));
    play(&variant, &mut state, &["d1d2", "b9b9*ambush"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&white, "b9"), &ViewCell::Empty);
    assert!(white.legal_moves.contains(&mv("b3b10")));

    let event = state.apply(&variant, &mv("b3b10")).unwrap();
    assert_eq!(
        (event.landed, event.captured, event.revealed),
        (sq("b3"), None, Some(sq("b9")))
    );
    assert!(state.board.get(sq("b10")).is_some(), "the chariot was not captured");
    assert!(!state.board.get(sq("b9")).unwrap().hidden);
    assert_eq!(state.to_move, Color::Black, "the turn is spent");
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.collision.map(|collision| (collision.landed, collision.blocker)),
        Some((sq("b3"), sq("b9")))
    );

    // The other way round: a hidden piece is a screen White does not know about. The quiet slide
    // towards b9 is cut short in front of it.
    let variant = xiangqi_ambush(["1r3g3", "9", "9", "9", "1h7", "9", "9", "1C7", "9", "3G5"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d1d2", "b6b6*ambush"]);
    let white = view_for(&variant, &state, Color::White);
    assert!(white.legal_moves.contains(&mv("b3b9")));
    assert!(!white.legal_moves.contains(&mv("b3b10")), "White knows of no screen");
    let event = state.apply(&variant, &mv("b3b9")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("b5"), Some(sq("b6"))));
}

#[test]
fn a_hidden_piece_on_the_leg_stops_a_lame_leaper() {
    // The janggi elephant goes one step straight, then two diagonally: b2 - b3 - c4 - d5. Its
    // second step is out of its detection range.
    let mut def = custom_def(8, false, &["7k", "8", "8", "8", "2r5", "8", "1E6", "7K"]);
    def.pieces = ["king", "rook", "janggi_elephant"].map(String::from).to_vec();
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    assert!(
        !state.legal_moves(&variant).contains(&mv("b2d5")),
        "the rook is in the way"
    );
    play(&variant, &mut state, &["h1h2", "c4c4*ambush"]);
    let white = view_for(&variant, &state, Color::White);
    assert!(white.legal_moves.contains(&mv("b2d5")));

    let event = state.apply(&variant, &mv("b2d5")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("b2"), Some(sq("c4"))));
    assert!(state.board.get(sq("d5")).is_none());
    assert!(
        !state.board.get(sq("b2")).unwrap().moved,
        "a piece that did not leave its square has not moved"
    );
}
