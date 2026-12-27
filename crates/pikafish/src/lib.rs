//! Pikafish as a brain (roadmap 47): the strongest engine for xiangqi, and nothing else.
//!
//! It is GPL-3 and its network may not be used commercially, so it is never linked into our code nor
//! packed with the app: whoever wants it has it downloaded from its official release and unpacked
//! here ([`install`]), and it runs as its own process that we speak UCI to. As with Fairy-Stockfish
//! the brain only sees a [`chess_core::PlayerView`], so a game with fog is never handed over. A
//! variant that is not exactly xiangqi is refused ([`plays`]).

mod brain;
mod install;
mod notation;

use std::env;
use std::path::{Path, PathBuf};

pub use brain::{
    PIKAFISH_DESCRIPTION, PIKAFISH_DESCRIPTION_EN, PIKAFISH_ID, PikafishBrain, PikafishSetup, Session, Strength,
    pikafish_level,
};
pub use install::{BINARY_NAME, NETWORK_NAME, install, install_for};
pub use notation::{find_move, plays, uci_move, view_fen};

/// Environment variable that points at the engine binary.
pub const BINARY_ENV: &str = "FOG_CHESS_PIKAFISH";

/// Looks for the engine: `$FOG_CHESS_PIKAFISH`, then `engines/pikafish/` next to the running program
/// or in a parent of the current directory (the repository during development).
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
        .map(|root| root.join("engines").join("pikafish").join(BINARY_NAME))
        .find(|path| path.is_file())
}
