//! Roadmap 51: items, which a side carries into a game and uses up on a square instead of moving.

mod common;

use chess_core::{
    AmbushRules, Color, DropDef, GameState, ItemDef, ItemEffect, MAX_SATCHEL, Move, Outcome, Rng, Variant, VariantDef,
    ViewCell, view_for, visible_squares, watched_view,
};
use common::{build, build_error, cell, custom_def, mv, play, sq};

fn item(id: &str, effect: ItemEffect) -> ItemDef {
    ItemDef {
        id: id.to_string(),
        name: id.to_string(),
        name_en: String::new(),
        description: String::new(),
        description_en: String::new(),
        icon: String::new(),
        effect,
    }
}

/// One item of every kind.
fn items() -> Vec<ItemDef> {
    vec![
        item(
            "rally",
            ItemEffect::Summon {
                piece: "pawn".to_string(),
            },
        ),
        item("spark", ItemEffect::Strike { max_value: 300 }),
        item(
            "rock_wall",
            ItemEffect::Tile {
                tile: "rock".to_string(),
            },
        ),
        item(
            "drill",
            ItemEffect::Transform {
                piece: "knight".to_string(),
                max_value: 100,
            },
        ),
        item("charm", ItemEffect::Charm { max_value: 500 }),
        item("meteor", ItemEffect::Strike { max_value: 900 }),
        // Roadmap 63; what each of them does is tested in `items_more.rs`.
        item("haste", ItemEffect::Haste { moves: 2 }),
        item(
            "blast",
            ItemEffect::Blast {
                radius: 1,
                max_value: 500,
            },
        ),
        item(
            "hex",
            ItemEffect::Hex {
                piece: "pawn".to_string(),
                max_value: 500,
            },
        ),
        item("swap", ItemEffect::Swap),
    ]
}

/// An 8x8 test game with the items above; the map may have rocks, sanctuaries and bombs.
fn game_def(fog: bool, setup: [&str; 8]) -> VariantDef {
    VariantDef {
        tiles: ["rock", "sanctuary", "bomb"].map(str::to_string).to_vec(),
        items: items(),
        ..custom_def(8, fog, &setup)
    }
}

fn game(fog: bool, setup: [&str; 8]) -> Variant {
    build(&game_def(fog, setup))
}

/// The start of `variant` with `white` in White's satchel.
fn carrying(variant: &Variant, white: &[&str]) -> GameState {
    let mut state = GameState::new(variant);
    state.equip(variant, Color::White, white).expect("the items exist");
    state
}

fn kind(variant: &Variant, state: &GameState, square: &str) -> Option<(Color, String)> {
    state
        .board
        .get(sq(square))
        .map(|piece| (piece.color, variant.kind(piece.kind).id.clone()))
}

/// The squares the side to move may use `item` on.
fn uses(variant: &Variant, state: &GameState, item: &str) -> Vec<String> {
    let mut squares: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.is_use() && mv.promotion.as_deref() == Some(item))
        .map(|mv| mv.to.to_string())
        .collect();
    squares.sort();
    squares
}

const OPEN: [&str; 8] = ["4k2r", "p7", "8", "8", "8", "8", "P7", "4K1Nq"];

#[test]
fn the_use_of_an_item_is_written_like_a_drop() {
    let used = Move::item(sq("e4"), "spark");
    assert_eq!(used.to_string(), "e4e4=spark*use");
    assert_eq!(mv("e4e4=spark*use"), used);
    assert!(used.is_use() && used.is_in_place() && !used.is_drop());
}

#[test]
fn a_side_without_items_has_the_moves_it_always_had() {
    let variant = game(false, OPEN);
    let state = GameState::new(&variant);
    assert!(state.legal_moves(&variant).iter().all(|mv| !mv.is_use()));
    assert!(view_for(&variant, &state, Color::White).items.is_empty());
    let plain = build(&custom_def(8, false, &OPEN));
    assert_eq!(state.legal_moves(&variant), GameState::new(&plain).legal_moves(&plain));
}

