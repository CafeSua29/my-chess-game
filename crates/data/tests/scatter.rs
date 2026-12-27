//! Roadmap 33: terrain drawn from the seed of each game in a variant written by hand (`[scatter]`).
//! Roadmap 37: for any number of players on a board of any shape, and on a map that goes on changing.
//! Roadmap 40: portals, the places they go round, and what changes during the game are drawn too.

use std::collections::BTreeSet;
use std::path::Path;

use chess_core::scatter::{ScatterDef, ScatterEvent, mirrored, scattered};
use chess_core::{
    Board, Color, DrawReason, GameState, Geometry, Move, Outcome, Rng, Square, Variant, VariantDef, ViewCell,
    WinReason, view_for, visible_squares,
};
use chess_data::Catalog;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data")
}

fn catalog() -> Catalog {
    Catalog::load(&data_dir()).expect("the shipped data directory is valid")
}

/// Where the map of `variant` has something, and what.
fn terrain(variant: &Variant) -> Vec<(Square, String)> {
    let board = variant.initial_board();
    board
        .squares()
        .filter(|&square| board.tile(square) != 0)
        .map(|square| (square, variant.tile_kind(board.tile(square)).id.clone()))
        .collect()
}

#[test]
fn the_same_seed_draws_the_same_map_and_another_seed_mostly_another() {
    let catalog = catalog();
    let plain = catalog.variant("scattered").expect("the variant");
    assert!(plain.scatter && plain.has_map(), "the list says the variant has a map");
    assert!(terrain(plain).is_empty(), "the variant of the list has none drawn");
    let mut maps = BTreeSet::new();
    for seed in 0..20 {
        let one = catalog.variant_for("scattered", seed).expect("a map");
        let again = catalog.variant_for("scattered", seed).expect("a map");
        assert_eq!(terrain(&one), terrain(&again), "seed {seed}");
        assert!(!one.scatter, "seed {seed}: the map of a game is drawn once");
        maps.insert(format!("{:?}", terrain(&one)));
    }
    assert!(maps.len() >= 15, "only {} different maps in 20 seeds", maps.len());
    // A variant without `[scatter]` is the one of the list.
    assert_eq!(
        catalog.variant_for("standard", 5).expect("standard"),
        *catalog.variant("standard").expect("standard")
    );
    assert!(catalog.variant_for("nothing", 5).is_err());
}

#[test]
fn every_side_has_its_share_of_the_map_anywhere_on_the_board() {
    let catalog = catalog();
    for (id, each) in [("scattered", 4), ("scattered-fog", 5)] {
        let (mut alike, mut under) = (0, 0);
        for seed in 0..30 {
            let label = format!("{id}, seed {seed}");
            let variant = catalog.variant_for(id, seed).expect("a map");
            let board = variant.initial_board();
            let laid = terrain(&variant);
            assert_eq!(laid.len(), 2 * each, "{label}: {laid:?}");
            let half = laid.iter().filter(|(square, _)| square.rank < 4).count();
            assert_eq!(half, each, "{label}: as much on each half: {laid:?}");
            for (square, tile) in &laid {
                assert!((1..=6).contains(&square.rank), "{label}: {square} lies on a back rank");
                if board.get(*square).is_some() {
                    under += 1;
                    assert!(
                        ["forest", "watchtower", "sanctuary"].contains(&tile.as_str()),
                        "{label}: a piece starts on the {tile} on {square}"
                    );
                }
            }
            alike += u32::from(
                laid.iter()
                    .all(|(square, tile)| laid.contains(&(Square::new(square.file, 7 - square.rank), tile.clone()))),
            );
            if id == "scattered-fog" {
                let towers = laid.iter().filter(|(_, tile)| tile == "watchtower").count();
                assert_eq!(towers, 2, "{label}: a watchtower a side");
            }
        }
        assert_eq!(alike, 0, "{id}: maps that are the same for both sides");
        assert_eq!(under > 0, id == "scattered-fog", "{id}: {under} tiles under a piece");
    }
}

