//! Game modes and boards (roadmap 14): every mode composes on every board into a valid variant,
//! fair to both sides, the same for the same seed, and the composed fog games keep their secrets.
//! Since roadmap 18 a mode is an army and any number of rules, merged by `ModeDef::combine`. Since
//! roadmap 34 the map falls anywhere on the board; the mirrored one of older games is still drawn
//! for them (`Choices::legacy_maps`).

mod common;

use std::collections::BTreeSet;

use chess_core::{
    BoardDef, Choices, Color, GameState, Guests, ModeDef, ModeLayer, Portal, Rng, Sources, Square, Variant, ViewCell,
    WinCondition, compose, compose_variant, compose_with, view_for,
};
use common::{piece_defs, tile_defs, variant};

macro_rules! data_file {
    ($path:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/", $path))
    };
}

const MODE_FILES: [&str; 34] = [
    data_file!("modes/classic.toml"),
    data_file!("modes/custom.toml"),
    data_file!("modes/arcane.toml"),
    data_file!("modes/legion.toml"),
    data_file!("modes/eastern.toml"),
    data_file!("modes/fog.toml"),
    data_file!("modes/terrain.toml"),
    data_file!("modes/forest.toml"),
    data_file!("modes/objects.toml"),
    data_file!("modes/ambush.toml"),
    data_file!("modes/shuffle.toml"),
    data_file!("modes/atomic.toml"),
    data_file!("modes/forced.toml"),
    data_file!("modes/extinction.toml"),
    data_file!("modes/double.toml"),
    data_file!("modes/rifle.toml"),
    data_file!("modes/stalemate.toml"),
    data_file!("modes/andernach.toml"),
    data_file!("modes/circe.toml"),
    data_file!("modes/progressive.toml"),
    data_file!("modes/checks.toml"),
    data_file!("modes/drops.toml"),
    data_file!("modes/benedict.toml"),
    data_file!("modes/traps.toml"),
    data_file!("modes/wander.toml"),
    data_file!("modes/giveaway.toml"),
    data_file!("modes/river.toml"),
    data_file!("modes/gates.toml"),
    data_file!("modes/ranks3.toml"),
    data_file!("modes/ranks4.toml"),
    data_file!("modes/ranks5.toml"),
    data_file!("modes/ranks6.toml"),
    data_file!("modes/ranks7.toml"),
    data_file!("modes/front.toml"),
];

/// Custom pieces with every rule: the old mode "Chaos".
const EVERYTHING: &str = "custom+fog+terrain+forest+objects+ambush";

