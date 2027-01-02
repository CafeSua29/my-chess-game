//! Games of more than two players and hexagonal boards (roadmap 15): the armies are turned to every
//! seat (the map too in games from before roadmap 34), the turn goes round and skips the players who are out, the last one left
//! wins, and nobody sees what the fog hides from them.

mod common;

use chess_core::{
    Board, BoardDef, Choices, Color, CoreError, DrawReason, GameState, Geometry, Guests, ModeDef, Move, Outcome, Piece,
    Rng, Sources, Square, Variant, ViewCell, WinCondition, WinReason, compose_variant, compose_with, view_for,
    visible_squares,
};
use common::{piece_defs, tile_defs};

macro_rules! data_file {
    ($path:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/", $path))
    };
}

const MODE_FILES: [&str; 7] = [
    data_file!("modes/classic.toml"),
    data_file!("modes/custom.toml"),
    data_file!("modes/fog.toml"),
    data_file!("modes/terrain.toml"),
    data_file!("modes/objects.toml"),
    data_file!("modes/ambush.toml"),
    data_file!("modes/forest.toml"),
];

const BOARD_FILES: [&str; 13] = [
    data_file!("boards/cross-12.toml"),
    data_file!("boards/cross-14.toml"),
    data_file!("boards/cross-14-3.toml"),
    data_file!("boards/hex-11.toml"),
    data_file!("boards/hex-11-3.toml"),
    data_file!("boards/hex-13-5.toml"),
    data_file!("boards/hex-13-6.toml"),
    data_file!("boards/octagon-10.toml"),
    data_file!("boards/octagon-14.toml"),
    data_file!("boards/diamond-12.toml"),
    data_file!("boards/diamond-16.toml"),
    data_file!("boards/ring-12.toml"),
    data_file!("boards/ring-14.toml"),
];

fn modes() -> Vec<ModeDef> {
    MODE_FILES
        .iter()
        .map(|text| ModeDef::from_toml(text).expect("shipped mode"))
        .collect()
}

fn boards() -> Vec<BoardDef> {
    BOARD_FILES
        .iter()
        .map(|text| BoardDef::from_toml(text).expect("shipped board"))
        .collect()
}

fn composed(mode_id: &str, board_id: &str, seed: u64) -> Variant {
    let mode = modes()
        .into_iter()
        .find(|mode| mode.id == mode_id)
        .expect("shipped mode");
    let board = boards()
        .into_iter()
        .find(|board| board.id == board_id)
        .expect("shipped board");
    compose_variant(&mode, &board, &piece_defs(), &tile_defs(), seed)
        .unwrap_or_else(|error| panic!("{mode_id} on {board_id}, seed {seed}: {error}"))
}

