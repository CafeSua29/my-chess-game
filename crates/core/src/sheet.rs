//! The piece library (roadmap 13): what one piece of the catalog is and where it moves.
//!
//! A piece file only makes sense inside a variant, so [`piece_card`] and [`piece_sheet`] build a
//! small one around it: the piece, every piece it refers to (promotions, what it turns into,
//! leaves behind or grants), the tiles it lays, and two royal anchors so that the variant is
//! valid. Zone limits (the palace, the river) belong to variants and are dropped here: the UI
//! states them in words from [`RuleInfo`](crate::RuleInfo).
//!
//! The diagram asks the move generator, never re-implements it: the piece stands in the middle of
//! an empty board and every square is tried with an enemy target on it, then with a screen in
//! front of it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::board::{Board, KindId, Piece};
use crate::error::CoreError;
use crate::movegen;
use crate::piece::PieceDef;
use crate::tile::{TileDef, TileInfo};
use crate::types::{Color, Square};
use crate::variant::{PieceInfo, Variant, VariantDef};

/// Smallest edge of the diagram board; the piece stands in its middle. Pieces that leap further
/// get a larger board, up to the largest one.
pub const SHEET_SIZE: u8 = 9;

const ANCHOR: &str = "sheet_anchor";
const TARGET: &str = "sheet_target";

/// A piece of the catalog as the library lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PieceCard {
    pub info: PieceInfo,
    /// The pieces its own fields name (promotions, `becomes`, `leaves`, `grants`...).
    pub related: Vec<PieceInfo>,
    /// The tiles it lays (`leaves_tile`).
    pub tiles: Vec<TileInfo>,
}

/// Where one piece moves, on an empty `size` x `size` board with the piece (White, moving up) on
/// `origin`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PieceSheet {
    pub card: PieceCard,
    pub size: u8,
    pub origin: Square,
    /// Empty squares it may move to.
    pub moves: Vec<Square>,
    /// Empty squares it may move to only while it has never moved.
    pub first_moves: Vec<Square>,
    /// Squares where it takes an enemy piece standing there.
    pub captures: Vec<Square>,
    /// Empty squares it reaches only over a piece in the way (one square short of the target).
    pub screen_moves: Vec<Square>,
    /// Enemy pieces it takes only over a piece in the way.
    pub screen_captures: Vec<Square>,
    /// Squares a capture lands on when it is not the square of the piece taken (a jump over it).
    pub landings: Vec<Square>,
}

/// The library card of the piece `id`.
pub fn piece_card(pieces: &[PieceDef], tiles: &[TileDef], id: &str) -> Result<PieceCard, CoreError> {
    let (variant, kind) = sheet_variant(pieces, tiles, id)?;
    Ok(card_of(&variant, kind, pieces))
}

