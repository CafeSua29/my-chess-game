//! Roadmap 57: a bot that carries items uses them by a rule of thumb, and leaves every other turn to
//! the brain it wraps, which never hears of an item.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use chess_brain::{Alchemist, Brain, GreedyBrain, without_items};
use chess_core::{Color, GameState, ItemDef, ItemEffect, Move, PlayerView, Rng, Square, Variant, VariantDef, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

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

/// An 8x8 game of chess pieces won by taking the king, with one item of every kind.
fn game(catalog: &Catalog, fog: bool, setup: [&str; 8]) -> Variant {
    let piece = |piece: &str| piece.to_string();
    let def = VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        width: 8,
        height: 8,
        pieces: ["pawn", "knight", "bishop", "rook", "queen", "king"]
            .map(piece)
            .to_vec(),
        tiles: vec!["rock".to_string()],
        fog,
        win: "capture_royal".to_string(),
        max_plies: 200,
        setup: setup.map(str::to_string).to_vec(),
        items: vec![
            item("rally", ItemEffect::Summon { piece: piece("knight") }),
            item("spark", ItemEffect::Strike { max_value: 150 }),
            item("meteor", ItemEffect::Strike { max_value: 900 }),
            item("charm", ItemEffect::Charm { max_value: 500 }),
            item(
                "crown",
                ItemEffect::Transform {
                    piece: piece("queen"),
                    max_value: 350,
                },
            ),
            item("wall", ItemEffect::Tile { tile: piece("rock") }),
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
                    piece: piece("pawn"),
                    max_value: 900,
                },
            ),
            item("haste", ItemEffect::Haste { moves: 2 }),
            item("swap", ItemEffect::Swap),
        ],
        ..VariantDef::default()
    };
    Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("the test game is valid")
}

fn alchemist(seed: u64) -> Alchemist {
    Alchemist::new(Box::new(GreedyBrain::new(seed)))
}

/// What a bot with `carried` in White's satchel plays at the start of `variant`.
fn choice(variant: &Variant, carried: &[&str]) -> Move {
    let mut state = GameState::new(variant);
    state.equip(variant, Color::White, carried).expect("the items exist");
    let view = view_for(variant, &state, Color::White);
    let mv = alchemist(1).choose_move(variant, &view).expect("a move");
    assert!(view.legal_moves.contains(&mv), "{mv} is a legal move");
    mv
}

fn sq(name: &str) -> Square {
    Square::parse(name).expect("a square")
}

/// Kings far apart, nothing attacked: a queen, a rook and a pawn to strike, a pawn of its own.
const QUIET: [&str; 8] = ["k7", "2q5", "5r2", "p7", "8", "8", "P7", "7K"];

#[test]
fn it_strikes_the_dearest_piece_an_item_reaches() {
    let catalog = catalog();
    let variant = game(&catalog, false, QUIET);
    assert_eq!(choice(&variant, &["meteor"]), Move::item(sq("c7"), "meteor"));
    // A charm that cannot win the queen wins the rook, which counts for more than striking it.
    assert_eq!(choice(&variant, &["charm"]), Move::item(sq("f6"), "charm"));
    assert_eq!(choice(&variant, &["meteor", "charm"]), Move::item(sq("f6"), "charm"));
}

#[test]
fn it_spends_no_item_on_a_pawn_and_lays_no_tile() {
    let catalog = catalog();
    let variant = game(&catalog, false, QUIET);
    // The spark reaches the pawn alone; where a rock helps is more than it knows.
    assert!(!choice(&variant, &["spark", "wall"]).is_use());
}

#[test]
fn it_calls_and_crowns_at_once() {
    let catalog = catalog();
    let variant = game(&catalog, false, QUIET);
    let called = choice(&variant, &["rally"]);
    assert!(
        called.is_use() && called.promotion.as_deref() == Some("rally"),
        "{called}"
    );
    assert_eq!(choice(&variant, &["crown"]), Move::item(sq("a2"), "crown"));
}

#[test]
fn it_blasts_where_most_of_the_enemy_dies_and_little_of_its_own() {
    let catalog = catalog();
    // Two knights a square apart, and a knight of its own right under the square between them.
    let variant = game(&catalog, false, ["k7", "8", "8", "2n1n3", "8", "3N4", "8", "7K"]);
    let blast = choice(&variant, &["blast"]);
    assert!(blast.is_use(), "{blast}");
    let apart = |name: &str| variant.apart(blast.to, sq(name));
    assert!(apart("c5") <= 1 && apart("e5") <= 1 && apart("d3") > 1, "{blast}");
    // One knight alone is not worth its own.
    let even = game(&catalog, false, ["k7", "8", "8", "8", "2n5", "2N5", "8", "7K"]);
    let blast = choice(&even, &["blast"]);
    assert!(!blast.is_use() || even.apart(blast.to, sq("c3")) > 1, "{blast}");
}