fn sq(text: &str) -> Square {
    Square::parse(text).unwrap()
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

/// The variant looks the same from every seat: the armies, and the map when `map` is set.
fn check_seats(variant: &Variant, map: bool, label: &str) {
    let players = variant.players();
    let start = variant.initial_board();
    let white = variant.frame(Color::White);
    for square in start.squares() {
        for &color in &players[1..] {
            let frame = variant.frame(color);
            let (file, rank) = white.own(square);
            let Some(image) = frame.place(file, rank, variant.width, variant.height) else {
                assert!(variant.is_hole(square), "{label}: {square} turns off the board");
                continue;
            };
            match (start.get(square), start.get(image)) {
                (Some(a), Some(b)) if a.color == Color::White => {
                    assert_eq!((a.kind, b.color), (b.kind, color), "{label}: {square} -> {image}");
                }
                (Some(_), Some(_)) | (None, None) => {}
                (Some(a), None) if a.color != Color::White => {}
                // An empty seat (three on a cross, five on a hexagon, roadmap 24).
                (None, Some(_)) if matches!(players.len(), 3 | 5) => {}
                other => panic!("{label}: {square} -> {image}: {other:?}"),
            }
            if map {
                assert_eq!(start.tile(square), start.tile(image), "{label}: the map at {square}");
            }
        }
    }
    for &color in players {
        let royals = start
            .pieces()
            .filter(|(_, piece)| piece.color == color && variant.kind(piece.kind).royal)
            .count();
        assert_eq!(royals, 1, "{label}: {color}");
    }
}

#[test]
fn every_mode_that_fits_composes_turned_alike_for_every_seat() {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let sources = Sources {
        pieces: &pieces,
        tiles: &tiles,
        variants: &[],
        guests: Guests::All,
        old_rounds: false,
        traits: &[],
    };
    let before = Choices {
        legacy_maps: true,
        ..Choices::default()
    };
    for mode in modes() {
        for board in boards() {
            for seed in 0..4 {
                let label = format!("{} on {}, seed {seed}", mode.id, board.id);
                let result = compose_variant(&mode, &board, &pieces, &tiles, seed);
                if let Err(reason) = mode.supports(&board) {
                    let error = result.expect_err(&label).to_string();
                    assert!(error.contains(&reason), "{label}: {error}");
                    continue;
                }
                let variant = result.unwrap_or_else(|error| panic!("{label}: {error}"));
                assert_eq!(variant.players().len(), usize::from(board.player_count()), "{label}");
                // Roadmap 35: a hexagon for two is won as the mode says.
                let for_two = board.player_count() == 2 && mode.win == "checkmate";
                assert_eq!(
                    variant.win == WinCondition::Checkmate,
                    for_two,
                    "{label}: with more players always won by taking the king"
                );
                check_seats(&variant, false, &label);
                assert!(
                    !GameState::new(&variant).legal_moves(&variant).is_empty(),
                    "{label}: White has no move"
                );
                // A game saved before roadmap 34 has the same map at every seat.
                let old = compose_with(&mode, &board, &sources, seed, &before)
                    .and_then(|def| Variant::build(&def, &pieces, &tiles))
                    .unwrap_or_else(|error| panic!("{label}, as before: {error}"));
                check_seats(&old, true, &label);
            }
        }
    }
}

/// Roadmap 34: every player has one of each object on their part of the board, on a square of its
/// own, and as many squares of terrain as the others.
#[test]
fn every_seat_has_its_share_of_the_map() {
    let mut turned = 0;
    for board in boards() {
        for seed in 0..12 {
            let variant = composed("objects", &board.id, seed);
            let label = format!("{}, seed {seed}", board.id);
            let start = variant.initial_board();
            let count = |id: &str| {
                start
                    .squares()
                    .filter(|&square| variant.tile_kind(start.tile(square)).id == id)
                    .count()
            };
            let seats = variant.players().len();
            for id in ["bomb", "treasure", "sanctuary"] {
                assert_eq!(count(id), seats, "{label}: {id}");
            }
            assert_eq!(variant.portals().len(), seats, "{label}");
            let kings: Vec<Square> = start
                .pieces()
                .filter(|(_, piece)| variant.kind(piece.kind).royal)
                .map(|(square, _)| square)
                .collect();
            for square in start.squares() {
                let id = variant.tile_kind(start.tile(square)).id.as_str();
                if matches!(id, "bomb" | "treasure") {
                    assert!(start.get(square).is_none(), "{label}: a piece on the {id} on {square}");
                    assert!(
                        kings
                            .iter()
                            .all(|king| king.file.abs_diff(square.file) > 1 || king.rank.abs_diff(square.rank) > 1),
                        "{label}: a {id} next to a king on {square}"
                    );
                }
            }
            // Nobody else has the same map from their seat.
            let (white, black) = (variant.frame(Color::White), variant.frame(variant.players()[1]));
            turned += u32::from(start.squares().all(|square| {
                let (file, rank) = white.own(square);
                black
                    .place(file, rank, variant.width, variant.height)
                    .is_none_or(|image| start.tile(square) == start.tile(image))
            }));
        }
    }
    assert_eq!(turned, 0, "maps that look the same from two seats");
}

#[test]
fn on_every_board_of_more_players_nobody_starts_within_reach_of_another() {
    // The armies of a crowded board must not touch: no player sees (so none can take) a piece
    // of another before anyone has moved. Fog makes "sees" exact: a view shows only what its
    // pieces reach.
    let fog = modes().into_iter().find(|mode| mode.id == "fog").unwrap();
    for board in boards() {
        let variant = compose_variant(&fog, &board, &piece_defs(), &tile_defs(), 0)
            .unwrap_or_else(|error| panic!("fog on {}: {error}", board.id));
        let state = GameState::new(&variant);
        for &color in variant.players() {
            let view = view_for(&variant, &state, color);
            let seen: Vec<String> = view
                .cells
                .iter()
                .enumerate()
                .filter_map(|(index, cell)| match cell {
                    ViewCell::Piece { color: other, .. } if *other != color => Some(format!(
                        "{other:?} on {}",
                        Square::new(
                            (index % usize::from(variant.width)) as u8,
                            (index / usize::from(variant.width)) as u8
                        )
                    )),
                    _ => None,
                })
                .collect();
            assert!(seen.is_empty(), "{}: {color:?} starts seeing {seen:?}", board.id);
        }
    }
}

#[test]
fn a_mode_that_does_not_fit_a_board_says_why() {
    let ambush = modes().into_iter().find(|mode| mode.id == "ambush").unwrap();
    let circe = ModeDef::from_toml(data_file!("modes/circe.toml")).unwrap();
    let custom = modes().into_iter().find(|mode| mode.id == "custom").unwrap();
    let cross = boards().into_iter().find(|board| board.id == "cross-14").unwrap();
    let hexagon = boards().into_iter().find(|board| board.id == "hex-11").unwrap();
    assert!(circe.supports(&cross).unwrap_err().contains("not 4"));
    assert!(circe.supports(&hexagon).is_ok(), "two players on a hexagon may");
    // Roadmap 24: any number of players may hide pieces.
    assert!(ambush.supports(&cross).is_ok() && ambush.supports(&hexagon).is_ok());
    // Roadmap 33 and 35: the armies draw pieces made for hexagons there.
    assert!(custom.supports(&hexagon).is_ok());
    let arcane = ModeDef::from_toml(data_file!("modes/arcane.toml")).unwrap();
    assert!(arcane.supports(&hexagon).is_ok());
    assert!(custom.supports(&cross).is_ok());
    let info = circe.info(&boards(), &tile_defs());
    assert_eq!(
        info.boards,
        ["hex-11", "octagon-10", "diamond-12", "ring-12"],
        "a mode only lists the boards it fits"
    );
}

#[test]
fn hexagonal_chess_starts_with_51_moves_on_91_cells() {
    let variant = composed("classic", "hex-11", 0);
    assert_eq!(variant.geometry(), Geometry::Hex);
    let cells = variant
        .initial_board()
        .squares()
        .filter(|&square| !variant.is_hole(square))
        .count();
    assert_eq!(cells, 91);
    let state = GameState::new(&variant);
    // The count of hexagonal chess: 51 moves for White in the starting position.
    assert_eq!(state.legal_moves(&variant).len(), 51);
    // Black's army is White's turned half a turn: the king on the cell facing White's.
    let start = variant.initial_board();
    let king = |color: Color| {
        start
            .pieces()
            .find(|(_, piece)| piece.color == color && variant.kind(piece.kind).royal)
            .map(|(square, _)| square)
            .unwrap()
    };
    assert_eq!(king(Color::White), sq("g1"));
    assert_eq!(king(Color::Black), sq("e11"));
}

#[test]
fn hexagonal_pawns_promote_at_the_far_edge() {
    let variant = composed("classic", "hex-11", 0);
    let id = |name: &str| variant.kind_by_id(name).unwrap();
    let mut board = Board::empty(variant.width, variant.height);
    board.set_tiles(variant.tiles_at(0));
    board.set(sq("f1"), Some(Piece::new(Color::White, id("hex_king"))));
    board.set(sq("a6"), Some(Piece::new(Color::Black, id("hex_king"))));
    // c11 is on the top edge of the grid; i8 on the upper right edge of the hexagon, below a
    // hole. Both are the far end for White, and so are f11 (the top corner) and e11.
    board.set(sq("c10"), Some(Piece::new(Color::White, id("hex_pawn"))));
    board.set(sq("i7"), Some(Piece::new(Color::White, id("hex_pawn"))));
    board.set(sq("f10"), Some(Piece::new(Color::White, id("hex_pawn"))));
    board.set(sq("e11"), Some(Piece::new(Color::Black, id("hex_bishop"))));
    let state = GameState::from_board(&variant, board, Color::White, None, 0, 0, None).unwrap();
    let moves = state.legal_moves(&variant);
    assert!(variant.is_hole(sq("i9")) && !variant.is_hole(sq("i8")));
    assert!(variant.at_far_end(Color::White, sq("i8")) && !variant.at_far_end(Color::White, sq("i7")));
    for (from, to) in [("c10", "c11"), ("i7", "i8"), ("f10", "f11"), ("f10", "e11")] {
        let promotions = moves
            .iter()
            .filter(|mv| mv.from == sq(from) && mv.to == sq(to) && mv.promotion.is_some())
            .count();
        assert_eq!(promotions, 4, "{from}-{to} promotes to each of the four pieces");
    }
    // Black's pawns run the other way: its far end is White's first cells.
    assert!(variant.at_far_end(Color::Black, sq("f1")) && !variant.at_far_end(Color::Black, sq("f11")));
}

#[test]
fn four_players_sit_on_the_four_sides_and_move_towards_the_middle() {
    let variant = composed("classic", "cross-14", 0);
    assert_eq!(variant.players(), [Color::White, Color::Black, Color::Red, Color::Blue]);
    let start = variant.initial_board();
    let at = |text: &str| {
        start
            .get(sq(text))
            .map(|piece| (piece.color, variant.kind(piece.kind).id.clone()))
    };
    // White below, Black on the left, Red on top, Blue on the right, each king on the queen's right.
    assert_eq!(at("h1"), Some((Color::White, "king".to_string())));
    assert_eq!(at("a7"), Some((Color::Black, "king".to_string())));
    assert_eq!(at("g14"), Some((Color::Red, "king".to_string())));
    assert_eq!(at("n8"), Some((Color::Blue, "king".to_string())));
    assert!(variant.is_hole(sq("a1")) && variant.is_hole(sq("c3")) && !variant.is_hole(sq("d3")));
    let mut state = GameState::new(&variant);
    // Eight pawns, one or two steps each, and two knights with two jumps each.
    assert_eq!(state.legal_moves(&variant).len(), 20);
    for (color, text) in [
        (Color::White, "e2e4"),
        (Color::Black, "b5d5"),
        (Color::Red, "e13e11"),
        (Color::Blue, "m5k5"),
    ] {
        assert_eq!(state.to_move, color);
        state
            .apply(&variant, &mv(text))
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
    assert_eq!((state.to_move, state.ply), (Color::White, 4));
    // Black's pawn left two squares to the right: it may be taken en passant by the next player.
    assert!(
        state.en_passant.is_some(),
        "Blue's double step leaves an en passant square"
    );
}

/// A cross with four kings: White's rook is about to take Red's.
fn four_kings(extra: &[(&str, Color, &str)]) -> (Variant, GameState) {
    let variant = composed("classic", "cross-14", 0);
    let id = |name: &str| variant.kind_by_id(name).unwrap();
    let mut board = Board::empty(variant.width, variant.height);
    board.set_tiles(variant.tiles_at(0));
    for (square, color, kind) in [
        ("h1", Color::White, "king"),
        ("a7", Color::Black, "king"),
        ("g14", Color::Red, "king"),
        ("n8", Color::Blue, "king"),
    ]
    .iter()
    .chain(extra)
    {
        board.set(
            sq(square),
            Some(Piece {
                moved: true,
                ..Piece::new(*color, id(kind))
            }),
        );
    }
    let state = GameState::from_board(&variant, board, Color::White, None, 0, 0, None).unwrap();
    (variant, state)
}

#[test]
fn a_player_whose_king_is_taken_is_out_and_the_turn_skips_them() {
    let (variant, mut state) = four_kings(&[("g5", Color::White, "rook"), ("e8", Color::Red, "pawn")]);
    state.apply(&variant, &mv("g5g14")).unwrap();
    assert_eq!(state.outcome, None);
    assert!(!state.in_game(&variant, Color::Red));
    assert!(
        state.board.pieces().all(|(_, piece)| piece.color != Color::Red),
        "Red's pieces leave"
    );
    assert_eq!(
        state.active_players(&variant),
        [Color::White, Color::Black, Color::Blue]
    );
    assert_eq!(state.to_move, Color::Black);
    let view = view_for(&variant, &state, Color::Blue);
    assert_eq!(view.out, [Color::Red]);
    state.apply(&variant, &mv("a7a8")).unwrap();
    assert_eq!(state.to_move, Color::Blue, "Red is skipped");
}

#[test]
fn the_last_player_left_wins() {
    let (variant, mut state) = four_kings(&[("g5", Color::White, "rook")]);
    state.resign(&variant, Color::Black).unwrap();
    assert_eq!(state.outcome, None);
    assert_eq!(state.to_move, Color::White, "resigning out of turn keeps the turn");
    assert_eq!(
        state.resign(&variant, Color::Black),
        Err(CoreError::IllegalMove("Black is no longer in the game".to_string()))
    );
    state.apply(&variant, &mv("g5g14")).unwrap();
    assert_eq!(state.to_move, Color::Blue, "Black and Red are out");
    state.time_out(&variant, Color::Blue).unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Timeout
        })
    );
    assert_eq!(state.apply(&variant, &mv("h1h2")), Err(CoreError::GameOver));
}

