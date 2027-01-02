//! Roadmap 41: round boards. The sectors go round, forward from the innermost ring leads over the
//! middle, and every rule that fits the number of players is played on them.

use std::path::Path;
use std::sync::OnceLock;

use chess_core::{
    ArmySlot, BoardDef, BoardShape, Choices, Color, GameState, Geometry, PlacedPiece, PositionDef, Rng, Square,
    Variant, ViewCell, WinCondition, perft, position_start, view_for, visible_squares,
};
use chess_data::Catalog;

const ROUND: [&str; 4] = ["round-18", "round-22", "round-18-3", "round-20-4"];

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
        Catalog::load(&dir).expect("the shipped data directory is valid")
    })
}

fn compose(mode: &str, board: &str, seed: u64) -> Variant {
    catalog()
        .compose(mode, board, seed)
        .unwrap_or_else(|error| panic!("{mode} on {board}, seed {seed}: {error}"))
}

fn sq(text: &str) -> Square {
    Square::parse(text).expect("a square")
}

/// A game of `mode` from a position on `board`, White to move.
fn position(mode: &str, board: &str, pieces: &[(Color, &str, &str)]) -> (Variant, GameState) {
    let position = PositionDef {
        pieces: pieces
            .iter()
            .map(|&(color, piece, square)| PlacedPiece {
                square: sq(square),
                color,
                piece: piece.to_string(),
            })
            .collect(),
        to_move: Color::White,
        tiles: Vec::new(),
    };
    let choices = Choices {
        position: Some(position.clone()),
        ..Choices::default()
    };
    let variant = catalog().compose_with(mode, board, 1, &choices).expect("composes");
    let start = position_start(&variant, &position, &compose(mode, board, 1)).expect("a fair position");
    (variant, start)
}

