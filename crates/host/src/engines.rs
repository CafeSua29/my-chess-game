//! Roadmap 47: finding the engines the player may have downloaded while the app runs, Pikafish and
//! Stockfish. Their places are looked at whenever one is asked for, until it is there and answers.
//! Since roadmap 50 the first start of an engine goes on in the background when it takes long, and the
//! engine is there as soon as it has answered.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, SystemTime};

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

/// How long a request waits for the first start of an engine, and how long it may take altogether before
/// the engine counts as broken.
const FIRST_WAIT: Duration = Duration::from_secs(10);
const PATIENCE: Duration = Duration::from_secs(180);

/// The first start of an engine, to see that it answers. It runs on a thread of its own: the first start
/// may take long (a virus scanner reads the whole program), and nobody is to wait for that, nor go
/// without the engine until the app is opened again.
pub struct Trial {
    answer: Receiver<Result<(), String>>,
    asked: bool,
}

impl Trial {
    pub fn of(start: impl FnOnce() -> Result<(), String> + Send + 'static) -> Trial {
        let (sender, answer) = mpsc::channel();
        thread::spawn(move || {
            // Nobody may be left to hear it.
            let _ = sender.send(start());
        });
        Trial { answer, asked: false }
    }

    /// Starts the engine `name` once and lets it go again.
    pub fn engine(name: &'static str, binary: PathBuf, home: PathBuf) -> Trial {
        Trial::of(move || Engine::start_within(name, &binary, &home, PATIENCE).map(drop))
    }

    /// What came of it; `None` while the engine has not answered. Who asks first waits a while.
    pub fn outcome(&mut self) -> Option<Result<(), String>> {
        let wait = if std::mem::replace(&mut self.asked, true) {
            Duration::ZERO
        } else {
            FIRST_WAIT
        };
        match self.answer.recv_timeout(wait) {
            Ok(outcome) => Some(outcome),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => Some(Err("its first start was broken off".to_string())),
        }
    }
}

/// Where an engine may be, and what came of looking.
pub struct Installed {
    /// What the program calls itself when it is asked (`id name`); any other is refused.
    name: &'static str,
    places: Vec<PathBuf>,
    ready: Option<PathBuf>,
    /// The file that is being started for the first time, and how old it is.
    trial: Option<(PathBuf, Option<SystemTime>, Trial)>,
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
            trial: None,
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
        let home = binary.parent().ok_or_else(|| format!("{name} has no folder"))?;
        // Another file has come to its place: that one is tried.
        self.trial
            .take_if(|(path, tried, _)| (&*path, *tried) != (&binary, age));
        let (_, _, trial) = self.trial.get_or_insert_with(|| {
            (
                binary.clone(),
                age,
                Trial::engine(name, binary.clone(), home.to_path_buf()),
            )
        });
        let Some(started) = trial.outcome() else {
            return Err(format!("{name} is still starting"));
        };
        self.trial = None;
        match started {
            Ok(()) => {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A program that answers late is there once it has answered, and one that fails stays away.
    #[test]
    fn an_engine_that_starts_slowly_is_found_later() {
        let file = std::env::current_exe().expect("this test");
        let tried = |start: fn() -> Result<(), String>| {
            let mut installed = Installed::at("Engine", vec![file.clone()]);
            let mut trial = Trial::of(start);
            // Whoever asked first has waited already.
            trial.asked = true;
            installed.trial = Some((file.clone(), written_at(&file), trial));
            installed
        };
        let until = |installed: &mut Installed| {
            for _ in 0..500 {
                match installed.get() {
                    Err(error) if error.contains("still starting") => thread::sleep(Duration::from_millis(20)),
                    other => return other,
                }
            }
            panic!("it never came to an end");
        };
        let mut slow = tried(|| {
            thread::sleep(Duration::from_millis(300));
            Ok(())
        });
        assert_eq!(slow.get(), Err("Engine is still starting".to_string()));
        assert_eq!(until(&mut slow), Ok(file.clone()));
        assert_eq!(slow.get(), Ok(file.clone()));

        let mut broken = tried(|| {
            thread::sleep(Duration::from_millis(100));
            Err("it is another program".to_string())
        });
        let refused = Err("Engine is not usable: it is another program".to_string());
        assert_eq!(until(&mut broken), refused);
        assert_eq!(broken.get(), refused, "it is not started again");
    }
}