#[test]
fn a_game_nobody_is_left_to_play_is_won_on_material() {
    let (variant, mut state) = four_kings(&[("g5", Color::Blue, "rook"), ("d4", Color::Black, "queen")]);
    state.adjudicate(&variant, WinReason::Adjudicated).unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Adjudicated
        })
    );
}

#[test]
fn random_games_of_four_and_six_go_round_and_end_with_one_winner() {
    for (mode, board) in [
        ("classic", "cross-12"),
        ("terrain", "cross-14"),
        ("objects", "hex-13-6"),
        ("classic", "hex-11-3"),
        ("terrain", "cross-14-3"),
        ("classic", "hex-13-5"),
    ] {
        for seed in 0..3 {
            let variant = composed(mode, board, seed);
            let mut rng = Rng::new(seed + 7);
            let mut state = GameState::new(&variant);
            while state.outcome.is_none() {
                let mover = state.to_move;
                assert!(
                    state.in_game(&variant, mover),
                    "{mode} on {board}: {mover} is out but to move"
                );
                let moves = state.legal_moves(&variant);
                assert!(
                    !moves.is_empty(),
                    "{mode} on {board}: {mover} has no move but is to move"
                );
                let choice = moves[rng.index(moves.len())].clone();
                state.apply(&variant, &choice).expect("generated moves are legal");
                for color in variant.players() {
                    if !state.in_game(&variant, *color) {
                        assert!(state.board.pieces().all(|(_, piece)| piece.color != *color));
                    }
                }
            }
            match state.outcome {
                Some(Outcome::Win { winner, .. }) => {
                    assert_eq!(
                        state.active_players(&variant),
                        [winner],
                        "{mode} on {board}, seed {seed}"
                    );
                }
                Some(Outcome::Draw { .. }) => assert!(state.ply >= variant.max_plies),
                None => unreachable!(),
            }
        }
    }
}

