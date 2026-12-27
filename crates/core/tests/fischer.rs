//! Castling as in Chess960 (roadmap 32, `fischer_castling`): the king and the rook start on any
//! files and end on the usual ones, and the move is written as the king onto its rook.

mod common;

use chess_core::{Color, GameState, Move, Variant, perft};
use common::{build, build_error, custom_def, sq, variant};

fn chess960() -> Variant {
    variant("standard").with_fischer_castling().expect("chess castles")
}

fn from(variant: &Variant, fen: &str) -> GameState {
    GameState::from_fen(variant, fen).unwrap_or_else(|error| panic!("{fen}: {error}"))
}

fn castles(variant: &Variant, state: &GameState) -> Vec<String> {
    let mut found: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| state.board.get(mv.to).is_some_and(|piece| piece.color == state.to_move))
        .map(ToString::to_string)
        .collect();
    found.sort();
    found
}

fn play(variant: &Variant, state: &mut GameState, text: &str) {
    let mv: Move = Move::parse(text).unwrap();
    state
        .apply(variant, &mv)
        .unwrap_or_else(|error| panic!("{text}: {error}"));
}

#[test]
fn perft_of_published_chess960_positions() {
    // The first positions of the usual Chess960 perft suite.
    let variant = chess960();
    for (fen, wanted) in [
        (
            "bqnb1rkr/pp3ppp/3ppn2/2p5/5P2/P2P4/NPP1P1PP/BQ1BNRKR w HFhf - 2 9",
            [21, 528, 12_189],
        ),
        (
            "2nnrbkr/p1qppppp/8/1ppb4/6PP/3PP3/PPP2P2/BQNNRBKR w HEhe - 1 9",
            [21, 807, 18_002],
        ),
        (
            "b1q1rrkb/pppppppp/3nn3/8/P7/1PPP4/4PPPP/BQNNRKRB w GE - 1 9",
            [20, 479, 10_471],
        ),
        (
            "qbbnnrkr/2pp2pp/p7/1p2pp2/8/P3PP2/1PPP1KPP/QBBNNR1R w hf - 0 9",
            [22, 593, 13_440],
        ),
    ] {
        let state = from(&variant, fen);
        let counts: Vec<u64> = (1..=3).map(|depth| perft(&variant, &state, depth)).collect();
        assert_eq!(counts, wanted, "{fen}");
    }
}

#[test]
fn from_the_usual_squares_it_is_ordinary_castling() {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let variant = chess960();
    let state = from(&variant, fen);
    assert_eq!(castles(&variant, &state), ["e1a1", "e1h1"]);
    let counts: Vec<u64> = (1..=3).map(|depth| perft(&variant, &state, depth)).collect();
    assert_eq!(counts, [48, 2039, 97_862]);
}

#[test]
fn both_pieces_reach_their_files_from_anywhere() {
    let variant = chess960();
    // (rank, move, where the king and the rook end)
    for (fen, mv, king, rook) in [
        ("4k3/8/8/8/8/8/8/1R4KR w H - 0 1", "g1h1", "g1", "f1"),
        ("4k3/8/8/8/8/8/8/1R4KR w B - 0 1", "g1b1", "c1", "d1"),
        ("4k3/8/8/8/8/8/8/RK6 w A - 0 1", "b1a1", "c1", "d1"),
        ("4k3/8/8/8/8/8/8/4KR2 w F - 0 1", "e1f1", "g1", "f1"),
        ("4k3/8/8/8/8/8/8/5KR1 w G - 0 1", "f1g1", "g1", "f1"),
    ] {
        let mut state = from(&variant, fen);
        assert_eq!(castles(&variant, &state), [mv], "{fen}");
        let pieces = state.board.pieces().count();
        play(&variant, &mut state, mv);
        let kind = |square: &str| {
            state
                .board
                .get(sq(square))
                .map(|piece| variant.kind(piece.kind).id.clone())
        };
        assert_eq!(kind(king).as_deref(), Some("king"), "{fen}");
        assert_eq!(kind(rook).as_deref(), Some("rook"), "{fen}");
        assert_eq!(state.board.pieces().count(), pieces, "{fen}: nobody is taken");
        assert!(
            state
                .board
                .pieces()
                .filter(|(_, piece)| piece.color == Color::White)
                .all(|(_, piece)| piece.moved)
        );
    }
}