/// The definition of a shipped variant, to change it.
fn def_of(id: &str) -> VariantDef {
    let text = std::fs::read_to_string(data_dir().join("variants").join(format!("{id}.toml"))).expect("the file");
    VariantDef::from_toml(&text).expect("the file parses")
}

/// The squares closest to the royal piece of `color`, or in its kingdom: those a square away from
/// two players alike belong to both.
fn part_of(variant: &Variant, board: &Board, color: Color) -> Vec<Square> {
    if variant.geometry() == Geometry::Kingdoms {
        let half = variant.height / 3;
        return board
            .squares()
            .filter(|square| usize::from(square.rank / half) == color.index())
            .collect();
    }
    let royal = |color: Color| {
        let found = board
            .pieces()
            .find(|(_, piece)| piece.color == color && variant.kind(piece.kind).royal);
        found.map(|(square, _)| square).expect("a royal piece")
    };
    let far = |a: Square, b: Square| a.file.abs_diff(b.file).max(a.rank.abs_diff(b.rank));
    let own = royal(color);
    board
        .squares()
        .filter(|&square| {
            variant
                .players()
                .iter()
                .all(|&other| far(square, own) <= far(square, royal(other)))
        })
        .collect()
}

/// Roadmap 37: the board of a player is what lies closest to their king, on the cross, on the
/// hexagon and in the three kingdoms.
#[test]
fn every_player_has_the_same_share_on_a_board_of_any_shape() {
    let catalog = catalog();
    let mut kingdoms = def_of("three-kingdoms");
    kingdoms.scatter = Some(ScatterDef {
        terrain: vec!["mud".to_string(), "water".to_string()],
        percent: 15,
        objects: vec!["sanctuary".to_string(), "rock".to_string()],
        ..ScatterDef::default()
    });
    for (def, players) in [
        (def_of("scattered-cross"), 4),
        (def_of("scattered-hex"), 3),
        (kingdoms, 3),
    ] {
        let id = &def.id;
        let scatter = def.scatter.clone().expect("a [scatter] table");
        let plain = VariantDef {
            scatter: None,
            ..def.clone()
        };
        let plain = Variant::build(&plain, catalog.pieces(), catalog.tiles()).expect("the board without it");
        let own = terrain(&plain);
        let mut maps = BTreeSet::new();
        let mut amounts = BTreeSet::new();
        for seed in 0..30 {
            let label = format!("{id}, seed {seed}");
            let variant = scattered(&def, catalog.pieces(), catalog.tiles(), seed).expect("a map");
            assert_eq!(variant.players().len(), players, "{label}");
            let board = variant.initial_board();
            let pieces: Vec<_> = board.pieces().collect();
            assert_eq!(pieces, plain.initial_board().pieces().collect::<Vec<_>>(), "{label}");
            let all = terrain(&variant);
            assert!(own.iter().all(|hole| all.contains(hole)), "{label}: the holes stay");
            let laid: Vec<&(Square, String)> = all.iter().filter(|at| !own.contains(at)).collect();
            assert_eq!(laid.len() % players, 0, "{label}: {laid:?}");
            amounts.insert(laid.len());
            for &color in variant.players() {
                let part = part_of(&variant, &board, color);
                let mine = laid.iter().filter(|(square, _)| part.contains(square)).count();
                assert!(mine >= laid.len() / players, "{label}: {mine} tiles for {color}");
                for object in &scatter.objects {
                    let one = laid
                        .iter()
                        .any(|(square, tile)| tile == object && part.contains(square));
                    assert!(one, "{label}: no {object} for {color}");
                }
            }
            for (square, tile) in &laid {
                if let Some(piece) = board.get(*square) {
                    assert!(!variant.kind(piece.kind).royal, "{label}: a king stands on {square}");
                    assert!(
                        ["forest", "watchtower", "sanctuary"].contains(&tile.as_str()),
                        "{label}: a piece starts on the {tile} on {square}"
                    );
                }
                if variant.geometry() != Geometry::Hex {
                    // Nothing on the back rank of the player who sits there.
                    let back = variant
                        .players()
                        .iter()
                        .any(|&color| variant.own(color, *square).1 == 0 && !variant.abroad(color, *square));
                    assert!(!back, "{label}: the {tile} on {square} lies on a back rank");
                }
            }
            maps.insert(format!("{laid:?}"));
        }
        assert!(maps.len() >= 28, "{id}: only {} different maps", maps.len());
        assert_eq!(amounts.len(), 1, "{id}: {amounts:?} tiles");
        assert!(amounts.iter().all(|&amount| amount >= 3 * players), "{id}: {amounts:?}");
    }
}

