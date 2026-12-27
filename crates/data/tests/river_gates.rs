//! Roadmap 33: the rules "River" (a river of flowing water between the armies, fords left dry) and
//! "Gates and Levers" (gates that a lever flips). Since roadmap 34 the river runs on any ranks
//! between the armies, its fords going straight across both; before, across the middle.

use std::path::Path;

use chess_core::{Board, Choices, Color, GameState, Move, Setup, Square, Variant, WinCondition};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn tile_at<'v>(variant: &'v Variant, board: &Board, square: Square) -> &'v str {
    &variant.tile_kind(board.tile(square)).id
}

/// The river of a game: for each rank of it, the squares and which way they flow.
fn river(variant: &Variant) -> Vec<(u8, Vec<(Square, &str)>)> {
    let board = variant.initial_board();
    let mut ranks: Vec<(u8, Vec<(Square, &str)>)> = Vec::new();
    for square in board.squares() {
        let id = tile_at(variant, &board, square);
        if !id.starts_with("river_") {
            continue;
        }
        match ranks.iter_mut().find(|(rank, _)| *rank == square.rank) {
            Some((_, row)) => row.push((square, id)),
            None => ranks.push((square.rank, vec![(square, id)])),
        }
    }
    ranks.sort_by_key(|(rank, _)| *rank);
    ranks
}

/// The files left dry on a rank of the river.
fn fords(row: &[(Square, &str)], width: u8) -> Vec<u8> {
    (0..width)
        .filter(|file| row.iter().all(|(square, _)| square.file != *file))
        .collect()
}

#[test]
fn the_river_fills_two_ranks_between_the_armies_but_its_fords() {
    let catalog = catalog();
    let mut ways = Vec::new();
    for board in ["square-10", "square-12", "square-16"] {
        let (width, height) = {
            let board = catalog.board(board).expect("shipped board");
            (board.width, board.height)
        };
        let mut places = std::collections::BTreeSet::new();
        for seed in 0..60 {
            let variant = catalog
                .compose("classic+river", board, seed)
                .expect("the river composes");
            let ranks = river(&variant);
            let label = format!("{board}, seed {seed}");
            let at: Vec<u8> = ranks.iter().map(|(rank, _)| *rank).collect();
            assert_eq!(at.len(), 2, "{label}: {at:?}");
            assert_eq!(at[1], at[0] + 1, "{label}: two ranks next to each other");
            // Both armies start with a dry rank in front of them.
            assert!(at[0] >= 3 && at[1] <= height - 4, "{label}: {at:?}");
            places.insert(at[0]);
            let way = ranks[0].1[0].1;
            let mut dry = Vec::new();
            for (rank, row) in &ranks {
                assert!(row.iter().all(|(_, id)| *id == way), "{label}: one way");
                let fords = fords(row, width);
                assert_eq!(fords.len(), usize::from((width / 4).max(1)), "{label}: fords");
                // Fords are a square apart at least, and dry.
                assert!(fords.windows(2).all(|pair| pair[1] - pair[0] > 1), "{label}: {fords:?}");
                for &file in &fords {
                    let square = Square::new(file, *rank);
                    assert_eq!(tile_at(&variant, &variant.initial_board(), square), "plain");
                }
                dry.push(fords);
            }
            assert_eq!(dry[0], dry[1], "{label}: a ford goes straight across");
            ways.push(way.to_string());
            assert_eq!(variant.win, WinCondition::Checkmate);
        }
        // Every place there is, not only the middle.
        assert_eq!(places, (3..=height - 5).collect(), "{board}");
    }
    assert!(
        ways.iter().any(|way| way == "river_east") && ways.iter().any(|way| way == "river_west"),
        "{ways:?}"
    );
}

#[test]
fn the_same_seed_gives_the_same_river() {
    let catalog = catalog();
    for seed in 0..10 {
        let compose = || {
            catalog
                .compose("classic+river+terrain", "square-12", seed)
                .expect("composes")
        };
        let (a, b) = (compose(), compose());
        assert_eq!(a.initial_board(), b.initial_board());
        // The terrain of the other rule stays off the river, and off the fords.
        let board = a.initial_board();
        let ranks: Vec<u8> = river(&a).iter().map(|(rank, _)| *rank).collect();
        assert_eq!(ranks.len(), 2, "seed {seed}");
        for square in board.squares().filter(|square| ranks.contains(&square.rank)) {
            let id = tile_at(&a, &board, square);
            assert!(
                id == "plain" || id.starts_with("river_"),
                "seed {seed}: {id} on {square}"
            );
        }
    }
}

