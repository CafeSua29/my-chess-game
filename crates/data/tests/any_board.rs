//! Roadmap 39: positions set up by hand on every board and for every number of players, armies and
//! bans on hexagons, and no drawn army that takes a king with the first move.

use std::path::Path;

use chess_core::{
    ArmySlot, BoardShape, Choices, Color, FRONT_COST, GameState, PlacedPiece, PlacedTile, PositionDef, Rng, Square,
    Variant, army_cost, check_start, piece_cost, position_start, view_for,
};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn sq(text: &str) -> Square {
    Square::parse(text).expect("a square")
}

/// The boards whose set-up is turned to every player: more than two of them, or cells of six sides.
fn turned_boards(catalog: &Catalog) -> Vec<String> {
    let boards: Vec<String> = catalog
        .boards()
        .iter()
        .filter(|board| board.shape != BoardShape::Rectangle || board.player_count() > 2)
        .map(|board| board.id.clone())
        .collect();
    assert!(boards.len() >= 11, "{boards:?}");
    boards
}

fn hexagons(catalog: &Catalog) -> Vec<String> {
    catalog
        .boards()
        .iter()
        .filter(|board| board.shape == BoardShape::Hexagon)
        .map(|board| board.id.clone())
        .collect()
}

fn position(pieces: &[(Color, &str, &str)], to_move: Color) -> PositionDef {
    PositionDef {
        pieces: pieces
            .iter()
            .map(|&(color, piece, square)| PlacedPiece {
                square: sq(square),
                color,
                piece: piece.to_string(),
            })
            .collect(),
        to_move,
        tiles: Vec::new(),
    }
}

/// The game of `position`, and the board it starts from.
fn start_of(
    catalog: &Catalog,
    mode: &str,
    board: &str,
    position: &PositionDef,
) -> Result<(Variant, GameState), String> {
    let choices = Choices {
        position: Some(position.clone()),
        ..Choices::default()
    };
    let variant = catalog.compose_with(mode, board, 1, &choices)?;
    let usual = catalog.compose(mode, board, 1)?;
    let start = position_start(&variant, position, &usual).map_err(|error| error.to_string())?;
    Ok((variant, start))
}

/// What stands where, by the names of the pieces.
fn standing(variant: &Variant, board: &chess_core::Board) -> Vec<(Square, Color, String)> {
    board
        .pieces()
        .map(|(square, piece)| (square, piece.color, variant.kind(piece.kind).id.clone()))
        .collect()
}

/// The usual set-up written out as a position is the usual game: the same pieces on the same
/// squares, with the same moves.
#[test]
fn the_usual_set_up_is_a_position_on_every_board() {
    let catalog = catalog();
    for board in turned_boards(&catalog) {
        let usual = catalog.compose("classic", &board, 1).expect("the usual game");
        let own = standing(&usual, &usual.initial_board());
        let written = PositionDef {
            pieces: own
                .iter()
                .map(|(square, color, piece)| PlacedPiece {
                    square: *square,
                    color: *color,
                    piece: piece.clone(),
                })
                .collect(),
            to_move: Color::White,
            tiles: Vec::new(),
        };
        let (variant, start) = start_of(&catalog, "classic", &board, &written).expect("the usual position");
        assert_eq!(standing(&variant, &start.board), own, "{board}");
        // The variant itself starts there too, which is what a bot is told of the start.
        assert_eq!(standing(&variant, &variant.initial_board()), own, "{board}");
        let moves = |variant: &Variant, state: &GameState| {
            let mut moves: Vec<String> = state.legal_moves(variant).iter().map(ToString::to_string).collect();
            moves.sort();
            moves
        };
        assert_eq!(
            moves(&variant, &start),
            moves(&usual, &GameState::new(&usual)),
            "{board}"
        );
        assert_eq!(variant.win, usual.win, "{board}");
    }
}

