//! Roadmap 30: the board of Cờ Tư Lệnh with the rules of other games. The mode's tiles go on the
//! mainland only, over the ground, and the sea and the coast keep their map. The players choose, ban
//! and set out pieces since roadmap 33, and since roadmap 37 pieces of other games fight beside its
//! own as troops; since roadmap 40 those with skills, jumps over screens and promotions too.

use std::path::Path;

use chess_core::{
    Board, Choices, Color, GameState, ModeLayer, Piece, PieceDef, PlacedPiece, PositionDef, Rng, Square, Variant,
    ViewCell, view_for, visible_squares,
};
use chess_data::Catalog;

const BOARD: &str = "commander";

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// The rules that go with the pieces of Cờ Tư Lệnh.
const PLAYS: [&str; 11] = [
    "fog",
    "ambush",
    "forest",
    "terrain",
    "objects",
    "traps",
    "wander",
    "stalemate",
    "extinction",
    "forced",
    "checks",
];

/// The armies of pieces of other games that go on the board.
const GUEST_ARMIES: [&str; 4] = ["custom", "arcane", "legion", "eastern"];

/// The troops whose places pieces of other games take (`stand_ins` of the board).
const STAND_INS: [&str; 4] = ["infantry", "militia", "tank", "artillery"];

/// The pieces of `variant` at the start: square, side, id.
fn pieces(variant: &Variant) -> Vec<(Square, Color, String)> {
    let board = variant.initial_board();
    board
        .pieces()
        .map(|(square, piece)| (square, piece.color, variant.kind(piece.kind).id.clone()))
        .collect()
}

fn piece<'a>(catalog: &'a Catalog, id: &str) -> &'a PieceDef {
    let found = catalog.pieces().iter().find(|piece| piece.id == id);
    found.unwrap_or_else(|| panic!("no piece '{id}'"))
}

#[test]
fn fitting_armies_and_rules_go_on_the_board() {
    let catalog = catalog();
    let infos = catalog.mode_infos();
    let on = |id: &str| {
        infos
            .iter()
            .find(|info| info.id == id)
            .unwrap_or_else(|| panic!("no mode '{id}'"))
            .boards
            .iter()
            .any(|board| board == BOARD)
    };
    for info in infos.iter().filter(|info| info.layer == ModeLayer::Army) {
        let goes = info.id == "classic" || GUEST_ARMIES.contains(&info.id.as_str());
        assert_eq!(on(&info.id), goes, "army '{}'", info.id);
    }
    // A game from before roadmap 40 has the guests of its time, and `legion` none without a skill.
    let before = Choices {
        legacy_guests: true,
        ..Choices::default()
    };
    let error = catalog
        .for_choices(&before)
        .compose_with("legion", BOARD, 1, &before)
        .expect_err("pieces with skills only");
    assert!(error.contains("no piece of the families"), "{error}");
    for id in PLAYS.into_iter().chain(["uneven"]) {
        assert!(on(id), "'{id}' is played on the board of Cờ Tư Lệnh");
    }
    // These change the pieces, what a capture does, how many moves a turn has, or how a game is won.
    for id in [
        "shuffle",
        "atomic",
        "rifle",
        "circe",
        "andernach",
        "benedict",
        "drops",
        "double",
        "progressive",
        "giveaway",
    ] {
        assert!(!on(id), "'{id}' is not played on the board of Cờ Tư Lệnh");
    }
}

