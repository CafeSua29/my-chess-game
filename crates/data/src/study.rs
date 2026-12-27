//! Named openings (`data/openings/*.toml`) and endings to practise (`data/endgames/*.toml`), both of
//! roadmap 47. The lines and positions are played through in the tests, not while loading.

use std::path::Path;

use chess_core::{CoreError, Move, Variant};
use serde::Deserialize;

use crate::{DataError, invalid, read, toml_files};

/// The attacking pieces an ending can be about, in the order they are practised in.
pub const ENDGAME_THEMES: [&str; 12] = [
    "soldier",
    "two_soldiers",
    "horse",
    "cannon",
    "chariot",
    "horse_soldier",
    "cannon_soldier",
    "horse_cannon",
    "two_horses",
    "two_cannons",
    "chariot_horse",
    "chariot_cannon",
];

/// An opening with a name, and a line that shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    pub id: String,
    pub variant: String,
    pub name: String,
    pub name_en: String,
    pub about: String,
    pub about_en: String,
    pub moves: Vec<Move>,
}

/// An ending for the side to move to win or to hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endgame {
    pub id: String,
    pub variant: String,
    /// One of [`ENDGAME_THEMES`].
    pub theme: String,
    /// The side to move wins; otherwise it holds the draw.
    pub win: bool,
    pub fen: String,
    pub rating: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpeningFile {
    variant: String,
    openings: Vec<OpeningDef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpeningDef {
    id: String,
    name: String,
    name_en: String,
    about: String,
    about_en: String,
    moves: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EndgameFile {
    variant: String,
    endgames: Vec<EndgameDef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EndgameDef {
    id: String,
    theme: String,
    goal: String,
    fen: String,
    rating: u32,
}

/// Reads every file of `dir` (which may be missing) and hands it to `add`, whose complaints name the
/// file.
fn each_file<T: for<'a> Deserialize<'a>>(
    dir: &Path,
    mut add: impl FnMut(T) -> Result<(), String>,
) -> Result<(), DataError> {
    if !dir.is_dir() {
        return Ok(());
    }
    for path in toml_files(dir)? {
        toml::from_str(&read(&path)?)
            .map_err(|error| error.to_string())
            .and_then(&mut add)
            .map_err(|message| invalid(&path, CoreError::InvalidData(message)))?;
    }
    Ok(())
}

fn known(variants: &[Variant], id: &str) -> Result<(), String> {
    if variants.iter().any(|variant| variant.id == id) {
        Ok(())
    } else {
        Err(format!("unknown variant '{id}'"))
    }
}

pub(crate) fn openings(dir: &Path, variants: &[Variant]) -> Result<Vec<Opening>, DataError> {
    let mut out: Vec<Opening> = Vec::new();
    each_file(dir, |file: OpeningFile| {
        known(variants, &file.variant)?;
        for def in file.openings {
            let moves = def
                .moves
                .split_whitespace()
                .map(|mv| Move::parse(mv).map_err(|error| format!("opening '{}': {error}", def.id)))
                .collect::<Result<Vec<Move>, String>>()?;
            if moves.is_empty() {
                return Err(format!("opening '{}' has no moves", def.id));
            }
            if out.iter().any(|other| other.id == def.id) {
                return Err(format!("two openings are called '{}'", def.id));
            }
            out.push(Opening {
                id: def.id,
                variant: file.variant.clone(),
                name: def.name,
                name_en: def.name_en,
                about: def.about,
                about_en: def.about_en,
                moves,
            });
        }
        Ok(())
    })?;
    Ok(out)
}

/// By theme, then by rating.
pub(crate) fn endgames(dir: &Path, variants: &[Variant]) -> Result<Vec<Endgame>, DataError> {
    let mut out: Vec<Endgame> = Vec::new();
    each_file(dir, |file: EndgameFile| {
        known(variants, &file.variant)?;
        for def in file.endgames {
            if !ENDGAME_THEMES.contains(&def.theme.as_str()) {
                return Err(format!("ending '{}' has the unknown theme '{}'", def.id, def.theme));
            }
            if out.iter().any(|other| other.id == def.id) {
                return Err(format!("two endings are called '{}'", def.id));
            }
            out.push(Endgame {
                win: match def.goal.as_str() {
                    "win" => true,
                    "draw" => false,
                    goal => return Err(format!("ending '{}' has the unknown goal '{goal}'", def.id)),
                },
                id: def.id,
                variant: file.variant.clone(),
                theme: def.theme,
                fen: def.fen,
                rating: def.rating,
            });
        }
        Ok(())
    })?;
    let place = |theme: &str| ENDGAME_THEMES.iter().position(|other| *other == theme);
    out.sort_by_key(|endgame| (place(&endgame.theme), endgame.rating));
    Ok(out)
}
