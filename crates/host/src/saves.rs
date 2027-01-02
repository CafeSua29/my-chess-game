//! Saved games played on this computer. A save is a JSON file in the host's save folder (`--saves`): the
//! setup of the game and every move, so loading replays the game from the start. The file holds
//! the whole game, the hidden moves of the bot included: it stays on the player's disk and is never
//! sent to the UI, which only gets [`SaveInfo`] and the replayed game's views.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chess_core::{ARRANGE_ACTION, Choices, Color, Outcome};
use serde::{Deserialize, Serialize};

use crate::protocol::{BotSeat, GameOrigin, RoomOdds, SaveInfo, TimeControl};
use crate::series::Series;

/// Written in every save, so that a stray JSON file is not taken for one.
pub const FORMAT: &str = "fog-chess-save";
/// Version of the save format. A save of a newer version is refused with a clear message. Version 2
/// (roadmap 24): several people, a bot per seat, a clock per player, and who left the game when.
/// Version 3 (roadmap 27): a game of a match. Version 4 (roadmap 28): what was chosen before the game.
/// Version 5 (roadmap 32): castling as in Chess960. Version 6 (roadmap 33): under fog, ambush or
/// forests the games of a board of another game keep its ways to set the pieces out and its points.
/// Version 7 (roadmap 34): the map is drawn anywhere instead of mirrored. Version 8 (roadmap 35): a
/// hexagon for two is won as its mode says, blasts there are measured in cells, and a game is drawn
/// once nobody can mate; games of online rooms. Version 9 (roadmap 38): the sea of Cờ Tư Lệnh is on
/// White's right instead of the left. Version 10 (roadmap 39): no drawn army can take a king with the
/// first move. Version 11 (roadmap 40): pieces with ways of their own are drawn for the board of Cờ
/// Tư Lệnh too. Version 12 (roadmap 43): every piece is drawn for round boards. Version 13 (roadmap
/// 45): pieces given away, games between bots, clocks with a delay, byoyomi or odds. Version 14 (roadmap
/// 46): what the people of a room give each other. Version 15 (roadmap 50): the mode with ambush is won
/// by checkmate.
pub const VERSION: u32 = 15;
/// The file the host keeps the unfinished game on this computer in, by itself (roadmap 45).
pub const AUTOSAVE: &str = "autosave.json";
/// Longest name of a save, in characters.
pub const MAX_NAME: usize = 80;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveFile {
    pub format: String,
    pub version: u32,
    pub name: String,
    /// Seconds since 1970-01-01 UTC.
    pub saved_at: u64,
    pub variant: String,
    /// Set for a game of a mode on a board (roadmap 14): the variant is composed again from them
    /// and `seed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<String>,
    /// The person at the screen.
    pub human: Color,
    /// Every person, when there are several (version 2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<Color>,
    /// Only bots play, watched from the side of `human` (version 13).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub watched: bool,
    pub bot: String,
    pub level: u32,
    /// Seats whose bot is not `bot` at `level` (version 2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bots: Vec<BotSeat>,
    pub seed: u32,
    /// What its pieces face down were dealt from, when that is not `seed` (roadmap 44): only in a game
    /// of a room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deal: Option<u32>,
    /// What was chosen before the game (version 4, roadmap 28): the bans, the exact armies, the
    /// position; and that its portals are drawn the way they were before that version.
    #[serde(default, skip_serializing_if = "Choices::is_empty")]
    pub prepared: Choices,
    /// The position an imported game started from (roadmap 17).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fen: Option<String>,
    /// The match this is a game of (version 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<Series>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<SavedClock>,
    /// Every move of every side, in the text form of `Move` ("e2e4", "e7e8=queen", "d1d1*ambush"),
    /// and since version 2 who left the game in between ("resign:Red", "timeout:White").
    pub moves: Vec<String>,
    /// How the game ended, when it did: needed for endings that are not moves (resignation, time).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<Outcome>,
    /// Who played it, when it is a game of an online room (version 8): `human` is its creator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<SavedRoom>,
}

/// The people of a saved game of an online room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedRoom {
    pub creator: String,
    pub guests: Vec<SavedGuest>,
    /// What one of them gives the other in every game (version 14).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odds: Option<RoomOdds>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedGuest {
    pub color: Color,
    pub name: String,
}

impl SaveFile {
    /// The names of the guests; empty for a game played on this computer.
    pub fn guest_names(&self) -> Vec<String> {
        let guests = self.room.iter().flat_map(|room| &room.guests);
        guests.map(|guest| guest.name.clone()).collect()
    }

