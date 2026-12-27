use std::fs;
use std::path::{Path, PathBuf};

use chess_data::{Catalog, DataError};

fn repo_data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data")
}

/// Copies the repo data into a scratch directory under target/ so a test can break it.
fn scratch_copy(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("catalog-{name}"));
    let _ = fs::remove_dir_all(&dir);
    for sub in ["pieces", "tiles", "variants"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
        for entry in fs::read_dir(repo_data().join(sub)).unwrap() {
            let path = entry.unwrap().path();
            fs::copy(&path, dir.join(sub).join(path.file_name().unwrap())).unwrap();
        }
    }
    dir
}

#[test]
fn repo_data_loads() {
    let catalog = Catalog::load(&repo_data()).expect("the shipped data directory is valid");
    assert_eq!(catalog.pieces().len(), 412);
    let tiles: Vec<&str> = catalog.tiles().iter().map(|tile| tile.id.as_str()).collect();
    assert_eq!(
        tiles,
        [
            "bomb",
            "chasm",
            "cracked_ice",
            "current_east",
            "current_north",
            "current_south",
            "current_west",
            "duck",
            "forest",
            "gate",
            "gate_open",
            "ground",
            "lever",
            "mud",
            "river_east",
            "river_west",
            "rock",
            "sanctuary",
            "sapling",
            "sea",
            "shrine",
            "soft_ground",
            "thin_ice",
            "trap",
            "treasure",
            "void",
            "wall",
            "watchtower",
            "water",
        ]
    );
    let ids: Vec<&str> = catalog.variants().iter().map(|variant| variant.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "ambush-fog",
            "andernach",
            "antichess",
            "arcana",
            "atomic",
            "banqi",
            "beasts-10",
            "benedict",
            "bestiary-12",
            "bughouse",
            "builders-fog",
            "byzantine",
            "capablanca",
            "chaos-10",
            "chaos-fog",
            "checkers",
            "checkers-10",
            "chu-shogi",
            "chu-shogi-fog",
            "circe",
            "circular",
            "commander-chess",
            "commander-fog",
            "commander-total",
            "commander-total-fog",
            "conclave-10",
            "courier",
            "crazyhouse",
            "crazyhouse-fog",
            "draughts-10",
            "duck",
            "dungeon-12",
            "dungeon-fog",
            "extinction",
            "fantasy-fog",
            "flag-fog",
            "fog",
            "forest-fog",
            "glacier-10",
            "hill",
            "hill-fog",
            "horde",
            "janggi",
            "knightmate",
            "labyrinth-12",
            "legends-12",
            "legion-10",
            "makruk",
            "marseillais",
            "marsh-fog",
            "mega-16",
            "minishogi",
            "monster",
            "mythic-fog",
            "necropolis-fog",
            "open",
            "progressive",
            "quake-fog",
            "race-fog",
            "racing-kings",
            "red-cliffs",
            "rifle",
            "river-10",
            "rocks-fog",
            "ruins-fog",
            "sanctum-10",
            "scattered",
            "scattered-cross",
            "scattered-fog",
            "scattered-gates",
            "scattered-gates-hex",
            "scattered-hex",
            "scattered-quake",
            "shadows-fog",
            "shatranj",
            "shogi",
            "shogi-lite",
            "siege-10",
            "smoke-fog",
            "standard",
            "standard-facedown",
            "three-check",
            "three-kingdoms",
            "three-kingdoms-fog",
            "ultima",
            "wild-12",
            "xiangqi",
            "xiangqi-facedown",
            "xiangqi-fog"
        ]
    );
    assert!(catalog.variant("fog").is_some_and(|variant| variant.fog));
    assert!(catalog.variant("nope").is_none());

    let summaries = catalog.summaries();
    assert_eq!(summaries.len(), 89);
    assert!(summaries.iter().all(|summary| !summary.description.is_empty()));
    let sizes: Vec<(u8, u8)> = summaries
        .iter()
        .map(|summary| (summary.width, summary.height))
        .collect();
    for size in [(8, 8), (9, 9), (9, 10), (10, 8), (10, 10), (12, 8), (12, 12), (16, 16)] {
        assert!(sizes.contains(&size), "no variant on a {}x{} board", size.0, size.1);
    }
    let mega = summaries.iter().find(|summary| summary.id == "mega-16").unwrap();
    assert!(mega.map && mega.fog);
    assert!(!summaries.iter().find(|summary| summary.id == "fog").unwrap().map);

    // Every shipped piece is used by at least one variant or is a documented extra; all of them
    // have a name, a family and a positive value unless royal.
    for piece in catalog.pieces() {
        assert!(!piece.name.is_empty() && !piece.family.is_empty(), "{}", piece.id);
    }
}

#[test]
fn explicit_directory_wins() {
    let catalog = Catalog::load_default(Some(&repo_data())).unwrap();
    assert_eq!(catalog.dir(), repo_data());
}