const BOARD_FILES: [&str; 5] = [
    data_file!("boards/square-8.toml"),
    data_file!("boards/square-10.toml"),
    data_file!("boards/square-12.toml"),
    data_file!("boards/square-14.toml"),
    data_file!("boards/square-16.toml"),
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

/// One mode file, or the parts named by `army+rule+rule` merged.
fn mode(choice: &str) -> ModeDef {
    let files = modes();
    let parts: Vec<&ModeDef> = choice
        .split('+')
        .map(|id| files.iter().find(|mode| mode.id == id).expect("shipped mode"))
        .collect();
    if parts.len() == 1 {
        return parts[0].clone();
    }
    ModeDef::combine(&parts).unwrap_or_else(|error| panic!("{choice}: {error}"))
}

/// Every army alone and all of them mixed, with each rule, and with every rule that goes with the ones before it in
/// the list (two rules may clash, roadmap 21); then with every rule that goes with the last ones. Of the
/// numbers of ranks these take the smallest, which every board has room for.
fn choices() -> Vec<ModeDef> {
    let files = modes();
    let rules: Vec<&ModeDef> = files.iter().filter(|mode| mode.layer == ModeLayer::Rule).collect();
    let mut out = Vec::new();
    let armies: Vec<&ModeDef> = files.iter().filter(|mode| mode.layer == ModeLayer::Army).collect();
    let mut line_ups: Vec<Vec<&ModeDef>> = armies.iter().map(|army| vec![*army]).collect();
    line_ups.push(armies);
    for line_up in line_ups {
        out.push(ModeDef::combine(&line_up).expect("the armies alone"));
        for rule in &rules {
            let parts: Vec<&ModeDef> = line_up.iter().chain([rule]).copied().collect();
            out.push(ModeDef::combine(&parts).expect("armies and rule"));
        }
        for order in [rules.clone(), rules.iter().rev().copied().collect()] {
            let mut all: Vec<&ModeDef> = line_up.clone();
            for rule in order.into_iter().filter(|rule: &&ModeDef| rule.ranks <= 3) {
                if all.iter().all(|part| part.clash(rule).is_none()) {
                    all.push(rule);
                }
            }
            out.push(ModeDef::combine(&all).expect("army and every rule that goes with it"));
        }
    }
    out
}

fn board(id: &str) -> BoardDef {
    boards()
        .into_iter()
        .find(|board| board.id == id)
        .expect("shipped board")
}

fn composed(mode_id: &str, board_id: &str, seed: u64) -> Variant {
    compose_variant(&mode(mode_id), &board(board_id), &piece_defs(), &tile_defs(), seed)
        .unwrap_or_else(|error| panic!("{mode_id} on {board_id}, seed {seed}: {error}"))
}

/// A game saved before roadmap 34: its map is drawn for one side and mirrored for the other.
fn composed_as_before(mode: &ModeDef, board: &BoardDef, seed: u64) -> Variant {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let sources = Sources {
        pieces: &pieces,
        tiles: &tiles,
        variants: &[],
        guests: Guests::All,
        old_rounds: false,
        traits: &[],
    };
    let choices = Choices {
        legacy_maps: true,
        ..Choices::default()
    };
    compose_with(mode, board, &sources, seed, &choices)
        .and_then(|def| Variant::build(&def, &pieces, &tiles))
        .unwrap_or_else(|error| panic!("{} on {}, seed {seed}, as before: {error}", mode.id, board.id))
}

fn mirror(variant: &Variant, square: Square) -> Square {
    Square::new(square.file, variant.height - 1 - square.rank)
}

/// The id of the tile on `square` at the start; `None` for a plain one.
fn tile_on(variant: &Variant, square: Square) -> Option<&str> {
    let tile = variant.initial_board().tile(square);
    (tile != 0).then(|| variant.tile_kind(tile).id.as_str())
}

/// The tiles that may lie under a piece at the start: they do nothing to the one standing there.
const GENTLE: [&str; 6] = [
    "forest",
    "sanctuary",
    "watchtower",
    "thin_ice",
    "soft_ground",
    "sapling",
];

/// Both sides have the same portals, as before roadmap 34: the mirror of each is a portal too, itself
/// or another one.
fn mirrored(variant: &Variant, portals: &[Portal]) -> bool {
    portals.iter().all(|portal| {
        let (a, b) = (mirror(variant, portal.a), mirror(variant, portal.b));
        portals
            .iter()
            .any(|other| (other.a, other.b) == (a, b) || (other.a, other.b) == (b, a))
    })
}

/// The armies of `variant` are mirror images of each other, with one king a side.
fn check_armies(variant: &Variant, label: &str) {
    let start = variant.initial_board();
    for square in start.squares() {
        let other = mirror(variant, square);
        match (start.get(square), start.get(other)) {
            (Some(a), Some(b)) => {
                assert_eq!(a.kind, b.kind, "{label}: {square} and {other}");
                assert_ne!(a.color, b.color, "{label}: {square} and {other}");
            }
            (None, None) => {}
            _ => panic!("{label}: {square} and {other} are not mirror images"),
        }
    }
    let royals = |color: Color| {
        start
            .pieces()
            .filter(|(_, piece)| piece.color == color && variant.kind(piece.kind).royal)
            .count()
    };
    // Losing chess has no royal piece: the king is an ordinary one.
    let kings = usize::from(variant.win != WinCondition::LoseAll);
    assert_eq!((royals(Color::White), royals(Color::Black)), (kings, kings), "{label}");
}

/// Roadmap 34: what a side meets at the start is fair, though the map is not the same for both.
fn check_the_map(variant: &Variant, label: &str) {
    let start = variant.initial_board();
    let king = |square: Square| {
        start.pieces().any(|(royal, piece)| {
            variant.kind(piece.kind).royal
                && royal.file.abs_diff(square.file) <= 1
                && royal.rank.abs_diff(square.rank) <= 1
        })
    };
    for square in start.squares() {
        let Some(tile) = tile_on(variant, square) else {
            continue;
        };
        if GENTLE.contains(&tile) {
            continue;
        }
        assert!(
            start.get(square).is_none(),
            "{label}: a piece stands on {tile} at {square}"
        );
        // The river runs between the armies, wherever the kings are.
        if !tile.starts_with("river_") {
            assert!(!king(square), "{label}: {tile} on {square}, next to a king");
        }
    }
    let portals = variant.info().portals;
    for portal in &portals {
        for end in [portal.a, portal.b] {
            assert_eq!(start.tile(end), 0, "{label}: a tile under the portal on {end}");
        }
    }
    // Everybody has room to play, and nobody takes anything through a portal on the first move.
    for color in [Color::White, Color::Black] {
        let state = GameState::from_setup(variant, chess_core::Setup::new(start.clone(), color)).expect("the start");
        let moves = state.legal_moves(variant);
        // When a capture is forced the list is only the captures, however few.
        assert!(
            moves.len() >= 4 || variant.forced_capture,
            "{label}: {color} has {} moves",
            moves.len()
        );
        // A piece standing on a portal is taken, or changes places, as on any other square.
        for mv in moves
            .iter()
            .filter(|mv| !mv.is_in_place() && start.get(mv.to).is_none())
        {
            let Some(exit) = variant.portal_exit(start.portal_stop(), mv.to) else {
                continue;
            };
            let Some(victim) = start.get(exit).filter(|piece| piece.color != color) else {
                continue;
            };
            // Offered because the mover does not see what guards the piece there: it does not go.
            let mut next = state.clone();
            next.apply(variant, mv).expect("an offered move");
            assert_eq!(
                next.board.get(exit).map(|piece| (piece.kind, piece.color)),
                Some((victim.kind, victim.color)),
                "{label}: {color} takes on {exit} with {mv}"
            );
        }
    }
}

#[test]
fn every_mode_composes_on_every_board_fair_to_both_sides() {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let (mut maps, mut alike) = (0, 0);
    for mode in choices() {
        // A river needs a board of nine ranks or more (roadmap 33, 40), and an army of many ranks a high one.
        for board in boards().into_iter().filter(|board| mode.supports(board).is_ok()) {
            for seed in 0..4 {
                let label = format!("{} on {}, seed {seed}", mode.id, board.id);
                let variant = compose_variant(&mode, &board, &pieces, &tiles, seed)
                    .unwrap_or_else(|error| panic!("{label}: {error}"));
                assert_eq!((variant.width, variant.height), (board.width, board.height), "{label}");
                assert_eq!(variant.fog, mode.fog, "{label}");
                check_armies(&variant, &label);
                check_the_map(&variant, &label);
                let start = variant.initial_board();
                // A river alone may happen to run across the middle.
                let mut laid = start.squares().filter_map(|square| tile_on(&variant, square));
                if laid.any(|tile| !tile.starts_with("river_")) {
                    maps += 1;
                    alike += u32::from(
                        start
                            .squares()
                            .all(|square| start.tile(square) == start.tile(mirror(&variant, square))),
                    );
                }
            }
        }
    }
    assert!(maps > 600, "only {maps} games had a map");
    assert_eq!(alike, 0, "of {maps} maps are the same for both sides");
}

#[test]
fn a_game_saved_before_keeps_its_mirrored_map() {
    for mode in choices().iter().filter(|mode| mode.ranks == 0 && !mode.front) {
        for board in boards().into_iter().filter(|board| mode.supports(board).is_ok()) {
            let label = format!("{} on {}, as before", mode.id, board.id);
            let variant = composed_as_before(mode, &board, 1);
            check_armies(&variant, &label);
            let start = variant.initial_board();
            for square in start.squares() {
                let other = mirror(&variant, square);
                assert_eq!(start.tile(square), start.tile(other), "{label}: the map at {square}");
                if start.get(square).is_some() {
                    assert_eq!(start.tile(square), 0, "{label}: a piece stands on a tile at {square}");
                }
            }
            let portals = variant.info().portals;
            assert!(
                mirrored(&variant, &portals),
                "{label}: a portal has its mirror: {portals:?}"
            );
        }
    }
}

#[test]
fn the_same_seed_gives_the_same_game_and_other_seeds_vary() {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let chaos = mode(EVERYTHING);
    let square_10 = board("square-10");
    let first = compose(&chaos, &square_10, &pieces, &tiles, 7).unwrap();
    assert_eq!(first, compose(&chaos, &square_10, &pieces, &tiles, 7).unwrap());
    let different = (0..10)
        .filter(|seed| compose(&chaos, &square_10, &pieces, &tiles, *seed).unwrap() != first)
        .count();
    assert!(different >= 8, "only {different} of 10 seeds give another game");
}

#[test]
fn classic_on_eight_by_eight_is_standard_chess() {
    let classic = composed("classic", "square-8", 3);
    let standard = variant("standard");
    assert_eq!(classic.win, WinCondition::Checkmate);
    assert!(!classic.fog && classic.ambush.is_none() && !classic.has_map());
    let ids = |variant: &Variant| {
        let board = variant.initial_board();
        board
            .squares()
            .map(|square| {
                board
                    .get(square)
                    .map(|piece| (piece.color, variant.kind(piece.kind).id.clone()))
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&classic), ids(&standard));
    let state = GameState::new(&classic);
    assert_eq!(state.legal_moves(&classic).len(), 20);
}

#[test]
fn custom_pieces_replace_the_classic_army_but_not_the_king_and_pawns() {
    for seed in 0..10 {
        let variant = composed("custom", "square-8", seed);
        assert_eq!(variant.win, WinCondition::Checkmate, "the rules of chess");
        let board = variant.initial_board();
        let back: Vec<&str> = (0..8)
            .map(|file| {
                let piece = board.get(Square::new(file, 0)).expect("a full back rank");
                variant.kind(piece.kind).id.as_str()
            })
            .collect();
        assert_eq!(back[4], "king", "seed {seed}");
        for (file, id) in back.iter().enumerate() {
            if file != 4 {
                assert!(
                    !["rook", "knight", "bishop", "queen"].contains(id),
                    "seed {seed}: {id} on the back rank"
                );
            }
        }
        // The same classic piece becomes the same custom piece: rooks a1 and h1, and so on.
        assert_eq!((back[0], back[1], back[2]), (back[7], back[6], back[5]), "seed {seed}");
        for file in 0..8 {
            let pawn = board.get(Square::new(file, 1)).expect("pawns");
            assert_eq!(variant.kind(pawn.kind).id, "pawn");
        }
    }
}

#[test]
fn every_side_has_its_share_of_objects_and_terrain_anywhere_on_the_board() {
    let count = |variant: &Variant, ranks: std::ops::Range<u8>, id: &str| {
        let start = variant.initial_board();
        start
            .squares()
            .filter(|square| ranks.contains(&square.rank) && tile_on(variant, *square) == Some(id))
            .count()
    };
    let (mut squares, mut ends, mut under) = (BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..60 {
        let objects = composed("classic+objects", "square-8", seed);
        let info = objects.info();
        let ids: Vec<&str> = info.tiles.iter().skip(1).map(|tile| tile.id.as_str()).collect();
        // A tower to see further from does nothing without the fog.
        assert_eq!(ids, ["bomb", "treasure", "sanctuary"]);
        for id in ids {
            for half in [0..4, 4..8] {
                assert_eq!(
                    count(&objects, half.clone(), id),
                    1,
                    "seed {seed}: {id} on ranks {half:?}"
                );
            }
        }
        assert_eq!(info.portals.len(), 2, "seed {seed}: {:?}", info.portals);
        let start = objects.initial_board();
        for square in start.squares().filter(|square| start.tile(*square) != 0) {
            squares.insert(square);
            under += usize::from(start.get(square).is_some());
        }
        for portal in &info.portals {
            for end in [portal.a, portal.b] {
                ends.insert(end);
                under += usize::from(start.get(end).is_some());
            }
        }
        assert!(objects.kind_by_id("dragon").is_some(), "the treasure needs its dragon");
    }
    // All over the board: not in the middle alone, and under the armies as well.
    let ranks = |squares: &BTreeSet<Square>| squares.iter().map(|square| square.rank).collect::<BTreeSet<u8>>();
    assert_eq!(ranks(&squares), (1..=6).collect(), "objects");
    assert_eq!(ranks(&ends), (1..=6).collect(), "portals");
    assert!(under > 60, "only {under} things lie under a piece in 60 games");
    let fog = composed("classic+objects+fog", "square-8", 5);
    assert_eq!(count(&fog, 0..4, "watchtower"), 1, "with the fog the tower is there");

    // A quarter of the ranks between the armies, half of it on each side: 8 ranks of 12 squares,
    // and 6 of 10, where the 15 squares become 16 for both to have as many.
    for (board, side, each) in [("square-12", 12, 12), ("square-10", 10, 8)] {
        for seed in 0..10 {
            let terrain = composed("classic+terrain", board, seed);
            let start = terrain.initial_board();
            let on = |ranks: std::ops::Range<u8>| {
                start
                    .squares()
                    .filter(|square| ranks.contains(&square.rank) && start.tile(*square) != 0)
                    .count()
            };
            assert_eq!(
                (on(0..side / 2), on(side / 2..side)),
                (each, each),
                "{board}, seed {seed}"
            );
            assert_eq!(
                (on(0..2), on(side - 2..side)),
                (0, 0),
                "{board}, seed {seed}: terrain under the armies"
            );
        }
    }
}

#[test]
fn a_mode_or_board_that_cannot_work_is_refused_with_its_reason() {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let mut bad = mode("objects");
    bad.win = "checkmate".to_string();
    let error = compose_variant(&bad, &board("square-8"), &pieces, &tiles, 0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("bomb") && error.contains("capture_royal"), "{error}");

    let mut crowded = mode("objects");
    crowded.portals = 40;
    let error = compose(&crowded, &board("square-8"), &pieces, &tiles, 0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("no room left"), "{error}");

    let mut forest = mode("terrain");
    forest.terrain = vec!["forest".to_string()];
    let error = compose_variant(&forest, &board("square-8"), &pieces, &tiles, 0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("fog"), "{error}");

    assert!(
        ModeDef::from_toml(
            "id = \"x\"\nlayer = \"rule\"\nname = \"X\"\ndescription = \"\"\norder = 1\nwin = \"stalemate\""
        )
        .is_err()
    );
    assert!(
        BoardDef::from_toml(
            "id = \"tiny\"\nname = \"4x4\"\nwidth = 4\nheight = 4\nback = [\"king\", \"rook\", \"rook\", \"rook\"]"
        )
        .unwrap_err()
        .to_string()
        .contains("outside")
    );
    assert!(
        BoardDef::from_toml("id = \"short\"\nname = \"8x8\"\nwidth = 8\nheight = 8\nback = [\"king\"]")
            .unwrap_err()
            .to_string()
            .contains("back lists 1")
    );
}

/// Random games of the composed fog and ambush modes: a side never sees a hidden piece that none of
/// its pieces detects, and the map is the same for both sides.
#[test]
fn random_games_of_the_composed_fog_modes_keep_the_secrets() {
    for (mode_id, board_id) in [
        ("fog", "square-10"),
        ("ambush", "square-8"),
        ("custom+forest", "square-10"),
        (EVERYTHING, "square-8"),
        (EVERYTHING, "square-12"),
        ("arcane+fog", "square-8"),
        ("arcane+fog+ambush+double", "square-10"),
        ("legion+fog", "square-8"),
        ("legion+fog+ambush+progressive+circe", "square-10"),
    ] {
        for seed in 0..3 {
            let variant = composed(mode_id, board_id, seed);
            let mut rng = Rng::new(seed + 100);
            let mut state = GameState::new(&variant);
            let mut plies = 0;
            while state.outcome.is_none() && plies < 300 {
                plies += 1;
                for viewer in [Color::White, Color::Black] {
                    let view = view_for(&variant, &state, viewer);
                    assert_eq!(view.tiles, state.board.tiles(), "{mode_id}: the map is public");
                    if variant.fog {
                        assert_eq!(view.opponent_last_move, None, "{mode_id}: moves are hidden in the fog");
                    }
                    for (square, piece) in state.board.pieces() {
                        let detected = state.board.pieces().any(|(other, mine)| {
                            let range = variant.kind(mine.kind).detect;
                            mine.color == viewer
                                && other.file.abs_diff(square.file) <= range
                                && other.rank.abs_diff(square.rank) <= range
                        });
                        let kind = variant.kind(piece.kind);
                        // Roadmap 21: a piece next to a friendly smoke-caster is covered too.
                        let cloaked = state.board.pieces().any(|(other, friend)| {
                            friend.color == piece.color
                                && other != square
                                && other.file.abs_diff(square.file) <= 1
                                && other.rank.abs_diff(square.rank) <= 1
                                && variant.kind(friend.kind).cloaks
                        });
                        let stealthy = (kind.stealth || cloaked) && !kind.royal;
                        if (piece.hidden || stealthy) && piece.color != viewer && !detected {
                            assert!(
                                !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                                "{mode_id} seed {seed}: {viewer} sees the hidden piece on {square}"
                            );
                        }
                    }
                }
                let moves = state.legal_moves(&variant);
                assert_eq!(moves, view_for(&variant, &state, state.to_move).legal_moves);
                let choice = moves[rng.index(moves.len())].clone();
                state.apply(&variant, &choice).expect("generated moves are legal");
            }
        }
    }
}

/// Roadmap 18: an army and any rules make one mode; checkmate stays only when no part needs the
/// royal pieces captured.
#[test]
fn an_army_and_rules_combine_into_one_mode() {
    let custom_fog = mode("custom+fog");
    assert_eq!(custom_fog.id, "custom+fog");
    assert!(custom_fog.custom_pieces && custom_fog.fog);
    assert_eq!(custom_fog.win, "capture_royal");
    assert_eq!(custom_fog.name, "Quân tùy biến + Sương mù");
    assert_eq!(custom_fog.name_en, "Custom pieces + Fog of war");
    let variant = composed("custom+fog", "square-10", 3);
    assert_eq!(variant.id, "custom_fog-square-10");
    assert!(variant.fog);
    assert_eq!(variant.info().win, WinCondition::CaptureRoyal);

    let terrain = mode("classic+terrain");
    assert_eq!(terrain.win, "checkmate", "terrain alone keeps checkmate");
    let everything = mode(EVERYTHING);
    assert_eq!(everything.ambush, 2);
    assert_eq!(everything.terrain, ["rock", "water", "mud", "forest"]);
    assert_eq!(everything.terrain_percent, 35);
    assert_eq!(everything.portals, 1);

    let files = modes();
    let find = |id: &str| files.iter().find(|mode| mode.id == id).expect("shipped mode");
    let refused = |parts: &[&ModeDef]| ModeDef::combine(parts).unwrap_err().to_string();
    assert!(refused(&[find("fog"), find("classic")]).contains("army first"));
    assert!(refused(&[find("classic"), find("fog"), find("custom")]).contains("before the rules"));
    assert!(refused(&[find("classic"), find("classic")]).contains("twice"));
    assert!(refused(&[find("classic"), find("fog"), find("fog")]).contains("twice"));
}

/// Roadmap 24: several armies in one game. Every slot of the back rank goes to one of them, each
/// army gets one, both sides get the same, and the seed deals them.
#[test]
fn several_armies_mix_on_one_back_rank() {
    let pieces = piece_defs();
    let family = |id: &str| pieces.iter().find(|piece| piece.id == id).unwrap().family.clone();
    let army_of = |id: &str| match family(id).as_str() {
        "chess" => "classic",
        "arcane" => "arcane",
        "legion" => "legion",
        "xiangqi" | "janggi" | "shogi" => "eastern",
        _ => "custom",
    };
    for (choice, win) in [
        ("classic+custom", WinCondition::Checkmate),
        ("classic+eastern", WinCondition::Checkmate),
        ("custom+eastern", WinCondition::Checkmate),
        ("classic+arcane", WinCondition::CaptureRoyal),
        ("custom+legion+fog", WinCondition::CaptureRoyal),
        ("classic+custom+arcane+legion+eastern", WinCondition::CaptureRoyal),
    ] {
        let mut back_ranks = Vec::new();
        for seed in 0..24 {
            let variant = composed(choice, "square-8", seed);
            assert_eq!(variant.win, win, "{choice}");
            let board = variant.initial_board();
            let id = |file: u8, rank: u8| {
                let piece = board.get(Square::new(file, rank)).expect("a full rank");
                variant.kind(piece.kind).id.clone()
            };
            let back: Vec<String> = (0..8).map(|file| id(file, 0)).collect();
            assert_eq!(back, (0..8).map(|file| id(file, 7)).collect::<Vec<_>>(), "{choice}");
            assert_eq!(back[4], "king", "{choice}: the king stays");
            assert!((0..8).all(|file| id(file, 1) == "pawn"), "{choice}");
            let mut armies: Vec<&str> = back.iter().filter(|id| *id != "king").map(|id| army_of(id)).collect();
            armies.sort_unstable();
            // Seven slots dealt evenly: no army is more than one slot ahead of another.
            let counts: Vec<usize> = armies.chunk_by(|a, b| a == b).map(<[&str]>::len).collect();
            let named = choice.split('+').filter(|part| *part != "fog").count();
            assert_eq!(counts.len(), named, "{choice} seed {seed}: {back:?}");
            assert!(
                counts.iter().max().unwrap() - counts.iter().min().unwrap() <= 1,
                "{choice} seed {seed}: {back:?}"
            );
            if !back_ranks.contains(&back) {
                back_ranks.push(back);
            }
        }
        assert!(back_ranks.len() >= 20, "{choice}: only {} back ranks", back_ranks.len());
    }
    let mixed = mode("classic+arcane+fog");
    assert_eq!(mixed.id, "classic+arcane+fog");
    assert_eq!(mixed.name, "Cờ vua cổ điển + Quân huyền thuật + Sương mù");
    assert!(
        mixed
            .description
            .contains("Trộn quân: Cờ vua cổ điển, Quân huyền thuật.")
    );
    assert!(
        mixed
            .description_en
            .contains("Mixed armies: Classic chess, Arcane pieces.")
    );
    // One army with rules is still dealt the old way: a kind for a kind.
    assert!(mode("custom+fog").mix.is_empty());
}

/// Roadmap 20: the shuffled back rank is a Fischer Random one, the same for both sides, and
/// drawn from the seed without changing anything else.
#[test]
fn the_shuffled_back_rank_keeps_the_bishops_apart_and_the_king_between_the_rooks() {
    let mut seen = Vec::new();
    for seed in 0..24 {
        let variant = composed("classic+shuffle", "square-8", seed);
        let board = variant.initial_board();
        let back: Vec<&str> = (0..8)
            .map(|file| {
                let piece = board.get(Square::new(file, 0)).expect("a full back rank");
                variant.kind(piece.kind).id.as_str()
            })
            .collect();
        let files = |id: &str| -> Vec<usize> { (0..8).filter(|file| back[*file] == id).collect() };
        let bishops = files("bishop");
        assert_eq!(bishops.len(), 2, "seed {seed}: {back:?}");
        assert_ne!(bishops[0] % 2, bishops[1] % 2, "seed {seed}: {back:?}");
        let rooks = files("rook");
        let king = files("king")[0];
        assert!(rooks[0] < king && king < rooks[1], "seed {seed}: {back:?}");
        assert_eq!((files("queen").len(), files("knight").len()), (1, 2), "seed {seed}");
        if !seen.contains(&back.join(" ")) {
            seen.push(back.join(" "));
        }
        // Every pawn has its two moves; the pieces behind them may have a few more.
        let state = GameState::new(&variant);
        assert!(state.legal_moves(&variant).len() >= 16, "seed {seed}: {back:?}");
    }
    assert!(seen.len() >= 16, "only {} back ranks in 24 seeds", seen.len());
    // The rest of the game is drawn as without the shuffle.
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let plain = compose_variant(&mode("custom+terrain"), &board("square-10"), &pieces, &tiles, 5).unwrap();
    let shuffled = compose_variant(&mode("custom+terrain+shuffle"), &board("square-10"), &pieces, &tiles, 5).unwrap();
    assert_eq!(plain.initial_board().tiles(), shuffled.initial_board().tiles());
    let kinds = |variant: &Variant| {
        let mut ids: Vec<String> = variant.info().pieces.iter().map(|piece| piece.id.clone()).collect();
        ids.sort();
        ids
    };
    assert_eq!(kinds(&plain), kinds(&shuffled));
}

#[test]
fn the_arcane_army_draws_from_its_own_family() {
    let pieces = piece_defs();
    let family = |id: &str| pieces.iter().find(|piece| piece.id == id).unwrap().family.clone();
    for (choice, fog) in [("arcane", false), ("arcane+fog", true)] {
        let mut stealthy = false;
        for seed in 0..12 {
            let variant = composed(choice, "square-8", seed);
            assert_eq!(variant.win, WinCondition::CaptureRoyal, "the arcane skills need it");
            let board = variant.initial_board();
            for file in (0..8).filter(|file| *file != 4) {
                let piece = board.get(Square::new(file, 0)).expect("a full back rank");
                let kind = variant.kind(piece.kind);
                assert_eq!(family(&kind.id), "arcane", "{choice} seed {seed}: {}", kind.id);
                stealthy |= kind.stealth;
            }
        }
        assert_eq!(stealthy, fog, "{choice}: stealthy pieces come with the fog only");
    }
    // The old army keeps its pool: no arcane piece in a custom game.
    for seed in 0..12 {
        let variant = composed("custom", "square-8", seed);
        assert!(variant.info().pieces.iter().all(|piece| family(&piece.id) != "arcane"));
    }
}

#[test]
fn the_new_rules_reach_the_composed_variant() {
    let variant = composed("classic+atomic+forced+extinction+rifle+stalemate", "square-8", 1);
    assert_eq!(variant.atomic, 1);
    assert!(variant.forced_capture && variant.extinction && variant.rifle && variant.stalemate_loses);
    assert_eq!(variant.win, WinCondition::CaptureRoyal);
    let double = composed("custom+double", "square-8", 2);
    assert_eq!(double.moves_per_turn, 2);
    // No custom piece of a double game moves twice by itself.
    assert!(
        double
            .info()
            .pieces
            .iter()
            .all(|piece| piece.steps <= 1 && !piece.moves_again)
    );
    // Two moves a turn and extinction need two players; the shuffle needs a back rank.
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let cross = BoardDef::from_toml(data_file!("boards/cross-12.toml")).unwrap();
    for choice in ["classic+double", "classic+extinction"] {
        let error = compose_variant(&mode(choice), &cross, &pieces, &tiles, 0)
            .unwrap_err()
            .to_string();
        assert!(error.contains("two players"), "{choice}: {error}");
    }
    let hexagon = BoardDef::from_toml(data_file!("boards/hex-11.toml")).unwrap();
    let error = compose_variant(&mode("classic+shuffle"), &hexagon, &pieces, &tiles, 0)
        .unwrap_err()
        .to_string();
    assert!(error.contains("shuffle"), "{error}");
}

/// Roadmap 21: the legion army draws from its own family, its smoke-casters only with the fog,
/// and the new rules reach the composed variant unless they clash.
#[test]
fn the_legion_army_and_the_rules_of_roadmap_21_compose() {
    let pieces = piece_defs();
    let family = |id: &str| pieces.iter().find(|piece| piece.id == id).unwrap().family.clone();
    for (choice, fog) in [("legion", false), ("legion+fog", true)] {
        let mut cloaking = false;
        for seed in 0..16 {
            let variant = composed(choice, "square-8", seed);
            assert_eq!(variant.win, WinCondition::CaptureRoyal, "the legion skills need it");
            let board = variant.initial_board();
            for file in (0..8).filter(|file| *file != 4) {
                let piece = board.get(Square::new(file, 0)).expect("a full back rank");
                let kind = variant.kind(piece.kind);
                assert_eq!(family(&kind.id), "legion", "{choice} seed {seed}: {}", kind.id);
                cloaking |= kind.cloaks;
            }
        }
        assert_eq!(cloaking, fog, "{choice}: smoke-casters come with the fog only");
    }
    for seed in 0..12 {
        let variant = composed("custom", "square-8", seed);
        assert!(variant.info().pieces.iter().all(|piece| family(&piece.id) != "legion"));
    }

    let variant = composed("classic+andernach", "square-8", 1);
    assert!(variant.andernach);
    assert_eq!(variant.win, WinCondition::Checkmate, "Andernach chess keeps checkmate");
    let variant = composed("classic+circe+progressive", "square-10", 1);
    assert!(variant.circe);
    assert_eq!(variant.progressive, 5);
    assert_eq!(variant.win, WinCondition::CaptureRoyal);
    let variant = composed("classic+checks", "square-8", 1);
    assert_eq!(variant.checks_to_win, 3);
    assert_eq!(variant.win, WinCondition::Checkmate);
    // The custom pieces of a progressive game never move twice by themselves.
    let progressive = composed("custom+progressive", "square-8", 2);
    assert!(
        progressive
            .info()
            .pieces
            .iter()
            .all(|piece| piece.steps <= 1 && !piece.moves_again)
    );

    // Rules that cannot be one game are refused, both ways round, with the reason.
    let files = modes();
    let find = |id: &str| files.iter().find(|mode| mode.id == id).expect("shipped mode");
    let refused = |parts: &[&ModeDef]| ModeDef::combine(parts).unwrap_err().to_string();
    assert!(refused(&[find("classic"), find("double"), find("progressive")]).contains("how many moves a turn"));
    assert!(refused(&[find("classic"), find("progressive"), find("double")]).contains("how many moves a turn"));
    assert!(refused(&[find("classic"), find("checks"), find("fog")]).contains("out of sight"));
    assert!(refused(&[find("classic"), find("ambush"), find("checks")]).contains("out of sight"));
    assert!(
        find("checks").clash(find("forest")).is_some(),
        "the forest comes with the fog"
    );
    assert!(find("circe").clash(find("andernach")).is_none());
    // Circe, progressive turns and counted checks need two players.
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let cross = BoardDef::from_toml(data_file!("boards/cross-12.toml")).unwrap();
    for choice in ["classic+circe", "classic+progressive", "classic+checks"] {
        let error = compose_variant(&mode(choice), &cross, &pieces, &tiles, 0)
            .unwrap_err()
            .to_string();
        assert!(error.contains("two players"), "{choice}: {error}");
    }
}

/// Roadmap 22: captured pieces may be dropped and pieces may turn instead of being taken, alone or
/// with the rules that can go with them.
#[test]
fn the_rules_of_roadmap_22_compose() {
    let drops = composed("classic+drops", "square-8", 1);
    let rules = drops.drops.as_ref().expect("the drop rules");
    let pawn = drops.kind_by_id("pawn").expect("a pawn");
    assert!(rules.not_first_rank[usize::from(pawn.0)], "as in crazyhouse");
    assert_eq!(drops.win, WinCondition::Checkmate);
    // Custom pieces go to the hand too, whatever they can do on the board.
    for seed in 0..8 {
        let variant = composed("custom+drops", "square-10", seed);
        assert!(variant.drops.is_some());
    }
    // In the fog the win is the capture of the king, and a game still ends.
    let fog = composed("classic+drops+fog", "square-8", 1);
    assert!(fog.drops.is_some() && fog.fog);
    assert_eq!(fog.win, WinCondition::CaptureRoyal);

    let benedict = composed("classic+benedict", "square-8", 1);
    assert!(benedict.benedict);
    assert_eq!(benedict.win, WinCondition::CaptureRoyal);
    assert!(composed("classic+benedict+fog", "square-8", 1).fog);
    assert_eq!(composed("classic+benedict+double", "square-8", 1).moves_per_turn, 2);

    let files = modes();
    let find = |id: &str| files.iter().find(|mode| mode.id == id).expect("shipped mode");
    let refused = |parts: &[&ModeDef]| ModeDef::combine(parts).unwrap_err().to_string();
    assert!(refused(&[find("classic"), find("circe"), find("drops")]).contains("where a captured piece goes"));
    assert!(refused(&[find("classic"), find("drops"), find("circe")]).contains("where a captured piece goes"));
    for other in ["atomic", "forced", "rifle", "andernach", "circe", "checks", "drops"] {
        assert!(
            refused(&[find("classic"), find("benedict"), find(other)]).contains("no captures"),
            "{other}"
        );
        assert!(find(other).clash(find("benedict")).is_some(), "{other}");
    }
    let (pieces, tiles) = (piece_defs(), tile_defs());
    let cross = BoardDef::from_toml(data_file!("boards/cross-12.toml")).unwrap();
    for choice in ["classic+drops", "classic+benedict"] {
        let error = compose_variant(&mode(choice), &cross, &pieces, &tiles, 0)
            .unwrap_err()
            .to_string();
        assert!(error.contains("two players"), "{choice}: {error}");
    }
    // Roadmap 35: on a hexagon for two as well.
    let hexagon = BoardDef::from_toml(data_file!("boards/hex-11.toml")).unwrap();
    compose_variant(&mode("classic+drops"), &hexagon, &pieces, &tiles, 0).expect("drops on a hexagon");
}

/// Roadmap 24: ground that reacts to the pieces, and portals that move, alone and with the portals and
/// tiles of other rules.
#[test]
fn the_rules_of_roadmap_24_compose() {
    let traps = composed("classic+traps", "square-8", 3);
    assert_eq!(traps.win, WinCondition::CaptureRoyal);
    // What ice and soft ground turn into is part of the variant, though the map does not start with it.
    for id in ["trap", "cracked_ice", "water", "mud"] {
        assert!(traps.tile_by_id(id).is_some(), "{id}");
    }
    let start = traps.initial_board();
    let pits = start
        .squares()
        .filter(|&square| traps.tile_kind(start.tile(square)).fatal)
        .count();
    assert_eq!(pits, 2, "one in each half");

    let wander = composed("classic+wander", "square-8", 3);
    assert_eq!(wander.win, WinCondition::Checkmate, "it leaves the way to win alone");
    let cycle = wander.info().portal_cycle.expect("the portals move");
    assert_eq!((cycle.every, cycle.stops.len()), (10, 4));
    for stop in &cycle.stops {
        assert_eq!(stop.len(), 2, "one portal for each side: {stop:?}");
    }
    assert!(cycle.stops.iter().any(|stop| *stop != cycle.stops[0]));
    let before = composed_as_before(&mode("classic+wander"), &board("square-8"), 3);
    let cycle = before.info().portal_cycle.expect("the portals move");
    for stop in &cycle.stops {
        assert!((1..=2).contains(&stop.len()), "{stop:?}");
        assert!(mirrored(&before, stop), "the same for both sides, as before: {stop:?}");
    }
    // The portal of the objects goes along.
    let both = composed("classic+objects+wander", "square-10", 5);
    let cycle = both.info().portal_cycle.expect("the portals move");
    assert!(cycle.stops.iter().all(|stop| stop.len() == 4), "{:?}", cycle.stops);
    // Without the rule the portals stay, as before.
    assert_eq!(composed("classic+objects", "square-10", 5).info().portal_cycle, None);

    // More than two players.
    let (pieces, tiles) = (piece_defs(), tile_defs());
    for (id, text) in [
        ("cross-12", data_file!("boards/cross-12.toml")),
        ("hex-13-6", data_file!("boards/hex-13-6.toml")),
    ] {
        let board = BoardDef::from_toml(text).unwrap();
        for seed in 0..6 {
            let variant = compose_variant(&mode("classic+traps+wander"), &board, &pieces, &tiles, seed)
                .unwrap_or_else(|error| panic!("{id}, seed {seed}: {error}"));
            let cycle = variant.info().portal_cycle.expect("the portals move");
            assert_eq!(cycle.stops.len(), 4);
            assert!(cycle.stops.iter().all(|stop| !stop.is_empty()), "{id}");
        }
    }
    for (change, words) in [
        ("portal_stops = 4\n", "portal_every go together"),
        ("portal_every = 10\n", "portal_every go together"),
        ("portals = 1\n", "needs portals to move"),
    ] {
        let text = data_file!("modes/wander.toml").replace(change, "");
        let error = ModeDef::from_toml(&text).unwrap_err().to_string();
        assert!(error.contains(words), "{error}");
    }
}

#[test]
fn losing_chess_goes_with_the_armies_but_not_with_what_hides_or_undoes_a_loss() {
    // Roadmap 29: the rule `giveaway` turns any army into losing chess.
    for army in ["classic", "custom", "legion"] {
        let variant = composed(&format!("{army}+giveaway"), "square-10", 3);
        assert_eq!(variant.win, WinCondition::LoseAll, "{army}");
        assert!(variant.forced_capture, "{army}");
        assert!(
            variant.kinds().iter().all(|kind| !kind.royal && !kind.castling),
            "{army}"
        );
    }
    let files = modes();
    let giveaway = files.iter().find(|mode| mode.id == "giveaway").expect("shipped mode");
    for other in [
        "fog",
        "forest",
        "ambush",
        "circe",
        "drops",
        "checks",
        "extinction",
        "stalemate",
        "benedict",
    ] {
        let other = files.iter().find(|mode| mode.id == other).expect("shipped mode");
        assert!(giveaway.clash(other).is_some(), "giveaway and {}", other.id);
        assert!(other.clash(giveaway).is_some(), "{} and giveaway", other.id);
    }
    // The rules that change how pieces are taken still go with it.
    for other in ["atomic", "forced", "shuffle", "terrain", "double", "andernach"] {
        let other = files.iter().find(|mode| mode.id == other).expect("shipped mode");
        assert!(giveaway.clash(other).is_none(), "giveaway and {}", other.id);
    }
    let atomic = composed("classic+atomic+giveaway", "square-8", 1);
    assert_eq!(atomic.win, WinCondition::LoseAll);
}

/// The pieces of White, rank by rank from the a-file on.
fn ranks_of(variant: &Variant) -> Vec<Vec<String>> {
    let board = variant.initial_board();
    let mut ranks: Vec<Vec<String>> = Vec::new();
    for rank in 0..variant.height {
        let pieces: Vec<String> = (0..variant.width)
            .filter_map(|file| board.get(Square::new(file, rank)))
            .filter(|piece| piece.color == Color::White)
            .map(|piece| variant.kind(piece.kind).id.clone())
            .collect();
        if !pieces.is_empty() {
            ranks.push(pieces);
        }
    }
    ranks
}

/// Roadmap 34: an army may fill three to seven ranks, the pawns always in front, with two empty ranks
/// or more between the armies.
#[test]
fn an_army_fills_as_many_ranks_as_the_rule_says() {
    let (pieces, tiles) = (piece_defs(), tile_defs());
    for ranks in 3u8..=7 {
        for board in boards() {
            for army in ["classic", "custom", "legion", "classic+custom", "classic+shuffle"] {
                let choice = mode(&format!("{army}+ranks{ranks}"));
                let label = format!("{} on {}", choice.id, board.id);
                let fits = board.height >= 2 * ranks + 2;
                assert_eq!(choice.supports(&board).is_ok(), fits, "{label}");
                let result = compose_variant(&choice, &board, &pieces, &tiles, 5);
                if !fits {
                    let error = result.expect_err(&label).to_string();
                    assert!(error.contains("ranks"), "{label}: {error}");
                    continue;
                }
                let variant = result.unwrap_or_else(|error| panic!("{label}: {error}"));
                check_armies(&variant, &label);
                let army = ranks_of(&variant);
                assert_eq!(army.len(), usize::from(ranks), "{label}");
                assert!(
                    army.iter().all(|rank| rank.len() == usize::from(board.width)),
                    "{label}"
                );
                let front = &army[usize::from(ranks) - 1];
                assert!(front.iter().all(|id| id == "pawn"), "{label}: {front:?}");
                assert!(!army[..usize::from(ranks) - 1].iter().flatten().any(|id| id == "pawn"));
                assert!(!GameState::new(&variant).legal_moves(&variant).is_empty(), "{label}");
            }
        }
    }
    // The ranks behind the pawns are the back rank again, a queen in the king's place.
    let army = ranks_of(&composed("classic+ranks4", "square-10", 1));
    let ranks = |army: &[Vec<String>], rank: usize| army[rank].join(" ");
    assert_eq!(ranks(&army, 1), ranks(&army, 2));
    assert_eq!(ranks(&army, 1), ranks(&army, 0).replace("king", "queen"));
    // Fischer's king still castles over the ranks in front of him.
    assert!(composed("classic+shuffle+ranks3", "square-8", 2).fischer_castling);
    // A deeper army plays longer before the game is called a draw.
    assert!(composed("classic+ranks5", "square-12", 1).max_plies > composed("classic", "square-12", 1).max_plies);
}

/// Roadmap 34: the front rank may be drawn too, of weak pieces, the same for both sides, and no game
/// starts with a piece to take.
#[test]
fn the_front_rank_may_be_drawn() {
    let defs = piece_defs();
    let cost = |id: &str| chess_core::piece_cost(defs.iter().find(|piece| piece.id == id).expect("a piece"));
    let mut seen = BTreeSet::new();
    let (mut all_pawns, mut redrawn) = (0, 0);
    for army in [
        "classic",
        "custom",
        "classic+ranks3",
        "custom+ranks3+terrain",
        "legion+fog",
    ] {
        for seed in 0..12 {
            let label = format!("{army}+front, seed {seed}");
            let variant = composed(&format!("{army}+front"), "square-10", seed);
            check_armies(&variant, &label);
            let ranks = ranks_of(&variant);
            let front = ranks.last().expect("an army");
            all_pawns += u32::from(front.iter().all(|id| id == "pawn"));
            for id in front {
                assert!(
                    cost(id) <= chess_core::FRONT_COST,
                    "{label}: {id} is worth {}, too strong for the front rank",
                    cost(id)
                );
                seen.insert(id.clone());
            }
            // Nothing in front strikes at once.
            for color in [Color::White, Color::Black] {
                let setup = chess_core::Setup::new(variant.initial_board(), color);
                let state = GameState::from_setup(&variant, setup).expect("the start");
                let rank = if color == Color::White {
                    ranks.len() - 1
                } else {
                    usize::from(variant.height) - ranks.len()
                };
                let board = variant.initial_board();
                assert!(
                    state
                        .legal_moves(&variant)
                        .iter()
                        .filter(|mv| usize::from(mv.from.rank) == rank && !mv.is_in_place())
                        .all(|mv| board.get(mv.to).is_none_or(|piece| piece.color == color)),
                    "{label}: {color} takes on the first move"
                );
            }
            // Behind it the army is the one without the rule, unless that one could not start fairly
            // behind this front rank: the game is then drawn again.
            let plain = ranks_of(&composed(army, "square-10", seed));
            redrawn += u32::from(!army.contains("terrain") && ranks[..ranks.len() - 1] != plain[..plain.len() - 1]);
        }
    }
    assert!(seen.len() >= 12, "only {} kinds in front: {seen:?}", seen.len());
    assert!(all_pawns <= 2, "{all_pawns} of 60 front ranks are all pawns");
    assert!(redrawn <= 4, "{redrawn} of 48 armies changed with their front rank");
}

/// Roadmap 34: a rule that clashes with another says why, in both languages, and only the ones no game
/// can be made of are refused when an old game is put together again.
#[test]
fn clashes_have_their_reasons_and_only_the_hard_ones_are_refused() {
    let files = modes();
    let uneven = ModeDef::from_toml(data_file!("modes/uneven.toml")).expect("shipped mode");
    let all: Vec<&ModeDef> = files.iter().chain([&uneven]).collect();
    for one in &all {
        assert!(one.clash(one).is_none(), "{} goes with itself", one.id);
        for other in &all {
            let clash = one.clash(other);
            assert_eq!(clash, other.clash(one), "{} and {}", one.id, other.id);
            let Some(clash) = clash else {
                continue;
            };
            assert!(!clash.reason.is_empty() && !clash.reason_en.is_empty());
            // An army goes in front of the rules.
            if one.layer == ModeLayer::Rule {
                continue;
            }
            let combined = ModeDef::combine(&[one, other]);
            assert_eq!(combined.is_err(), clash.hard, "{} and {}", one.id, other.id);
        }
    }
    let find = |id: &str| all.iter().copied().find(|mode| mode.id == id).expect("shipped mode");
    for (one, other, hard) in [
        ("uneven", "shuffle", false),
        ("atomic", "andernach", false),
        ("legion", "benedict", false),
        ("arcane", "benedict", false),
        ("ranks3", "ranks5", true),
        ("double", "progressive", true),
    ] {
        let clash = find(one)
            .clash(find(other))
            .unwrap_or_else(|| panic!("{one} and {other}"));
        assert_eq!(clash.hard, hard, "{one} and {other}");
        let parts = [find("classic"), find("custom"), find(one), find(other)];
        assert!(ModeDef::first_clash(&parts).is_some());
        if hard {
            assert!(ModeDef::combine(&parts).is_err(), "{one} and {other}");
        }
    }
    // What another rule brings along already.
    assert!(find("forest").includes(find("fog")));
    assert!(find("giveaway").includes(find("forced")));
    assert!(!find("fog").includes(find("forest")));
    for one in &all {
        for other in &all {
            let known = [("forest", "fog"), ("giveaway", "forced")];
            assert_eq!(
                one.includes(other),
                known.contains(&(one.id.as_str(), other.id.as_str())),
                "{} includes {}",
                one.id,
                other.id
            );
        }
    }
}