/// A game saved before roadmap 34: the river flows across the middle, each rank the image of the
/// other, and under a half turn the far one flows the other way.
#[test]
fn an_older_game_has_its_river_in_the_middle() {
    let catalog = catalog();
    let old = Choices {
        legacy_maps: true,
        ..Choices::default()
    };
    for (board, half_turn) in [
        ("square-10", false),
        ("square-12", false),
        ("square-16", false),
        ("chu-shogi", true),
    ] {
        for seed in 0..8 {
            let variant = catalog
                .compose_with("classic+river", board, seed, &old)
                .expect("composes");
            let ranks = river(&variant);
            let middle = variant.height / 2;
            let at: Vec<u8> = ranks.iter().map(|(rank, _)| *rank).collect();
            assert_eq!(at, [middle - 1, middle], "{board}, seed {seed}");
            let mut low = fords(&ranks[0].1, variant.width);
            if half_turn {
                low = low.iter().rev().map(|file| variant.width - 1 - file).collect();
            }
            assert_eq!(low, fords(&ranks[1].1, variant.width), "{board}, seed {seed}");
            assert_eq!(ranks[0].1[0].1 != ranks[1].1[0].1, half_turn, "{board}, seed {seed}");
        }
    }
}

#[test]
fn the_river_needs_a_board_of_squares_with_nine_ranks_or_more() {
    let catalog = catalog();
    let info = catalog
        .mode_infos()
        .into_iter()
        .find(|info| info.id == "river")
        .expect("the river rule");
    assert!(info.terrain);
    for board in ["square-10", "square-12", "square-14", "square-16", "shogi"] {
        assert!(info.boards.iter().any(|id| id == board), "{board}");
    }
    for board in ["square-8", "hex-11", "cross-12", "commander", "minishogi"] {
        assert!(!info.boards.iter().any(|id| id == board), "{board}");
    }
    let error = catalog.compose("classic+river", "square-8", 1).expect_err("too small");
    assert!(error.contains("9 ranks or more"), "{error}");
}

/// Shogi leaves three ranks between its armies (roadmap 40): the river is one of them, any, with its
/// fords, and the whole army of both sides stays dry.
#[test]
fn the_river_of_shogi_is_one_rank_wide() {
    let catalog = catalog();
    let mut places = std::collections::BTreeSet::new();
    for mode in [
        "classic+river",
        "classic+river+terrain+objects",
        "custom+fog+river+wander",
    ] {
        for seed in 0..20 {
            let label = format!("{mode}, seed {seed}");
            let variant = catalog.compose(mode, "shogi", seed).expect(&label);
            let start = variant.initial_board();
            let ranks = river(&variant);
            assert_eq!(ranks.len(), 1, "{label}: one rank");
            let (rank, row) = &ranks[0];
            assert!((3..=5).contains(rank), "{label}: between the pawns, not {rank}");
            assert_eq!(fords(row, 9).len(), 2, "{label}");
            assert!(
                row.iter()
                    .all(|(square, id)| start.get(*square).is_none() && *id == row[0].1),
                "{label}"
            );
            places.insert(*rank);
        }
    }
    assert_eq!(places.len(), 3, "anywhere between the armies: {places:?}");
}

#[test]
fn a_board_of_another_game_may_have_a_river_too() {
    let catalog = catalog();
    let info = catalog
        .mode_infos()
        .into_iter()
        .find(|info| info.id == "river")
        .expect("the river rule");
    assert!(info.boards.iter().any(|id| id == "chu-shogi"), "{:?}", info.boards);
    for seed in 0..6 {
        let variant = catalog.compose("classic+river", "chu-shogi", seed).expect("composes");
        let start = variant.initial_board();
        for (rank, row) in river(&variant) {
            assert!(
                row.iter().all(|(square, _)| start.get(*square).is_none()),
                "seed {seed}: rank {rank}"
            );
        }
        assert!(!river(&variant).is_empty(), "seed {seed}");
    }
}

