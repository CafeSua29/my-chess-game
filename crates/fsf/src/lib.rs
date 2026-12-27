//! Fairy-Stockfish as a brain (roadmap 05).
//!
//! Fairy-Stockfish is GPL-3, so it never links into our code: it runs as its own process and we
//! speak UCI to it. Our variants become sections of its `variants.ini` ([`fsf_variant`]); a
//! variant it cannot express exactly is refused with reasons instead of being approximated. The
//! brain still only sees a [`chess_core::PlayerView`]: the FEN sent to the engine is built from
//! the view, so a game with fog or ambush is never handed over. In the fog the engine judges guesses
//! of the board instead ([`FsfJudge`], roadmap 41).

pub mod betza;
mod brain;
mod config;
pub mod engine;
mod judge;
mod notation;

use std::env;
use std::path::{Path, PathBuf};

pub use brain::{FSF_DESCRIPTION, FSF_DESCRIPTION_EN, FSF_ID, FsfBrain, FsfSetup, RATINGS, Session, fsf_level};
pub use config::{FsfVariant, MAX_FILES, MAX_RANKS, PromotionStyle, fsf_section, fsf_variant, is_chess, is_xiangqi};
pub use engine::{Budget, Engine, Line, Score, System};
pub use judge::{FsfJudge, can_take_royal, plays};
pub use notation::{before_the_pass, find_move, uci_move, view_fen};

/// Environment variable that points at the engine binary.
pub const BINARY_ENV: &str = "FOG_CHESS_FSF";

/// File name of the binary in `engines/fairy-stockfish/`.
pub const BINARY_NAME: &str = if cfg!(windows) {
    "fairy-stockfish.exe"
} else {
    "fairy-stockfish"
};

/// Looks for the engine: `$FOG_CHESS_FSF`, then `engines/fairy-stockfish/` next to the running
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
        .map(|root| root.join("engines").join("fairy-stockfish").join(BINARY_NAME))
        .find(|path| path.is_file())
}