/// Roadmap 37: nothing is drawn where the map changes by its schedule, and the schedule goes on over
/// what was drawn.
#[test]
fn a_drawn_map_leaves_room_for_events_and_wandering_portals() {
    let catalog = catalog();
    let sq = |text: &str| Square::parse(text).expect("a square");
    let centre = ["e5", "f5", "e6", "f6"].map(sq);
    let ends = ["b5", "i6", "d4", "g7", "i5", "b6"].map(sq);
    for seed in 0..40 {
        let label = format!("seed {seed}");
        let variant = catalog.variant_for("scattered-quake", seed).expect("a map");
        let laid = terrain(&variant);
        assert!(laid.len() >= 8, "{label}: {laid:?}");
        for (square, tile) in &laid {
            assert!(
                !centre.contains(square) && !ends.contains(square),
                "{label}: {tile} on {square}"
            );
        }
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() && state.ply < 80 {
            let risen = (state.ply / 16) % 2 == 1;
            for square in centre {
                let tile = &variant.tile_kind(state.board.tile(square)).id;
                assert_eq!(tile == "rock", risen, "{label}, ply {}: {square}", state.ply);
            }
            for (square, tile) in &laid {
                assert_eq!(
                    &variant.tile_kind(state.board.tile(*square)).id,
                    tile,
                    "{label}: {square}"
                );
            }
            let stop = usize::try_from(state.ply / 12 % 3).expect("a stop");
            let [portal] = variant.portals_at(state.board.portal_stop()) else {
                panic!("{label}: one portal at a time");
            };
            assert_eq!([portal.a, portal.b], [ends[2 * stop], ends[2 * stop + 1]], "{label}");
            let moves = state.legal_moves(&variant);
            let mv = moves[rng.index(moves.len())].clone();
            state.apply(&variant, &mv).expect("a legal move");
        }
    }
}