/// Pieces stand anywhere, also where another player starts, and move the way their owner does.
#[test]
fn pieces_stand_in_the_part_of_somebody_else() {
    let catalog = catalog();
    // Cờ Tam Quốc: a soldier of the first kingdom over the river, in the half of the second one.
    let far = position(
        &[
            (Color::White, "kingdom_general", "e1"),
            (Color::White, "soldier", "c8"),
            (Color::White, "chariot", "a13"),
            (Color::Black, "kingdom_general", "e6"),
            (Color::Red, "kingdom_general", "d11"),
        ],
        Color::Black,
    );
    let (variant, start) = start_of(&catalog, "classic", "kingdoms", &far).expect("a fair position");
    assert_eq!(start.to_move, Color::Black);
    assert_eq!(
        standing(&variant, &variant.initial_board()),
        standing(&variant, &start.board)
    );
    let own: Vec<(Square, Color)> = start
        .board
        .pieces()
        .map(|(square, piece)| (square, piece.color))
        .collect();
    for (square, color) in [("c8", Color::White), ("a13", Color::White), ("d11", Color::Red)] {
        assert!(own.contains(&(sq(square), color)), "{square}: {own:?}");
    }
    // Over the river a soldier goes on towards the back rank of that half, and sideways.
    let mut state = start.clone();
    state.to_move = Color::White;
    let goes: Vec<Square> = state
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("c8"))
        .map(|mv| mv.to)
        .collect();
    for square in ["c7", "b8", "d8"] {
        assert!(goes.contains(&sq(square)), "{square}: {goes:?}");
    }

    // A cross for four: a pawn of Black's in the middle still walks away from Black's side.
    let cross = position(
        &[
            (Color::White, "king", "f1"),
            (Color::Black, "king", "a6"),
            (Color::Black, "pawn", "f6"),
            (Color::Red, "king", "g12"),
            (Color::Blue, "king", "l7"),
        ],
        Color::Black,
    );
    let (variant, start) = start_of(&catalog, "classic", "cross-12", &cross).expect("a fair position");
    let pawn: Vec<Square> = start
        .legal_moves(&variant)
        .iter()
        .filter(|mv| mv.from == sq("f6"))
        .map(|mv| mv.to)
        .collect();
    assert_eq!(pawn, [sq("g6")], "one step: it has left its own rank");

    // Hexagonal chess is won by mate, from a position too.
    let hexagon = position(
        &[
            (Color::White, "hex_king", "f1"),
            (Color::White, "hex_queen", "f6"),
            (Color::Black, "hex_king", "e11"),
        ],
        Color::White,
    );
    let (variant, start) = start_of(&catalog, "classic", "hex-11", &hexagon).expect("a fair position");
    assert_eq!(variant.win, chess_core::WinCondition::Checkmate);
    assert!(start.legal_moves(&variant).len() > 20);
}

#[test]
fn a_position_that_makes_no_game_is_refused_everywhere() {
    let catalog = catalog();
    let kings = [
        (Color::White, "king", "f1"),
        (Color::Black, "king", "a6"),
        (Color::Red, "king", "g12"),
        (Color::Blue, "king", "l7"),
    ];
    let error = |more: &[(Color, &'static str, &'static str)], without: usize, to_move: Color| {
        let mut pieces = kings[without..].to_vec();
        pieces.extend(more);
        start_of(&catalog, "classic", "cross-12", &position(&pieces, to_move)).expect_err("the position is refused")
    };
    assert!(error(&[], 1, Color::Black).contains("royal"));
    assert!(error(&[(Color::White, "rook", "a6")], 0, Color::White).contains("a6"));
    // A cut corner of the cross, off the board, and a colour that sits at no side of it.
    assert!(error(&[(Color::White, "rook", "a1")], 0, Color::White).contains("not on the board"));
    assert!(error(&[(Color::White, "rook", "p16")], 0, Color::White).contains("not on the board"));
    assert!(error(&[(Color::Green, "rook", "f6")], 0, Color::White).contains("does not play"));
    // Black to move takes the king of Red at once; with White to move somebody may still do
    // something about it.
    let strike = [(Color::Black, "rook", "g6")];
    let message = error(&strike, 0, Color::Black);
    assert!(
        message.contains("can be taken at once") && message.contains("g6"),
        "{message}"
    );
    let mut fair = kings.to_vec();
    fair.extend(strike);
    assert!(start_of(&catalog, "classic", "cross-12", &position(&fair, Color::White)).is_ok());
    // Pieces of another ground: squares on hexagons, straight lines over the river.
    let hexagon = catalog.placeable("classic", "hex-11").expect("positions on hexagons");
    assert!(hexagon.iter().all(|id| id.starts_with("hex_")), "{hexagon:?}");
    let kingdoms = catalog.placeable("classic", "kingdoms").expect("positions for three");
    assert!(!kingdoms.iter().any(|id| id == "pawn" || id.starts_with("hex_")));
}

