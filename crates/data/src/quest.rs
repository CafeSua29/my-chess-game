//! The files of `data/quest/` (roadmap 51): the modes of a run, its warbands, relics, potions,
//! gear, events, foes and arenas.

use std::path::Path;

use chess_core::{PieceDef, TileDef};
use chess_quest::QuestData;

use crate::{DataError, Puzzle, read, toml_files};

/// Reads every file of `dir` and checks it against the pieces and tiles of the game. A data
/// directory without `quest/` has no runs.
pub(crate) fn load(dir: &Path, pieces: &[PieceDef], tiles: &[TileDef]) -> Result<QuestData, DataError> {
    if !dir.is_dir() {
        return Ok(QuestData::default());
    }
    let mut files: Vec<(String, String)> = Vec::new();
    for path in toml_files(dir)? {
        files.push((path.display().to_string(), read(&path)?));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    QuestData::from_toml(&files, pieces, tiles).map_err(DataError::Catalog)
}

/// The puzzles of the way are drawn by variant (roadmap 63): each variant named must have some.
pub(crate) fn check_puzzles(quest: &QuestData, puzzles: &[Puzzle]) -> Result<(), String> {
    let Some(rules) = &quest.puzzles else {
        return Ok(());
    };
    match rules
        .variants
        .iter()
        .find(|variant| !puzzles.iter().any(|puzzle| puzzle.variant == **variant))
    {
        Some(bare) => Err(format!("[puzzles] names the variant '{bare}', which has no puzzle")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_puzzles_of_the_way_must_exist() {
        let rules = |variants: &[&str]| chess_quest::PuzzleRules {
            variants: variants.iter().map(|id| id.to_string()).collect(),
            rating: 600,
            per_step: 40,
            most: 1800,
            tries: 1,
            gold: 20,
            loot: None,
        };
        let puzzle = Puzzle {
            id: "one".to_string(),
            variant: "standard".to_string(),
            fen: String::new(),
            moves: Vec::new(),
            mate: 1,
            gain: false,
            rating: 600,
            themes: Vec::new(),
            source: None,
        };
        let mut quest = QuestData::default();
        assert_eq!(
            check_puzzles(&quest, &[]),
            Ok(()),
            "no puzzles on the way, nothing to have"
        );
        quest.puzzles = Some(rules(&["standard"]));
        assert_eq!(check_puzzles(&quest, std::slice::from_ref(&puzzle)), Ok(()));
        quest.puzzles = Some(rules(&["standard", "shogi"]));
        let error = check_puzzles(&quest, &[puzzle]).expect_err("shogi has none");
        assert!(error.contains("'shogi'"), "{error}");
    }
}