/// The library card of the piece `id` and its movement diagram.
pub fn piece_sheet(pieces: &[PieceDef], tiles: &[TileDef], id: &str) -> Result<PieceSheet, CoreError> {
    let (variant, kind) = sheet_variant(pieces, tiles, id)?;
    let card = card_of(&variant, kind, pieces);
    let size = variant.width;
    let origin = Square::new(size / 2, size / 2);
    let mover = |moved: bool| Piece {
        moved,
        ..Piece::new(Color::White, kind)
    };
    let target = variant
        .kind_by_id(TARGET)
        .ok_or_else(|| CoreError::InvalidData("the sheet variant lost its target piece".to_string()))?;

    let reach = |board: &Board| -> Vec<Square> {
        movegen::moves_from(&variant, board, origin)
            .into_iter()
            .filter(|mv| mv.action.is_none())
            .map(|mv| mv.to)
            .collect()
    };
    // Every capture of the piece on `origin` that takes the piece on `victim`, by landing square.
    let takes = |board: &Board, victim: Square| -> Vec<Square> {
        let mut landings = Vec::new();
        for mv in movegen::moves_from(&variant, board, origin) {
            if mv.action.is_some() || landings.contains(&mv.to) {
                continue;
            }
            let mut after = board.clone();
            if let Ok(Some(_)) = movegen::play(&variant, &mut after, &mv)
                && after.get(victim).is_none_or(|piece| piece.color == Color::White)
            {
                landings.push(mv.to);
            }
        }
        landings
    };

    let mut empty = Board::empty(size, size);
    empty.set(origin, Some(mover(true)));
    let moves = unique(reach(&empty));
    let mut fresh = Board::empty(size, size);
    fresh.set(origin, Some(mover(false)));
    let first_moves: Vec<Square> = unique(reach(&fresh))
        .into_iter()
        .filter(|square| !moves.contains(square))
        .collect();

    let mut sheet = PieceSheet {
        card,
        size,
        origin,
        moves,
        first_moves,
        captures: Vec::new(),
        screen_moves: Vec::new(),
        screen_captures: Vec::new(),
        landings: Vec::new(),
    };
    for square in empty.squares() {
        if square == origin {
            continue;
        }
        let mut board = empty.clone();
        board.set(square, Some(Piece::new(Color::Black, target)));
        let landings = takes(&board, square);
        if !landings.is_empty() {
            sheet.captures.push(square);
            for landing in landings {
                if landing != square && !sheet.landings.contains(&landing) {
                    sheet.landings.push(landing);
                }
            }
            continue;
        }
        // A screen one step short of the square, on the line from the piece.
        let Some(screen) = step_back(origin, square) else {
            continue;
        };
        board.set(screen, Some(Piece::new(Color::White, target)));
        if !takes(&board, square).is_empty() {
            sheet.screen_captures.push(square);
        }
        if !sheet.moves.contains(&square) && !sheet.first_moves.contains(&square) {
            let mut screened = empty.clone();
            screened.set(screen, Some(Piece::new(Color::White, target)));
            if reach(&screened).contains(&square) {
                sheet.screen_moves.push(square);
            }
        }
    }
    Ok(sheet)
}

fn unique(mut squares: Vec<Square>) -> Vec<Square> {
    squares.sort();
    squares.dedup();
    squares
}

/// The square one step from `to` back towards `from` along the shortest whole step between them,
/// when that is not `from` itself.
fn step_back(from: Square, to: Square) -> Option<Square> {
    let dx = i16::from(to.file) - i16::from(from.file);
    let dy = i16::from(to.rank) - i16::from(from.rank);
    let divisor = gcd(dx.unsigned_abs(), dy.unsigned_abs());
    if divisor < 2 {
        return None;
    }
    let divisor = i16::try_from(divisor).ok()?;
    let (sx, sy) = (dx / divisor, dy / divisor);
    let file = u8::try_from(i16::from(to.file) - sx).ok()?;
    let rank = u8::try_from(i16::from(to.rank) - sy).ok()?;
    Some(Square::new(file, rank))
}

fn gcd(a: u16, b: u16) -> u16 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn card_of(variant: &Variant, kind: KindId, defs: &[PieceDef]) -> PieceCard {
    let info = variant.info();
    let own = variant.kind(kind).id.clone();
    let mut card_info = None;
    let mut related = Vec::new();
    for mut piece in info.pieces {
        // The zones were dropped to build the variant; the words still name them.
        if let Some(def) = defs.iter().find(|def| def.id == piece.id) {
            piece.promotes_in.clone_from(&def.promotes_in);
            for (rule, original) in piece.moves.iter_mut().zip(&def.moves) {
                rule.from_zone.clone_from(&original.from_zone);
                rule.to_zone.clone_from(&original.to_zone);
            }
        }
        if piece.id == own {
            card_info = Some(piece);
        } else if piece.id != ANCHOR && piece.id != TARGET {
            related.push(piece);
        }
    }
    PieceCard {
        info: card_info.unwrap_or_else(|| panic!("the sheet variant has the piece '{own}'")),
        related,
        tiles: info.tiles.into_iter().skip(1).collect(),
    }
}

