//! Roadmaps 33 and 35: the armies and rules of the mode picker on the board of Cờ Tam Quốc. The tiles
//! of a mode lie anywhere, as many in each of the three halves (alike in the three before roadmap
//! 34); drawn and chosen armies are made of pieces that find their way over the river.

use std::path::Path;

use chess_core::{
    Choices, Color, GameState, Geometry, Move, Rng, Square, Variant, ViewCell, army_cost, view_for, visible_squares,
};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// The modes the picker offers on the board of Cờ Tam Quốc.
fn offered(catalog: &Catalog) -> Vec<String> {
    catalog
        .mode_infos()
        .into_iter()
        .filter(|info| info.boards.iter().any(|board| board == "kingdoms"))
        .map(|info| info.id)
        .collect()
}

#[test]
fn the_modes_that_go_on_the_board_of_three_kingdoms() {
    let catalog = catalog();
    assert_eq!(
        offered(&catalog),
        [
            "classic",
            "custom",
            "arcane",
            "legion",
            "eastern",
            "fog",
            "terrain",
            "forest",
            "objects",
            "ambush",
            "atomic",
            "forced",
            "rifle",
            "stalemate",
            "andernach",
            "traps",
            "wander",
            "uneven",
            // Roadmap 39.
            "river",
            "gates",
            // Roadmap 36.
            "ranks5",
            "front",
            // Roadmap 44.
            "facedown",
            // Roadmap 56.
            "synergy",
        ],
        "the armies and rules that go with three players and the river of three kingdoms"
    );
    // The board of the game as it is.
    let plain = catalog.compose("classic", "kingdoms", 1).expect("the classic army");
    assert_eq!(plain.id, "three-kingdoms");
    for (mode, why) in [
        ("checks", "two players"),
        ("shuffle", "back rank of chess"),
        ("ranks3", "already stands"),
    ] {
        let error = catalog.compose(mode, "kingdoms", 1).expect_err(mode);
        assert!(error.contains(why), "{mode}: {error}");
    }
}

/// Roadmap 34: every kingdom has one of each object in its half, and no tile lies on a back rank,
/// next to a Lord or, when it does something to a piece, under one.
#[test]
fn the_tiles_lie_anywhere_on_the_three_halves() {
    let catalog = catalog();
    let mut alike = 0;
    for mode in ["terrain", "traps", "gates", "fog+terrain"] {
        for seed in 0..10 {
            let label = format!("{mode}, seed {seed}");
            let variant = catalog.compose(mode, "kingdoms", seed).expect("the mode goes");
            assert_eq!(variant.geometry(), Geometry::Kingdoms, "{label}");
            let board = variant.initial_board();
            let laid: Vec<(Square, &str)> = board
                .squares()
                .filter(|&square| board.tile(square) != 0)
                .map(|square| (square, variant.tile_kind(board.tile(square)).id.as_str()))
                .collect();
            assert!(!laid.is_empty(), "{label}: tiles were laid");
            for &(square, tile) in &laid {
                assert!(square.rank % 5 > 0, "{label}: {tile} on the back rank at {square}");
                // Ice and soft ground do nothing to the piece that starts on them.
                assert!(
                    board.get(square).is_none() || ["thin_ice", "soft_ground"].contains(&tile),
                    "{label}: a piece starts on the {tile} on {square}"
                );
            }
            for object in ["trap", "lever", "gate_open"] {
                let halves: Vec<usize> = (0..3)
                    .map(|half| {
                        laid.iter()
                            .filter(|(square, tile)| square.rank / 5 == half && *tile == object)
                            .count()
                    })
                    .collect();
                let has = variant.tile_by_id(object).is_some() && halves.iter().sum::<usize>() > 0;
                assert!(!has || halves == [1, 1, 1], "{label}: {object} {halves:?}");
            }
            alike += u32::from(laid.iter().all(|&(square, tile)| {
                (0..3).all(|half| laid.contains(&(Square::new(square.file, square.rank % 5 + half * 5), tile)))
            }));
        }
    }
    assert_eq!(alike, 0, "maps that are the same in the three halves");
}