/// Roadmap 39: on the board of Cờ Tam Quốc the water runs across every half, behind the soldiers on
/// the bank, away from the middle file or towards it, the same for every kingdom.
#[test]
fn the_river_of_three_kingdoms_flows_the_same_for_everybody() {
    let catalog = catalog();
    let mut seen = std::collections::BTreeSet::new();
    for mode in ["river", "river+terrain", "custom+uneven+river+gates", "river+wander"] {
        for seed in 0..12 {
            let label = format!("{mode}, seed {seed}");
            let variant = catalog.compose(mode, "kingdoms", seed).expect(&label);
            let board = variant.initial_board();
            let ranks = river(&variant);
            assert_eq!(
                ranks.iter().map(|(rank, _)| *rank).collect::<Vec<_>>(),
                [3, 8, 13],
                "{label}"
            );
            let dry = fords(&ranks[0].1, 9);
            assert!(
                dry.len() == 3 && dry[1] == 4 && dry[0] + dry[2] == 8 && dry[0] < 3,
                "{label}: {dry:?}"
            );
            let way = ranks[0].1[0].1;
            for (rank, row) in &ranks {
                assert_eq!(fords(row, 9), dry, "{label}: the same fords");
                for (square, id) in row {
                    // Left and right of the middle file it flows the other way.
                    assert_eq!(*id == way, square.file < 4, "{label}: {square}");
                    assert!(board.get(*square).is_none(), "{label}: {square}");
                }
                // Nothing else lies on the fords.
                for &file in &dry {
                    let ford = Square::new(file, *rank);
                    assert_eq!(tile_at(&variant, &board, ford), "plain", "{label}: {ford}");
                }
            }
            seen.insert((way.to_string(), dry[0]));
        }
    }
    assert!(seen.len() >= 5, "both ways and different fords: {seen:?}");
}

/// Five ranks of pieces fill every half: the soldiers then stand in the water on the bank, and the
/// points between them stay dry.
#[test]
fn the_river_of_deep_armies_runs_under_the_soldiers() {
    let catalog = catalog();
    for (mode, seed) in [
        ("river+ranks5", 1),
        ("river+ranks5", 2),
        ("custom+river+ranks5+front", 3),
    ] {
        let variant = catalog.compose(mode, "kingdoms", seed).expect(mode);
        let board = variant.initial_board();
        let ranks = river(&variant);
        assert_eq!(
            ranks.iter().map(|(rank, _)| *rank).collect::<Vec<_>>(),
            [4, 9, 14],
            "{mode}"
        );
        for (rank, row) in &ranks {
            let files: Vec<u8> = row.iter().map(|(square, _)| square.file).collect();
            assert_eq!(files, [0, 2, 6, 8], "{mode}, rank {rank}");
            assert!(row.iter().all(|(square, _)| board.get(*square).is_some()), "{mode}");
        }
        // The first move is made, then the soldiers of Shu drift where there is room.
        let mut state = GameState::new(&variant);
        let first = state.legal_moves(&variant)[0].clone();
        let event = state.apply(&variant, &first).expect("a legal move");
        assert!(!event.pushed.is_empty(), "{mode}: {event:?}");
    }
}

/// The water carries the pieces of whoever moved, each the way it flows in that half, and never over
/// the river; random games go through it.
#[test]
fn pieces_drift_along_the_banks_of_the_three_kingdoms() {
    let catalog = catalog();
    let mut drifts = 0;
    for seed in 0..8 {
        let variant = catalog.compose("fog+river", "kingdoms", seed).expect("composes");
        let mut rng = chess_core::Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() && state.ply < 150 {
            let moves = state.legal_moves(&variant);
            let mv = moves[rng.index(moves.len())].clone();
            let event = state.apply(&variant, &mv).expect("a legal move");
            for push in &event.pushed {
                let to = push.to.expect("a current drops nobody");
                let (df, _) = variant
                    .tile_kind(state.board.tile(push.from))
                    .drift
                    .expect("only the river pushes");
                assert_eq!(push.from.rank, to.rank, "seed {seed}");
                assert_eq!(
                    i16::from(to.file) - i16::from(push.from.file),
                    i16::from(df),
                    "seed {seed}"
                );
                drifts += 1;
            }
        }
    }
    assert!(drifts > 20, "{drifts}");
}