/// With four players in the fog each one sees only what its own pieces reach: what the others
/// do out of sight leaves its view as it was, and its moves too.
#[test]
fn under_fog_with_four_players_each_sees_only_its_own_sight() {
    let variant = composed("fog", "cross-14", 0);
    let start = GameState::new(&variant);
    let id = |name: &str| variant.kind_by_id(name).unwrap();
    // Red's knight on g13 goes somewhere else that White cannot see.
    let mut board = variant.initial_board();
    board.set(sq("e14"), None);
    board.set(
        sq("f12"),
        Some(Piece {
            moved: true,
            ..Piece::new(Color::Red, id("knight"))
        }),
    );
    let visible = visible_squares(&variant, &variant.initial_board(), Color::White);
    assert!(!visible[board.index(sq("f12"))] && !visible[board.index(sq("e14"))]);
    let moved = GameState::from_board(&variant, board, Color::White, None, 0, 0, None).unwrap();
    assert_eq!(
        view_for(&variant, &start, Color::White),
        view_for(&variant, &moved, Color::White)
    );
    assert_ne!(
        view_for(&variant, &start, Color::Red),
        view_for(&variant, &moved, Color::Red)
    );

    for seed in 0..3 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        for _ in 0..120 {
            if state.outcome.is_some() {
                break;
            }
            for &viewer in variant.players() {
                let view = view_for(&variant, &state, viewer);
                let sight = visible_squares(&variant, &state.board, viewer);
                // The pawn the player to move may take en passant is in its sight too.
                let en_passant = state
                    .en_passant
                    .filter(|_| state.to_move == viewer)
                    .map(|ep| state.board.index(ep.victim));
                for (index, cell) in view.cells.iter().enumerate() {
                    if let ViewCell::Piece { color, .. } = cell {
                        assert!(
                            *color == viewer || sight[index] || en_passant == Some(index),
                            "{viewer} sees a {color} piece out of sight on {} at ply {}",
                            state.board.squares().nth(index).unwrap(),
                            state.ply
                        );
                    }
                }
                assert_eq!(view.opponent_last_move, None, "moves are hidden in the fog");
                assert_eq!(view.legal_moves.is_empty(), state.to_move != viewer);
            }
            let moves = state.legal_moves(&variant);
            let choice = moves[rng.index(moves.len())].clone();
            state.apply(&variant, &choice).expect("generated moves are legal");
        }
    }
}

