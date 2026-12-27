//! Shared by the tests of chess-fsf: the catalog and variants built to try every piece.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use chess_core::{PieceDef, Variant, VariantDef, ZoneDef};
use chess_data::Catalog;
use chess_fsf::fsf_variant;

pub fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// The catalog variants that Fairy-Stockfish plays: no fog, ambush or map, at most 12x10. Janggi is
/// the engine's own.
pub const SUPPORTED: [&str; 20] = [
    "antichess",
    "bughouse",
    "capablanca",
    "courier",
    "crazyhouse",
    "extinction",
    "hill",
    "horde",
    "janggi",
    "knightmate",
    "makruk",
    "minishogi",
    "open",
    "racing-kings",
    "shatranj",
    "shogi",
    "shogi-lite",
    "standard",
    "three-check",
    "xiangqi",
];

pub const WIDTH: u8 = 12;
pub const HEIGHT: u8 = 10;

/// The zones the pieces refer to, laid out on a 12x10 board.
fn zones() -> Vec<ZoneDef> {
    [
        ("promotion_zone", "a8:l10"),
        ("palace", "e1:g3"),
        ("home_side", "a1:l5"),
        ("far_side", "a6:l10"),
        ("home", "a1:l5"),
        ("far", "a6:l10"),
        ("ford", "f1:f10"),
        ("palace_lines", "e1 g1 f2 e3 g3"),
        ("far_line", "a10:l10"),
        ("camp", "a1:l2"),
        ("second", "a2:l2"),
    ]
    .into_iter()
    .map(|(id, squares)| ZoneDef {
        id: id.to_string(),
        squares: squares.split(' ').map(str::to_string).collect(),
        shared: false,
    })
    .collect()
}

fn piece<'a>(catalog: &'a Catalog, id: &str) -> &'a PieceDef {
    catalog
        .pieces()
        .iter()
        .find(|piece| piece.id == id)
        .unwrap_or_else(|| panic!("no piece {id}"))
}

/// Letters for every piece but the royal one, which keeps `K`.
const LETTERS: &str = "ABCDEFGHIJLMNOPQRSTUVWXYZ";

