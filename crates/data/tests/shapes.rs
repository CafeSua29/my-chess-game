//! Roadmap 40: octagons, diamonds and rings. The squares missing from them are holes; the armies
//! stand clear of each other, a pawn promotes at the edge and is only stopped by a hole in the
//! middle, and every rule that fits the number of players is played on them.

use std::path::Path;
use std::sync::OnceLock;

use chess_core::{
    ArmySlot, BoardDef, BoardShape, Choices, Color, GameState, PlacedPiece, PositionDef, Rng, Square, Variant,
    WinCondition, position_start,
};
use chess_data::Catalog;

const NEW: [&str; 6] = [
    "octagon-10",
    "octagon-14",
    "diamond-12",
    "diamond-16",
    "ring-12",
    "ring-14",
];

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

/// The board as text, top rank first: `#` for a square of it, a space for a hole.
fn outline(variant: &Variant) -> Vec<String> {
    (0..variant.height)
        .rev()
        .map(|rank| {
            let row: String = (0..variant.width)
                .map(|file| {
                    if variant.is_hole(Square::new(file, rank)) {
                        ' '
                    } else {
                        '#'
                    }
                })
                .collect();
            row.trim_end().to_string()
        })
        .collect()
}

#[test]
fn the_boards_have_their_shapes() {
    assert_eq!(
        outline(&compose("classic", "octagon-10", 1)),
        [
            "  ######",
            " ########",
            "##########",
            "##########",
            "##########",
            "##########",
            "##########",
            "##########",
            " ########",
            "  ######",
        ]
    );
    assert_eq!(
        outline(&compose("classic", "diamond-12", 1)),
        [
            "     ##",
            "    ####",
            "   ######",
            "  ########",
            " ##########",
            "############",
            "############",
            " ##########",
            "  ########",
            "   ######",
            "    ####",
            "     ##",
        ]
    );
    assert_eq!(
        outline(&compose("classic", "ring-12", 1)),
        [
            "  ########",
            " ##########",
            "############",
            "############",
            "#####  #####",
            "####    ####",
            "####    ####",
            "#####  #####",
            "############",
            "############",
            " ##########",
            "  ########",
        ]
    );
    let squares = |board: &str| {
        let variant = compose("classic", board, 1);
        let start = variant.initial_board();
        start.squares().filter(|&square| !variant.is_hole(square)).count()
    };
    assert_eq!(NEW.map(squares), [88, 172, 84, 144, 120, 160]);
}

/// Two play for checkmate, four until one is left; with as many pieces as the board says.
#[test]
fn the_classic_game_is_won_as_on_every_board() {
    for (board, pieces) in NEW.iter().zip([32, 64, 32, 48, 32, 64]) {
        let variant = compose("classic", board, 1);
        let two = variant.players().len() == 2;
        assert_eq!(variant.win == WinCondition::Checkmate, two, "{board}");
        assert_eq!(variant.initial_board().pieces().count(), pieces, "{board}");
    }
    // The classic army of the ring castles.
    let ring = compose("classic", "ring-12", 1);
    let start = GameState::from_setup(
        &ring,
        chess_core::Setup::new(
            {
                let mut board = ring.initial_board();
                for file in ["h1", "i1"] {
                    board.set(sq(file), None);
                }
                board
            },
            Color::White,
        ),
    )
    .expect("a start");
    let castles = |to: &str| {
        start
            .legal_moves(&ring)
            .iter()
            .any(|mv| mv.from == sq("g1") && mv.to == sq(to))
    };
    assert!(castles("i1"), "the king goes two squares towards the rook on j1");
}

fn position(board: &str, pieces: &[(Color, &str, &str)]) -> (Variant, GameState) {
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
    let variant = catalog().compose_with("classic", board, 1, &choices).expect("composes");
    let start = position_start(&variant, &position, &compose("classic", board, 1)).expect("a fair position");
    (variant, start)
}

/// The moves of the piece on `from`, as text.
fn moves(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut moves: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from))
        .map(ToString::to_string)
        .collect();
    moves.sort();
    moves
}

#[test]
fn a_pawn_promotes_at_the_edge_and_stops_at_the_hole() {
    let kings = [(Color::White, "king", "g1"), (Color::Black, "king", "g12")];
    let with = |more: &[(Color, &'static str, &'static str)]| [&kings, more].concat();
    // Before the hole: no step ahead, and no promotion either; it goes on by taking.
    let (ring, state) = position(
        "ring-12",
        &with(&[
            (Color::White, "pawn", "e4"),
            (Color::White, "pawn", "e5"),
            (Color::Black, "rook", "d6"),
        ]),
    );
    assert!(ring.is_hole(sq("e6")) && ring.is_hole(sq("f5")));
    assert_eq!(moves(&ring, &state, "e4"), [""; 0]);
    assert_eq!(moves(&ring, &state, "e5"), ["e5d6"]);
    assert!(!ring.at_far_end(Color::White, sq("e5")));
    assert!(!ring.at_far_end(Color::Black, sq("f9")), "Black's pawns stop there too");
    // The upper edge of a diamond is where the pawns of the outer files promote.
    let (diamond, state) = position(
        "diamond-12",
        &with(&[(Color::White, "pawn", "c8"), (Color::White, "pawn", "f10")]),
    );
    assert!(diamond.is_hole(sq("c10")));
    assert_eq!(
        moves(&diamond, &state, "c8").len(),
        4,
        "onto c9, the last square of the file"
    );
    assert_eq!(moves(&diamond, &state, "f10"), ["f10f11"]);
    let (octagon, _) = position(
        "octagon-10",
        &[(Color::White, "king", "f1"), (Color::Black, "king", "f10")],
    );
    assert!(octagon.at_far_end(Color::White, sq("a8")) && !octagon.at_far_end(Color::White, sq("a7")));
    assert!(octagon.at_far_end(Color::Black, sq("j3")));
}