/// How far apart two squares are for a piece that looks out for hidden ones: the steps of a king,
/// on hexagons too.
fn apart(variant: &Variant, a: Square, b: Square) -> u8 {
    let (df, dr) = (
        i16::from(a.file) - i16::from(b.file),
        i16::from(a.rank) - i16::from(b.rank),
    );
    let third = if variant.geometry() == Geometry::Hex {
        df + dr
    } else {
        0
    };
    u8::try_from(df.abs().max(dr.abs()).max(third.abs())).unwrap()
}

/// Roadmap 24: with more than two players each opponent finds hidden pieces with their own only.
#[test]
fn a_hidden_piece_shows_to_the_player_who_finds_it_and_to_nobody_else() {
    let variant = composed("ambush", "cross-12", 0);
    assert_eq!(variant.players().len(), 4);
    let knight = variant.kind_by_id("knight").unwrap();
    let mut board = variant.initial_board();
    // White's knight stands in the middle of the board, next to a knight of Black.
    let (white, black) = (sq("f6"), sq("e7"));
    board.set(
        white,
        Some(Piece {
            moved: true,
            ..Piece::new(Color::White, knight)
        }),
    );
    board.set(
        black,
        Some(Piece {
            moved: true,
            ..Piece::new(Color::Black, knight)
        }),
    );
    let mut state = GameState::from_board(&variant, board, Color::White, None, 0, 0, None).unwrap();
    let cell =
        |state: &GameState, viewer: Color| view_for(&variant, state, viewer).cells[state.board.index(white)].clone();
    let shown = |hidden: bool| ViewCell::Piece {
        color: Color::White,
        kind: "knight".to_string(),
        hidden,
    };
    for &viewer in variant.players() {
        assert_eq!(cell(&state, viewer), shown(false));
    }
    state.apply(&variant, &mv("f6f6*ambush")).unwrap();
    assert_eq!(cell(&state, Color::White), shown(true));
    assert_eq!(
        cell(&state, Color::Black),
        shown(true),
        "Black's knight stands next to it"
    );
    for viewer in [Color::Red, Color::Blue] {
        assert_eq!(cell(&state, viewer), ViewCell::Empty, "{viewer}");
        assert_eq!(view_for(&variant, &state, viewer).opponent_last_move, None);
    }
    // Black's knight goes away: now nobody but White knows.
    state.apply(&variant, &mv("e7c8")).unwrap();
    assert_eq!(cell(&state, Color::Black), ViewCell::Empty);
    // For Red and Blue the game is the same as if White had passed on another hidden piece.
    assert!(!view_for(&variant, &state, Color::Red).legal_moves.is_empty());
}