/// A 12x10 variant with `royal` (one per side, on f1 and f10) and `others`, each once per side:
/// White's on ranks 1 and 2 from the a-file on, Black's on the mirror squares.
pub fn trial_variant(catalog: &Catalog, id: &str, royal: &str, others: &[&str], win: &str) -> Variant {
    let mut symbols = BTreeMap::new();
    symbols.insert(royal.to_string(), "K".to_string());
    let mut letters = LETTERS.chars();
    let mut pieces = vec![royal.to_string()];
    for &other in others {
        symbols.insert(
            other.to_string(),
            letters.next().expect("at most 25 pieces").to_string(),
        );
        pieces.push(other.to_string());
    }
    // Pieces the others turn into have to be part of the variant too.
    let mut index = 1;
    while index < pieces.len() {
        let def = piece(catalog, &pieces[index]);
        let mut targets = def.promotes_to.clone();
        targets.extend(
            [
                def.becomes.clone(),
                def.promotes_on_capture.clone(),
                def.leaves.clone(),
                def.grants.clone(),
                def.hero.clone(),
            ]
            .into_iter()
            .filter(|t| !t.is_empty()),
        );
        for target in targets {
            if !pieces.contains(&target) {
                symbols.insert(target.clone(), letters.next().expect("at most 25 pieces").to_string());
                pieces.push(target);
            }
        }
        index += 1;
    }
    // Squares of rank 1 then rank 2, skipping f1 for the royal piece.
    let mut squares: Vec<(u8, u8)> = (0..WIDTH).filter(|&file| file != 5).map(|file| (file, 0)).collect();
    squares.extend((0..WIDTH).map(|file| (file, 1)));
    let mut white = vec![vec!['.'; usize::from(WIDTH)]; 2];
    white[0][5] = 'K';
    for (&other, &(file, rank)) in others.iter().zip(&squares) {
        white[usize::from(rank)][usize::from(file)] = symbols[other].chars().next().expect("one letter");
    }
    let row = |cells: &[char], black: bool| -> String {
        let mut text = String::new();
        let mut empty = 0;
        for &cell in cells {
            if cell == '.' {
                empty += 1;
                continue;
            }
            if empty > 0 {
                text.push_str(&empty.to_string());
                empty = 0;
            }
            text.push(if black { cell.to_ascii_lowercase() } else { cell });
        }
        if empty > 0 {
            text.push_str(&empty.to_string());
        }
        text
    };
    let mut setup = vec![row(&white[0], true), row(&white[1], true)];
    for _ in 0..HEIGHT - 4 {
        setup.push(WIDTH.to_string());
    }
    setup.push(row(&white[1], false));
    setup.push(row(&white[0], false));
    // Tiles the pieces leave behind have to be part of the variant too; a forest and a stealthy
    // piece need fog.
    let mut tiles: Vec<String> = Vec::new();
    for id in &pieces {
        let leaves = &piece(catalog, id).leaves_tile;
        if !leaves.is_empty() && !tiles.contains(leaves) {
            tiles.push(leaves.clone());
        }
    }
    let fog = catalog
        .tiles()
        .iter()
        .any(|tile| tile.conceals && tiles.contains(&tile.id))
        || pieces.iter().any(|id| piece(catalog, id).needs_fog());
    let def = VariantDef {
        id: id.to_string(),
        name: id.to_string(),
        description: "Thử quân cho Fairy-Stockfish.".to_string(),
        width: WIDTH,
        height: HEIGHT,
        pieces,
        tiles,
        fog,
        win: win.to_string(),
        max_plies: 300,
        setup,
        symbols,
        zones: zones(),
        ..VariantDef::default()
    };
    Variant::build(&def, catalog.pieces(), catalog.tiles()).unwrap_or_else(|error| panic!("{id}: {error}"))
}

/// A variant with `id` alone: as the royal piece under checkmate when it is royal, else beside the
/// king under capture_royal.
pub fn solo_variant(catalog: &Catalog, id: &str) -> Variant {
    // Combined arms only go with capture_royal, and not with a king that castles.
    if piece(catalog, id).combined_arms().is_some() {
        return if piece(catalog, id).royal {
            trial_variant(catalog, "solo", id, &[], "capture_royal")
        } else {
            trial_variant(catalog, "solo", "shah", &[id], "capture_royal")
        };
    }
    if piece(catalog, id).royal {
        trial_variant(catalog, "solo", id, &[], "checkmate")
    } else {
        trial_variant(catalog, "solo", "king", &[id], "capture_royal")
    }
}

/// Ids of the catalog pieces that Fairy-Stockfish can play, alone beside a royal piece.
pub fn representable(catalog: &Catalog) -> Vec<String> {
    catalog
        .pieces()
        .iter()
        .filter(|piece| fsf_variant(&solo_variant(catalog, &piece.id)).is_ok())
        .map(|piece| piece.id.clone())
        .collect()
}

/// Variants that together hold every representable piece that neither is royal nor promotes,
/// twelve per variant, under capture_royal. The royal piece is the shah, which does not castle:
/// the castling check of Fairy-Stockfish 14 (`check_standard_castling`) crashes when a side has
/// a single rook, and castling is covered by the chess variants of the catalog.
pub fn coverage_variants(catalog: &Catalog) -> Vec<Variant> {
    let ids: Vec<String> = representable(catalog)
        .into_iter()
        .filter(|id| {
            let piece = piece(catalog, id);
            !piece.royal && piece.promotes_to.is_empty()
        })
        .collect();
    // One soldier-like piece per variant at most: the engine has a single soldier type.
    ids.chunks(12)
        .enumerate()
        .map(|(index, chunk)| {
            let others: Vec<&str> = chunk.iter().map(String::as_str).collect();
            trial_variant(catalog, &format!("cover-{index}"), "shah", &others, "capture_royal")
        })
        .collect()
}