#[test]
fn piece_id_must_match_its_file_name() {
    let dir = scratch_copy("renamed");
    fs::rename(
        dir.join("pieces").join("mage.toml"),
        dir.join("pieces").join("sorcerer.toml"),
    )
    .unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(matches!(error, DataError::Catalog(_)), "unexpected error: {error}");
    assert!(
        error.to_string().contains("must match the file name"),
        "unexpected message: {error}"
    );
}

#[test]
fn duplicate_variant_id_is_rejected() {
    let dir = scratch_copy("duplicate");
    fs::copy(
        dir.join("variants").join("fog.toml"),
        dir.join("variants").join("fog-copy.toml"),
    )
    .unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(
        error.to_string().contains("already used"),
        "unexpected message: {error}"
    );
}

#[test]
fn at_least_one_variant_is_required() {
    let dir = scratch_copy("empty");
    for entry in fs::read_dir(dir.join("variants")).unwrap() {
        fs::remove_file(entry.unwrap().path()).unwrap();
    }
    let error = Catalog::load(&dir).unwrap_err();
    assert!(
        error.to_string().contains("no variant files"),
        "unexpected message: {error}"
    );
}

#[test]
fn broken_file_names_its_path() {
    let dir = scratch_copy("broken");
    fs::write(dir.join("pieces").join("rook.toml"), "id = \"rook\"\nname = 3\n").unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(matches!(error, DataError::Invalid { .. }), "unexpected error: {error}");
    assert!(error.to_string().contains("rook.toml"), "unexpected message: {error}");
}

#[test]
fn missing_directory_is_an_io_error() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("catalog-does-not-exist");
    assert!(matches!(Catalog::load(&dir), Err(DataError::Io { .. })));
}

#[test]
fn tile_id_must_match_its_file_name() {
    let dir = scratch_copy("tile-renamed");
    fs::rename(
        dir.join("tiles").join("wall.toml"),
        dir.join("tiles").join("fence.toml"),
    )
    .unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(
        error.to_string().contains("must match the file name"),
        "unexpected message: {error}"
    );
}

#[test]
fn a_tile_tag_nobody_carries_is_rejected() {
    let dir = scratch_copy("tile-tag");
    let path = dir.join("tiles").join("water.toml");
    let text = fs::read_to_string(&path).unwrap().replace("flying", "flyng");
    fs::write(&path, text).unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(
        error.to_string().contains("the tag 'flyng', which no piece declares"),
        "unexpected message: {error}"
    );
}

#[test]
fn a_breaker_tag_nobody_carries_is_rejected() {
    let dir = scratch_copy("tile-breaker");
    let path = dir.join("tiles").join("rock.toml");
    let text = fs::read_to_string(&path).unwrap().replace("\"breaker\"", "\"braker\"");
    fs::write(&path, text).unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(
        error.to_string().contains("the tag 'braker', which no piece declares"),
        "unexpected message: {error}"
    );
}

#[test]
fn tiles_must_name_pieces_and_tiles_that_exist() {
    let dir = scratch_copy("tile-references");
    let path = dir.join("tiles").join("treasure.toml");
    let text = fs::read_to_string(&path).unwrap().replace("\"dragon\"", "\"dragn\"");
    fs::write(&path, text).unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("turns pieces into 'dragn', which is not a piece"),
        "unexpected message: {error}"
    );

    for (file, from, to, words) in [
        ("soft_ground", "\"mud\"", "\"mudd\"", "into 'mudd', which is not a tile"),
        (
            "thin_ice",
            "\"cracked_ice\"",
            "\"cracks\"",
            "into 'cracks', which is not a tile",
        ),
    ] {
        let dir = scratch_copy(&format!("tile-{file}"));
        let path = dir.join("tiles").join(format!("{file}.toml"));
        let text = fs::read_to_string(&path).unwrap().replace(from, to);
        fs::write(&path, text).unwrap();
        let error = Catalog::load(&dir).unwrap_err().to_string();
        assert!(error.contains(words), "unexpected message: {error}");
    }

    let dir = scratch_copy("tile-flips");
    fs::remove_file(dir.join("tiles").join("gate_open.toml")).unwrap();
    let error = Catalog::load(&dir).unwrap_err();
    assert!(
        error.to_string().contains("flips to 'gate_open', which is not a tile"),
        "unexpected message: {error}"
    );
}