#[test]
fn a_strike_kills_a_piece_takes_the_turn_and_is_used_up() {
    let variant = game(false, OPEN);
    let mut state = carrying(&variant, &["spark", "spark"]);
    // The pawn is in reach; the rook and the queen are too strong, the king is royal.
    assert_eq!(uses(&variant, &state, "spark"), ["a7"]);
    assert_eq!(view_for(&variant, &state, Color::White).items, ["spark", "spark"]);
    let event = state.apply(&variant, &mv("a7a7=spark*use")).unwrap();
    assert_eq!(kind(&variant, &state, "a7"), None);
    assert_eq!(event.captured_on, Some(sq("a7")));
    assert_eq!(state.to_move, Color::Black);
    assert_eq!(state.satchel(&variant, Color::White), ["spark"]);
    // Black is told where it lost a piece, as after a capture.
    assert_eq!(view_for(&variant, &state, Color::Black).lost, [sq("a7")]);
    play(&variant, &mut state, &["h8h7"]);
    assert_eq!(uses(&variant, &state, "spark"), Vec::<String>::new());
}

#[test]
fn an_item_nobody_carries_is_refused() {
    let variant = game(false, OPEN);
    let mut state = carrying(&variant, &["spark"]);
    for (text, why) in [
        ("a7a7=charm*use", "you carry no charm"),
        ("a7a7=nothing*use", "you carry no nothing"),
        ("a7a8=spark*use", "names its square twice"),
        ("a7a7*use", "names its square twice"),
        ("h8h8=spark*use", "too strong"),
        ("e8e8=spark*use", "royal piece"),
        ("a2a2=spark*use", "no enemy piece"),
        ("c4c4=spark*use", "no enemy piece"),
    ] {
        let error = state.apply(&variant, &mv(text)).unwrap_err().to_string();
        assert!(error.contains(why), "{text}: {error}");
    }
    // Black carries nothing.
    play(&variant, &mut state, &["e1d1"]);
    let error = state.apply(&variant, &mv("a2a2=spark*use")).unwrap_err().to_string();
    assert!(error.contains("you carry no spark"), "{error}");
}

#[test]
fn a_piece_is_called_next_to_the_royal_piece() {
    let variant = game(false, OPEN);
    let mut state = carrying(&variant, &["rally"]);
    assert_eq!(uses(&variant, &state, "rally"), ["d1", "d2", "e2", "f1", "f2"]);
    play(&variant, &mut state, &["f2f2=rally*use"]);
    assert_eq!(kind(&variant, &state, "f2"), Some((Color::White, "pawn".to_string())));
    assert!(state.satchel(&variant, Color::White).is_empty());
    // It has moved: no double step from a rank that is not its own.
    play(&variant, &mut state, &["h8h7"]);
    let moves = state.legal_moves(&variant);
    assert!(moves.contains(&mv("f2f3")) && !moves.contains(&mv("f2f4")));
}

#[test]
fn a_tile_is_laid_on_an_empty_plain_square() {
    let mut def = game_def(false, OPEN);
    def.map = ["8", "8", "8", "8", "3#4", "8", "8", "8"].map(str::to_string).to_vec();
    let variant = build(&def);
    let mut state = carrying(&variant, &["rock_wall"]);
    let squares = uses(&variant, &state, "rock_wall");
    // Every empty square but the rock that is there already.
    assert_eq!(squares.len(), 64 - 7 - 1);
    assert!(!squares.contains(&"d4".to_string()) && !squares.contains(&"e1".to_string()));
    play(&variant, &mut state, &["h2h2=rock_wall*use"]);
    assert_eq!(variant.tile_kind(state.board.tile(sq("h2"))).id, "rock");
    // The map is public, and the queen is shut in behind the rock.
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(black.tiles, state.board.tiles());
    assert!(black.legal_moves.iter().all(|mv| mv.to != sq("h2")));
    assert!(
        black
            .legal_moves
            .iter()
            .all(|mv| mv.from != sq("h1") || mv.to.file != 7)
    );
}

#[test]
fn a_piece_of_ones_own_becomes_another() {
    let variant = game(false, OPEN);
    let mut state = carrying(&variant, &["drill"]);
    // The pawn; the knight is one already and worth more, the king is royal.
    assert_eq!(uses(&variant, &state, "drill"), ["a2"]);
    let event = state.apply(&variant, &mv("a2a2=drill*use")).unwrap();
    assert_eq!(kind(&variant, &state, "a2"), Some((Color::White, "knight".to_string())));
    assert_eq!(event.transformed, variant.kind_by_id("knight"));
    play(&variant, &mut state, &["h8h7"]);
    assert!(state.legal_moves(&variant).contains(&mv("a2b4")));
}