#[test]
fn it_hexes_the_dearest_piece_and_leaves_what_it_cannot_judge() {
    let catalog = catalog();
    let variant = game(&catalog, false, QUIET);
    assert_eq!(choice(&variant, &["hex"]), Move::item(sq("c7"), "hex"));
    // Which moves to make in a row, which pieces to change places: more than it knows.
    assert!(!choice(&variant, &["haste", "swap"]).is_use());
}

#[test]
fn a_king_in_danger_or_within_reach_comes_before_any_item() {
    let catalog = catalog();
    // The rook on h8 attacks the king on h1.
    let attacked = game(&catalog, false, ["k6r", "8", "2q5", "8", "8", "8", "P7", "7K"]);
    assert!(!choice(&attacked, &["meteor", "rally"]).is_use());
    // The rook on a1 takes the king on a8.
    let winning = game(&catalog, false, ["k7", "8", "2q5", "8", "8", "8", "7P", "R6K"]);
    assert_eq!(choice(&winning, &["meteor"]), Move::parse("a1a8").expect("a move"));
}

/// A brain that fails the test when it is shown an item, and plays its first legal move.
struct Blind {
    asked: Arc<AtomicUsize>,
}

impl Brain for Blind {
    fn id(&self) -> &'static str {
        "blind"
    }

    fn choose_move(&mut self, _variant: &Variant, view: &PlayerView) -> Option<Move> {
        assert!(view.items.is_empty(), "the brain inside is shown no item");
        assert!(view.legal_moves.iter().all(|mv| !mv.is_use()));
        self.asked.fetch_add(1, Ordering::Relaxed);
        view.legal_moves.first().cloned()
    }

    fn observe(&mut self, _variant: &Variant, view: &PlayerView, played: &Move) {
        assert!(view.items.is_empty() && !played.is_use());
    }
}

#[test]
fn the_brain_inside_never_hears_of_an_item() {
    let catalog = catalog();
    let variant = game(&catalog, false, QUIET);
    let mut state = GameState::new(&variant);
    state
        .equip(&variant, Color::White, &["spark", "wall", "meteor"])
        .expect("the items exist");
    let asked = Arc::new(AtomicUsize::new(0));
    let mut brain = Alchemist::new(Box::new(Blind { asked: asked.clone() }));
    assert!(brain.uses_items());
    let view = view_for(&variant, &state, Color::White);
    let used = brain.choose_move(&variant, &view).expect("a move");
    assert!(used.is_use());
    brain.observe(&variant, &view, &used);
    assert_eq!(asked.load(Ordering::Relaxed), 0);
    state.apply(&variant, &used).expect("the item is used");
    state
        .apply(&variant, &Move::parse("a8b8").expect("a move"))
        .expect("Black moves");
    let view = view_for(&variant, &state, Color::White);
    let moved = brain.choose_move(&variant, &view).expect("a move");
    assert!(!moved.is_use());
    brain.observe(&variant, &view, &moved);
    assert_eq!(asked.load(Ordering::Relaxed), 1);
    // What is left of a view without its items is the view of a game that has none.
    assert_eq!(without_items(&view).cells, view.cells);
}

#[test]
fn whole_games_in_the_fog_are_played_with_legal_moves_only() {
    let catalog = catalog();
    let start = ["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"];
    let variant = game(&catalog, true, start);
    let mut used = 0;
    for seed in 0..12u64 {
        let mut state = GameState::new(&variant);
        for color in [Color::White, Color::Black] {
            state
                .equip(
                    &variant,
                    color,
                    &[
                        "meteor", "charm", "rally", "crown", "spark", "blast", "hex", "haste", "swap",
                    ],
                )
                .expect("the items exist");
        }
        let mut brains = [alchemist(seed), alchemist(seed + 100)];
        let mut rng = Rng::new(seed);
        while state.outcome.is_none() {
            let color = state.to_move;
            let view = view_for(&variant, &state, color);
            // Now and then a random move, so that the games differ and pieces come into sight.
            let mv = if rng.index(4) == 0 {
                view.legal_moves[rng.index(view.legal_moves.len())].clone()
            } else {
                brains[color.index()].choose_move(&variant, &view).expect("a move")
            };
            assert!(
                view.legal_moves.contains(&mv),
                "seed {seed}: {mv} is legal for {color:?}"
            );
            used += usize::from(mv.is_use());
            state
                .apply(&variant, &mv)
                .unwrap_or_else(|error| panic!("seed {seed}: {mv} was refused: {error}"));
        }
    }
    assert!(used >= 12, "{used} items used in twelve games");
}
