//! Roadmap 36: the players say how much of each tile a game has, on every board.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use chess_core::{Choices, GameState, MOST_OF_A_KIND, MapChoices, MapPart, ModeInfo, Square, TERRAIN_AMOUNTS, Variant};
use chess_data::Catalog;

const MAPS: [&str; 6] = ["terrain", "forest", "objects", "traps", "gates", "wander"];

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
        Catalog::load(&dir).expect("the shipped data directory is valid")
    })
}

fn infos() -> Vec<ModeInfo> {
    catalog().mode_infos()
}

fn terrain(id: &str, share: u32) -> MapChoices {
    MapChoices {
        terrain: BTreeMap::from([(id.to_string(), share)]),
        ..MapChoices::default()
    }
}

fn objects(id: &str, copies: u32) -> MapChoices {
    MapChoices {
        objects: BTreeMap::from([(id.to_string(), copies)]),
        ..MapChoices::default()
    }
}

fn compose(mode: &str, board: &str, seed: u64, map: MapChoices) -> Result<Variant, String> {
    let choices = Choices {
        map,
        ..Choices::default()
    };
    catalog().compose_with(mode, board, seed, &choices)
}

/// The squares of every tile on the map a game starts with.
fn laid(variant: &Variant) -> BTreeMap<String, Vec<Square>> {
    let board = variant.initial_board();
    let mut out: BTreeMap<String, Vec<Square>> = BTreeMap::new();
    for square in board.squares() {
        let tile = board.tile(square);
        if tile != 0 {
            out.entry(variant.tile_kind(tile).id.clone()).or_default().push(square);
        }
    }
    out
}

/// Every amount of every tile, on every board its rule is offered on: a game, with none of what was
/// switched off, and as many objects for the one side as for the other.
#[test]
fn every_amount_makes_a_game_on_every_board() {
    let infos = infos();
    std::thread::scope(|scope| {
        for rule in MAPS {
            let info = infos.iter().find(|info| info.id == rule).expect("the rule");
            for board in &info.boards {
                scope.spawn(move || {
                    let mode = format!("classic+{rule}+fog").replace("+forest+fog", "+forest");
                    let players = catalog().board(board).expect("the board").player_count();
                    let try_it = |map: MapChoices, what: &str| -> Option<BTreeMap<String, Vec<Square>>> {
                        let label = format!("{mode} on {board}, {what}");
                        if catalog().check_map(&mode, &map).is_err() {
                            return None;
                        }
                        let variant = compose(&mode, board, 7, map).unwrap_or_else(|error| panic!("{label}: {error}"));
                        assert!(
                            !GameState::new(&variant).legal_moves(&variant).is_empty(),
                            "{label}: no move"
                        );
                        Some(laid(&variant))
                    };
                    for tile in &info.tiles {
                        let id = tile.id.as_str();
                        match tile.part {
                            MapPart::Terrain => {
                                for share in TERRAIN_AMOUNTS {
                                    if let Some(map) = try_it(terrain(id, share), &format!("{id} {share}%"))
                                        && share == 0
                                    {
                                        assert!(!map.contains_key(id), "{mode} on {board}: {id} is off");
                                    }
                                }
                            }
                            MapPart::Object => {
                                for copies in 0..=MOST_OF_A_KIND {
                                    let Some(map) = try_it(objects(id, copies), &format!("{copies} {id}")) else {
                                        continue;
                                    };
                                    let of_it = map.get(id).map_or(0, Vec::len);
                                    let most = usize::try_from(copies).expect("small") * usize::from(players);
                                    assert!(of_it <= most, "{mode} on {board}: {of_it} of {id}");
                                }
                            }
                            MapPart::River => {}
                        }
                    }
                    if info.portals > 0 {
                        for pairs in 0..=MOST_OF_A_KIND {
                            let map = MapChoices {
                                portals: Some(pairs),
                                ..MapChoices::default()
                            };
                            try_it(map, &format!("{pairs} pairs of portals"));
                        }
                    }
                });
            }
        }
    });
}