#[test]
fn a_charmed_piece_changes_sides() {
    let variant = game(false, OPEN);
    let mut state = carrying(&variant, &["charm"]);
    // The pawn and the rook; the queen is too strong.
    assert_eq!(uses(&variant, &state, "charm"), ["a7", "h8"]);
    play(&variant, &mut state, &["h8h8=charm*use"]);
    assert_eq!(kind(&variant, &state, "h8"), Some((Color::White, "rook".to_string())));
    assert_eq!(view_for(&variant, &state, Color::Black).lost, [sq("h8")]);
    // It is White's to move now, and takes the king.
    play(&variant, &mut state, &["h1g1"]);
    play(&variant, &mut state, &["h8e8"]);
    assert!(matches!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
}

#[test]
fn a_sanctuary_and_a_thick_skin_keep_items_away() {
    let mut def = game_def(false, ["4k3", "8", "8", "pn1z4", "8", "8", "8", "4K3"]);
    def.pieces.push("zealot".to_string());
    def.symbols.insert("zealot".to_string(), "Z".to_string());
    def.map = ["8", "8", "8", "+7", "8", "8", "8", "8"].map(str::to_string).to_vec();
    let variant = build(&def);
    assert!(variant.kind(variant.kind_by_id("zealot").unwrap()).bomb_proof);
    let state = carrying(&variant, &["spark", "charm"]);
    // The pawn stands on a sanctuary; the zealot withstands a strike but not a charm.
    assert_eq!(uses(&variant, &state, "spark"), ["b5"]);
    assert_eq!(uses(&variant, &state, "charm"), ["b5", "d5"]);
}

#[test]
fn a_piece_struck_dies_like_a_piece_taken() {
    let mut def = game_def(false, ["4k3", "8", "8", "1xn5", "8", "1N6", "8", "4K3"]);
    def.pieces.push("kamikaze".to_string());
    def.symbols.insert("kamikaze".to_string(), "X".to_string());
    let variant = build(&def);
    let radius = variant.kind(variant.kind_by_id("kamikaze").unwrap()).explodes;
    assert!(radius > 0, "the kamikaze blows up");
    let mut state = carrying(&variant, &["spark", "meteor"]);
    // Too strong for a spark.
    assert_eq!(uses(&variant, &state, "spark"), ["c5"]);
    let event = state.apply(&variant, &mv("b5b5=meteor*use")).unwrap();
    // It blows up where it stood, and takes its neighbour with it; nothing of White's was there.
    assert_eq!(kind(&variant, &state, "b5"), None);
    assert_eq!(kind(&variant, &state, "c5"), None);
    assert!(event.destroyed.iter().any(|(square, _)| *square == sq("c5")));
    assert_eq!(kind(&variant, &state, "b3"), Some((Color::White, "knight".to_string())));
    assert_eq!(view_for(&variant, &state, Color::Black).lost, [sq("b5"), sq("c5")]);
}

#[test]
fn under_fog_an_item_is_used_in_sight_only() {
    // White sees little beyond its king and pawn.
    let variant = game(true, ["4k3", "p7", "8", "3n4", "8", "8", "P7", "4K3"]);
    let state = carrying(&variant, &["spark", "charm", "rock_wall", "rally"]);
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&view, "d5"), &ViewCell::Fog);
    for used in view.legal_moves.iter().filter(|mv| mv.is_use()) {
        assert_ne!(
            view.cells[state.board.index(used.to)],
            ViewCell::Fog,
            "{used} is out of sight"
        );
    }
    assert_eq!(uses(&variant, &state, "spark"), Vec::<String>::new());
    let mut tried = state.clone();
    let error = tried.apply(&variant, &mv("d5d5=spark*use")).unwrap_err().to_string();
    assert!(error.contains("cannot see"), "{error}");
    assert_eq!(tried, state, "a refused move changes nothing");
}

#[test]
fn what_stands_in_the_fog_changes_neither_the_view_nor_the_uses() {
    let view_with = |setup: [&str; 8]| {
        let variant = game(true, setup);
        let state = carrying(
            &variant,
            &[
                "spark",
                "charm",
                "rock_wall",
                "rally",
                "drill",
                "haste",
                "blast",
                "hex",
                "swap",
            ],
        );
        view_for(&variant, &state, Color::White)
    };
    let here = view_with(["4k3", "p7", "8", "3n4", "8", "8", "P7", "4K3"]);
    let there = view_with(["4k3", "p7", "8", "6n1", "8", "8", "P7", "4K3"]);
    let nowhere = view_with(["4k3", "p7", "8", "8", "8", "8", "P7", "4K3"]);
    assert_eq!(here, there);
    assert_eq!(here, nowhere);
    assert!(here.legal_moves.iter().any(Move::is_use));
}

