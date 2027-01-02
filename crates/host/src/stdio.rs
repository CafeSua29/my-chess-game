//! The line transport of [`Host`]: one JSON request per line on stdin; on stdout, one JSON
//! reply per request followed by the events it caused (for the local UI or for a room guest, see
//! `protocol.rs`). Logs go to stderr. The process exits with code 0 when stdin closes, so it
//! never outlives the application that spawned it. Fairy-Stockfish, when used, is a child of this
//! process and quits when its stdin closes.
//!
//! `--install-pikafish <archive> --into <dir>` unpacks a downloaded release of Pikafish instead, says
//! on stdout where its binary is, and exits (roadmap 47). `--install-stockfish` does the same for
//! Stockfish.
//!
//! It is a function rather than the program itself because iOS starts no other programs: there the
//! host runs on a thread inside the app (`chess-embed`).

use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use chess_data::Catalog;
use chess_fsf::FsfSetup;

use crate::Host;

const USAGE: &str = "usage: chess-host [--data <dir>] [--fsf <fairy-stockfish binary>] [--pikafish <pikafish binary>]
                  [--stockfish <stockfish binary>] [--saves <dir>]
       chess-host --install-pikafish <release archive> --into <dir> [--for <win32|linux|darwin|android>]
       chess-host --install-stockfish <release archive> --into <dir> [--for <win32|linux|darwin|android>]";

#[derive(Default)]
struct Args {
    data: Option<PathBuf>,
    fsf: Option<PathBuf>,
    /// Where Pikafish may be; given again for another place.
    pikafish: Vec<PathBuf>,
    /// Where Stockfish may be; given again for another place.
    stockfish: Vec<PathBuf>,
    saves: Option<PathBuf>,
    install_pikafish: Option<PathBuf>,
    install_stockfish: Option<PathBuf>,
    into: Option<PathBuf>,
    /// The system a package is made for, when an engine is unpacked for another one than this.
    system: Option<chess_fsf::System>,
}

fn parse_args(mut args: impl Iterator<Item = OsString>) -> Result<Args, String> {
    let mut parsed = Args::default();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data") => {
                let value = args.next().ok_or("--data needs a directory")?;
                parsed.data = Some(PathBuf::from(value));
            }
            Some("--fsf") => {
                let value = args
                    .next()
                    .ok_or("--fsf needs the path of the Fairy-Stockfish binary")?;
                parsed.fsf = Some(PathBuf::from(value));
            }
            Some("--pikafish") => {
                let value = args.next().ok_or("--pikafish needs the path of the Pikafish binary")?;
                parsed.pikafish.push(PathBuf::from(value));
            }
            Some("--install-pikafish") => {
                let value = args.next().ok_or("--install-pikafish needs the release archive")?;
                parsed.install_pikafish = Some(PathBuf::from(value));
            }
            Some("--stockfish") => {
                let value = args
                    .next()
                    .ok_or("--stockfish needs the path of the Stockfish binary")?;
                parsed.stockfish.push(PathBuf::from(value));
            }
            Some("--install-stockfish") => {
                let value = args.next().ok_or("--install-stockfish needs the release archive")?;
                parsed.install_stockfish = Some(PathBuf::from(value));
            }
            Some("--into") => {
                let value = args.next().ok_or("--into needs a directory")?;
                parsed.into = Some(PathBuf::from(value));
            }
            Some("--for") => {
                let value = args.next().ok_or("--for needs a system")?;
                let system = value.to_str().and_then(chess_fsf::System::named);
                parsed.system = Some(system.ok_or("--for needs win32, linux, darwin or android")?);
            }
            Some("--saves") => {
                let value = args.next().ok_or("--saves needs a directory")?;
                parsed.saves = Some(PathBuf::from(value));
            }
            Some("--help" | "-h") => return Err(USAGE.to_string()),
            _ => return Err(format!("unexpected argument '{}'\n{USAGE}", arg.to_string_lossy())),
        }
    }
    Ok(parsed)
}

/// Unpacks the release archive of an engine into a folder and says where its binary is.
type Install = fn(&std::path::Path, &std::path::Path, chess_fsf::System) -> Result<PathBuf, String>;

/// Runs the host with the arguments of its program until `input` ends.
pub fn run(args: impl Iterator<Item = OsString>, mut input: impl BufRead, mut output: impl Write) -> ExitCode {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("chess-host: {message}");
            return ExitCode::from(2);
        }
    };

    let installing = match (args.install_pikafish, args.install_stockfish) {
        (Some(archive), _) => Some(("--install-pikafish", archive, chess_pikafish::install_for as Install)),
        (None, Some(archive)) => Some(("--install-stockfish", archive, chess_stockfish::install_for as Install)),
        (None, None) => None,
    };
    if let Some((flag, archive, install)) = installing {
        let Some(into) = args.into else {
            eprintln!("chess-host: {flag} needs --into <dir>");
            return ExitCode::from(2);
        };
        return match install(&archive, &into, args.system.unwrap_or(chess_fsf::System::HERE)) {
            Ok(binary) => {
                let said = writeln!(output, "{}", binary.display());
                if said.is_ok() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(error) => {
                eprintln!("chess-host: {error}");
                ExitCode::FAILURE
            }
        };
    }

    let host = match Catalog::load_default(args.data.as_deref()) {
        Ok(catalog) => {
            eprintln!(
                "chess-host {}: {} variants from {}",
                env!("CARGO_PKG_VERSION"),
                catalog.variants().len(),
                catalog.dir().display()
            );
            Host::new(catalog)
        }
        Err(error) => {
            // Stay alive so the client can show the reason instead of a dead pipe.
            eprintln!("chess-host: {error}");
            Host::without_data(error.to_string())
        }
    };

    // Without --fsf, look for engines/fairy-stockfish/ (next to the program or in the repository).
    let host = match args.fsf.or_else(chess_fsf::find_binary) {
        Some(binary) => {
            eprintln!("chess-host: Fairy-Stockfish at {}", binary.display());
            host.with_fsf(FsfSetup {
                binary,
                work_dir: std::env::temp_dir(),
            })
        }
        None => host,
    };
    // Pikafish may be installed while the app runs, so its place is given even when nothing is there
    // yet (roadmap 47). Without --pikafish it is looked for like Fairy-Stockfish.
    let places = if args.pikafish.is_empty() {
        chess_pikafish::find_binary().into_iter().collect()
    } else {
        args.pikafish
    };
    let host = if places.is_empty() {
        host
    } else {
        host.with_pikafish(places)
    };
    // Stockfish likewise.
    let places = if args.stockfish.is_empty() {
        chess_stockfish::find_binary().into_iter().collect()
    } else {
        args.stockfish
    };
    let host = if places.is_empty() {
        host
    } else {
        host.with_stockfish(places)
    };
    let mut host = match args.saves {
        Some(dir) => host.with_saves(dir),
        None => host,
    };

    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        // EOF or a broken pipe both mean the client is gone.
        match input.read_until(b'\n', &mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // Bytes that are not UTF-8 become replacement characters and are answered as a bad request.
        let line = String::from_utf8_lossy(&buffer);
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut written = Ok(());
        for reply in host.handle_line(line) {
            written = written.and_then(|()| writeln!(output, "{reply}"));
        }
        // A closed output means the client is gone: leave quietly.
        if written.and_then(|()| output.flush()).is_err() {
            break;
        }
    }
    ExitCode::SUCCESS
}