/// The small variant built around the piece `id`, and the kind of that piece in it.
fn sheet_variant(pieces: &[PieceDef], tiles: &[TileDef], id: &str) -> Result<(Variant, KindId), CoreError> {
    let find = |id: &str| pieces.iter().find(|piece| piece.id == id);
    let root = find(id).ok_or_else(|| CoreError::InvalidData(format!("unknown piece '{id}'")))?;

    // The piece and everything it names, in the order met.
    let mut chosen: Vec<PieceDef> = Vec::new();
    let mut queue: Vec<&PieceDef> = vec![root];
    while let Some(piece) = queue.pop() {
        if chosen.iter().any(|other| other.id == piece.id) {
            continue;
        }
        let mut names: Vec<&str> = piece.promotes_to.iter().map(String::as_str).collect();
        names.extend(
            [
                &piece.becomes,
                &piece.promotes_on_capture,
                &piece.leaves,
                &piece.grants,
                &piece.hero,
            ]
            .into_iter()
            .filter(|name| !name.is_empty())
            .map(String::as_str),
        );
        for name in names {
            let other = find(name).ok_or_else(|| {
                CoreError::InvalidData(format!("piece '{}' names the unknown piece '{name}'", piece.id))
            })?;
            queue.push(other);
        }
        // Zones belong to variants: the diagram shows the moves as if every zone allowed them.
        let mut copy = piece.clone();
        copy.promotes_in.clear();
        copy.en_passant_from.clear();
        for rule in &mut copy.moves {
            rule.from_zone.clear();
            rule.to_zone.clear();
        }
        chosen.push(copy);
    }
    let tile_ids: Vec<String> = chosen
        .iter()
        .filter(|piece| !piece.leaves_tile.is_empty())
        .map(|piece| piece.leaves_tile.clone())
        .fold(Vec::new(), |mut ids, tile| {
            if !ids.contains(&tile) {
                ids.push(tile);
            }
            ids
        });

    let helper = |name: &str, royal: bool| -> Result<PieceDef, CoreError> {
        PieceDef::from_toml(&format!(
            "id = \"{name}\"\nname = \"{name}\"\nsymbol = \"Z\"\nvalue = 100\nroyal = {royal}\nimmobile = true\n"
        ))
    };
    chosen.push(helper(ANCHOR, true)?);
    // A target for every rule, also for those that only take some pieces: the words say which.
    let mut target = helper(TARGET, false)?;
    for tag in root.moves.iter().flat_map(|rule| &rule.targets) {
        if !target.tags.contains(tag) {
            target.tags.push(tag.clone());
        }
    }
    chosen.push(target);

    // Every piece gets its own letter: the pieces named here may share symbols.
    let letters: Vec<char> = ('A'..='Z').collect();
    // Room for the longest vector of the piece on both sides of it, and one square more.
    let longest = chosen
        .iter()
        .filter(|piece| piece.id == id)
        .flat_map(|piece| piece.moves.iter())
        .flat_map(|rule| rule.vectors.iter())
        .map(|&[f, r]| f.unsigned_abs().max(r.unsigned_abs()))
        .max()
        .unwrap_or(1);
    // One free square beyond the longest leap on each side; SHEET_SIZE <= MAX_BOARD_SIZE - 1.
    let size = longest
        .max(3)
        .saturating_add(1)
        .saturating_mul(2)
        .saturating_add(1)
        .clamp(SHEET_SIZE, crate::types::MAX_BOARD_SIZE - 1);
    if chosen.len() > letters.len() {
        return Err(CoreError::InvalidData(format!(
            "piece '{id}' names too many other pieces for its library page"
        )));
    }
    let symbols: BTreeMap<String, String> = chosen
        .iter()
        .zip(&letters)
        .map(|(piece, letter)| (piece.id.clone(), letter.to_string()))
        .collect();
    let anchor_letter = letters[chosen.len() - 2];
    let mut setup: Vec<String> = (0..size).map(|_| size.to_string()).collect();
    setup[0] = format!("{}{}", size - 1, anchor_letter.to_ascii_lowercase());
    setup[usize::from(size) - 1] = format!("{anchor_letter}{}", size - 1);

    let def = VariantDef {
        id: format!("sheet-{}", id.replace('_', "-")),
        name: root.name.clone(),
        description: String::new(),
        width: size,
        height: size,
        pieces: chosen.iter().map(|piece| piece.id.clone()).collect(),
        // Tiles a piece lays may conceal, which needs fog; the diagram does not look at it.
        fog: true,
        win: "capture_royal".to_string(),
        max_plies: 0,
        setup,
        symbols,
        tiles: tile_ids,
        ..VariantDef::default()
    };
    let variant = Variant::build(&def, &chosen, tiles)?;
    let kind = variant
        .kind_by_id(id)
        .ok_or_else(|| CoreError::InvalidData(format!("the sheet variant lost the piece '{id}'")))?;
    Ok((variant, kind))
}
