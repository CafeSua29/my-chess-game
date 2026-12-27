//! Roadmap 47: finding the engines the player may have downloaded while the app runs, Pikafish and
//! Stockfish. Their places are looked at whenever one is asked for, until it is there and answers.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chess_fsf::{Engine, FsfSetup};
use chess_pikafish::PikafishSetup;
use chess_stockfish::StockfishSetup;

/// The engines there are to judge a position with.
#[derive(Debug, Clone, Default)]
pub struct Engines {
    pub fsf: Option<FsfSetup>,
    pub pikafish: Option<PikafishSetup>,
    pub stockfish: Option<StockfishSetup>,
}

/// Where an engine may be, and what came of looking.
pub struct Installed {
    /// What the program calls itself when it is asked (`id name`); any other is refused.
    name: &'static str,
    places: Vec<PathBuf>,
    ready: Option<PathBuf>,
    /// The file that was tried and did not answer, how old it was, and why.
    broken: Option<(PathBuf, Option<SystemTime>, String)>,
}

fn written_at(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|data| data.modified()).ok()
}

impl Installed {
    /// The engine `name`, nowhere yet.
    pub fn nowhere(name: &'static str) -> Installed {
        Installed::at(name, Vec::new())
    }

    pub fn at(name: &'static str, places: Vec<PathBuf>) -> Installed {
        Installed {
            name,
            places,
            ready: None,
            broken: None,
        }
    }

    /// The binary of the engine, started once to see that it answers.
    pub fn get(&mut self) -> Result<PathBuf, String> {
        let name = self.name;
        if let Some(binary) = self.ready.take_if(|binary| !binary.is_file()) {
            eprintln!("chess-host: {name} is gone from {}", binary.display());
        }
        if let Some(binary) = &self.ready {
            return Ok(binary.clone());
        }
        let Some(binary) = self.places.iter().find(|place| place.is_file()).cloned() else {
            return Err(format!("{name} is not installed"));
        };
        let age = written_at(&binary);
        if let Some((path, tried, error)) = &self.broken
            && (path, *tried) == (&binary, age)
        {
            return Err(format!("{name} is not usable: {error}"));
        }
        let started = binary
            .parent()
            .ok_or_else(|| "it has no folder".to_string())
            .and_then(|home| Engine::start_as(name, &binary, home));
        match started {
            Ok(_) => {
                eprintln!("chess-host: {name} at {}", binary.display());
                self.ready = Some(binary.clone());
                Ok(binary)
            }
            Err(error) => {
                eprintln!("chess-host: {name} is not usable: {error}");
                self.broken = Some((binary, age, error.clone()));
                Err(format!("{name} is not usable: {error}"))
            }
        }
    }
}