/// Roadmap 40: the portals, their stops and what changes come from the seed, off each other's
/// squares, and the game goes by them.
#[test]
fn portals_and_what_changes_are_drawn_from_the_seed() {
    let catalog = catalog();
    let plain = catalog.variant("scattered-gates").expect("the variant");
    assert!(plain.scatter && plain.info().portals.is_empty() && plain.events().is_empty());
    let mut maps = BTreeSet::new();
    for seed in 0..60 {
        let label = format!("seed {seed}");
        let variant = catalog.variant_for("scattered-gates", seed).expect("a map");
        assert_eq!(
            variant,
            catalog.variant_for("scattered-gates", seed).expect("a map"),
            "{label}"
        );
        let info = variant.info();
        maps.insert(format!("{:?} {:?} {:?}", info.portals, info.portal_cycle, info.events));
        let cycle = info.portal_cycle.as_ref().expect("they move");
        assert_eq!((cycle.every, cycle.stops.len()), (10, 3), "{label}");
        assert_eq!(
            cycle.stops[0], info.portals,
            "{label}: the first stop is where they start"
        );
        let ends: Vec<Square> = cycle.stops.iter().flatten().flat_map(|gate| [gate.a, gate.b]).collect();
        assert_eq!(ends.len(), 12, "{label}: two pairs at each stop");
        let [rise, sink] = &info.events[..] else {
            panic!("{label}: {:?}", info.events);
        };
        assert_eq!(
            (rise.first, rise.every, sink.first, sink.every),
            (12, 24, 24, 24),
            "{label}"
        );
        let rocks: Vec<Square> = rise.set.iter().map(|change| change.square).collect();
        assert_eq!(
            rocks,
            sink.set.iter().map(|change| change.square).collect::<Vec<_>>(),
            "{label}"
        );
        // As many on each half, on squares that are plain, empty and away from the kings.
        assert_eq!(
            rocks.iter().filter(|square| square.rank < 4).count(),
            2,
            "{label}: {rocks:?}"
        );
        assert_eq!(rocks.len(), 4, "{label}: {rocks:?}");
        let board = variant.initial_board();
        let laid = terrain(&variant);
        assert_eq!(laid.len(), 2, "{label}: {laid:?}");
        for &square in &rocks {
            assert!(
                (2..=5).contains(&square.rank) && board.get(square).is_none(),
                "{label}: {square}"
            );
        }
        for &square in ends.iter().chain(&rocks) {
            assert_eq!(board.tile(square), 0, "{label}: {square}");
        }
        assert!(
            ends.iter().all(|end| !rocks.contains(end)),
            "{label}: a portal on a rock"
        );
        // Nobody takes anything with the first move, through a portal or not.
        for color in [Color::White, Color::Black] {
            let start = GameState::from_setup(&variant, chess_core::Setup::new(variant.initial_board(), color));
            for mv in start.expect("a start").legal_moves(&variant) {
                assert!(board.get(mv.to).is_none(), "{label}: {color} takes with {mv:?}");
                let mut next = GameState::from_setup(&variant, chess_core::Setup::new(variant.initial_board(), color))
                    .expect("a start");
                let applied = next.apply(&variant, &mv).expect("legal");
                assert!(applied.captured.is_none(), "{label}: {color} takes with {mv:?}");
            }
        }
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() && state.ply < 70 {
            let risen = (state.ply / 12) % 2 == 1;
            for &square in &rocks {
                let tile = &variant.tile_kind(state.board.tile(square)).id;
                assert_eq!(tile == "rock", risen, "{label}, ply {}: {square}", state.ply);
            }
            let stop = usize::try_from(state.ply / 10 % 3).expect("a stop");
            assert_eq!(
                variant.portals_at(state.board.portal_stop()),
                cycle.stops[stop],
                "{label}"
            );
            let moves = state.legal_moves(&variant);
            state
                .apply(&variant, &moves[rng.index(moves.len())])
                .expect("a legal move");
        }
    }
    assert!(maps.len() >= 58, "only {} different maps", maps.len());
}

/// Rocks rising under the pieces and portals that move about never take a king off the board: such a
/// game ends by the rules of standard chess, and the same one ends the same way.
#[test]
fn games_on_moving_ground_end_by_the_rules_of_chess() {
    let catalog = catalog();
    let mut mates = 0;
    for seed in 0..24 {
        let label = format!("seed {seed}");
        let variant = catalog.variant_for("scattered-gates", seed).expect("a map");
        let play = || {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            while state.outcome.is_none() {
                let moves = state.legal_moves(&variant);
                state
                    .apply(&variant, &moves[rng.index(moves.len())])
                    .expect("a legal move");
                let kings = state.board.pieces().filter(|(_, piece)| variant.kind(piece.kind).royal);
                assert_eq!(kings.count(), 2, "{label}, ply {}", state.ply);
            }
            state
        };
        let state = play();
        match state.outcome {
            Some(Outcome::Win {
                reason: WinReason::Checkmate,
                ..
            }) => mates += 1,
            Some(Outcome::Draw {
                reason: DrawReason::NoMoves | DrawReason::FiftyMoves | DrawReason::Repetition | DrawReason::Material,
            }) => {}
            ref other => panic!("{label}: unexpected outcome {other:?}"),
        }
        let again = play();
        assert_eq!((state.history, state.board), (again.history, again.board), "{label}");
    }
    assert!(mates > 0, "nobody was mated");
}

/// Roadmap 40: as much for each of three players, on a board of hexagons.
#[test]
fn every_player_has_portals_and_tides_of_their_own_on_a_hexagon() {
    let catalog = catalog();
    for seed in 0..30 {
        let label = format!("seed {seed}");
        let variant = catalog.variant_for("scattered-gates-hex", seed).expect("a map");
        let info = variant.info();
        assert_eq!(info.portals.len(), 3, "{label}");
        assert!(info.portal_cycle.is_none(), "{label}: they stay");
        let board = variant.initial_board();
        let tide: Vec<Square> = info.events[0].set.iter().map(|change| change.square).collect();
        assert_eq!(tide.len(), 6, "{label}");
        for &color in variant.players() {
            let part = part_of(&variant, &board, color);
            assert!(
                tide.iter().filter(|square| part.contains(square)).count() >= 2,
                "{label}: {color}"
            );
        }
        for portal in &info.portals {
            assert!(!tide.contains(&portal.a) && !tide.contains(&portal.b), "{label}");
        }
    }
}

