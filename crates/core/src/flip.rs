//! Turns the board of a variant left to right. The sea of Cờ Tư Lệnh lay on White's left until
//! roadmap 38; the games saved before that are built on the board as it was
//! ([`crate::Choices::legacy_sea`]).

use crate::error::CoreError;
use crate::players::Geometry;
use crate::types::Square;
use crate::variant::VariantDef;

/// `def` with the first file last: its setup, map and zones. Only for a board of squares for two
/// that names no other square, so that nothing is left where it was unnoticed.
pub fn flipped(def: &VariantDef) -> Result<VariantDef, CoreError> {
    let refuse = |what: &str| {
        Err(CoreError::InvalidData(format!(
            "variant '{}' cannot be turned left to right: {what}",
            def.id
        )))
    };
    if def.geometry != Geometry::Square || def.players.is_some_and(|players| players != 2) {
        return refuse("it is not a board of squares for two");
    }
    if !def.portals.is_empty()
        || !def.one_way_portals.is_empty()
        || def.portal_cycle.is_some()
        || !def.events.is_empty()
        || !def.rosters.is_empty()
        || !def.lineups.is_empty()
        || def.scatter.is_some()
    {
        return refuse("it has portals, events, rosters, lineups or scattered terrain");
    }
    let mut turned = def.clone();
    for row in turned.setup.iter_mut().chain(&mut turned.map) {
        *row = flip_row(row);
    }
    for text in turned.zones.iter_mut().flat_map(|zone| &mut zone.squares) {
        *text = flip_squares(text, def.width)?;
    }
    Ok(turned)
}

/// A row of a setup or a map from its other end. Digits in a row are one number.
fn flip_row(row: &str) -> String {
    let mut cells: Vec<String> = Vec::new();
    let mut in_number = false;
    for c in row.chars() {
        match cells.last_mut() {
            Some(number) if in_number && c.is_ascii_digit() => number.push(c),
            _ => cells.push(c.to_string()),
        }
        in_number = c.is_ascii_digit();
    }
    cells.into_iter().rev().collect()
}

/// `"d6"` or `"a1:b12"`, the corner on the left still first.
fn flip_squares(text: &str, width: u8) -> Result<String, CoreError> {
    let flip = |text: &str| -> Result<Square, CoreError> {
        let square: Square = text.parse()?;
        let file = width
            .checked_sub(square.file + 1)
            .ok_or_else(|| CoreError::InvalidData(format!("{text} is not on the board")))?;
        Ok(Square::new(file, square.rank))
    };
    Ok(match text.split_once(':') {
        None => flip(text)?.to_string(),
        Some((first, second)) => {
            let (a, b) = (flip(first)?, flip(second)?);
            let corner = |file: u8, rank: u8| Square::new(file, rank);
            let low = corner(a.file.min(b.file), a.rank.min(b.rank));
            let high = corner(a.file.max(b.file), a.rank.max(b.rank));
            format!("{low}:{high}")
        }
    })
}