/// A game saved before roadmap 34.
#[test]
fn in_an_older_game_every_kingdom_has_the_same_tiles_in_its_own_half() {
    let catalog = catalog();
    let old = Choices {
        legacy_maps: true,
        ..Choices::default()
    };
    for mode in ["terrain", "traps", "gates", "fog+terrain"] {
        for seed in 0..10 {
            let variant = catalog
                .compose_with(mode, "kingdoms", seed, &old)
                .expect("the mode goes");
            assert_eq!(variant.geometry(), Geometry::Kingdoms, "{mode}");
            let board = variant.initial_board();
            let tile = |square: Square| variant.tile_kind(board.tile(square)).id.clone();
            let mut laid = 0;
            for file in 0..9 {
                for rank in 0..5 {
                    let own = Square::new(file, rank);
                    let others = [Square::new(file, rank + 5), Square::new(file, rank + 10)];
                    assert!(
                        others.iter().all(|&square| tile(square) == tile(own)),
                        "{mode}, seed {seed}: {own} and the same point of the other kingdoms"
                    );
                    if board.tile(own) != 0 {
                        laid += 1;
                        assert!(rank >= 3, "{mode}, seed {seed}: {own} lies in front of the palace");
                        assert!(board.get(own).is_none(), "{mode}, seed {seed}: nothing stands on {own}");
                    }
                }
            }
            assert!(laid > 0, "{mode}, seed {seed}: tiles were laid");
        }
    }
}

#[test]
fn random_games_of_three_kingdoms_with_rules_play_on_and_keep_the_fog() {
    let catalog = catalog();
    let mut collisions = 0;
    for mode in [
        "terrain",
        "traps",
        "gates",
        "forced",
        "rifle",
        "stalemate",
        "andernach",
        "fog+terrain",
        "fog+gates",
        "ambush",
        "fog+ambush",
        "forest",
        "objects",
        "fog+objects+wander",
        "atomic",
        "custom",
        "custom+uneven+atomic",
        "arcane+ambush",
        "legion+fog",
        "eastern+forest+ambush+objects",
        "classic+custom+eastern+wander",
    ] {
        let mut kept = 0;
        for seed in 0..3 {
            let variant: Variant = catalog.compose(mode, "kingdoms", seed + 3).expect("the mode goes");
            // What a player does not know of does not stand in the way of their sight either, so the
            // sight on the true board says too little.
            let hides = variant.ambush.is_some()
                || variant.tile_kinds().iter().any(|tile| tile.conceals)
                || variant.kinds().iter().any(|kind| kind.cloaks);
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            for _ in 0..150 {
                if state.outcome.is_some() {
                    break;
                }
                let moves = state.legal_moves(&variant);
                for &viewer in variant.players() {
                    let view = view_for(&variant, &state, viewer);
                    assert_eq!(
                        view.tiles,
                        state.board.tiles(),
                        "{mode}, seed {seed}: the map is public"
                    );
                    if viewer == state.to_move {
                        assert_eq!(view.legal_moves, moves, "{mode}, seed {seed}: the view has the moves");
                    } else {
                        assert!(view.legal_moves.is_empty(), "{mode}, seed {seed}: {viewer} waits");
                    }
                    for (square, piece) in state.board.pieces().filter(|(_, piece)| piece.hidden) {
                        let found = state.board.pieces().any(|(other, mine)| {
                            mine.color == viewer && variant.apart(other, square) <= variant.kind(mine.kind).detect
                        });
                        if piece.color != viewer && !found {
                            kept += 1;
                            assert!(
                                !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                                "{mode}, seed {seed}: {viewer} sees the hidden piece on {square} at ply {}",
                                state.ply
                            );
                        }
                    }
                    if variant.fog && !hides {
                        // Nobody sees a piece of another kingdom out of the sight of their own.
                        let sight = visible_squares(&variant, &state.board, viewer);
                        for (index, cell) in view.cells.iter().enumerate() {
                            if let ViewCell::Piece { color, .. } = cell {
                                assert!(
                                    *color == viewer || sight[index],
                                    "{mode}, seed {seed}: {viewer} sees a {color} piece out of sight at ply {}",
                                    state.ply
                                );
                            }
                        }
                        assert_eq!(view.opponent_last_move, None, "{mode}, seed {seed}: moves are hidden");
                    }
                }
                let mv: Move = moves[rng.index(moves.len())].clone();
                let event = state
                    .apply(&variant, &mv)
                    .unwrap_or_else(|error| panic!("{mode}, seed {seed}: {mv} was offered but refused: {error}"));
                collisions += u32::from(event.revealed.is_some());
                assert!(
                    hides || variant.fog || event.revealed.is_none(),
                    "{mode}: nothing is hidden there"
                );
            }
        }
        if mode.contains("ambush") {
            assert!(kept > 100, "{mode}: pieces hid {kept} times");
        }
    }
    assert!(collisions > 0, "nobody ran into a hidden piece");
}

