//! Stockfish as a brain: the strongest engine for chess, and nothing else.
//!
//! It is GPL-3, so it is never linked into our code: it runs as its own process that we speak UCI
//! to. It is some 100 MB with its network inside, so it is not packed with the app either: whoever
//! wants it has it downloaded from its official release and unpacked here ([`install`]). As with
//! Fairy-Stockfish the brain only sees a [`chess_core::PlayerView`], so a game with fog is never
//! handed over. A variant that is not exactly chess, or Chess960, is refused ([`plays`]).

mod brain;
mod install;
mod notation;

use std::env;
use std::path::{Path, PathBuf};

pub use brain::{
    RATINGS, STOCKFISH_DESCRIPTION, STOCKFISH_DESCRIPTION_EN, STOCKFISH_ID, Session, StockfishBrain, StockfishSetup,
    Strength, stockfish_level,
};
pub use install::{BINARY_NAME, install, install_for};
pub use notation::{find_move, plays, uci_move, view_fen};

/// Environment variable that points at the engine binary.
pub const BINARY_ENV: &str = "FOG_CHESS_STOCKFISH";

/// Looks for the engine: `$FOG_CHESS_STOCKFISH`, then `engines/stockfish/` next to the running
/// program or in a parent of the current directory (the repository during development).
pub fn find_binary() -> Option<PathBuf> {
    if let Some(path) = env::var_os(BINARY_ENV) {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        roots.extend(dir.ancestors().map(Path::to_path_buf));
    }
    if let Ok(dir) = env::current_dir() {
        roots.extend(dir.ancestors().map(Path::to_path_buf));
    }
    roots
        .into_iter()
        .map(|root| root.join("engines").join("stockfish").join(BINARY_NAME))
        .find(|path| path.is_file())
}
