//! The files of `data/traits/` (roadmap 52): the races and classes of the pieces.

use std::path::Path;

use chess_core::{MADE_SEPARATOR, PieceDef, TraitAxis, TraitDef};

use crate::{DataError, check_stem, invalid, read, toml_files};

/// How the families begin whose pieces are only played where races and classes do not count: banqi and
/// circular chess.
const APART: [&str; 2] = ["banqi", "circular"];
/// How the families begin that are played on boards of hexagons.
const HEXAGONAL: &str = "hex";

/// Reads every race and class of `dir`, races first, and checks them against the pieces: a piece has
/// one of each, with tiers on the board it is played on, but for those that count nowhere. In a data
/// directory without `traits/` nothing counts them: what the pieces say they are is not looked at, and
/// a mode or an emblem that needs them is refused where it is read.
pub(crate) fn load(dir: &Path, pieces_dir: &Path, pieces: &[PieceDef]) -> Result<Vec<TraitDef>, DataError> {
    let mut traits: Vec<TraitDef> = Vec::new();
    if !dir.is_dir() {
        return Ok(traits);
    }
    for path in toml_files(dir)? {
        let def = TraitDef::from_toml(&read(&path)?).map_err(|error| invalid(&path, error))?;
        check_stem(&path, &def.id)?;
        def.check(pieces).map_err(|error| invalid(&path, error))?;
        traits.push(def);
    }
    traits.sort_by(|a, b| (a.axis, a.order, &a.id).cmp(&(b.axis, b.order, &b.id)));

    for piece in pieces {
        let fail = |message: String| {
            let path = pieces_dir.join(format!("{}.toml", piece.id));
            Err(DataError::Catalog(format!("{}: {message}", path.display())))
        };
        if piece.id.contains(MADE_SEPARATOR) {
            return fail(format!(
                "the id has '{MADE_SEPARATOR}' in it, which is kept for pieces made for one game"
            ));
        }
        let mut axes: Vec<TraitAxis> = Vec::new();
        for id in &piece.traits {
            match traits.iter().find(|def| def.id == *id) {
                Some(def) if piece.family.starts_with(HEXAGONAL) && def.hexagon.is_empty() => {
                    return fail(format!("the trait '{id}' has no [[hexagon]] tiers for this piece"));
                }
                Some(def) => axes.push(def.axis),
                None => return fail(format!("the trait '{id}' is no race or class of data/traits")),
            }
        }
        if APART.iter().any(|family| piece.family.starts_with(family)) {
            if !axes.is_empty() {
                return fail("races and classes do not count on the board of this piece".to_string());
            }
        } else if axes != [TraitAxis::Race, TraitAxis::Class] {
            return fail("it needs traits = [\"<race>\", \"<class>\"]: one of each".to_string());
        }
    }
    Ok(traits)
}