/// Roadmap 35: drawn armies are the same for the three kingdoms unless every side draws its own,
/// the Lord and the soldiers stay, and nobody can take a Lord at once.
#[test]
fn drawn_armies_find_their_way_over_the_river() {
    let catalog = catalog();
    let army = |variant: &Variant, player: usize| -> Vec<(Square, String)> {
        let mut own: Vec<(Square, String)> = variant
            .initial_board()
            .pieces()
            .filter(|(_, piece)| piece.color == variant.players()[player])
            .map(|(square, piece)| {
                (
                    Square::new(square.file, square.rank % 5),
                    variant.kind(piece.kind).id.clone(),
                )
            })
            .collect();
        own.sort_by_key(|(square, _)| (square.rank, square.file));
        own
    };
    let classic = catalog.compose("classic", "kingdoms", 0).expect("classic");
    let ordinary = army(&classic, 0);
    let mut drawn: Vec<String> = Vec::new();
    for mode in [
        "custom",
        "arcane",
        "legion",
        "eastern",
        "custom+uneven",
        "legion+eastern",
    ] {
        let mut differ = 0;
        for seed in 0..12 {
            let variant = catalog.compose(mode, "kingdoms", seed).expect("the armies go");
            let armies: Vec<_> = (0..3).map(|player| army(&variant, player)).collect();
            for own in &armies {
                assert_eq!(own.len(), ordinary.len(), "{mode}, seed {seed}");
                for ((square, piece), (at, usual)) in own.iter().zip(&ordinary) {
                    assert_eq!(square, at, "{mode}, seed {seed}");
                    if usual == "kingdom_general" || usual == "soldier" {
                        assert_eq!(piece, usual, "{mode}, seed {seed}: {square}");
                    } else if piece != usual && !drawn.contains(piece) {
                        drawn.push(piece.clone());
                    }
                }
            }
            differ += u32::from(armies[0] != armies[1] && armies[1] != armies[2]);
            let state = GameState::new(&variant);
            for mv in state.legal_moves(&variant) {
                let taken = state.board.get(mv.to).filter(|piece| piece.color != Color::White);
                assert!(
                    taken.is_none_or(|piece| !variant.kind(piece.kind).royal),
                    "{mode}, seed {seed}: {mv} takes a Lord at once"
                );
            }
        }
        assert_eq!(
            differ > 0,
            mode.contains("uneven"),
            "{mode}: {differ} of 12 with an army each"
        );
    }
    assert!(drawn.len() >= 30, "only {} kinds drawn: {drawn:?}", drawn.len());
}

/// Roadmap 35: bans and armies of one's own.
#[test]
fn the_three_kingdoms_ban_pieces_and_bring_armies() {
    let catalog = catalog();
    let muster = catalog
        .muster("classic", "kingdoms", 100)
        .expect("an army for the kingdoms");
    assert_eq!(muster.home.len(), 18);
    assert_eq!((muster.front.len(), muster.squares.len()), (9, 45));
    assert!(muster.front.iter().all(|square| square.rank == 4));
    assert!(muster.pool.iter().any(|piece| piece.id == "archbishop"));
    for piece in ["pawn", "grasshopper_rider", "king"] {
        assert!(!muster.pool.iter().any(|own| own.id == piece), "{piece}");
    }
    let bans = vec!["cannon".to_string(), "chariot".to_string()];
    let mut rng = Rng::new(35);
    let armies: Vec<_> = (0..3).map(|_| muster.draw(&bans, &mut rng)).collect();
    for army in &armies {
        muster.check(army, &bans).expect("a drawn army is allowed");
        let cost = army_cost(
            army.iter()
                .filter_map(|slot| catalog.pieces().iter().find(|piece| piece.id == slot.piece)),
        );
        assert!(cost <= muster.budget, "{cost}");
    }
    let choices = Choices {
        bans: bans.clone(),
        armies: armies.clone(),
        ..Choices::default()
    };
    let variant = catalog
        .compose_with("classic+fog+ambush", "kingdoms", 9, &choices)
        .expect("the armies go");
    let board = variant.initial_board();
    for (player, army) in (0u8..).zip(&armies) {
        for slot in army {
            let square = Square::new(slot.square.file, slot.square.rank + player * 5);
            let piece = board.get(square).unwrap_or_else(|| panic!("nothing on {square}"));
            assert_eq!(piece.color, variant.players()[usize::from(player)]);
            assert_eq!(variant.kind(piece.kind).id, slot.piece);
        }
    }
    // A ban alone: the closest piece in cost takes the place of the banned one.
    let banned = Choices {
        bans,
        ..Choices::default()
    };
    let variant = catalog
        .compose_with("fog", "kingdoms", 9, &banned)
        .expect("the ban goes");
    assert!(variant.kind_by_id("cannon").is_none() && variant.kind_by_id("chariot").is_none());
    assert_eq!(variant.initial_board().pieces().count(), 54);
}