    /// Everybody who played it at the computer, in turn order.
    pub fn people(&self) -> Vec<Color> {
        if self.watched {
            Vec::new()
        } else if self.people.is_empty() {
            vec![self.human]
        } else {
            self.people.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedClock {
    pub control: TimeControl,
    /// Version 1: the time of the two players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    white_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    black_ms: Option<u32>,
    /// Version 2: the time of every player, in turn order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    left_ms: Vec<u32>,
    /// Version 13: the periods of byoyomi every player has left.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub periods: Vec<u32>,
}

impl SaveFile {
    /// What was chosen before the game. Games saved before version 4 drew their portals facing each
    /// other across the middle; before version 5, the lineups and points of the board's own game
    /// were left out where something was hidden.
    pub fn choices(&self) -> Choices {
        let mut choices = self.prepared.clone();
        choices.legacy_portals |= self.version < 4 && self.mode.is_some();
        // A king on a shuffled back rank castled two squares then.
        choices.legacy_castling |= self.version < 5 && self.mode.is_some();
        choices.legacy_lineups |= self.version < 6 && self.mode.is_some();
        // The map was mirrored then, that of a ready-made variant with `[scatter]` too.
        choices.legacy_maps |= self.version < 7;
        choices.legacy_rules |= self.version < 8;
        choices.legacy_sea |= self.version < 9;
        choices.legacy_starts |= self.version < 10 && self.mode.is_some();
        choices.legacy_guests |= self.version < 11 && self.mode.is_some();
        // Byzantine chess is a ready-made variant.
        choices.legacy_round |= self.version < 12;
        choices.legacy_ambush |= self.version < 15 && self.mode.is_some();
        choices
    }

    /// What the headers of its PGN have to say, when those can tell everything the game was laid out
    /// from (roadmap 45).
    pub fn origin(&self) -> Option<GameOrigin> {
        let choices = self.choices();
        let handicap = choices.handicap.clone();
        let told = Choices {
            handicap: handicap.clone(),
            ..Choices::default()
        };
        (self.room.is_none() && self.fen.is_none() && choices == told).then(|| GameOrigin {
            seed: self.seed,
            mode: self.mode.clone(),
            board: self.board.clone(),
            handicap,
        })
    }
}

impl SavedClock {
    pub fn new(control: TimeControl, left_ms: Vec<u32>, periods: Vec<u32>) -> SavedClock {
        SavedClock {
            control,
            white_ms: None,
            black_ms: None,
            left_ms,
            periods,
        }
    }

    /// The time left of each of `players` players.
    pub fn left(&self, players: usize) -> Result<Vec<u32>, String> {
        let left: Vec<u32> = if self.left_ms.is_empty() {
            self.white_ms.into_iter().chain(self.black_ms).collect()
        } else {
            self.left_ms.clone()
        };
        if left.len() != players {
            return Err(format!(
                "the saved clock has {} times for {players} players",
                left.len()
            ));
        }
        Ok(left)
    }
}

/// How many of the saved entries are moves, and not somebody leaving the game or setting the pieces
/// out before it.
pub fn plies(entries: &[String]) -> u32 {
    let arrange = format!("*{ARRANGE_ACTION}");
    let moves = entries
        .iter()
        .filter(|entry| !entry.contains(':') && !entry.ends_with(&arrange));
    u32::try_from(moves.count()).unwrap_or(u32::MAX)
}

pub fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

/// A file name the host wrote itself: letters, digits, `-` and `_`, ending in `.json`. Anything
/// else (a path, `..`) is refused, so a request can never reach outside the save folder.
pub fn check_file_name(file: &str) -> Result<(), String> {
    let stem = file.strip_suffix(".json").unwrap_or("");
    let fine =
        !stem.is_empty() && stem.len() <= 64 && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if fine {
        Ok(())
    } else {
        Err(format!("'{file}' is not the name of a saved game"))
    }
}

pub fn read(dir: &Path, file: &str) -> Result<SaveFile, String> {
    check_file_name(file)?;
    let path = dir.join(file);
    let text = fs::read_to_string(&path).map_err(|error| format!("cannot read the saved game '{file}': {error}"))?;
    parse(&text).map_err(|error| format!("the saved game '{file}' is damaged: {error}"))
}

pub fn parse(text: &str) -> Result<SaveFile, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if value.get("format").and_then(serde_json::Value::as_str) != Some(FORMAT) {
        return Err("not a Fog Chess save".to_string());
    }
    let version = value.get("version").and_then(serde_json::Value::as_u64).unwrap_or(0);
    if version > u64::from(VERSION) {
        return Err(format!(
            "it was written by a newer version of the game (save version {version}, this one reads {VERSION})"
        ));
    }
    serde_json::from_value(value).map_err(|error| error.to_string())
}

/// Writes `save` under a new file name and returns that name.
pub fn write(dir: &Path, save: &SaveFile) -> Result<String, String> {
    fs::create_dir_all(dir).map_err(|error| format!("cannot create the save folder {}: {error}", dir.display()))?;
    let text = serde_json::to_string_pretty(save).map_err(|error| error.to_string())?;
    for attempt in 0..1000u32 {
        let file = if attempt == 0 {
            format!("save-{}.json", save.saved_at)
        } else {
            format!("save-{}-{attempt}.json", save.saved_at)
        };
        let path: PathBuf = dir.join(&file);
        if path.exists() {
            continue;
        }
        fs::write(&path, &text).map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        return Ok(file);
    }
    Err("too many saves in the same second".to_string())
}

/// Writes `save` as the unfinished game, in place of the one before it. The old file stays whole until
/// the new one is: a computer that goes off in between loses a move, not the game.
pub fn write_current(dir: &Path, save: &SaveFile) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("cannot create the save folder {}: {error}", dir.display()))?;
    let text = serde_json::to_string(save).map_err(|error| error.to_string())?;
    let (path, fresh) = (dir.join(AUTOSAVE), dir.join("autosave.tmp"));
    fs::write(&fresh, text)
        .and_then(|()| fs::rename(&fresh, &path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// The unfinished game, if there is one that can be read.
pub fn current(dir: &Path) -> Option<SaveFile> {
    if !dir.join(AUTOSAVE).exists() {
        return None;
    }
    read(dir, AUTOSAVE)
        .inspect_err(|error| eprintln!("chess-host: {error}"))
        .ok()
}

/// Forgets the unfinished game: it was played to its end.
pub fn forget_current(dir: &Path) {
    let path = dir.join(AUTOSAVE);
    if path.exists()
        && let Err(error) = fs::remove_file(&path)
    {
        eprintln!("chess-host: cannot remove {}: {error}", path.display());
    }
}

pub fn delete(dir: &Path, file: &str) -> Result<(), String> {
    check_file_name(file)?;
    fs::remove_file(dir.join(file)).map_err(|error| format!("cannot delete the saved game '{file}': {error}"))
}

/// Every readable save in `dir`, newest first, with `describe` filling in the variant names.
/// Files that are not saves are skipped (and reported on stderr).
pub fn list(dir: &Path, describe: impl Fn(&str, SaveFile) -> SaveInfo) -> Result<Vec<SaveInfo>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("cannot read the save folder {}: {error}", dir.display())),
    };
    let mut saves = Vec::new();
    for entry in entries.flatten() {
        let Some(file) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if check_file_name(&file).is_err() || file == AUTOSAVE {
            continue;
        }
        match read(dir, &file) {
            Ok(save) => saves.push(describe(&file, save)),
            Err(error) => eprintln!("chess-host: {error}"),
        }
    }
    saves.sort_by(|a, b| b.saved_at.cmp(&a.saved_at).then_with(|| b.file.cmp(&a.file)));
    Ok(saves)
}

pub fn clamp_name(name: &str) -> String {
    let name = name.trim();
    let name: String = name.chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_cannot_leave_the_folder() {
        assert!(check_file_name("save-1765800000.json").is_ok());
        assert!(check_file_name("save-1765800000-2.json").is_ok());
        for bad in [
            "../x.json",
            "a/b.json",
            "a\\b.json",
            ".json",
            "save.txt",
            "",
            "..json",
            "c:x.json",
        ] {
            assert!(check_file_name(bad).is_err(), "{bad} should be refused");
        }
    }

    #[test]
    fn newer_saves_and_strangers_are_refused() {
        assert!(
            parse(r#"{"format":"other","version":1}"#)
                .unwrap_err()
                .contains("not a Fog Chess save")
        );
        let newer = r#"{"format":"fog-chess-save","version":99}"#;
        assert!(parse(newer).unwrap_err().contains("newer version"));
        let unknown = r#"{"format":"fog-chess-save","version":1,"name":"x","saved_at":1,"variant":"fog","human":"White","bot":"random","level":4,"seed":1,"moves":[],"extra":1}"#;
        assert!(parse(unknown).unwrap_err().contains("unknown field"));
    }
}
