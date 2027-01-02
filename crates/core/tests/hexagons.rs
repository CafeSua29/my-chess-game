//! Roadmap 35: what reaches the squares around, or goes by a straight line, on a hexagonal board:
//! blasts, frozen neighbours, captures by withdrawing, approaching and pinching, pushes, lame leaps;
//! and check and checkmate for two players. Coordinates are axial: (1, 0) is the neighbour up and to
//! the right, (0, 1) straight up, (-1, 1) up and to the left.

// Only src/ has to be pure (crates/core/clippy.toml): these tests use the shipped files.
#![allow(clippy::disallowed_methods)]

mod common;

use chess_core::{
    Board, BoardDef, Color, GameState, ModeDef, Move, Outcome, Piece, Square, Variant, VariantDef, WinCondition,
    WinReason, compose, movegen,
};
use common::{build_error, mv, piece_defs, sq, tile_defs};

/// Hexagonal chess for two with `extra` kinds of pieces beside its own.
fn definition(rules: &[&str], extra: &[&str]) -> VariantDef {
    let read = |id: &str| {
        let path = format!("{}/../../data/modes/{id}.toml", env!("CARGO_MANIFEST_DIR"));
        ModeDef::from_toml(&std::fs::read_to_string(path).expect("a mode file")).expect("a mode")
    };
    let parts: Vec<ModeDef> = ["classic"].iter().chain(rules).map(|id| read(id)).collect();
    let mode = ModeDef::combine(&parts.iter().collect::<Vec<_>>()).expect("the parts go together");
    let board = BoardDef::from_toml(include_str!("../../../data/boards/hex-11.toml")).expect("the board");
    let mut def = compose(&mode, &board, &piece_defs(), &tile_defs(), 1).expect("composes");
    for (letter, id) in ["À", "Á", "Â", "Ã", "Ä", "Å"].iter().zip(extra) {
        def.pieces.push(id.to_string());
        def.symbols.insert(id.to_string(), letter.to_string());
    }
    def
}

fn hexagon(rules: &[&str], extra: &[&str]) -> Variant {
    common::build(&definition(rules, extra))
}

/// Both kings in their corners and the pieces of `men`, White to move.
fn position(variant: &Variant, men: &[(&str, Color, &str)]) -> GameState {
    let mut board = Board::empty(variant.width, variant.height);
    board.set_tiles(variant.tiles_at(0));
    for &(square, color, kind) in [("k1", Color::White, "hex_king"), ("a11", Color::Black, "hex_king")]
        .iter()
        .chain(men)
    {
        let kind = variant.kind_by_id(kind).unwrap_or_else(|| panic!("no {kind}"));
        board.set(
            sq(square),
            Some(Piece {
                moved: true,
                ..Piece::new(color, kind)
            }),
        );
    }
    GameState::from_board(variant, board, Color::White, None, 0, 0, None).expect("a valid position")
}

/// The cell `(df, dr)` away from f6, the middle of the board.
fn at(df: i8, dr: i8) -> String {
    let shift = |from: u8, by: i8| u8::try_from(i16::from(from) + i16::from(by)).expect("on the board");
    Square::new(shift(5, df), shift(5, dr)).to_string()
}

fn go(from: &str, to: &str) -> Move {
    mv(&format!("{from}{to}"))
}

fn stands(state: &GameState, square: &str) -> Option<Color> {
    state.board.get(sq(square)).map(|piece| piece.color)
}

const EDGES: [(i8, i8); 6] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)];
const CORNERS: [(i8, i8); 6] = [(1, 1), (-1, -1), (2, -1), (-2, 1), (1, -2), (-1, 2)];

#[test]
fn a_cell_has_six_neighbours() {
    let variant = hexagon(&[], &[]);
    let near: Vec<String> = variant.neighbours(sq("f6")).map(|square| square.to_string()).collect();
    assert_eq!(near.len(), 6, "{near:?}");
    for (df, dr) in EDGES {
        assert!(near.contains(&at(df, dr)));
        assert_eq!(variant.apart(sq("f6"), sq(&at(df, dr))), 1);
    }
    for (df, dr) in CORNERS {
        assert_eq!(variant.apart(sq("f6"), sq(&at(df, dr))), 2, "across a corner");
    }
    assert_eq!(variant.apart(sq("a11"), sq("k1")), 10, "along one side of the grid");
    assert_eq!(variant.apart(sq("f1"), sq("f11")), 10);
}

