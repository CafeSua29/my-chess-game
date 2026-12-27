//! Roadmap 36: armies of more ranks and a drawn front rank on crosses, hexagons and the boards of
//! other games.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use chess_core::{
    BoardShape, Color, FRONT_COST, GameState, Geometry, Move, Rng, Setup, Square, Variant, check_start, piece_cost,
};
use chess_data::Catalog;

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
        Catalog::load(&dir).expect("the shipped data directory is valid")
    })
}

/// The boards that take armies of this many ranks.
const DEEP: [(u8, &[&str]); 5] = [
    (
        3,
        &[
            "square-8",
            "square-10",
            "square-12",
            "square-14",
            "square-16",
            "cross-16",
            "cross-16-3",
            "hex-11-3",
            "hex-15",
            "capablanca",
            "courier",
            "makruk",
            "shatranj",
            "shogi",
            "octagon-10",
            "diamond-12",
            "diamond-16",
            "ring-12",
            "round-18-3",
            "round-22",
        ],
    ),
    (
        4,
        &[
            "square-10",
            "square-12",
            "square-14",
            "square-16",
            "hex-15",
            "janggi",
            "xiangqi",
        ],
    ),
    (5, &["square-12", "square-14", "square-16", "chu-shogi", "kingdoms"]),
    (6, &["square-14", "square-16"]),
    (7, &["square-16"]),
];

/// The boards whose front rank is drawn: all but two.
const NO_FRONT: [&str; 2] = ["commander", "minishogi"];

/// The army of White, square by square, as `(piece id, royal)`.
fn whites(variant: &Variant) -> BTreeMap<Square, String> {
    variant
        .initial_board()
        .pieces()
        .filter(|(_, piece)| piece.color == Color::White)
        .map(|(square, piece)| (square, variant.kind(piece.kind).id.clone()))
        .collect()
}

/// The moves `color` would have if it began, each with whether it takes something.
fn first_moves(variant: &Variant, color: Color) -> Vec<(Move, bool)> {
    let board = variant.initial_board();
    let start = GameState::from_setup(variant, Setup::new(variant.initial_board(), color)).expect("a start");
    start
        .legal_moves(variant)
        .into_iter()
        .map(|mv| {
            let takes = board.get(mv.to).is_some_and(|piece| piece.color != color);
            (mv, takes)
        })
        .collect()
}

/// Whether nobody can take anything with the first move, whoever moves.
fn nothing_hangs(variant: &Variant, label: &str) {
    for &color in variant.players() {
        for (mv, takes) in first_moves(variant, color) {
            assert!(!takes, "{label}: {color} takes with {mv:?}");
        }
    }
}

fn play_on(variant: &Variant, seed: u64, plies: usize, label: &str) {
    let mut rng = Rng::new(seed);
    let mut state = GameState::new(variant);
    for _ in 0..plies {
        if state.outcome.is_some() {
            break;
        }
        let moves = state.legal_moves(variant);
        assert!(!moves.is_empty(), "{label}: a game that goes on has moves");
        let mv = moves[rng.index(moves.len())].clone();
        state
            .apply(variant, &mv)
            .unwrap_or_else(|error| panic!("{label}: {mv:?}: {error}"));
    }
}

#[test]
fn every_board_says_how_deep_its_armies_stand() {
    let infos = catalog().mode_infos();
    for (ranks, boards) in DEEP {
        let info = infos.iter().find(|info| info.ranks == ranks).expect("the rule");
        let mut offered = info.boards.clone();
        offered.sort();
        let mut expected: Vec<String> = boards.iter().map(ToString::to_string).collect();
        expected.sort();
        assert_eq!(offered, expected, "{ranks} ranks");
    }
    let front = infos.iter().find(|info| info.front).expect("the rule");
    let without: Vec<&str> = catalog()
        .boards()
        .iter()
        .map(|board| board.id.as_str())
        .filter(|id| !front.boards.iter().any(|other| other == id))
        .collect();
    assert_eq!(without.len(), NO_FRONT.len(), "{without:?}");
    assert!(NO_FRONT.iter().all(|id| without.contains(id)), "{without:?}");
    // The rest says why.
    let why = |mode: &str, board: &str| catalog().compose(mode, board, 1).expect_err("refused");
    assert!(why("classic+ranks3", "cross-14").contains("cut corners"));
    assert!(why("classic+ranks3", "hex-11").contains("next to each other"));
    assert!(why("classic+ranks3", "xiangqi").contains("already stands 4 ranks deep"));
    assert!(why("classic+ranks3", "round-20-4").contains("already stands 3 ranks deep"));
    assert!(why("classic+ranks4", "round-20-4").contains("strike each other round the board"));
    assert!(why("classic+ranks4", "shogi").contains("two empty ranks"));
    assert!(why("classic+ranks4", "commander").contains("does not stand in ranks"));
    assert!(why("classic+front", "minishogi").contains("no front rank"));
    assert!(why("classic+front", "commander").contains("no front rank"));
}