/// Every piece that is offered for a position can really stand in one, on every kind of board.
#[test]
fn every_placeable_piece_can_be_placed_on_every_ground() {
    let catalog = catalog();
    for (mode, board, king, seats, least) in [
        ("classic", "cross-12", "king", vec!["f1", "a6", "g12", "l7"], 150),
        ("classic+fog", "cross-14-3", "king", vec!["g1", "a7", "h14"], 150),
        ("classic", "hex-11", "hex_king", vec!["f1", "f11"], 30),
        ("classic+fog", "hex-11-3", "hex_king", vec!["g1", "a9", "k3"], 45),
        ("classic", "kingdoms", "kingdom_general", vec!["e1", "e6", "e11"], 60),
    ] {
        let ids = catalog.placeable(mode, board).expect("positions are set up here");
        assert!(ids.len() >= least, "{mode} on {board}: only {} pieces", ids.len());
        assert!(ids.iter().any(|id| id == king), "{board}");
        let colors = catalog
            .compose(mode, board, 1)
            .expect("the usual game")
            .players()
            .to_vec();
        for id in &ids {
            let mut pieces: Vec<(Color, &str, &str)> = colors
                .iter()
                .zip(&seats)
                .map(|(&color, &square)| (color, king, square))
                .collect();
            pieces.push((Color::White, id, "f3"));
            let choices = Choices {
                position: Some(position(&pieces, colors[1])),
                ..Choices::default()
            };
            let variant = catalog
                .compose_with(mode, board, 1, &choices)
                .unwrap_or_else(|error| panic!("{mode} on {board}, {id}: {error}"));
            assert!(variant.kind_by_id(id).is_some());
        }
    }
}

/// The tiles of a position lie where they were put, and what a rule lays goes around them and the
/// pieces.
#[test]
fn tiles_are_set_out_by_hand_on_every_board() {
    let catalog = catalog();
    for (board, king, seats, tiles) in [
        ("cross-12", "king", vec!["f1", "a6", "g12", "l7"], ["f5", "g8"]),
        ("hex-11-3", "hex_king", vec!["g1", "a9", "k3"], ["f5", "f6"]),
        ("kingdoms", "kingdom_general", vec!["e1", "e6", "e11"], ["b4", "b9"]),
    ] {
        for mode in ["classic", "classic+terrain", "classic+objects"] {
            let colors = catalog
                .compose(mode, board, 1)
                .expect("the usual game")
                .players()
                .to_vec();
            let pieces: Vec<(Color, &str, &str)> = colors
                .iter()
                .zip(&seats)
                .map(|(&color, &square)| (color, king, square))
                .collect();
            let mut written = position(&pieces, Color::White);
            written.tiles = tiles
                .iter()
                .map(|&square| PlacedTile {
                    square: sq(square),
                    tile: "rock".to_string(),
                })
                .collect();
            let (variant, start) = start_of(&catalog, mode, board, &written).expect("a fair position");
            let named = |square: Square| variant.tile_kind(start.board.tile(square)).id.clone();
            for square in tiles {
                assert_eq!(named(sq(square)), "rock", "{mode} on {board}: {square}");
            }
            for &(_, _, square) in &pieces {
                assert_eq!(start.board.tile(sq(square)), 0, "{mode} on {board}: {square}");
            }
            let laid = start.board.tiles().iter().filter(|&&tile| tile != 0).count();
            let holes = start.board.squares().filter(|&square| variant.is_hole(square)).count();
            let portals = !variant.portals().is_empty();
            assert!(
                (laid > tiles.len() + holes || portals) == (mode != "classic"),
                "{mode} on {board}: {laid} tiles"
            );
            let mut twice = written.clone();
            twice.tiles.push(twice.tiles[0].clone());
            assert!(
                start_of(&catalog, mode, board, &twice)
                    .expect_err("two tiles")
                    .contains("two tiles")
            );
        }
    }
}