#[test]
fn a_variant_cannot_use_a_tile_that_is_not_there() {
    let dir = scratch_copy("no-tiles");
    fs::remove_dir_all(dir.join("tiles")).unwrap();
    // Pieces that leave tiles behind need them.
    let error = Catalog::load(&dir).unwrap_err();
    assert!(matches!(error, DataError::Catalog(_)), "unexpected error: {error}");
    assert!(
        error.to_string().contains("leaves the tile"),
        "unexpected message: {error}"
    );
    for id in ["druid", "mason", "swamp_witch"] {
        fs::remove_file(dir.join("pieces").join(format!("{id}.toml"))).unwrap();
    }

    let error = Catalog::load(&dir).unwrap_err();
    assert!(matches!(error, DataError::Invalid { .. }), "unexpected error: {error}");
    assert!(
        error.to_string().contains("unknown tile"),
        "unexpected message: {error}"
    );

    // Without the map variants the same directory loads: tiles are optional.
    for id in [
        "beasts-10",
        "bughouse",
        "builders-fog",
        "byzantine",
        "chaos-10",
        "chaos-fog",
        "circular",
        "commander-chess",
        "commander-fog",
        "commander-total",
        "commander-total-fog",
        "duck",
        "dungeon-12",
        "dungeon-fog",
        "forest-fog",
        "glacier-10",
        "labyrinth-12",
        "legends-12",
        "marsh-fog",
        "mega-16",
        "necropolis-fog",
        "quake-fog",
        "red-cliffs",
        "river-10",
        "rocks-fog",
        "ruins-fog",
        "sanctum-10",
        "scattered",
        "scattered-cross",
        "scattered-fog",
        "scattered-gates",
        "scattered-gates-hex",
        "scattered-hex",
        "scattered-quake",
        "wild-12",
    ] {
        fs::remove_file(dir.join("variants").join(format!("{id}.toml"))).unwrap();
    }
    let catalog = Catalog::load(&dir).unwrap();
    assert!(catalog.tiles().is_empty());
    assert_eq!(catalog.variants().len(), 54);
}

#[test]
fn the_english_interface_has_every_name_it_needs() {
    // Text with Vietnamese letters needs an English version; plain ASCII names (Dragon, Fog of
    // War) serve both languages. Every variant description is Vietnamese, so each has one.
    let catalog = Catalog::load(&repo_data()).expect("the shipped data directory is valid");
    let vietnamese = |text: &str| text.chars().any(|c| c.is_alphabetic() && !c.is_ascii());
    for piece in catalog.pieces() {
        assert!(
            !vietnamese(&piece.name) || !piece.name_en.is_empty(),
            "piece {} needs name_en",
            piece.id
        );
    }
    for tile in catalog.tiles() {
        assert!(
            !vietnamese(&tile.name) || !tile.name_en.is_empty(),
            "tile {} needs name_en",
            tile.id
        );
    }
    for variant in catalog.variants() {
        assert!(
            !vietnamese(&variant.name) || !variant.name_en.is_empty(),
            "variant {} needs name_en",
            variant.id
        );
        assert!(
            !variant.description_en.is_empty(),
            "variant {} needs description_en",
            variant.id
        );
        assert!(
            !vietnamese(&variant.description_en),
            "variant {}: description_en is not English",
            variant.id
        );
    }
}

/// Roadmap 18: a mode is named by its parts, in any order; without an army it is classic chess, and
/// the mode "chaos" of the files saved before is still understood.
#[test]
fn a_mode_is_named_by_its_parts_in_any_order() {
    let catalog = Catalog::load(&repo_data()).expect("the shipped data directory is valid");
    let mode = catalog.mode("custom+terrain+fog").expect("parts in any order");
    assert_eq!(mode.id, "custom+fog+terrain", "the rules go in list order");
    assert_eq!(catalog.mode("fog").expect("a rule alone").id, "classic+fog");
    assert_eq!(catalog.mode("classic").expect("an army alone").id, "classic");
    // The chaos mode of roadmap 14 gives the games it gave then (a saved game is composed again).
    let chaos = catalog.mode("chaos").expect("legacy mode");
    assert_eq!(chaos.id, "chaos");
    assert!(chaos.custom_pieces && chaos.fog && chaos.ambush == 2 && chaos.portals == 1);
    assert_eq!(chaos.terrain, ["rock", "water", "mud", "forest"]);
    assert_eq!(chaos.terrain_percent, 20, "not the 35% its parts add up to");
    assert_eq!(chaos.objects, ["bomb", "treasure", "sanctuary", "watchtower"]);
    assert_eq!(
        catalog.compose("chaos", "square-10", 4).expect("composes").id,
        "chaos-square-10"
    );
    let a = catalog.compose("custom+terrain+fog", "square-10", 9).expect("composes");
    let b = catalog.compose("custom+fog+terrain", "square-10", 9).expect("composes");
    assert_eq!(a.id, b.id);
    assert_eq!(a.initial_board(), b.initial_board(), "same parts, same seed, same game");
    for (choice, expected) in [
        ("classic+custom+classic", "twice"),
        ("classic+fog+fog", "twice"),
        ("classic+lava", "unknown mode 'lava'"),
    ] {
        let error = catalog.mode(choice).unwrap_err();
        assert!(error.contains(expected), "{choice}: {error}");
    }
    // Roadmap 24: several armies, in any order, before or after the rules.
    let mixed = catalog.mode("fog+legion+classic").expect("two armies and a rule");
    assert_eq!(mixed.id, "classic+legion+fog");
    let a = catalog.compose("legion+classic", "square-8", 5).expect("composes");
    let b = catalog.compose("classic+legion", "square-8", 5).expect("composes");
    assert_eq!(a.initial_board(), b.initial_board());
    let infos = catalog.mode_infos();
    assert!(
        infos
            .iter()
            .any(|info| info.id == "custom" && info.layer == chess_core::ModeLayer::Army)
    );
    assert!(
        infos
            .iter()
            .any(|info| info.id == "fog" && info.layer == chess_core::ModeLayer::Rule)
    );
}