/// A line ends at a hole: a rook does not see across the middle of the ring.
#[test]
fn nothing_crosses_a_hole() {
    let (ring, state) = position(
        "ring-12",
        &[
            (Color::White, "king", "g1"),
            (Color::White, "rook", "d6"),
            (Color::White, "knight", "e8"),
            (Color::Black, "king", "j12"),
            (Color::Black, "rook", "i6"),
        ],
    );
    let rook = moves(&ring, &state, "d6");
    assert!(
        rook.contains(&"d6a6".to_string()) && !rook.iter().any(|mv| mv.starts_with("d6e") || mv.starts_with("d6i"))
    );
    // A knight jumps, but not into the hole.
    let knight = moves(&ring, &state, "e8");
    assert!(knight.contains(&"e8g9".to_string()), "{knight:?}");
    assert!(
        !knight.iter().any(|mv| ["e8g7", "e8f6"].contains(&mv.as_str())),
        "{knight:?}"
    );
}

/// Every rule a board takes is played on it, alone and all of them together, with every kind of
/// army; random games go on without a rule broken.
#[test]
fn every_rule_that_fits_is_played_on_the_new_boards() {
    let infos = catalog().mode_infos();
    for board in NEW {
        let two = !board.ends_with("14") && !board.ends_with("16");
        let fits = |id: &str| {
            let info = infos.iter().find(|info| info.id == id).expect(id);
            info.boards.iter().any(|other| other == board)
        };
        for id in [
            "custom", "arcane", "legion", "eastern", "fog", "ambush", "terrain", "objects", "wander", "gates", "front",
            "uneven", "rifle",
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
        assert_eq!(
            fits("shuffle"),
            !["octagon-10", "diamond-12", "diamond-16"].contains(&board),
            "{board}"
        );
        for mode in [
            "classic+fog+terrain+objects",
            "custom+uneven+front+wander",
            "arcane+legion+fog+ambush+traps",
            "eastern+gates+atomic",
        ] {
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

/// Deeper armies go where there is room: not into the hole, nor into the armies at the sides.
#[test]
fn deeper_armies_need_the_room() {
    let supports = |board: &str, ranks: u8| {
        let mode = format!("classic+ranks{ranks}");
        catalog()
            .compose(&mode, board, 1)
            .map(|variant| variant.initial_board().pieces().count())
    };
    assert_eq!(supports("ring-12", 3), Ok(48));
    assert!(supports("ring-12", 4).is_err_and(|error| error.contains("the hole in the middle")));
    assert!(supports("ring-14", 3).is_err_and(|error| error.contains("meet at the cut corners")));
    assert!(supports("octagon-14", 3).is_err_and(|error| error.contains("meet at the cut corners")));
    assert_eq!(supports("octagon-10", 3), Ok(48));
    assert!(supports("octagon-10", 4).is_err_and(|error| error.contains("next to each other")));
    assert_eq!(supports("diamond-12", 3), Ok(48));
    assert_eq!(supports("diamond-16", 3), Ok(72));
    assert!(supports("diamond-16", 4).is_err_and(|error| error.contains("next to each other")));
}

/// Everybody may bring an army there: the squares to fill are those of the ordinary one.
#[test]
fn players_bring_their_own_armies() {
    for board in NEW {
        let muster = catalog().muster("classic", board, 100).expect(board);
        let mut rng = Rng::new(3);
        let army: Vec<ArmySlot> = muster.draw(&[], &mut rng);
        muster.check(&army, &[]).expect(board);
        assert!(
            muster.pool.iter().all(|piece| !piece.family.starts_with("hex")),
            "{board}"
        );
        let players = usize::from(catalog().board(board).expect(board).player_count());
        let choices = Choices {
            armies: vec![army; players],
            ..Choices::default()
        };
        catalog().compose_with("classic", board, 1, &choices).expect(board);
    }
}

#[test]
fn a_shape_that_does_not_work_is_refused() {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("data/boards/ring-12.toml"),
    )
    .expect("the ring");
    let ring = BoardDef::from_toml(&text).expect("valid");
    assert_eq!((ring.shape, ring.corner, ring.hole), (BoardShape::Ring, 2, 4));
    let refused = |from: &str, to: &str| BoardDef::from_toml(&text.replace(from, to)).expect_err(to).to_string();
    assert!(refused("hole = 4", "hole = 3").contains("hole = 3"));
    assert!(refused("hole = 4", "hole = 8").contains("room for the armies"));
    assert!(refused("hole = 4", "").contains("hole = 0"));
    assert!(refused("corner = 2", "corner = 5").contains("corner = 5"));
    assert!(refused("shape = \"ring\"", "shape = \"octagon\"").contains("hole is for a ring"));
    assert!(refused("players = 2", "players = 5").contains("2 to 4 players"));
    assert!(refused("shape = \"ring\"", "shape = \"diamond\"").contains("a cross, an octagon or a ring"));
    assert!(refused("hole = 4\nback", "hole = 4\narmy = { king = [\"g1\"] }\nback").contains("not both"));
}