/// The cells of an army on a hexagon: its own ones and those behind its pawns, no one's twice.
#[test]
fn an_army_of_a_hexagon_has_cells_of_its_own() {
    let catalog = catalog();
    for board in hexagons(&catalog) {
        let muster = catalog.muster("classic", &board, 100).expect("an army for a hexagon");
        let variant = catalog.compose("classic", &board, 1).expect("the usual game");
        let pawns = muster.home.iter().filter(|(_, piece)| piece.id == "hex_pawn").count();
        assert_eq!(muster.front.len(), pawns, "{board}");
        assert!(muster.home.iter().all(|(square, _)| muster.squares.contains(square)));
        // The small armies of three and more fill their corner; two players have room to choose.
        let room = muster.squares.len() - muster.home.len();
        assert!(room > 0 || variant.players().len() > 2, "{board}: {room}");
        assert_eq!(muster.royal_squares().len(), 1);
        // Turned to every player the cells are still on the board and nobody else's.
        let mut taken: Vec<Square> = Vec::new();
        for &color in variant.players() {
            for &square in &muster.squares {
                let at = variant
                    .frame(color)
                    .carry(square, variant.width, variant.height)
                    .filter(|&at| !variant.is_hole(at))
                    .unwrap_or_else(|| panic!("{board}: {square} of {color} is off the board"));
                assert!(!taken.contains(&at), "{board}: {at} belongs to two players");
                taken.push(at);
            }
        }
        // Every family for hexagons is there to choose from, the pawns only where they stand.
        for piece in ["hex_dragon", "hex_horse", "hex_cannon", "hex_queen"] {
            assert!(muster.pool.iter().any(|own| own.id == piece), "{piece}");
        }
        assert!(muster.pool.iter().all(|piece| piece.id.starts_with("hex_")));
        assert!(muster.pool.len() > 30, "{board}: {:?}", muster.pool);
        assert!(muster.may_ban("hex_queen") || !muster.pool.iter().any(|piece| piece.id == "hex_queen"));
        assert!(!muster.may_ban("hex_pawn") && !muster.may_ban("hex_king"));
    }
}

#[test]
fn armies_and_bans_go_on_hexagons() {
    let catalog = catalog();
    let mut rng = Rng::new(39);
    let (mut drawn, mut unfair) = (0, 0);
    for board in hexagons(&catalog) {
        let players = usize::from(catalog.board(&board).expect("a board").player_count());
        for (mode, percent) in [("classic", 100), ("classic+fog", 130), ("classic+ranks3", 100)] {
            let bans = vec!["hex_rook".to_string(), "hex_dragon".to_string()];
            let Ok(muster) = catalog.muster(mode, &board, percent) else {
                assert_eq!(mode, "classic+ranks3", "{board}");
                continue;
            };
            let armies: Vec<Vec<ArmySlot>> = (0..players).map(|_| muster.draw(&bans, &mut rng)).collect();
            for army in &armies {
                muster.check(army, &bans).expect("a drawn army is allowed");
                let piece = |id: &str| catalog.pieces().iter().find(|piece| piece.id == id).expect("a piece");
                let cost = army_cost(army.iter().map(|slot| piece(&slot.piece)));
                assert!(
                    cost <= muster.budget && cost * 4 >= muster.budget * 3,
                    "{board}: {cost}"
                );
                for slot in army.iter().filter(|slot| muster.in_front(slot.square)) {
                    assert!(slot.piece == "hex_pawn" || piece_cost(piece(&slot.piece)) <= FRONT_COST);
                }
            }
            let choices = Choices {
                bans: bans.clone(),
                armies: armies.clone(),
                ..Choices::default()
            };
            let variant = catalog
                .compose_with(mode, &board, 7, &choices)
                .unwrap_or_else(|error| panic!("{mode} on {board}: {error}"));
            let start = variant.initial_board();
            for (&color, army) in variant.players().iter().zip(&armies) {
                assert_eq!(
                    start.pieces().filter(|(_, piece)| piece.color == color).count(),
                    army.len()
                );
                for slot in army {
                    let at = variant.frame(color).carry(slot.square, variant.width, variant.height);
                    let piece = at.and_then(|at| start.get(at)).expect("the piece stands there");
                    assert_eq!((piece.color, &variant.kind(piece.kind).id), (color, &slot.piece));
                }
            }
            drawn += 1;
            unfair += u32::from(check_start(&variant, &GameState::new(&variant), true).is_err());
        }
        // Without an army of anybody's own a banned piece gives its place, drawn or not.
        for mode in ["classic", "custom", "arcane+uneven"] {
            for seed in 0..6 {
                let choices = Choices {
                    bans: vec!["hex_rook".to_string(), "hex_knight".to_string()],
                    armies: if mode == "classic" {
                        let muster = catalog.muster(mode, &board, 100).expect("an army");
                        vec![muster.ordinary(&["hex_rook".to_string(), "hex_knight".to_string()]); players]
                    } else {
                        Vec::new()
                    },
                    ..Choices::default()
                };
                let variant = catalog
                    .compose_with(mode, &board, seed, &choices)
                    .expect("a game without them");
                let known = |id: &str| {
                    variant
                        .initial_board()
                        .pieces()
                        .any(|(_, piece)| variant.kind(piece.kind).id == id)
                };
                assert!(
                    !known("hex_rook") && !known("hex_knight") || mode != "classic",
                    "{mode} on {board}"
                );
            }
        }
    }
    assert!(
        drawn >= 10 && unfair * 3 <= drawn,
        "{unfair} of {drawn} armies strike at once"
    );
}