/// The army of the board stays where it was, but for its front, and every place behind that is
/// taken.
#[test]
fn a_deeper_army_fills_the_ranks_behind_its_front() {
    for (ranks, boards) in DEEP {
        for board in boards {
            let def = catalog().board(board).expect("the board");
            for army in ["classic", "custom", "legion", "classic+eastern", "custom+uneven"] {
                let label = format!("{army}+ranks{ranks} on {board}");
                let deep = catalog()
                    .compose(&format!("{army}+ranks{ranks}"), board, 11)
                    .unwrap_or_else(|error| panic!("{label}: {error}"));
                let usual = catalog().compose("classic", board, 11).expect("the classic army");
                // A game that ends after so many moves goes on longer.
                let plain = catalog().compose(army, board, 11).expect("the same army");
                assert_eq!(plain.max_plies > 0, deep.max_plies > plain.max_plies, "{label}");
                let (now, before) = (whites(&deep), whites(&usual));
                assert!(now.len() > before.len(), "{label}");
                // An octagon and a diamond (roadmap 40): the army follows the outline of the board.
                if matches!(def.shape, BoardShape::Octagon | BoardShape::Diamond) {
                    let hole = deep.tile_by_id("void").expect("cut corners");
                    let board = deep.initial_board();
                    for front in now.keys() {
                        for rank in 0..front.rank {
                            let square = Square::new(front.file, rank);
                            let own = board.tile(square) == hole || now.contains_key(&square);
                            assert!(own, "{label}: nothing on {square}");
                        }
                    }
                } else if def.shape != BoardShape::Hexagon {
                    // On a round board: the sectors of the army, up to the gap behind the last.
                    let files = if def.shape == BoardShape::Round {
                        0..def.width / def.player_count() - 1
                    } else {
                        def.corner..def.width - def.corner
                    };
                    for rank in 1..ranks - 1 {
                        for file in files.clone() {
                            let square = Square::new(file, rank);
                            assert!(now.contains_key(&square), "{label}: nothing on {square}");
                        }
                    }
                    assert!(now.keys().all(|square| square.rank < ranks), "{label}");
                }
                // One royal piece where it was, and as many pawns as before.
                let royals = |variant: &Variant| -> Vec<Square> {
                    let board = variant.initial_board();
                    let mut own: Vec<Square> = board
                        .pieces()
                        .filter(|(_, piece)| piece.color == Color::White && variant.kind(piece.kind).royal)
                        .map(|(square, _)| square)
                        .collect();
                    own.sort();
                    own
                };
                assert_eq!(royals(&deep), royals(&usual), "{label}");
                assert!(deep.initial_board().pieces().count() > 0);
                assert!(
                    check_start(&deep, &GameState::new(&deep), true).is_ok(),
                    "{label}: a king hangs"
                );
                for &color in deep.players() {
                    let moves = first_moves(&deep, color);
                    assert!(
                        moves.len() * 2 >= usize::from(def.width),
                        "{label}: {} moves for {color}",
                        moves.len()
                    );
                }
                play_on(&deep, 5, 40, &label);
            }
            // Cannons shoot over the first screen from the start in xiangqi and janggi, as always.
            if !["xiangqi", "janggi", "kingdoms"].contains(board) {
                let deep = catalog()
                    .compose(&format!("classic+ranks{ranks}"), board, 1)
                    .expect("composes");
                nothing_hangs(&deep, &format!("classic+ranks{ranks} on {board}"));
            }
        }
    }
}