#[test]
fn the_map_stays_and_the_tiles_of_a_mode_lie_on_the_ground() {
    let catalog = catalog();
    let own = catalog.variant("commander-chess").expect("Cờ Tư Lệnh");
    let own_board = own.initial_board();
    let mut laid = 0;
    let mut ranks = std::collections::BTreeSet::new();
    let old = Choices {
        legacy_maps: true,
        ..Choices::default()
    };
    let games = ["classic+terrain", "classic+traps", "classic+objects"]
        .into_iter()
        .flat_map(|mode| (0..6).flat_map(move |seed| [(mode, seed, false), (mode, seed, true)]));
    for (mode, seed, before) in games {
        let choices = if before { old.clone() } else { Choices::default() };
        let variant = catalog
            .compose_with(mode, BOARD, seed, &choices)
            .expect("the mode composes");
        let board = variant.initial_board();
        let pieces = |variant: &chess_core::Variant, board: &chess_core::Board| {
            board
                .pieces()
                .map(|(square, piece)| (square, piece.color, variant.kind(piece.kind).id.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(pieces(&variant, &board), pieces(own, &own_board), "{mode}");
        for square in board.squares() {
            let tile = variant.tile_kind(board.tile(square));
            let was = own.tile_kind(own_board.tile(square));
            if tile.id == was.id {
                continue;
            }
            laid += 1;
            assert_eq!(
                was.id, "ground",
                "{mode}, seed {seed}: {} on {square}, which was {}",
                tile.id, was.id
            );
            let under = tile.under.map(|under| variant.tile_kind(under).id.as_str());
            assert_eq!(under, Some("ground"), "{mode}: {} lies over the ground", tile.id);
            if before {
                // Only the free middle of the mainland: from the front ranks of the armies in.
                assert!((4..=7).contains(&square.rank), "{mode}: {} on {square}", tile.id);
            } else {
                ranks.insert(square.rank);
            }
        }
    }
    assert!(laid > 40, "only {laid} tiles laid");
    assert!(ranks.len() > 6, "tiles on the ranks {ranks:?} only");
}

#[test]
fn objects_bring_no_treasure() {
    let catalog = catalog();
    for seed in 0..8 {
        let variant = catalog
            .compose("classic+objects", BOARD, seed)
            .expect("objects compose");
        assert!(
            variant.tile_kinds().iter().all(|tile| tile.transforms_to.is_none()),
            "seed {seed}: a treasure"
        );
        assert!(variant.description.contains("kho báu"), "{}", variant.description);
    }
}

#[test]
fn armies_bans_and_positions_take_troops_of_any_game() {
    // Roadmap 33: the players may choose, ban and set out the pieces of Cờ Tư Lệnh. Roadmap 37: and
    // those of other games that can fight beside them.
    let catalog = catalog();
    let reason = "fight with combined arms";
    let own = catalog.variant("commander-chess").expect("Cờ Tư Lệnh").kinds().to_vec();
    let of_commander_chess = |id: &str| own.iter().any(|kind| kind.id == id);
    let fits = |id: &str| of_commander_chess(id) || piece(&catalog, id).may_enlist();
    let muster = catalog.muster("classic", BOARD, 100).expect("an army is built");
    let guests = muster
        .pool
        .iter()
        .filter(|piece| !of_commander_chess(&piece.id))
        .count();
    assert!(
        guests > 200 && guests + 10 == muster.pool.len(),
        "{guests} of {}",
        muster.pool.len()
    );
    assert!(muster.pool.iter().all(|piece| fits(&piece.id)));
    // A guest stands where the map lets it, by the arm it fights in.
    let barred = |id: &str| muster.squares.iter().filter(|&&at| muster.is_barred(at, id)).count();
    assert!(barred("knight") > 0 && barred("bat") > 0, "no troop in the sea");
    assert_eq!(barred("kraken"), 0, "one that swims goes everywhere");
    let placeable = catalog.placeable("classic", BOARD).expect("a position is set up");
    for id in [
        "commander",
        "navy",
        "tank_hero",
        "knight",
        "kraken",
        "cannon",
        "pawn",
        "immobilizer",
        "archer",
    ] {
        assert!(placeable.iter().any(|piece| piece == id), "{id} may be set out");
    }
    // Royal, of a hexagon, a copy of its victim, one that infects, a wall, one half of a set.
    for id in ["king", "hex_bishop", "chameleon", "plaguebearer", "barricade", "egg"] {
        assert!(!placeable.iter().any(|piece| piece == id), "{id} may not be set out");
    }
    assert!(placeable.iter().all(|id| fits(id)), "{placeable:?}");

    // A banned piece gives its place to the one of Cờ Tư Lệnh closest to it in cost.
    let bans = Choices {
        bans: vec!["tank".to_string()],
        ..Choices::default()
    };
    let banned = catalog.compose_with("classic", BOARD, 1, &bans).expect("a ban");
    let ids = |variant: &Variant| -> Vec<String> { pieces(variant).into_iter().map(|(_, _, id)| id).collect() };
    let kept = ids(&banned);
    assert!(!kept.iter().any(|id| id == "tank"), "{kept:?}");
    assert_eq!(kept.len(), ids(catalog.variant("commander-chess").unwrap()).len());
    assert!(kept.iter().all(|id| of_commander_chess(id)));

    // An army of one's own, drawn from the pool, then one with a knight and one with a cannon.
    let mut rng = Rng::new(4);
    let drawn = muster.draw(&[], &mut rng);
    let armies = Choices {
        armies: vec![drawn.clone(), drawn.clone()],
        ..Choices::default()
    };
    let chosen = catalog
        .compose_with("classic", BOARD, 1, &armies)
        .expect("armies drawn from the pool");
    assert!(ids(&chosen).iter().all(|id| fits(id)));
    // The infantry of the usual army makes place for a piece of another game.
    let with = |stranger: &str| {
        let mut army = muster.ordinary(&[]);
        let slot = army
            .iter_mut()
            .find(|slot| slot.piece == "infantry")
            .expect("an infantry");
        slot.piece = stranger.to_string();
        let armies = Choices {
            armies: vec![army.clone(), army],
            ..Choices::default()
        };
        catalog.compose_with("classic", BOARD, 1, &armies)
    };
    let knights = with("knight").expect("a knight goes for an infantry");
    assert_eq!(ids(&knights).iter().filter(|id| *id == "knight").count(), 2);
    assert!(knights.has_combined_arms());
    let cannons = with("cannon").expect("a cannon goes for an infantry");
    assert_eq!(ids(&cannons).iter().filter(|id| *id == "cannon").count(), 2);
    for stranger in ["chameleon", "hex_bishop", "king"] {
        let error = with(stranger).expect_err(stranger);
        assert!(error.contains(&format!("'{stranger}'")), "{error}");
    }
    assert!(with("chameleon").expect_err("a copy").contains(reason));

    // A position of two commanders and a piece, under fog.
    let place = |square: Square, color: Color, piece: &str| PlacedPiece {
        square,
        color,
        piece: piece.to_string(),
    };
    let position = |piece: &str| {
        let choices = Choices {
            position: Some(PositionDef {
                pieces: vec![
                    place(Square::new(6, 0), Color::White, "commander"),
                    place(Square::new(4, 3), Color::White, piece),
                    place(Square::new(6, 11), Color::Black, "commander"),
                ],
                to_move: Color::White,
                tiles: Vec::new(),
            }),
            ..Choices::default()
        };
        catalog.compose_with("classic+fog", BOARD, 1, &choices)
    };
    let placed = position("bat").expect("a position");
    assert_eq!(ids(&placed), ["commander", "bat", "commander"]);
    let pawn = position("pawn").expect("a pawn promotes to pieces that fight here");
    assert_eq!(ids(&pawn), ["commander", "pawn", "commander"]);
    assert!(pawn.kind_by_id("queen").is_some(), "what it promotes to comes along");
    let error = position("chameleon").expect_err("a chameleon copies");
    assert!(error.contains("'chameleon'") && error.contains(reason), "{error}");
}

/// Roadmap 37: the pieces of the other games stand where troops stood, the same for both sides,
/// nothing can be taken at once, and a guest counts for the arm it fights in.
#[test]
fn pieces_of_other_games_take_the_places_of_troops() {
    let catalog = catalog();
    let own = catalog.variant("commander-chess").expect("Cờ Tư Lệnh");
    let home = pieces(own);
    let mut met = std::collections::BTreeSet::new();
    let mut uneven = 0;
    for mode in [
        "custom",
        "arcane",
        "legion",
        "eastern",
        "classic+eastern",
        "custom+uneven",
    ] {
        for seed in 0..30 {
            let variant = catalog
                .compose(mode, BOARD, seed)
                .unwrap_or_else(|error| panic!("{mode} {seed}: {error}"));
            let drawn = pieces(&variant);
            assert_eq!(drawn.len(), home.len());
            for (now, was) in drawn.iter().zip(&home) {
                assert_eq!((now.0, now.1), (was.0, was.1), "{mode} {seed}");
                if now.2 != was.2 {
                    assert!(
                        STAND_INS.contains(&was.2.as_str()),
                        "{mode} {seed}: {} for {}",
                        now.2,
                        was.2
                    );
                    assert!(piece(&catalog, &now.2).may_enlist(), "{mode} {seed}: {}", now.2);
                    met.insert(now.2.clone());
                }
            }
            assert!(drawn != home, "{mode} {seed}: nobody came");
            let side = |color: Color| -> Vec<(u8, u8, &str)> {
                let mut side: Vec<(u8, u8, &str)> = drawn
                    .iter()
                    .filter(|(_, owner, _)| *owner == color)
                    .map(|(square, _, id)| {
                        let rank = if color == Color::White {
                            square.rank
                        } else {
                            11 - square.rank
                        };
                        (square.file, rank, id.as_str())
                    })
                    .collect();
                side.sort_unstable();
                side
            };
            if mode.ends_with("uneven") {
                uneven += usize::from(side(Color::White) != side(Color::Black));
            } else {
                assert_eq!(side(Color::White), side(Color::Black), "{mode} {seed}");
            }
            // Nobody takes anything with the first move, whoever has it.
            let state = GameState::new(&variant);
            for mv in state.legal_moves(&variant) {
                let mut after = state.clone();
                let event = after.apply(&variant, &mv).expect("a legal move");
                assert!(event.captured.is_none(), "{mode} {seed}: {mv} takes at once");
            }
            // Losing every ship, every aircraft or the whole army still loses: a guest stands in
            // the group of its arm.
            assert_eq!(variant.losses().len(), 3, "{mode} {seed}");
            for (_, _, id) in &drawn {
                let kind = variant.kind_by_id(id).expect("a kind");
                let kind_of = variant.kind(kind);
                let is = |tag: &str| kind_of.tags.iter().any(|own| own == tag);
                if piece(&catalog, id).may_enlist() {
                    let counts: Vec<bool> = variant
                        .losses()
                        .iter()
                        .map(|group| group[usize::from(kind.0)])
                        .collect();
                    assert_eq!(counts, [is("ship"), is("aircraft"), is("land")], "{mode} {seed}: {id}");
                }
            }
            assert!(
                variant.description.contains("Quân của cờ khác đánh như quân bộ")
                    && variant.description_en.contains("Pieces of other games fight as troops"),
                "{mode} {seed}: {}",
                variant.description
            );
        }
    }
    assert!(met.len() > 40, "only {met:?}");
    assert!(uneven > 20, "{uneven} uneven games");
}

/// Random games of every rule the board plays: nothing breaks, every move of the list is played,
/// under fog a view shows nothing its side cannot see, and no stack in ambush or in the forest shows
/// unless an enemy piece stands close enough to find it.
#[test]
fn random_games_on_the_board_play_on_and_keep_the_fog() {
    let catalog = catalog();
    let mut rng = Rng::new(3030);
    let (mut fogged, mut hidden) = (0, 0);
    // Every rule with the own pieces, in the light and in the fog, then with those of other games.
    let guests = GUEST_ARMIES.iter().cycle();
    let modes = PLAYS
        .iter()
        .map(|rule| format!("classic+{rule}"))
        .chain(PLAYS.iter().map(|rule| match *rule {
            "fog" | "checks" => format!("classic+{rule}"),
            _ => format!("classic+fog+{rule}"),
        }))
        .chain(PLAYS.iter().zip(guests).map(|(rule, army)| match *rule {
            "fog" => format!("{army}+uneven+fog"),
            "checks" => format!("{army}+checks"),
            _ => format!("classic+{army}+fog+{rule}"),
        }));
    for mode in modes {
        let variant = catalog
            .compose(&mode, BOARD, rng.next_u64() >> 12)
            .unwrap_or_else(|error| panic!("{mode}: {error}"));
        let mut state = GameState::new(&variant);
        for _ in 0..60 {
            let moves = state.legal_moves(&variant);
            if state.outcome.is_some() || moves.is_empty() {
                break;
            }
            fogged += usize::from(variant.fog);
            for color in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, color);
                if variant.fog {
                    // What a side sees, on the board it believes in.
                    let mut believed = state.board.clone();
                    for (square, piece) in state.board.pieces() {
                        if piece.color != color && concealed(&variant, &state.board, square, piece, color) {
                            believed.set(square, None);
                        }
                    }
                    let seen = visible_squares(&variant, &believed, color);
                    for (index, cell) in view.cells.iter().enumerate() {
                        if !seen[index] {
                            assert_eq!(*cell, ViewCell::Fog, "{mode}: square {index} leaks to {color}");
                        }
                    }
                }
                for (square, piece) in state.board.pieces().filter(|(_, piece)| piece.color != color) {
                    if concealed(&variant, &state.board, square, piece, color) {
                        hidden += 1;
                        assert!(
                            !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                            "{mode}: the stack on {square} shows to {color}"
                        );
                    }
                }
            }
            let mv = moves[rng.index(moves.len())].clone();
            state
                .apply(&variant, &mv)
                .unwrap_or_else(|error| panic!("{mode}: {mv}: {error}"));
        }
    }
    assert!(fogged > 100, "only {fogged} positions under fog");
    assert!(hidden > 20, "only {hidden} concealed stacks");
}

/// Whether `piece` on `square` is concealed from `viewer`: in ambush or in the forest, not
/// carrying the Commander, and no piece of `viewer` near enough to find it.
fn concealed(variant: &Variant, board: &Board, square: Square, piece: Piece, viewer: Color) -> bool {
    let covered = piece.hidden || (variant.tile_kind(board.tile(square)).conceals && !variant.holds_royal(piece));
    covered
        && !board.pieces().any(|(other, mine)| {
            mine.color == viewer
                && other.file.abs_diff(square.file).max(other.rank.abs_diff(square.rank))
                    <= variant.kind(mine.kind).detect
        })
}

/// Roadmap 38: the sea is on White's right. A game saved before that is written from its mode, board
/// and seed on the board as it was, whatever its pieces and rules; other boards know nothing of it.
#[test]
fn an_older_game_has_its_sea_on_the_left() {
    let catalog = catalog();
    let older = Choices {
        legacy_sea: true,
        ..Choices::default()
    };
    let sea = |variant: &Variant| -> Vec<u8> {
        let board = variant.initial_board();
        let mut files: Vec<u8> = board
            .squares()
            .filter(|square| variant.tile_kind(board.tile(*square)).id == "sea")
            .map(|square| square.file)
            .collect();
        files.sort_unstable();
        files.dedup();
        files
    };
    for mode in ["classic", "custom", "classic+terrain", "custom+fog+traps"] {
        for seed in 0..4 {
            let today = catalog.compose(mode, BOARD, seed).expect("composes");
            assert_eq!(sea(&today), [9, 10], "{mode}, seed {seed}");
            let old = catalog.compose_with(mode, BOARD, seed, &older).expect("composes");
            assert_eq!(sea(&old), [0, 1], "{mode}, seed {seed}");
            // The ships are at sea on both.
            for variant in [&today, &old] {
                let ships = pieces(variant).into_iter().filter(|(_, _, id)| id == "navy");
                let files: Vec<u8> = ships.map(|(square, ..)| square.file).collect();
                assert_eq!(files.len(), 4);
                assert!(files.iter().all(|file| [1, 2, 8, 9].contains(file)), "{files:?}");
            }
        }
    }
    let files = catalog.for_choices(&older);
    for variant in catalog.variants() {
        let old = files.variant(&variant.id).expect("the same variants");
        if variant.id.starts_with("commander-") {
            assert_eq!((sea(variant), sea(old)), (vec![9, 10], vec![0, 1]), "{}", variant.id);
        } else {
            assert_eq!(old, variant, "{}", variant.id);
        }
    }
    // Asked again, the older files stay the older files.
    let twice = files.for_choices(&older);
    assert_eq!(twice.variant("commander-chess"), files.variant("commander-chess"));
    assert_eq!(
        catalog.compose_with("classic+terrain", "square-10", 3, &older),
        catalog.compose("classic+terrain", "square-10", 3)
    );
}