/// Games from positions with every number of players, in the fog and out of it, play on to the end
/// of a few dozen moves without breaking, and nobody is told of a piece they do not see.
#[test]
fn games_from_positions_play_on() {
    let catalog = catalog();
    let mut rng = Rng::new(3939);
    for board in turned_boards(&catalog) {
        for mode in ["classic", "classic+fog"] {
            // The usual pieces, half of them, on squares drawn from the whole board.
            let usual = catalog.compose(mode, &board, 1).expect("the usual game");
            let start = usual.initial_board();
            let mut open: Vec<Square> = start.squares().filter(|&square| !usual.is_hole(square)).collect();
            let mut written = PositionDef {
                pieces: Vec::new(),
                to_move: usual.players()[rng.index(usual.players().len())],
                tiles: Vec::new(),
            };
            for (square, piece) in start.pieces() {
                let kind = usual.kind(piece.kind);
                if !kind.royal && rng.index(2) == 0 {
                    continue;
                }
                // The general of Cờ Tam Quốc never leaves the palace.
                let at = if kind.royal {
                    square
                } else {
                    open[rng.index(open.len())]
                };
                if written.pieces.iter().any(|placed| placed.square == at) {
                    continue;
                }
                open.retain(|other| *other != at);
                written.pieces.push(PlacedPiece {
                    square: at,
                    color: piece.color,
                    piece: kind.id.clone(),
                });
            }
            let mut royal: Vec<Color> = Vec::new();
            for placed in &written.pieces {
                if catalog
                    .pieces()
                    .iter()
                    .any(|piece| piece.id == placed.piece && piece.royal)
                {
                    royal.push(placed.color);
                }
            }
            if royal.len() < usual.players().len() {
                continue;
            }
            let (variant, mut state) = match start_of(&catalog, mode, &board, &written) {
                Ok(start) => start,
                Err(error) => {
                    assert!(
                        error.contains("at once") || error.contains("over"),
                        "{mode} on {board}: {error}"
                    );
                    continue;
                }
            };
            for _ in 0..40 {
                if state.outcome.is_some() {
                    break;
                }
                for &color in variant.players() {
                    let view = view_for(&variant, &state, color);
                    assert!(mode == "classic+fog" || view.cells.iter().all(|cell| *cell != chess_core::ViewCell::Fog));
                }
                let moves = state.legal_moves(&variant);
                let mv = moves[rng.index(moves.len())].clone();
                state.apply(&variant, &mv).expect("a legal move");
            }
        }
    }
}

/// Long lines cross everywhere on a board for five or six: whatever is drawn, nobody takes a king
/// with the first move. Before roadmap 39 up to half of the starts of some modes let somebody.
#[test]
fn no_drawn_army_takes_a_king_at_once() {
    let catalog = catalog();
    let catalog = &catalog;
    std::thread::scope(|scope| {
        for board in catalog.boards().iter().map(|board| board.id.as_str()) {
            scope.spawn(move || {
                for mode in ["custom", "arcane", "eastern+uneven", "eastern+uneven+front"] {
                    for seed in 0..8 {
                        // Not every rule goes on every board.
                        let Ok(variant) = catalog.compose(mode, board, seed) else {
                            break;
                        };
                        check_start(&variant, &GameState::new(&variant), true)
                            .unwrap_or_else(|error| panic!("{mode} on {board}, seed {seed}: {error}"));
                    }
                }
            });
        }
    });
}