/// A piece that stops in the river drifts downstream at the end of its side's turn; a rook sliding
/// into it stops there.
#[test]
fn a_piece_in_the_river_drifts_and_a_slide_stops_there() {
    let catalog = catalog();
    let variant = (0..20)
        .map(|seed| catalog.compose("classic+river", "square-10", seed).expect("composes"))
        .find(|variant| river(variant)[0].1.iter().any(|(square, _)| square.file == 0))
        .expect("a river that flows on the a-file");
    let ranks = river(&variant);
    let (rank, east) = (ranks[0].0, ranks[0].1[0].1 == "river_east");
    let king = variant.kind_by_id("king").expect("king");
    let rook = variant.kind_by_id("rook").expect("rook");
    let piece = chess_core::Piece::new;
    let mut board = variant.initial_board();
    let all: Vec<Square> = board.squares().collect();
    for square in all {
        board.set(square, None);
    }
    board.set(Square::new(5, 0), Some(piece(Color::White, king)));
    board.set(Square::new(5, 9), Some(piece(Color::Black, king)));
    // A rook on the a-file slides up: it stops in the river (the a-file is not a ford).
    board.set(Square::new(0, 0), Some(piece(Color::White, rook)));
    let mut state = GameState::from_setup(&variant, Setup::new(board, Color::White)).expect("a position");
    let moves = state.legal_moves(&variant);
    let ups: Vec<u8> = moves
        .iter()
        .filter(|mv| mv.from == Square::new(0, 0) && mv.to.file == 0)
        .map(|mv| mv.to.rank)
        .collect();
    assert_eq!(ups.iter().max(), Some(&rank), "{ups:?}");
    state
        .apply(&variant, &Move::new(Square::new(0, 0), Square::new(0, rank)))
        .expect("into the river");
    let drifted = if east { 1 } else { 0 };
    let board = state.board.clone();
    assert_eq!(
        board.get(Square::new(drifted, rank)).map(|piece| piece.kind),
        Some(rook),
        "the rook drifts {}",
        if east { "east" } else { "west, off nowhere: it stays" }
    );
}

#[test]
fn every_half_has_a_lever_and_an_open_gate_and_a_lever_flips_them() {
    let catalog = catalog();
    for board in ["square-8", "square-10", "hex-11", "cross-12"] {
        for seed in 0..6 {
            let variant = catalog.compose("classic+gates", board, seed).expect("gates compose");
            assert_eq!(variant.win, WinCondition::CaptureRoyal, "{board}");
            let start = variant.initial_board();
            let count = |id: &str| {
                start
                    .squares()
                    .filter(|&square| tile_at(&variant, &start, square) == id)
                    .count()
            };
            let seats = variant.players().len();
            assert_eq!(count("lever"), seats, "{board}, seed {seed}: a lever for each side");
            assert!(count("gate_open") >= seats, "{board}, seed {seed}");
            assert!(count("gate") >= 1, "{board}, seed {seed}: closed gates");
        }
    }
    // A random game that stops on a lever flips every gate.
    let variant = catalog.compose("classic+gates", "square-10", 2).expect("gates compose");
    let mut state = GameState::new(&variant);
    let mut rng = chess_core::Rng::new(33);
    let mut flipped = false;
    for _ in 0..300 {
        let moves = state.legal_moves(&variant);
        if moves.is_empty() || state.outcome.is_some() {
            break;
        }
        let before = state.board.clone();
        let lever = moves
            .iter()
            .find(|mv| !mv.is_in_place() && tile_at(&variant, &before, mv.to) == "lever");
        let mv = lever.cloned().unwrap_or_else(|| moves[rng.index(moves.len())].clone());
        state.apply(&variant, &mv).expect("a legal move");
        if lever.is_some() {
            for square in before.squares() {
                let (was, now) = (
                    tile_at(&variant, &before, square),
                    tile_at(&variant, &state.board, square),
                );
                match was {
                    "gate" => assert_eq!(now, "gate_open", "{square}"),
                    "gate_open" => assert_eq!(now, "gate", "{square}"),
                    _ => {}
                }
            }
            flipped = true;
            break;
        }
    }
    assert!(flipped, "no lever was reached");
}