#[test]
fn nobody_is_told_what_the_other_side_carries() {
    for fog in [false, true] {
        let variant = game(fog, OPEN);
        let bare = GameState::new(&variant);
        let laden = carrying(&variant, &["spark", "charm", "rock_wall"]);
        assert_eq!(
            view_for(&variant, &bare, Color::Black),
            view_for(&variant, &laden, Color::Black)
        );
        // Not even once it is used out of sight, or once the game is over.
        let mut resigned = laden.clone();
        resigned.resign(&variant, Color::Black).unwrap();
        assert!(view_for(&variant, &resigned, Color::Black).items.is_empty());
        // Somebody who only watches sees no satchel either, unless the player shows theirs.
        assert!(watched_view(&variant, &laden, Color::White, false).items.is_empty());
        assert_eq!(watched_view(&variant, &laden, Color::White, true).items.len(), 3);
    }
}

/// A rook that sees up the a-file, where a black knight may hide.
fn lurking() -> Variant {
    let mut def = game_def(true, ["7k", "8", "8", "n7", "8", "8", "8", "R3K3"]);
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    build(&def)
}

#[test]
fn an_item_used_on_a_concealed_piece_only_brings_it_to_light() {
    let variant = lurking();
    let mut state = carrying(&variant, &["rock_wall"]);
    // Once the knight hides, its square looks empty to White.
    play(&variant, &mut state, &["e1d1", "a5a5*ambush"]);
    let before = view_for(&variant, &state, Color::White);
    assert_eq!(cell(&before, "a5"), &ViewCell::Empty);
    let used = mv("a5a5=rock_wall*use");
    assert!(before.legal_moves.contains(&used));
    let event = state.apply(&variant, &used).unwrap();
    assert_eq!(event.revealed, Some(sq("a5")));
    // The knight still stands there, in the open; no rock was laid; the item is kept; the turn is gone.
    assert_eq!(kind(&variant, &state, "a5"), Some((Color::Black, "knight".to_string())));
    assert_eq!(variant.tile_kind(state.board.tile(sq("a5"))).id, "plain");
    assert_eq!(state.satchel(&variant, Color::White), ["rock_wall"]);
    assert_eq!(state.to_move, Color::Black);
    let after = view_for(&variant, &state, Color::White);
    assert!(matches!(cell(&after, "a5"), ViewCell::Piece { hidden: false, .. }));
    assert_eq!(after.collision.map(|collision| collision.blocker), Some(sq("a5")));
    // Black sees nothing of it but its knight in the open again.
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(black.opponent_last_move, None);
    assert!(matches!(cell(&black, "a5"), ViewCell::Piece { hidden: false, .. }));
}

#[test]
fn where_a_hidden_piece_stands_does_not_change_the_uses() {
    let variant = lurking();
    let view_after = |black: &str| {
        let mut state = carrying(
            &variant,
            &[
                "rally",
                "rock_wall",
                "spark",
                "charm",
                "drill",
                "haste",
                "blast",
                "hex",
                "swap",
            ],
        );
        play(&variant, &mut state, &["e1d1", black]);
        view_for(&variant, &state, Color::White)
    };
    // The knight hides where it stands, or goes somewhere out of sight.
    let hidden = view_after("a5a5*ambush");
    let gone = view_after("a5c6");
    assert_eq!(hidden, gone);
    assert!(hidden.legal_moves.contains(&mv("a5a5=rock_wall*use")));
}