#[test]
fn less_is_less_and_more_is_more() {
    let count = |mode: &str, map: MapChoices, id: &str| -> usize {
        (0..20)
            .map(|seed| {
                let variant = compose(mode, "square-12", seed, map.clone()).expect("composes");
                laid(&variant).get(id).map_or(0, Vec::len)
            })
            .sum()
    };
    let rocks = |share: u32| count("classic+terrain", terrain("rock", share), "rock");
    let (none, few, usual, many) = (rocks(0), rocks(50), rocks(100), rocks(200));
    assert_eq!(none, 0);
    assert!(
        few * 3 < usual * 2 && usual * 3 < many * 2 && few > 0,
        "{few}, {usual}, {many} rocks"
    );
    // The others keep about their share: water is not what fills the place of the rocks.
    let water = |share: u32| count("classic+terrain", terrain("rock", share), "water");
    assert!(water(0) < water(100) * 5 / 4, "{} and {}", water(0), water(100));
    for copies in 0..=3 {
        let bombs = count("classic+objects", objects("bomb", copies), "bomb");
        assert_eq!(bombs, 20 * 2 * usize::try_from(copies).expect("small"));
    }
    for pairs in 0..=3u32 {
        let map = MapChoices {
            portals: Some(pairs),
            ..MapChoices::default()
        };
        let variant = compose("classic+objects", "square-12", 3, map).expect("composes");
        assert_eq!(variant.portals().len(), 2 * usize::try_from(pairs).expect("small"));
    }
}

#[test]
fn every_side_has_as_many_objects() {
    for (board, half) in [("square-10", 5), ("xiangqi", 5)] {
        for seed in 0..12 {
            let map = MapChoices {
                objects: BTreeMap::from([("bomb".to_string(), 3), ("treasure".to_string(), 2)]),
                portals: Some(0),
                ..MapChoices::default()
            };
            let variant = compose("classic+objects", board, seed, map).expect("composes");
            let laid = laid(&variant);
            for id in ["bomb", "treasure"] {
                let squares = &laid[id];
                let mine = squares.iter().filter(|square| square.rank < half).count();
                assert_eq!(mine * 2, squares.len(), "{board}, seed {seed}: {id} on {squares:?}");
            }
            assert_eq!(
                (laid["bomb"].len(), laid["treasure"].len()),
                (6, 4),
                "{board}, seed {seed}"
            );
        }
    }
}

/// The usual amounts, said out loud, are the game without a word.
#[test]
fn the_usual_amounts_are_the_same_game() {
    for board in ["square-8", "cross-14", "hex-11", "xiangqi", "kingdoms"] {
        for seed in 0..4 {
            let map = MapChoices {
                terrain: BTreeMap::from([("rock".to_string(), 100), ("mud".to_string(), 100)]),
                objects: BTreeMap::from([("bomb".to_string(), 1)]),
                portals: Some(1),
                ..MapChoices::default()
            };
            let said = compose("custom+terrain+objects", board, seed, map).expect("composes");
            let plain = catalog()
                .compose("custom+terrain+objects", board, seed)
                .expect("composes");
            assert_eq!(said.initial_board(), plain.initial_board(), "{board}, seed {seed}");
            assert_eq!(said.portals(), plain.portals(), "{board}, seed {seed}");
            assert_eq!(said.description, plain.description);
        }
    }
}

#[test]
fn the_game_says_what_its_map_has() {
    let map = MapChoices {
        terrain: BTreeMap::from([("rock".to_string(), 200), ("water".to_string(), 0)]),
        objects: BTreeMap::from([("bomb".to_string(), 2)]),
        portals: Some(3),
        ..MapChoices::default()
    };
    for board in ["square-10", "cross-14", "hex-11", "shogi", "kingdoms"] {
        let variant = compose("classic+terrain+objects", board, 1, map.clone()).expect("composes");
        assert!(
            variant
                .description
                .contains("Bản đồ tự chỉnh (Đá: nhiều; Nước: không có; Bom: 2 mỗi bên; Cổng: 3 cặp mỗi bên)."),
            "{board}: {}",
            variant.description
        );
        assert!(
            variant.description_en.contains("Portals: 3 pairs a side"),
            "{board}: {}",
            variant.description_en
        );
    }
}