/// A blast takes the six neighbours: none of the two squares next to the cell on the grid that are
/// further on the hexagon.
#[test]
fn a_blast_reaches_the_six_neighbours() {
    let variant = hexagon(&["atomic"], &[]);
    let mut men = vec![
        ("f3".to_string(), Color::White, "hex_rook"),
        ("f6".to_string(), Color::Black, "hex_rook"),
    ];
    for (df, dr) in EDGES
        .into_iter()
        .chain([(1, 1), (-1, -1)])
        .filter(|&step| step != (0, -1))
    {
        men.push((at(df, dr), Color::Black, "hex_knight"));
    }
    let men: Vec<(&str, Color, &str)> = men
        .iter()
        .map(|(square, color, id)| (square.as_str(), *color, *id))
        .collect();
    let mut state = position(&variant, &men);
    state.apply(&variant, &go("f3", "f6")).expect("the rook takes");
    assert_eq!(stands(&state, "f6"), None);
    for (df, dr) in EDGES {
        assert_eq!(stands(&state, &at(df, dr)), None, "{df} {dr}");
    }
    assert_eq!(stands(&state, &at(1, 1)), Some(Color::Black));
    assert_eq!(stands(&state, &at(-1, -1)), Some(Color::Black));
}

#[test]
fn a_paralyzer_holds_its_six_neighbours() {
    let variant = hexagon(&["fog"], &["hex_gorgon"]);
    for (step, held) in EDGES
        .into_iter()
        .map(|step| (step, true))
        .chain([((1, 1), false), ((-1, -1), false)])
    {
        let gorgon = at(step.0, step.1);
        let state = position(
            &variant,
            &[("f6", Color::White, "hex_rook"), (&gorgon, Color::Black, "hex_gorgon")],
        );
        let moves = state.legal_moves(&variant);
        assert_eq!(!moves.iter().any(|mv| mv.from == sq("f6")), held, "{step:?}");
    }
}

/// Stepping straight away from an enemy piece takes it, along the lines of the edges and of the
/// corners.
#[test]
fn a_fugitive_takes_what_it_leaves_behind() {
    let variant = hexagon(&["fog"], &["hex_fugitive"]);
    for (df, dr) in EDGES.into_iter().chain(CORNERS) {
        let behind = at(-df, -dr);
        let mut state = position(
            &variant,
            &[
                ("f6", Color::White, "hex_fugitive"),
                (&behind, Color::Black, "hex_knight"),
            ],
        );
        state.apply(&variant, &go("f6", &at(df, dr))).expect("it steps away");
        assert_eq!(stands(&state, &behind), None, "{df} {dr}");
    }
    // Not when it goes another way.
    let mut state = position(
        &variant,
        &[("f6", Color::White, "hex_fugitive"), ("f5", Color::Black, "hex_knight")],
    );
    state.apply(&variant, &go("f6", "g6")).expect("it steps aside");
    assert_eq!(stands(&state, "f5"), Some(Color::Black));
}

#[test]
fn an_advancer_takes_what_it_runs_up_to() {
    let variant = hexagon(&["fog"], &["hex_advancer"]);
    for (df, dr) in EDGES.into_iter().chain(CORNERS) {
        let (near, far) = (at(df, dr), at(2 * df, 2 * dr));
        let mut state = position(
            &variant,
            &[("f6", Color::White, "hex_advancer"), (&far, Color::Black, "hex_knight")],
        );
        state.apply(&variant, &go("f6", &near)).expect("it runs up");
        assert_eq!(stands(&state, &far), None, "{df} {dr}");
        assert_eq!(stands(&state, &near), Some(Color::White));
    }
}

/// A piece between two of the other side is taken along each of the three straight lines, and not
/// along a line through the corners.
#[test]
fn a_jailer_pinches_along_the_three_lines() {
    let variant = hexagon(&["fog"], &["hex_jailer"]);
    for (df, dr) in EDGES {
        // The jailer comes to f6 from the side; the victim is next to it, the partner behind.
        let (victim, partner) = (at(df, dr), at(2 * df, 2 * dr));
        let (side, _) = EDGES
            .into_iter()
            .map(|(x, y)| ((x, y), (x, y) != (df, dr) && (x, y) != (-df, -dr)))
            .find(|&(_, aside)| aside)
            .expect("a line aside");
        let start = at(2 * side.0, 2 * side.1);
        let men = [
            (start.as_str(), Color::White, "hex_jailer"),
            (&victim, Color::Black, "hex_knight"),
            (&partner, Color::White, "hex_knight"),
        ];
        let mut state = position(&variant, &men);
        state.apply(&variant, &go(&start, "f6")).expect("it comes");
        assert_eq!(stands(&state, &victim), None, "{df} {dr}");
    }
    let men = [
        ("f3", Color::White, "hex_jailer"),
        (&at(1, 1), Color::Black, "hex_knight"),
        (&at(2, 2), Color::White, "hex_knight"),
    ];
    let mut state = position(&variant, &men);
    state.apply(&variant, &go("f3", "f6")).expect("it comes");
    assert_eq!(
        stands(&state, &at(1, 1)),
        Some(Color::Black),
        "no line of three cells in a row"
    );
}