#[test]
fn random_ambush_games_of_more_players_keep_the_secrets() {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let (modes, boards) = (modes(), boards());
    let part = |id: &str| modes.iter().find(|mode| mode.id == id).unwrap();
    let mut hidden_from_some = 0;
    let mut collisions = 0;
    for (ids, board_id) in [
        (vec!["ambush"], "cross-12"),
        (vec!["ambush"], "cross-14-3"),
        (vec!["ambush"], "hex-13-6"),
        (vec!["ambush"], "hex-11-3"),
        (vec!["fog", "ambush"], "hex-13-5"),
        (
            vec!["custom", "fog", "ambush", "terrain", "forest", "objects"],
            "cross-14",
        ),
    ] {
        let mut parts = vec![part("classic")];
        parts.retain(|_| ids[0] != "custom");
        parts.extend(ids.iter().map(|id| part(id)));
        let mode = ModeDef::combine(&parts).unwrap();
        let board = boards.iter().find(|board| board.id == board_id).unwrap();
        for seed in 0..3 {
            let variant = compose_variant(&mode, board, &pieces, &tiles, seed).unwrap();
            let mut rng = Rng::new(seed + 7);
            let mut state = GameState::new(&variant);
            for _ in 0..200 {
                if state.outcome.is_some() {
                    break;
                }
                for &viewer in variant.players() {
                    let view = view_for(&variant, &state, viewer);
                    for (square, piece) in state.board.pieces().filter(|(_, piece)| piece.hidden) {
                        let found = state.board.pieces().any(|(other, mine)| {
                            mine.color == viewer && apart(&variant, other, square) <= variant.kind(mine.kind).detect
                        });
                        if piece.color == viewer || found {
                            continue;
                        }
                        hidden_from_some += 1;
                        assert!(
                            !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                            "{} on {board_id}, seed {seed}, ply {}: {viewer} sees the hidden piece on {square}",
                            mode.id,
                            state.ply
                        );
                    }
                }
                let moves = view_for(&variant, &state, state.to_move).legal_moves;
                assert_eq!(moves, state.legal_moves(&variant));
                let choice = moves[rng.index(moves.len())].clone();
                let event = state.apply(&variant, &choice).unwrap_or_else(|error| {
                    panic!("{board_id}, seed {seed}: {choice} was offered but refused: {error}")
                });
                collisions += usize::from(event.revealed.is_some());
            }
        }
    }
    assert!(
        hidden_from_some > 1000,
        "the games should hide pieces: {hidden_from_some}"
    );
    assert!(collisions > 0, "the games should run into hidden pieces");
}

#[test]
fn fen_and_two_player_only_rules_refuse_more_players() {
    let variant = composed("classic", "cross-14", 0);
    let error = GameState::from_fen(&variant, "8/8 w").unwrap_err().to_string();
    assert!(error.contains("4 players"), "{error}");
    let hexagon = composed("classic", "hex-11", 0);
    assert!(GameState::from_fen(&hexagon, "8/8 w").is_err());
}

#[test]
fn more_than_two_players_may_agree_to_a_draw() {
    // Roadmap 17: the host asks everybody still in the game; the core only records the result.
    let variant = composed("classic", "cross-12", 1);
    let mut state = GameState::new(&variant);
    state.agree_draw(&variant).expect("everybody agreed");
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Agreement
        })
    );
    assert!(matches!(state.agree_draw(&variant), Err(CoreError::GameOver)));
}