/// The players may have the portals that move go round more places or fewer, sooner or later
/// (roadmap 40); the rest of the map stays where it is.
#[test]
fn the_portals_that_move_keep_the_schedule_asked_for() {
    let schedule = |stops: u32, every: u32| MapChoices {
        portal_stops: Some(stops),
        portal_every: Some(every),
        ..MapChoices::default()
    };
    for board in ["square-8", "cross-14", "hex-11", "xiangqi", "kingdoms", "commander"] {
        for mode in ["classic+wander", "classic+wander+traps"] {
            let usual = compose(mode, board, 5, MapChoices::default()).expect("composes");
            for (stops, every) in [(2, 4), (3, 24), (6, 6)] {
                let variant = compose(mode, board, 5, schedule(stops, every)).expect("composes");
                let cycle = variant.info().portal_cycle.expect("the portals move");
                assert_eq!(cycle.stops.len(), stops as usize, "{mode} on {board}");
                assert_eq!(cycle.every, every, "{mode} on {board}");
                let told = &variant.description_en;
                assert!(told.contains(&format!("Portals go round {stops} places")), "{told}");
                assert_eq!(
                    variant.portals(),
                    usual.portals(),
                    "{mode} on {board}: the first place stays"
                );
                assert_eq!(variant.initial_board(), usual.initial_board(), "{mode} on {board}");
            }
        }
    }
    let refused = |mode: &str, map: &MapChoices| catalog().check_map(mode, map).expect_err(mode);
    assert!(refused("classic+objects", &schedule(4, 10)).contains("stay where they are"));
    assert!(refused("classic+wander", &schedule(5, 10)).contains("not 5"));
    assert!(refused("classic+wander", &schedule(4, 7)).contains("not 7"));
}

/// A rule nothing is left of is refused where a new game is chosen; so is an amount of something
/// the game does not lay, and a watchtower alone where there is no fog to look through.
#[test]
fn a_rule_that_would_do_nothing_is_refused() {
    let refused = |mode: &str, map: &MapChoices| catalog().check_map(mode, map).expect_err(mode);
    assert!(refused("classic+forest", &terrain("forest", 0)).contains("nothing of 'forest' is left"));
    assert!(refused("classic+forest+objects", &terrain("forest", 0)).contains("nothing of 'forest' is left"));
    assert!(refused("classic+terrain", &terrain("forest", 50)).contains("no terrain 'forest'"));
    assert!(refused("classic+objects", &objects("trap", 2)).contains("no object 'trap'"));
    let no_portals = MapChoices {
        portals: Some(0),
        ..MapChoices::default()
    };
    assert!(refused("classic+wander", &no_portals).contains("nothing of 'wander' is left"));
    assert!(refused("classic+wander+objects", &no_portals).contains("'wander'"));
    assert!(catalog().check_map("classic+objects", &no_portals).is_ok());
    let tower = MapChoices {
        objects: ["bomb", "treasure", "sanctuary"]
            .iter()
            .map(|id| (id.to_string(), 0))
            .collect(),
        portals: Some(0),
        ..MapChoices::default()
    };
    assert!(refused("classic+objects", &tower).contains("nothing of 'objects' is left"));
    assert!(catalog().check_map("classic+objects+fog", &tower).is_ok());
    // Levers and gates only work together: some of both, or the rule is left out.
    let gates = |lever: u32, closed: u32, open: u32| MapChoices {
        terrain: BTreeMap::from([("gate".to_string(), closed)]),
        objects: BTreeMap::from([("lever".to_string(), lever), ("gate_open".to_string(), open)]),
        ..MapChoices::default()
    };
    let check = |map: &MapChoices| catalog().check_map("classic+gates", map);
    assert!(check(&gates(0, 100, 1)).is_err_and(|error| error.contains("need each other")));
    assert!(check(&gates(2, 0, 0)).is_err_and(|error| error.contains("need each other")));
    assert!(check(&gates(0, 0, 0)).is_err_and(|error| error.contains("nothing of 'gates' is left")));
    for fine in [gates(1, 0, 1), gates(1, 50, 0), gates(3, 200, 3)] {
        assert_eq!(check(&fine), Ok(()));
    }
    // A game from before roadmap 34 has the map it had.
    let old = Choices {
        legacy_maps: true,
        map: terrain("rock", 50),
        ..Choices::default()
    };
    assert!(catalog().compose_with("classic+terrain", "square-8", 1, &old).is_err());
}