/// Where the piece on `from` may go, sorted.
fn targets(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut out: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from))
        .map(|mv| mv.to.to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

fn sorted(squares: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = squares.iter().map(ToString::to_string).collect();
    out.sort();
    out
}

fn play(variant: &Variant, state: &mut GameState, moves: &[&str]) {
    for text in moves {
        let mv = text.parse().expect("a move");
        state
            .apply(variant, &mv)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
}

const KINGS: [(Color, &str, &str); 2] = [(Color::White, "king", "e1"), (Color::Black, "king", "n1")];

#[test]
fn everybody_starts_at_the_rim_of_their_own_sectors() {
    for (board, pieces) in ROUND.iter().zip([32, 40, 30, 48]) {
        let variant = compose("classic", board, 1);
        assert_eq!(variant.geometry(), Geometry::Round);
        let start = variant.initial_board();
        assert_eq!(start.pieces().count(), pieces, "{board}");
        let two = variant.players().len() == 2;
        assert_eq!(variant.win == WinCondition::Checkmate, two, "{board}");
        let slice = usize::from(variant.width) / variant.players().len();
        for (square, piece) in start.pieces() {
            assert_eq!(
                usize::from(square.file) / slice,
                piece.color.index(),
                "{board}: {square}"
            );
            assert!(!variant.is_hole(square), "{board}: {square}");
            assert!(!variant.abroad(piece.color, square), "{board}: {square}");
        }
        // The same moves for everybody, and nothing to take.
        let moves: Vec<usize> = variant
            .players()
            .iter()
            .map(|&color| chess_core::movegen::moves_for(&variant, &start, color).len())
            .collect();
        assert!(
            moves.iter().all(|&count| count == moves[0] && count > 10),
            "{board}: {moves:?}"
        );
        for &color in variant.players() {
            assert_eq!(
                chess_core::movegen::captures_for(&variant, &start, color),
                [],
                "{board}: {color}"
            );
        }
    }
    let variant = compose("classic", "round-18", 1);
    let holes: Vec<String> = variant
        .initial_board()
        .squares()
        .filter(|&square| variant.is_hole(square))
        .map(|square| square.to_string())
        .collect();
    assert_eq!(holes, ["i1", "r1", "i2", "r2"]);
}

#[test]
fn a_rook_goes_round_the_ring_and_over_the_middle() {
    let (variant, state) = position(
        "classic",
        "round-18",
        &[
            &KINGS[..],
            &[(Color::White, "rook", "c3"), (Color::Black, "knight", "p3")],
        ]
        .concat(),
    );
    // Along its ring both ways, over the last sector, until the knight; in and out through the middle
    // to the rim of the sector across, l, and back to its own rim.
    assert_eq!(
        targets(&variant, &state, "c3"),
        sorted(&[
            "a3", "b3", "r3", "q3", "p3", "d3", "e3", "f3", "g3", "h3", "i3", "j3", "k3", "l3", "m3", "n3", "o3", "c4",
            "l4", "l2", "l1", "c2", "c1",
        ])
    );
    // Alone on its ring it goes all the way round, but not back onto itself.
    let (variant, state) = position(
        "classic",
        "round-18",
        &[&KINGS[..], &[(Color::White, "rook", "c4")]].concat(),
    );
    assert_eq!(targets(&variant, &state, "c4").len(), 17 + 3 + 3);
}

#[test]
fn a_bishop_keeps_its_colour_over_the_middle() {
    let (variant, state) = position(
        "classic",
        "round-18",
        &[&KINGS[..], &[(Color::White, "bishop", "c3")]].concat(),
    );
    // In on both slants, over the middle beside the sector across (b4 to j4, d4 to n4) and out again.
    let bishop = targets(&variant, &state, "c3");
    assert_eq!(
        bishop,
        sorted(&[
            "b4", "j4", "i3", "h2", "g1", "d4", "n4", "o3", "p2", "q1", "b2", "a1", "d2",
        ])
    );
    let colour = |square: Square| (square.file + square.rank) % 2;
    assert!(
        bishop.iter().all(|square| colour(sq(square)) == colour(sq("c3"))),
        "{bishop:?}"
    );
}

#[test]
fn a_pawn_goes_in_over_the_middle_and_out_to_promote() {
    let (variant, state) = position(
        "classic",
        "round-18",
        &[
            &KINGS[..],
            &[
                (Color::White, "pawn", "c4"),
                (Color::White, "pawn", "l3"),
                (Color::White, "pawn", "p2"),
                (Color::White, "pawn", "b2"),
                (Color::Black, "pawn", "k2"),
                (Color::Black, "pawn", "o1"),
                (Color::Black, "rook", "m4"),
            ],
        ]
        .concat(),
    );
    // Straight over the middle, and slanting over it to take; the pawn that has not moved goes two.
    assert_eq!(targets(&variant, &state, "c4"), ["l4", "m4"]);
    // Among Black's sectors forward is outwards.
    assert_eq!(targets(&variant, &state, "l3"), ["k2", "l2"]);
    assert_eq!(targets(&variant, &state, "p2"), ["o1", "p1"]);
    assert_eq!(targets(&variant, &state, "b2"), ["b3", "b4"]);
    let promotes = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.to == sq("p1"))
        .count();
    assert_eq!(promotes, 4, "queen, rook, bishop or knight on Black's rim");
    assert!(variant.at_far_end(Color::White, sq("p1")) && !variant.at_far_end(Color::White, sq("c1")));
    assert!(variant.at_far_end(Color::Black, sq("c1")) && !variant.at_far_end(Color::Black, sq("p1")));
    // A pawn that went round to the gap has nothing left ahead of it: it promotes there.
    assert!(variant.at_far_end(Color::White, sq("r3")) && !variant.at_far_end(Color::White, sq("i3")));
}

#[test]
fn castling_and_en_passant_are_those_of_chess() {
    let (variant, mut state) = position(
        "classic",
        "round-18",
        &[
            (Color::White, "king", "e1"),
            (Color::White, "rook", "a1"),
            (Color::White, "rook", "h1"),
            (Color::White, "pawn", "c2"),
            (Color::Black, "king", "n1"),
            (Color::Black, "rook", "j1"),
            (Color::Black, "rook", "q1"),
            (Color::Black, "pawn", "b4"),
        ],
    );
    assert_eq!(
        targets(&variant, &state, "e1"),
        ["c1", "d1", "d2", "e2", "f1", "f2", "g1"],
        "two squares towards both rooks"
    );
    // A black pawn among White's sectors goes outwards, and takes the pawn that passed it.
    play(&variant, &mut state, &["c2c4"]);
    assert_eq!(targets(&variant, &state, "b4"), ["b3", "c3"]);
    assert_eq!(
        targets(&variant, &state, "n1"),
        ["l1", "m1", "m2", "n2", "o1", "o2", "p1"],
        "Black castles both ways too"
    );
    play(&variant, &mut state, &["b4c3"]);
    assert!(state.board.get(sq("c4")).is_none(), "taken in passing");
    play(&variant, &mut state, &["e1g1"]);
    assert_eq!(
        state
            .board
            .get(sq("f1"))
            .map(|piece| variant.kind(piece.kind).id.clone()),
        Some("rook".to_string())
    );
}

#[test]
fn squares_are_measured_round_the_board() {
    let variant = compose("classic", "round-18", 1);
    for (a, b, apart) in [
        ("a1", "r1", 1),
        ("a1", "q3", 2),
        ("c4", "l4", 1),
        ("c4", "m4", 1),
        ("c4", "n4", 2),
        ("c1", "l1", 7),
        ("a1", "j1", 7),
        ("e2", "e2", 0),
    ] {
        assert_eq!(variant.apart(sq(a), sq(b)), apart, "{a}-{b}");
        assert_eq!(variant.apart(sq(b), sq(a)), apart, "{b}-{a}");
    }
    let near: Vec<Square> = variant.neighbours(sq("a4")).collect();
    assert_eq!(near.len(), 8, "{near:?}");
    assert!(
        ["r4", "r3", "j4", "i4", "k4"]
            .iter()
            .all(|square| near.contains(&sq(square))),
        "{near:?}"
    );
}

/// A mover that does not know of a piece in ambush runs into it, whichever way round it goes, and a
/// piece seen by nobody is in no view.
#[test]
fn hidden_pieces_are_run_into_round_the_ring_and_over_the_middle() {
    let hidden = |more: &[(Color, &'static str, &'static str)], concealed: &str| {
        let (variant, mut state) = position("classic+ambush", "round-18", &[&KINGS[..], more].concat());
        let mut piece = state.board.get(sq(concealed)).expect("a piece");
        piece.hidden = true;
        state.board.set(sq(concealed), Some(piece));
        (variant, state)
    };
    // From c3 the long way round to p3 passes m3, the short way r3 and q3.
    for (at, to, lands) in [("l2", "l1", "l3"), ("q3", "p3", "p3")] {
        let (variant, mut state) = hidden(&[(Color::White, "rook", "c3"), (Color::Black, "knight", at)], at);
        let view = view_for(&variant, &state, Color::White);
        let cell = &view.cells[usize::from(sq(at).rank) * 18 + usize::from(sq(at).file)];
        assert!(!matches!(cell, ViewCell::Piece { .. }), "{at} is seen: {cell:?}");
        assert!(targets(&variant, &state, "c3").contains(&to.to_string()));
        play(&variant, &mut state, &[&format!("c3{to}")]);
        let landed = state.history.last().expect("an event").landed;
        // Over the middle it stops before the piece; on the ring the other way round is free.
        assert_eq!(landed, sq(lands), "met on {at}");
    }
    // Hidden on both ways round, it is met on one of them.
    let (variant, mut state) = hidden(
        &[
            (Color::White, "rook", "c3"),
            (Color::Black, "knight", "q3"),
            (Color::Black, "bishop", "m3"),
        ],
        "q3",
    );
    let mut bishop = state.board.get(sq("m3")).expect("a bishop");
    bishop.hidden = true;
    state.board.set(sq("m3"), Some(bishop));
    play(&variant, &mut state, &["c3p3"]);
    let landed = state.history.last().expect("an event").landed;
    assert!([sq("r3"), sq("l3")].contains(&landed), "{landed}");
}

/// Nobody is told what an enemy piece out of sight is: with every such piece changed into a knight the
/// view is the same, and none of them is in it.
#[test]
fn the_fog_keeps_its_secrets_round_the_board() {
    for (board, mode) in ROUND
        .into_iter()
        .flat_map(|board| [(board, "classic+fog"), (board, "classic+fog+ambush")])
    {
        let variant = compose(mode, board, 1);
        let knight = variant.kind_by_id("knight").expect("knights");
        for seed in 0..3 {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            for _ in 0..80 {
                let moves = state.legal_moves(&variant);
                if state.outcome.is_some() || moves.is_empty() {
                    break;
                }
                for &viewer in variant.players() {
                    let label = format!("{mode} on {board}: {viewer} at ply {}", state.ply);
                    let view = view_for(&variant, &state, viewer);
                    let mut other = state.clone();
                    for (square, mut piece) in state.board.pieces().filter(|(_, piece)| piece.color != viewer) {
                        let shown = &view.cells[state.board.index(square)];
                        if matches!(shown, ViewCell::Piece { color, .. } if *color == piece.color) {
                            continue;
                        }
                        if !variant.kind(piece.kind).royal {
                            piece.kind = knight;
                            other.board.set(square, Some(piece));
                        }
                    }
                    let changed = view_for(&variant, &other, viewer);
                    assert_eq!(view.cells, changed.cells, "{label}");
                    assert_eq!(view.legal_moves, changed.legal_moves, "{label}");
                    // What hides in ambush blocks nothing as far as the viewer knows, so it sees past it.
                    if variant.ambush.is_some() {
                        continue;
                    }
                    let sight = visible_squares(&variant, &state.board, viewer);
                    for (index, cell) in view.cells.iter().enumerate() {
                        if let ViewCell::Piece { color, .. } = cell {
                            assert!(
                                *color == viewer || sight[index],
                                "{label}: a {color} piece out of sight"
                            );
                        }
                    }
                }
                state
                    .apply(&variant, &moves[rng.index(moves.len())])
                    .expect("a legal move");
            }
        }
    }
}

/// Every rule a round board takes is played on it, with every kind of army; random games go on
/// without a rule broken.
#[test]
fn every_rule_that_fits_is_played_on_round_boards() {
    let infos = catalog().mode_infos();
    for board in ROUND {
        let two = compose("classic", board, 1).players().len() == 2;
        let fits = |id: &str| {
            let info = infos.iter().find(|info| info.id == id).expect(id);
            info.boards.iter().any(|other| other == board)
        };
        for id in [
            "custom", "eastern", "fog", "ambush", "terrain", "objects", "wander", "gates", "traps", "front", "uneven",
            "rifle", "atomic",
        ] {
            assert!(fits(id), "{id} on {board}");
        }
        for id in [
            "drops",
            "circe",
            "double",
            "giveaway",
            "checks",
            "benedict",
            "extinction",
            "progressive",
        ] {
            assert_eq!(fits(id), two, "{id} on {board}");
        }
        assert!(!fits("river"), "{board}");
        assert_eq!(fits("shuffle"), board != "round-20-4", "{board}");
        let mut modes = vec![
            "classic+fog+terrain+objects",
            "custom+uneven+front+wander",
            "custom+fog+ambush+traps",
            "eastern+gates+atomic",
            "classic+forced+rifle+forest",
        ];
        if two {
            modes.extend([
                "classic+drops",
                "classic+circe",
                "custom+double+fog",
                "classic+giveaway",
                "classic+checks+terrain",
                "custom+benedict",
                "classic+extinction+stalemate",
                "classic+progressive",
                "classic+andernach",
            ]);
        }
        for mode in modes {
            for seed in 0..3 {
                let variant = compose(mode, board, seed);
                let label = format!("{mode} on {board}, seed {seed}");
                let mut rng = Rng::new(seed);
                let mut state = GameState::new(&variant);
                for _ in 0..60 {
                    let moves = state.legal_moves(&variant);
                    if state.outcome.is_some() || moves.is_empty() {
                        break;
                    }
                    state
                        .apply(&variant, &moves[rng.index(moves.len())])
                        .unwrap_or_else(|error| panic!("{label}: {error}"));
                    let holes = state
                        .board
                        .pieces()
                        .filter(|(square, _)| variant.is_hole(*square))
                        .count();
                    assert_eq!(holes, 0, "{label}: a piece in a hole");
                }
            }
        }
    }
}

/// The map lies anywhere, on squares of the board, as much of it for everybody.
#[test]
fn every_player_has_a_share_of_the_map() {
    for board in ROUND {
        for seed in 0..6 {
            let variant = compose("classic+objects", board, seed);
            let players = variant.players().len();
            let slice = usize::from(variant.width) / players;
            let start = variant.initial_board();
            let mut each = vec![0; players];
            for square in start.squares().filter(|&square| start.tile(square) != 0) {
                if !variant.is_hole(square) {
                    each[usize::from(square.file) / slice] += 1;
                }
            }
            assert!(
                each.iter().all(|&count| count == each[0] && count > 0),
                "{board}, seed {seed}: {each:?}"
            );
        }
    }
}

#[test]
fn deeper_armies_need_a_deeper_gap() {
    let ranks = |board: &str, ranks: u8| {
        catalog()
            .compose(&format!("classic+ranks{ranks}"), board, 1)
            .map(|variant| variant.initial_board().pieces().count())
    };
    assert!(ranks("round-18", 3).is_err_and(|error| error.contains("strike each other round the board")));
    assert_eq!(ranks("round-22", 3), Ok(60));
    assert!(ranks("round-22", 4).is_err_and(|error| error.contains("strike each other round the board")));
    assert_eq!(ranks("round-18-3", 3), Ok(45));
}

#[test]
fn players_bring_their_own_armies_to_round_boards() {
    for board in ROUND {
        let muster = catalog().muster("classic", board, 100).expect(board);
        let mut rng = Rng::new(3);
        let army: Vec<ArmySlot> = muster.draw(&[], &mut rng);
        muster.check(&army, &[]).expect(board);
        let players = usize::from(catalog().board(board).expect(board).player_count());
        let choices = Choices {
            armies: vec![army; players],
            ..Choices::default()
        };
        catalog().compose_with("classic", board, 1, &choices).expect(board);
    }
}

/// What means nothing on a round board is refused, with the reason.
#[test]
fn a_round_board_says_what_it_does_not_know() {
    let def = |piece: &str| {
        // The withdrawer needs a game that is won by taking the king.
        let (mode, board) = (catalog().mode("classic+fog"), catalog().board("round-18"));
        let (mode, board) = (mode.expect("a mode"), board.expect("a board"));
        let (pieces, tiles) = (catalog().pieces(), catalog().tiles());
        let mut def = chess_core::compose(&mode, board, pieces, tiles, 1).expect("a definition");
        def.pieces.push(piece.to_string());
        def.symbols.insert(piece.to_string(), "É".to_string());
        Variant::build(&def, pieces, tiles).map(drop)
    };
    let error = def("rook").expect_err("listed twice").to_string();
    assert!(error.contains("more than once"), "{error}");
    // Every way of moving is known since roadmap 43.
    for piece in ["withdrawer", "griffon", "lion"] {
        def(piece).expect(piece);
    }
    let refused = |change: &dyn Fn(&mut BoardDef)| {
        let mut board = catalog().board("round-18").expect("a board").clone();
        change(&mut board);
        board.validate().expect_err("refused").to_string()
    };
    assert!(refused(&|board| board.width = 17).contains("even number of sectors"));
    assert!(refused(&|board| board.width = 24).contains("outside 6..=22"));
    assert!(refused(&|board| board.height = 3).contains("outside 4..=16"));
    assert!(refused(&|board| board.moat = 4).contains("leaves no ring to pass"));
    assert!(refused(&|board| board.moat = 0).contains("back lists 8 pieces for a side 9 squares wide"));
    assert!(refused(&|board| board.shape = BoardShape::Rectangle).contains("outside 6..=16"));
}

/// The two games of the ring: the pawns run away from their pieces on both sides, and six sectors on
/// they stand where the pieces of the other player began.
#[test]
fn ring_pawns_run_both_ways_round_to_the_far_line() {
    for (id, promotes) in [("circular", true), ("byzantine", false)] {
        let variant = catalog().variant(id).expect("shipped");
        let mut state = GameState::new(variant);
        assert_eq!(state.board.pieces().count(), 32, "{id}");
        assert_eq!(targets(variant, &state, "f1"), sorted(&["g1"]), "{id}");
        assert_eq!(targets(variant, &state, "c4"), sorted(&["b4"]), "{id}");
        play(
            variant,
            &mut state,
            &["f1g1", "n4o4", "g1h1", "o4p4", "h1i1", "p4a4", "i1j1", "n3o3"],
        );
        // Face to face with the pawn on k1 it can only take, on the ring beside its own.
        assert_eq!(targets(variant, &state, "j1"), sorted(&["k2"]), "{id}");
        play(variant, &mut state, &["j1k2", "o3p3"]);
        let last: Vec<String> = state
            .legal_moves(variant)
            .iter()
            .filter(|mv| mv.from == sq("k2") && mv.to == sq("l1"))
            .map(ToString::to_string)
            .collect();
        // On the line a pawn may turn into one of four pieces, or go on as it is.
        let choices: &[&str] = if promotes {
            &["k2l1", "k2l1=queen", "k2l1=rook", "k2l1=bishop", "k2l1=knight"]
        } else {
            &["k2l1"]
        };
        assert_eq!(last, choices, "{id}");
        // The innermost ring is the hole: nobody crosses it.
        assert!(state.legal_moves(variant).iter().all(|mv| mv.to.rank < 4), "{id}");
    }
}

/// The same numbers as a count written on its own from the rules.
#[test]
fn perft_on_round_boards() {
    for (board, nodes) in [
        ("round-18", [20u64, 400, 9380]),
        ("round-22", [28, 784, 26920]),
        ("round-18-3", [12, 144, 1728]),
    ] {
        let variant = compose("classic", board, 1);
        let state = GameState::new(&variant);
        let counted = [1, 2, 3].map(|depth| perft(&variant, &state, depth));
        assert_eq!(counted, nodes, "{board}");
    }
    for (id, nodes) in [("circular", [12u64, 144, 2040]), ("byzantine", [14, 196, 2912])] {
        let variant = catalog().variant(id).expect("shipped");
        let state = GameState::new(variant);
        let counted = [1, 2, 3].map(|depth| perft(variant, &state, depth));
        assert_eq!(counted, nodes, "{id}");
    }
}