#[test]
fn a_ram_pushes_along_the_line_it_came() {
    let variant = hexagon(&["fog"], &["hex_battering_ram"]);
    for (df, dr) in EDGES {
        let (near, far) = (at(df, dr), at(2 * df, 2 * dr));
        let mut state = position(
            &variant,
            &[
                ("f6", Color::White, "hex_battering_ram"),
                (&near, Color::Black, "hex_knight"),
            ],
        );
        state.apply(&variant, &go("f6", &near)).expect("it pushes");
        assert_eq!(stands(&state, &near), Some(Color::White), "{df} {dr}");
        assert_eq!(stands(&state, &far), Some(Color::Black), "{df} {dr}");
    }
}

/// The horse of xiangqi on hexagons: the leg is the neighbour from which a step across a corner
/// lands; each of the six stops two leaps.
#[test]
fn the_horse_of_hexagons_has_six_legs() {
    let variant = hexagon(&[], &["hex_ma"]);
    let targets = |men: &[(&str, Color, &str)]| {
        let state = position(&variant, men);
        movegen::destinations_from(&variant, &state.board, sq("f6"))
    };
    let free = targets(&[("f6", Color::White, "hex_ma")]);
    assert_eq!(free.len(), 12);
    let mut stopped = Vec::new();
    for (df, dr) in EDGES {
        let leg = at(df, dr);
        let left = targets(&[("f6", Color::White, "hex_ma"), (&leg, Color::White, "hex_pawn")]);
        assert_eq!(left.len(), 10, "{leg}");
        stopped.extend(free.iter().filter(|square| !left.contains(square)).copied());
    }
    stopped.sort_by_key(|square| (square.file, square.rank));
    stopped.dedup();
    assert_eq!(stopped.len(), 12, "every leap has one leg");
    // Straight up two, then one to the side: over (0, 1), as (1, 2) is one step across a corner on.
    let left = targets(&[("f6", Color::White, "hex_ma"), (&at(0, 1), Color::Black, "hex_pawn")]);
    assert!(!left.contains(&sq(&at(1, 2))) && !left.contains(&sq(&at(-1, 3))));
}

#[test]
fn what_only_works_on_squares_is_refused() {
    assert!(build_error(&definition(&["fog"], &["marshal"])).contains("board of squares"));
    // A lame leap of the squares crosses no one cell of a hexagon.
    assert!(build_error(&definition(&["fog"], &["kingdom_banner"])).contains("lame leap"));
}

/// Two players: a king in check must get out of it, and is mated when it cannot.
#[test]
fn check_and_mate_on_hexagons() {
    let variant = hexagon(&[], &[]);
    assert_eq!(variant.win, WinCondition::Checkmate);
    // Black's king stands in the corner a11, on the lines of a queen and a rook.
    let men = [("d5", Color::White, "hex_queen"), ("b6", Color::White, "hex_rook")];
    let mut state = position(&variant, &men);
    let mating: Vec<Move> = state
        .legal_moves(&variant)
        .into_iter()
        .filter(|mv| {
            let mut next = state.clone();
            next.apply(&variant, mv).expect("a legal move");
            matches!(
                next.outcome,
                Some(Outcome::Win {
                    winner: Color::White,
                    reason: WinReason::Checkmate
                })
            )
        })
        .collect();
    assert!(!mating.is_empty(), "the queen and the rook mate the king in the corner");
    state.apply(&variant, &mating[0]).expect("mate");
    assert!(state.legal_moves(&variant).is_empty());
    // A piece on the line of an enemy rook to its own king stays on that line.
    let men = [
        ("k3", Color::White, "hex_knight"),
        ("k6", Color::Black, "hex_rook"),
        ("e5", Color::White, "hex_rook"),
    ];
    let state = position(&variant, &men);
    let moves = state.legal_moves(&variant);
    assert!(
        !moves.iter().any(|mv| mv.from == sq("k3")),
        "the knight is pinned: {moves:?}"
    );
}