/// The map of a game saved before roadmap 34.
#[test]
fn an_older_game_has_the_mirror_image_between_the_armies() {
    let catalog = catalog();
    for (id, each) in [("scattered", 4), ("scattered-fog", 5)] {
        let def = def_of(id);
        for seed in 0..30 {
            let variant = mirrored(&def, catalog.pieces(), catalog.tiles(), seed).expect("a map");
            assert_eq!(
                variant,
                catalog.mirrored_variant_for(id, seed).expect("a map"),
                "{id}, seed {seed}"
            );
            let board = variant.initial_board();
            let laid = terrain(&variant);
            assert_eq!(laid.len(), 2 * each, "{id}, seed {seed}: {laid:?}");
            for (square, tile) in &laid {
                assert!((2..=5).contains(&square.rank), "{id}, seed {seed}: {square}");
                assert!(board.get(*square).is_none(), "{id}, seed {seed}: {square}");
                let mirror = Square::new(square.file, 7 - square.rank);
                assert!(
                    laid.contains(&(mirror, tile.clone())),
                    "{id}, seed {seed}: {square} and {mirror} hold the same"
                );
            }
        }
    }
}

/// The board of the game without what `viewer` cannot know of: the enemy pieces in a forest that no
/// piece of theirs stands close enough to find.
fn without_the_covered(variant: &Variant, board: &Board, viewer: Color) -> Board {
    let found = |square: Square| {
        board.pieces().any(|(at, piece)| {
            let range = variant.kind(piece.kind).detect;
            piece.color == viewer
                && range > 0
                && at.file.abs_diff(square.file) <= range
                && at.rank.abs_diff(square.rank) <= range
        })
    };
    let mut known = board.clone();
    for (square, piece) in board.pieces() {
        let covered = variant.tile_kind(board.tile(square)).conceals && !variant.kind(piece.kind).royal;
        if piece.color != viewer && covered && !found(square) {
            known.set(square, None);
        }
    }
    known
}

#[test]
fn random_games_on_drawn_maps_play_on() {
    let catalog = catalog();
    for id in [
        "scattered",
        "scattered-fog",
        "scattered-quake",
        "scattered-cross",
        "scattered-hex",
        "scattered-gates",
        "scattered-gates-hex",
    ] {
        for seed in 0..4 {
            let variant = catalog.variant_for(id, seed).expect("a map");
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            for _ in 0..120 {
                if state.outcome.is_some() {
                    break;
                }
                let moves = state.legal_moves(&variant);
                for &viewer in variant.players() {
                    let view = view_for(&variant, &state, viewer);
                    assert_eq!(view.tiles, state.board.tiles(), "{id}, seed {seed}: the map is public");
                    if variant.fog && state.in_game(&variant, viewer) {
                        let known = without_the_covered(&variant, &state.board, viewer);
                        let sight = visible_squares(&variant, &known, viewer);
                        // Who may take a pawn en passant sees it.
                        let passing = state.en_passant.filter(|_| state.to_move == viewer);
                        for (square, cell) in known.squares().zip(&view.cells) {
                            if let ViewCell::Piece { color, .. } = cell {
                                assert!(
                                    *color == viewer
                                        || passing.is_some_and(|passing| passing.victim == square)
                                        || sight[known.index(square)] && known.get(square).is_some(),
                                    "{id}, seed {seed}: {viewer} sees the piece on {square}"
                                );
                            }
                        }
                        assert_eq!(view.opponent_last_move, None, "{id}, seed {seed}: moves are hidden");
                    }
                }
                assert_eq!(view_for(&variant, &state, state.to_move).legal_moves, moves);
                let mv: Move = moves[rng.index(moves.len())].clone();
                state.apply(&variant, &mv).expect("a legal move");
            }
        }
    }
}

