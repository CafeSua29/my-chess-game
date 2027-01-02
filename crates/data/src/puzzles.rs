//! Puzzles (roadmap 28): positions the side to move wins in a few moves. `chess-cli puzzles` makes
//! the files; the test `every_puzzle_is_solved_by_its_line` plays each of them out.

use std::path::Path;

use chess_core::{CoreError, Move, Variant};
use serde::Deserialize;

use crate::{DataError, invalid, read, toml_files};

/// One position to win.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    /// Stays the same when the files are made again with the same position in them.
    pub id: String,
    /// The variant it is played in.
    pub variant: String,
    /// The position; the side to move solves it.
    pub fen: String,
    /// The solution: the moves of the solver and the best defence, in turns. A turn that ends with
    /// the duck is two of them.
    pub moves: Vec<Move>,
    /// The turns the solver needs, those of its partner with them. Where two teams play the line ends
    /// when nobody can save the king any more (roadmap 48).
    pub mate: u32,
    /// Roadmap 47: the solution does not end the game but wins material or the game in the long run,
    /// and each of its moves is much better than any other. The last move is the solver's too.
    pub gain: bool,
    /// How hard it is, on the scale of players' ratings.
    pub rating: u32,
    /// What it is about: `sacrifice`, `quiet`, `promotion`, `drop`; where something is won also `check`
    /// and `capture`, for the first move; where two teams play `partner`, when the two mate together; in
    /// xiangqi the name of the mate at the end (roadmap 49); `master` for a position of a shipped game
    /// (roadmap 61).
    pub themes: Vec<String>,
    /// The game it was found in, for a position of the shipped games (roadmap 61): who played, and
    /// where.
    pub source: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PuzzleFile {
    variant: String,
    /// The puzzles win something ([`Puzzle::gain`]); otherwise they win the game.
    #[serde(default)]
    gain: bool,
    puzzles: Vec<PuzzleDef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PuzzleDef {
    id: String,
    fen: String,
    moves: String,
    rating: u32,
    #[serde(default)]
    themes: Vec<String>,
    source: Option<String>,
}

/// The themes the app has words for. From `horse_cannon` on they are the mates of xiangqi that have a
/// name (roadmap 49), told by `chess_brain::patterns`.
const THEMES: [&str; 22] = [
    "sacrifice",
    "quiet",
    "promotion",
    "drop",
    "check",
    "capture",
    "partner",
    "master",
    "horse_cannon",
    "double_cannon",
    "smothered",
    "iron_bolt",
    "heaven_earth",
    "double_chariot",
    "trough_horse",
    "corner_horse",
    "angler_horse",
    "high_horse",
    "discovered_horse",
    "two_soldiers",
    "face_to_face",
    "stalemate",
];

/// Every puzzle under `dir`, which may be missing. The positions are not played out here: that
/// takes longer than reading everything else.
pub(crate) fn load(dir: &Path, variants: &[Variant]) -> Result<Vec<Puzzle>, DataError> {
    let mut out: Vec<Puzzle> = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for path in toml_files(dir)? {
        let fail = |message: String| invalid(&path, CoreError::InvalidData(message));
        let file: PuzzleFile = toml::from_str(&read(&path)?).map_err(|error| fail(error.to_string()))?;
        let Some(variant) = variants.iter().find(|variant| variant.id == file.variant) else {
            return Err(fail(format!("unknown variant '{}'", file.variant)));
        };
        // What both sides play from one turn of the solver to the next. The last step wins.
        let round = if variant.duck.is_some() { 4 } else { 2 };
        for def in file.puzzles {
            let moves = def
                .moves
                .split_whitespace()
                .map(Move::parse)
                .collect::<Result<Vec<Move>, CoreError>>()
                .map_err(|error| fail(format!("puzzle '{}': {error}", def.id)))?;
            if moves.len() % round != 1 {
                return Err(fail(format!(
                    "puzzle '{}' does not end with a move of the solver",
                    def.id
                )));
            }
            if let Some(theme) = def.themes.iter().find(|theme| !THEMES.contains(&theme.as_str())) {
                return Err(fail(format!("puzzle '{}' has the unknown theme '{theme}'", def.id)));
            }
            if out.iter().any(|other| other.id == def.id) {
                return Err(fail(format!("two puzzles are called '{}'", def.id)));
            }
            out.push(Puzzle {
                id: def.id,
                variant: file.variant.clone(),
                fen: def.fen,
                mate: u32::try_from(moves.len() / round + 1).unwrap_or(u32::MAX),
                moves,
                gain: file.gain,
                rating: def.rating,
                themes: def.themes,
                source: def.source,
            });
        }
    }
    Ok(out)
}