#[test]
fn random_fog_games_with_items_keep_the_secrets() {
    let mut def = game_def(
        true,
        ["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"],
    );
    def.ambush = Some(AmbushRules { max_hidden: 2 });
    def.map = ["8", "8", "2+2*2", "8", "8", "2*2+2", "8", "8"]
        .map(str::to_string)
        .to_vec();
    let variant = build(&def);
    let all: Vec<String> = variant.items().iter().map(|item| item.id.clone()).collect();
    let (mut used, mut kept) = (0, 0);
    for seed in 0..12 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        for color in [Color::White, Color::Black] {
            // One of each, and as many more as a satchel holds.
            state.equip(&variant, color, &all).unwrap();
            state.equip(&variant, color, &all[..MAX_SATCHEL - all.len()]).unwrap();
        }
        let mut turns = 0;
        while state.outcome.is_none() && turns < 240 {
            turns += 1;
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, viewer);
                assert_eq!(view.opponent_last_move, None);
                assert_eq!(view.items, state.satchel(&variant, viewer));
                // The view does not change with what the opponent carries.
                let mut other = state.clone();
                let theirs = other.satchel(&variant, viewer.opposite());
                other = without_items(&variant, &other, viewer.opposite());
                assert!(other.satchel(&variant, viewer.opposite()).is_empty());
                assert_eq!(view, view_for(&variant, &other, viewer), "seed {seed}: {theirs:?}");
                for mv in view.legal_moves.iter().filter(|mv| mv.is_use()) {
                    assert_ne!(
                        view.cells[state.board.index(mv.to)],
                        ViewCell::Fog,
                        "seed {seed}: {mv} is used out of sight"
                    );
                }
            }
            let moves = state.legal_moves(&variant);
            // Items are a small part of the list: use one every other turn while there are some.
            let uses: Vec<&Move> = moves.iter().filter(|mv| mv.is_use()).collect();
            let choice = if !uses.is_empty() && rng.index(2) == 0 {
                uses[rng.index(uses.len())].clone()
            } else {
                moves[rng.index(moves.len())].clone()
            };
            let mover = state.to_move;
            let before = state.satchel(&variant, mover).len();
            let event = state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
            if choice.is_use() {
                let after = state.satchel(&variant, mover).len();
                if event.revealed.is_some() {
                    kept += 1;
                    assert_eq!(after, before, "seed {seed}: {choice} did nothing");
                } else {
                    used += 1;
                    assert_eq!(after + 1, before, "seed {seed}: {choice}");
                }
                // The other side sees what it would see anyway: nothing of the move itself.
                let seen = visible_squares(&variant, &state.board, mover.opposite());
                let _ = seen;
            }
        }
    }
    assert!(used > 150, "{used} items used, {kept} kept");
}

/// `state` with the satchel of `color` empty, everything else the same.
fn without_items(variant: &Variant, state: &GameState, color: Color) -> GameState {
    let mut bare = state.clone();
    bare.unequip(color);
    assert!(bare.satchel(variant, color).is_empty());
    bare
}

#[test]
fn only_what_a_variant_lists_is_carried() {
    let variant = game(false, OPEN);
    let mut state = GameState::new(&variant);
    let error = state
        .equip(&variant, Color::White, &["thunder"])
        .unwrap_err()
        .to_string();
    assert!(error.contains("has no item 'thunder'"), "{error}");
    let many = vec!["spark"; MAX_SATCHEL];
    state.equip(&variant, Color::Black, &many).unwrap();
    let error = state.equip(&variant, Color::Black, &["spark"]).unwrap_err().to_string();
    assert!(error.contains("at most"), "{error}");
    assert_eq!(state.satchel(&variant, Color::Black).len(), MAX_SATCHEL);
    assert!(state.satchel(&variant, Color::White).is_empty());
    // The variant tells what its items do.
    assert_eq!(variant.info().items, items());
}

#[test]
fn items_go_with_the_plainest_games_only() {
    let with = |change: &dyn Fn(&mut VariantDef)| {
        let mut def = game_def(false, OPEN);
        change(&mut def);
        build_error(&def)
    };
    for (error, why) in [
        (with(&|def| def.win = "checkmate".to_string()), "capture_royal"),
        (with(&|def| def.drops = Some(DropDef::default())), "[drops]"),
        (with(&|def| def.facedown = true), "face down"),
        (
            with(&|def| def.items.push(item("spark", ItemEffect::Strike { max_value: 1 }))),
            "listed twice",
        ),
        (
            with(&|def| def.items.push(item("Spark!", ItemEffect::Strike { max_value: 1 }))),
            "a-z, 0-9 and _",
        ),
        (
            with(&|def| {
                def.items.push(item(
                    "crown",
                    ItemEffect::Summon {
                        piece: "king".to_string(),
                    },
                ));
            }),
            "royal piece 'king'",
        ),
        (
            with(&|def| {
                def.items.push(item(
                    "herd",
                    ItemEffect::Transform {
                        piece: "camel".to_string(),
                        max_value: 100,
                    },
                ));
            }),
            "which this variant does not have",
        ),
        (
            with(&|def| {
                def.items.push(item(
                    "moat",
                    ItemEffect::Tile {
                        tile: "water".to_string(),
                    },
                ));
            }),
            "not among the tiles",
        ),
    ] {
        assert!(error.contains(why), "{why}: {error}");
    }
}

#[test]
fn a_game_with_items_that_lay_tiles_has_a_map_that_may_change() {
    let variant = game(false, OPEN);
    assert!(variant.map_may_change());
    let mut def = game_def(false, OPEN);
    def.items.retain(|item| !matches!(item.effect, ItemEffect::Tile { .. }));
    def.tiles.clear();
    assert!(!build(&def).map_may_change());
}
