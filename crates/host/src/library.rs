//! Roadmap 61: the games shipped with the app, `games/<variant>/*.pgn` of the data directory. There
//! are tens of thousands of them, so the files are only cut into games here: who played each comes
//! from its headers, and a game is played through when it is opened.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use chess_data::Catalog;

use crate::protocol::{GameRecord, LibraryHead, RecordTag};
use crate::{records, study};

/// First moves told with each game, enough to name its opening.
const START_MOVES: usize = 20;

/// Where a game lies in the files.
struct Place {
    file: usize,
    from: u64,
    len: usize,
}

/// The files of one kind of chess, and where each game is in them.
struct Shelf {
    files: Vec<PathBuf>,
    places: Vec<Place>,
}

/// The shelves already looked through, by variant.
#[derive(Default)]
pub struct Library {
    shelves: HashMap<String, Shelf>,
}

fn failed(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

/// The files of a variant, in the order of their names; none where it has no games.
fn files_of(catalog: &Catalog, variant: &str) -> Result<Vec<PathBuf>, String> {
    // The id is checked before it becomes part of a path.
    study::variant(catalog, variant)?;
    let dir = catalog.dir().join("games").join(variant);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|error| failed(&dir, &error))? {
        let path = entry.map_err(|error| failed(&dir, &error))?.path();
        if path.extension().is_some_and(|extension| extension == "pgn") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Where the games of `text` begin and end: a header that does not follow another one begins a game.
fn cut(text: &str) -> Vec<(usize, usize)> {
    let mut games = Vec::new();
    let (mut start, mut at, mut in_headers) = (None, 0, false);
    for line in text.split_inclusive('\n') {
        let header = line.trim_start().starts_with('[');
        if header && !in_headers {
            games.extend(start.map(|start| (start, at)));
            start = Some(at);
        }
        if !line.trim().is_empty() {
            in_headers = header;
        }
        at += line.len();
    }
    games.extend(start.map(|start| (start, at)));
    games
}

/// What the lists show of a game: its headers and its first moves. The files hold the main line only,
/// so every word that is no number and no result is a move.
fn head_of(tags: &[RecordTag], moves: &str) -> LibraryHead {
    let tag = |names: &[&str]| {
        let found = tags.iter().find(|tag| names.contains(&tag.name.as_str()));
        found.map(|tag| tag.value.clone()).unwrap_or_default()
    };
    let played: Vec<&str> = moves
        .split_whitespace()
        .filter(|word| !word.ends_with('.') && !matches!(*word, "1-0" | "0-1" | "1/2-1/2" | "*"))
        .collect();
    LibraryHead {
        white: tag(&["White", "Red"]),
        black: tag(&["Black"]),
        event: tag(&["Event"]),
        date: tag(&["Date"]),
        result: tag(&["Result"]),
        moves: u32::try_from(played.len()).unwrap_or(u32::MAX),
        start: played[..played.len().min(START_MOVES)].join(" "),
        white_elo: tag(&["WhiteElo"]).parse().ok(),
        black_elo: tag(&["BlackElo"]).parse().ok(),
    }
}

impl Library {
    /// Every game of `variant`, in the order of the files.
    pub fn heads(&mut self, catalog: &Catalog, variant: &str) -> Result<Vec<LibraryHead>, String> {
        let files = files_of(catalog, variant)?;
        let mut heads = Vec::new();
        let mut places = Vec::new();
        for (file, path) in files.iter().enumerate() {
            let text = fs::read_to_string(path).map_err(|error| failed(path, &error))?;
            for (from, to) in cut(&text) {
                for (tags, moves) in records::games(&text[from..to]) {
                    heads.push(head_of(&tags, &moves));
                    places.push(Place {
                        file,
                        from: from as u64,
                        len: to - from,
                    });
                }
            }
        }
        self.shelves.insert(variant.to_string(), Shelf { files, places });
        Ok(heads)
    }

    /// The game at `index` of `heads`, played through.
    pub fn game(&mut self, catalog: &Catalog, variant: &str, index: u32) -> Result<GameRecord, String> {
        if !self.shelves.contains_key(variant) {
            self.heads(catalog, variant)?;
        }
        let shelf = &self.shelves[variant];
        let place = usize::try_from(index).ok().and_then(|index| shelf.places.get(index));
        let place = place.ok_or_else(|| format!("'{variant}' has no game {index}"))?;
        let path = &shelf.files[place.file];
        let mut bytes = vec![0; place.len];
        let mut file = File::open(path).map_err(|error| failed(path, &error))?;
        file.seek(SeekFrom::Start(place.from))
            .and_then(|_| file.read_exact(&mut bytes))
            .map_err(|error| failed(path, &error))?;
        let text = String::from_utf8(bytes).map_err(|error| format!("{}: {error}", path.display()))?;
        let record = records::read(catalog, &text, variant)?.into_iter().next();
        record.ok_or_else(|| format!("'{variant}' has no game {index}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_cut_where_the_headers_begin() {
        let text = "[Event \"A\"]\n[Red \"Anna\"]\n[Result \"1-0\"]\n\n1. P2-5 M8.7 2. M2.3 1-0\n\n[Event \"B\"]\n[White \"Bea\"]\n[WhiteElo \"2700\"]\n\n1. e4 *\n";
        let games = cut(text);
        assert_eq!(games.len(), 2);
        assert!(text[games[1].0..games[1].1].starts_with("[Event \"B\"]"));
        let heads: Vec<LibraryHead> = games
            .iter()
            .flat_map(|&(from, to)| records::games(&text[from..to]))
            .map(|(tags, moves)| head_of(&tags, &moves))
            .collect();
        assert_eq!((heads[0].white.as_str(), heads[0].moves), ("Anna", 3));
        assert_eq!(
            (heads[0].start.as_str(), heads[0].result.as_str()),
            ("P2-5 M8.7 M2.3", "1-0")
        );
        assert_eq!((heads[1].white.as_str(), heads[1].start.as_str()), ("Bea", "e4"));
        assert_eq!(
            (heads[1].white_elo, heads[1].black_elo, heads[0].white_elo),
            (Some(2700), None, None)
        );
    }
}