#[test]
fn bad_scatter_tables_say_why() {
    let catalog = catalog();
    let def = def_of("scattered");
    let error = |scatter: ScatterDef| -> String {
        let def = VariantDef {
            scatter: Some(scatter),
            ..def.clone()
        };
        match Variant::build(&def, catalog.pieces(), catalog.tiles()) {
            Ok(_) => panic!("{:?} should be refused", def.scatter),
            Err(error) => error.to_string(),
        }
    };
    let terrain = |ids: &[&str], percent: u8| ScatterDef {
        terrain: ids.iter().map(|id| id.to_string()).collect(),
        percent,
        ..ScatterDef::default()
    };
    let event = |tile: &str, count: u8, every: u32, lasts: u32| ScatterDef {
        events: vec![ScatterEvent {
            tile: tile.to_string(),
            count,
            every: Some(every),
            lasts,
            ..ScatterEvent::default()
        }],
        ..ScatterDef::default()
    };
    let gates = |portals: u8, portal_stops: u8, portal_every: u32| ScatterDef {
        portals,
        portal_stops,
        portal_every,
        ..ScatterDef::default()
    };
    let mut twice = event("rock", 1, 10, 5);
    twice.events[0].at_ply = Some(4);
    let cases: [(ScatterDef, &str); 19] = [
        (ScatterDef::default(), "lays nothing"),
        (terrain(&["rock"], 0), "go together"),
        (terrain(&["rock"], 41), "above 40"),
        (terrain(&["lava"], 10), "'lava', which does not exist"),
        (terrain(&["current_east"], 10), "one way"),
        (terrain(&["void"], 10), "hole"),
        (gates(5, 0, 0), "above 4"),
        (gates(1, 3, 0), "go together"),
        (gates(1, 0, 9), "go together"),
        (gates(1, 1, 9), "go together"),
        (gates(1, 7, 9), "above 6"),
        (gates(0, 3, 9), "needs portals"),
        (event("rock", 0, 10, 5), "between 1 and 8"),
        (event("rock", 1, 10, 10), "less than every"),
        (event("rock", 1, 0, 0), "at least 1"),
        (event("bomb", 1, 10, 5), "from the start"),
        (event("void", 1, 10, 5), "hole"),
        (event("lava", 1, 10, 5), "does not exist"),
        (twice, "one of them"),
    ];
    for (scatter, word) in cases {
        let message = error(scatter);
        assert!(message.contains(word), "{word}: {message}");
    }
    // Too much to lay: the error comes when the map is drawn.
    for (id, room) in [
        ("scattered", "16 free squares in each half"),
        ("scattered-hex", "free squares for each player"),
    ] {
        let mut crowded = def_of(id);
        crowded.scatter = Some(ScatterDef {
            objects: (0..40).map(|_| "rock".to_string()).collect(),
            ..ScatterDef::default()
        });
        let message = scattered(&crowded, catalog.pieces(), catalog.tiles(), 1)
            .map(|_| ())
            .expect_err("no room");
        assert!(message.to_string().contains(room), "{message}");
    }
    // The portals of the file and those drawn do not mix when either moves.
    let refused = |def: &VariantDef| {
        scattered(def, catalog.pieces(), catalog.tiles(), 1)
            .map(|_| ())
            .expect_err("refused")
            .to_string()
    };
    let mut mixed = def_of("scattered-quake");
    mixed.scatter = Some(gates(1, 0, 0));
    assert!(refused(&mixed).contains("[portal_cycle] of the file"));
    let mut mixed = def_of("scattered-gates");
    mixed.portals = vec![["a4".to_string(), "h5".to_string()]];
    assert!(refused(&mixed).contains("the portals of the file"));
    if let Some(rules) = &mut mixed.scatter {
        (rules.portal_stops, rules.portal_every) = (0, 0);
    }
    let both = scattered(&mixed, catalog.pieces(), catalog.tiles(), 1).expect("portals that stay");
    assert_eq!(both.info().portals.len(), 3);
}