#[test]
fn the_places_of_the_king_go_to_the_strongest_piece() {
    let rank = |mode: &str, board: &str, rank: u8| -> String {
        let variant = catalog().compose(mode, board, 1).expect("composes");
        let army = whites(&variant);
        (0..variant.width)
            .map(|file| army.get(&Square::new(file, rank)).map_or("-", String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(
        rank("classic+ranks4", "xiangqi", 1),
        "chariot horse elephant advisor chariot advisor elephant horse chariot"
    );
    // The cannons stay where they were, and the soldiers in front.
    assert_eq!(
        rank("classic+ranks4", "xiangqi", 2),
        "chariot cannon elephant advisor chariot advisor elephant cannon chariot"
    );
    assert_eq!(
        rank("classic+ranks4", "xiangqi", 3),
        "soldier - soldier - soldier - soldier - soldier"
    );
    assert_eq!(
        rank("classic+ranks3", "makruk", 1),
        "rukh knight khon rukh ferz khon knight rukh"
    );
    assert_eq!(rank("classic+ranks3", "makruk", 2), "bia bia bia bia bia bia bia bia");
    assert_eq!(
        rank("classic+ranks3", "cross-16", 1),
        "- - - - rook knight bishop queen queen bishop knight rook - - - -"
    );
}

/// On a hexagon the pawns stand further on, and the other pieces of the army fill the cells behind.
#[test]
fn an_army_on_a_hexagon_goes_forward() {
    let usual = whites(&catalog().compose("classic", "hex-15", 1).expect("composes"));
    let pawns = |army: &BTreeMap<Square, String>| -> Vec<Square> {
        army.iter()
            .filter(|(_, id)| *id == "hex_pawn")
            .map(|(&square, _)| square)
            .collect()
    };
    for ranks in [3u8, 4] {
        let deep = whites(
            &catalog()
                .compose(&format!("classic+ranks{ranks}"), "hex-15", 1)
                .expect("composes"),
        );
        let steps = ranks - 2;
        let moved: Vec<Square> = pawns(&usual)
            .into_iter()
            .map(|square| Square::new(square.file, square.rank + steps))
            .collect();
        assert_eq!(pawns(&deep), moved, "{ranks} ranks");
        for (square, id) in &usual {
            if id != "hex_pawn" {
                assert_eq!(deep.get(square), Some(id), "{ranks} ranks: {square}");
            }
        }
        // Two queens more, for the queen's own copy and for the king's.
        let queens = |army: &BTreeMap<Square, String>| army.values().filter(|id| *id == "hex_queen").count();
        assert!(queens(&deep) >= queens(&usual) + 2, "{ranks} ranks");
        assert_eq!(deep.values().filter(|id| *id == "hex_king").count(), 1);
    }
}

#[test]
fn the_front_rank_is_drawn_on_every_kind_of_board() {
    let catalog = catalog();
    let costs: BTreeMap<&str, u32> = catalog
        .pieces()
        .iter()
        .map(|piece| (piece.id.as_str(), piece_cost(piece)))
        .collect();
    for board in catalog.boards() {
        if NO_FRONT.contains(&board.id.as_str()) {
            continue;
        }
        let mut kinds: Vec<String> = Vec::new();
        let mut redrawn = 0;
        for (round, army) in [
            "classic",
            "custom",
            "classic+fog",
            "legion",
            "eastern+uneven",
            "classic",
        ]
        .iter()
        .cycle()
        .take(18)
        .enumerate()
        {
            let seed = u64::try_from(round).expect("small");
            let label = format!("{army}+front on {}, seed {seed}", board.id);
            let army_only = army.replace("+uneven", "");
            let variant = catalog
                .compose(&format!("{army}+front"), &board.id, seed)
                .unwrap_or_else(|error| panic!("{label}: {error}"));
            let home = catalog.compose(&army_only, &board.id, seed).expect("the army alone");
            let classic = whites(&catalog.compose("classic", &board.id, seed).expect("the classic army"));
            let now = whites(&variant);
            // The same squares are taken as without the rule.
            assert!(now.keys().eq(whites(&home).keys()), "{label}");
            // The front: where the weakest kind of the classic army stands, in front of the rest.
            let pawn = match board.id.as_str() {
                "xiangqi" | "kingdoms" => "soldier",
                "janggi" => "palace_soldier",
                "shogi" | "chu-shogi" => "shogi_pawn",
                "makruk" => "bia",
                "shatranj" | "courier" => "baidaq",
                _ if board.shape == BoardShape::Hexagon => "hex_pawn",
                _ => "pawn",
            };
            let front: Vec<Square> = classic
                .iter()
                .filter(|(_, id)| *id == pawn)
                .map(|(&square, _)| square)
                .collect();
            // A player of the round board for four has five sectors, one of them the gap to the next.
            let least = if board.id == "round-20-4" { 4 } else { 5 };
            assert!(front.len() >= least, "{label}: {classic:?}");
            for square in &front {
                let id = &now[square];
                assert!(costs[id.as_str()] <= FRONT_COST, "{label}: {id} on {square}");
                if !kinds.contains(id) {
                    kinds.push(id.clone());
                }
            }
            redrawn += usize::from(front.iter().any(|square| now[square] != pawn));
            // Nothing in front takes anything with the first move of its side.
            for (mv, takes) in first_moves(&variant, Color::White) {
                assert!(
                    !front.contains(&mv.from) || !takes,
                    "{label}: {} strikes at once",
                    now[&mv.from]
                );
            }
            check_start(&variant, &GameState::new(&variant), true).unwrap_or_else(|error| panic!("{label}: {error}"));
            if round < 6 {
                play_on(&variant, seed, 40, &label);
            }
        }
        assert!(kinds.len() >= 5, "{}: only {kinds:?} in front", board.id);
        assert!(redrawn >= 12, "{}: drawn {redrawn} times of 18", board.id);
    }
}

/// Everybody draws from the same bag of pieces unless the armies differ.
#[test]
fn the_sides_have_the_same_front_unless_the_armies_differ() {
    for board in ["xiangqi", "shogi", "hex-11", "hex-13-6", "kingdoms", "cross-16-3"] {
        for (mode, alike) in [("classic+front", true), ("classic+front+uneven", false)] {
            let mut differ = 0;
            for seed in 0..6 {
                let variant = catalog().compose(mode, board, seed).expect("composes");
                let count = |color: Color| {
                    let mut ids: Vec<&str> = Vec::new();
                    let start = variant.initial_board();
                    for (_, piece) in start.pieces().filter(|(_, piece)| piece.color == color) {
                        ids.push(&variant.kind(piece.kind).id);
                    }
                    ids.sort_unstable();
                    ids.join(" ")
                };
                let armies: Vec<String> = variant.players().iter().map(|&color| count(color)).collect();
                differ += usize::from(armies.windows(2).any(|pair| pair[0] != pair[1]));
            }
            if alike {
                assert_eq!(differ, 0, "{mode} on {board}");
            } else {
                assert!(differ >= 4, "{mode} on {board}: {differ} of 6");
            }
        }
    }
}

/// Deep armies and drawn fronts together with the rules that lay a map: there is room for all of
/// it wherever both are offered.
#[test]
fn a_map_fits_around_the_deeper_armies() {
    let catalog = catalog();
    let maps = ["terrain", "forest", "objects", "traps", "gates", "wander", "river"];
    let offered: BTreeMap<String, Vec<String>> = catalog
        .mode_infos()
        .into_iter()
        .map(|info| (info.id, info.boards))
        .collect();
    std::thread::scope(|scope| {
        for (ranks, boards) in DEEP {
            for board in boards {
                let offered = &offered;
                scope.spawn(move || {
                    let on = |rule: &&str| offered[*rule].iter().any(|id| id == board);
                    let maps: Vec<&str> = maps.iter().copied().filter(|rule| on(rule)).collect();
                    let mut modes: Vec<String> = maps.iter().map(ToString::to_string).collect();
                    modes.push(maps.join("+"));
                    for rule in modes {
                        for army in ["classic", "custom+front"] {
                            let mode = format!("{army}+ranks{ranks}+{rule}");
                            for seed in 0..3 {
                                let variant = catalog
                                    .compose(&mode, board, seed)
                                    .unwrap_or_else(|error| panic!("{mode} on {board}, seed {seed}: {error}"));
                                assert!(!GameState::new(&variant).legal_moves(&variant).is_empty());
                            }
                        }
                    }
                });
            }
        }
    });
}

/// The board of the bigger hexagon is the usual one with two more rings of cells.
#[test]
fn the_bigger_hexagon_has_the_same_army() {
    let small = catalog().compose("classic", "hex-11", 1).expect("composes");
    let big = catalog().compose("classic", "hex-15", 1).expect("composes");
    assert_eq!(big.geometry(), Geometry::Hex);
    let moved: BTreeMap<Square, String> = whites(&small)
        .into_iter()
        .map(|(square, id)| (Square::new(square.file + 2, square.rank), id))
        .collect();
    assert_eq!(whites(&big), moved);
    nothing_hangs(&big, "hex-15");
}
