//! The program `chess-host`: see [`chess_host::stdio`].

use std::process::ExitCode;

fn main() -> ExitCode {
    chess_host::stdio::run(
        std::env::args_os().skip(1),
        std::io::stdin().lock(),
        std::io::stdout().lock(),
    )
}