#[test]
fn what_stands_in_the_way_or_attacks_the_king_forbids_it() {
    let variant = chess960();
    for (fen, why) in [
        ("4k3/8/8/8/8/8/8/RKN5 w A - 0 1", "a knight where the king lands"),
        ("4k3/8/8/8/8/8/8/RK1N4 w A - 0 1", "a knight where the rook lands"),
        ("2r1k3/8/8/8/8/8/8/RK6 w A - 0 1", "the king would land in check"),
        ("1r2k3/8/8/8/8/8/8/RK6 w A - 0 1", "the king is in check"),
        (
            "3rk3/8/8/8/8/8/8/R4K2 w A - 0 1",
            "the king would cross an attacked square",
        ),
        (
            "4k3/8/8/8/8/8/8/rR1K4 w B - 0 1",
            "the rook that leaves was the king's cover",
        ),
        ("4k3/8/8/8/8/8/8/RK6 w - - 0 1", "no right"),
    ] {
        let state = from(&variant, fen);
        assert_eq!(castles(&variant, &state), Vec::<String>::new(), "{why}");
    }
}

#[test]
fn the_rights_are_read_and_written() {
    let variant = chess960();
    for (fen, written) in [
        ("rk5r/8/8/8/8/8/8/RK5R w HAha - 0 1", "KQkq"),
        ("rk5r/8/8/8/8/8/8/RK5R w Kq - 0 1", "Kq"),
        ("4k3/8/8/8/8/8/8/1K3R1R w F - 0 1", "F"),
        ("4k3/8/8/8/8/8/8/1K3R1R w KF - 0 1", "KF"),
    ] {
        let state = from(&variant, fen);
        let again = state.to_fen(&variant).unwrap();
        assert_eq!(again.split(' ').nth(2), Some(written), "{fen}");
        let back = from(&variant, &again);
        assert_eq!(castles(&variant, &back), castles(&variant, &state), "{fen}");
    }
    for bad in ["4k3/8/8/8/8/8/8/RK6 w K - 0 1", "4k3/8/8/8/8/8/8/RK6 w x - 0 1"] {
        assert!(GameState::from_fen(&variant, bad).is_err(), "{bad}");
    }
}

#[test]
fn under_fog_a_piece_out_of_sight_does_not_show_in_the_list() {
    // The rook ends on d1, which nobody of White sees: castling waits until somebody does, and the
    // list is the same whether a black piece stands there or not.
    let empty_rows = ["8"; 6];
    let mut rows = vec!["1k6"];
    rows.extend(empty_rows);
    rows.push("RK6");
    let mut def = custom_def(8, true, &rows);
    def.fischer_castling = true;
    let variant = build(&def);
    let list = |fen: &str| -> Vec<String> {
        from(&variant, fen)
            .legal_moves(&variant)
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let empty = list("1k6/8/8/8/8/8/8/RK6 w A - 0 1");
    assert_eq!(empty, list("1k6/8/8/8/8/8/8/RK1n4 w A - 0 1"));
    assert!(!empty.contains(&"b1a1".to_string()));
    assert!(list("1k6/8/8/8/8/2N5/8/RK6 w A - 0 1").contains(&"b1a1".to_string()));
}

#[test]
fn only_two_players_on_squares_castle_this_way() {
    assert!(
        variant("xiangqi").with_fischer_castling().is_none(),
        "nothing castles there"
    );
    let mut def = common::variant_def("three-kingdoms");
    def.fischer_castling = true;
    assert!(build_error(&def).contains("fischer_castling"));
}
