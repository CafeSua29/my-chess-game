//! Unpacking the archive Pikafish is released in. Who downloads it (the app, `scripts/`) checks its
//! SHA-256 first; here only the few files we need are taken out of it, by their exact names.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use sevenz_rust2::{ArchiveReader, Password};

use chess_fsf::{Engine, System};

/// File name of the binary once it is installed.
pub const BINARY_NAME: &str = if cfg!(windows) { "pikafish.exe" } else { "pikafish" };
/// File name of its network, which it looks for under this name.
pub const NETWORK_NAME: &str = "pikafish.nnue";

/// What is taken out of the archive for `system`, and the name it gets: the one program of the
/// release that runs there (it picks the instructions of the processor itself), its network, and
/// the licences, which stay with the program.
fn wanted(system: System) -> [(&'static str, &'static str); 5] {
    let program = match system {
        System::Windows => ("Pikafish-Windows-x86-64-universal.exe", "pikafish.exe"),
        System::MacOs => ("Pikafish-MacOS-universal", "pikafish"),
        System::Linux => ("Pikafish-Linux-x86-64-universal", "pikafish"),
        System::Android => ("Pikafish-Android-arm64-universal", "pikafish"),
    };
    [
        program,
        (NETWORK_NAME, NETWORK_NAME),
        ("Copying.txt", "Copying.txt"),
        ("NNUE-License.md", "NNUE-License.md"),
        ("AUTHORS", "AUTHORS"),
    ]
}

/// Unpacks the release `archive` into the folder `into` (created when missing) and starts the engine
/// once. Returns where the binary is. When something fails, nothing under the final names has
/// changed unless the last step, giving the files their names, was already running.
pub fn install(archive: &Path, into: &Path) -> Result<PathBuf, String> {
    install_for(archive, into, System::HERE)
}

/// [`install`] for a package of `system`: the one archive holds the programs of all of them. The
/// engine of another system cannot be started here: it is only put in place.
pub fn install_for(archive: &Path, into: &Path, system: System) -> Result<PathBuf, String> {
    let shown = |path: &Path, error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let wanted = wanted(system);
    let program = wanted[0].1;
    let half = into.join("unpacking");
    if half.exists() {
        fs::remove_dir_all(&half).map_err(|error| shown(&half, &error))?;
    }
    fs::create_dir_all(&half).map_err(|error| shown(&half, &error))?;
    let unpacked = unpack(archive, &wanted, &half).and_then(|()| {
        let binary = half.join(program);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).map_err(|error| shown(&binary, &error))?;
        }
        if system != System::HERE {
            return Ok(());
        }
        Engine::start_as("Pikafish", &binary, &half).map(drop)
    });
    let placed = unpacked.and_then(|()| {
        // The binary last: with it the engine counts as installed.
        for (_, name) in wanted.iter().rev() {
            fs::rename(half.join(name), into.join(name)).map_err(|error| shown(&into.join(name), &error))?;
        }
        Ok(into.join(program))
    });
    let _ = fs::remove_dir_all(&half);
    placed
}

fn unpack(archive: &Path, wanted: &[(&'static str, &'static str)], into: &Path) -> Result<(), String> {
    let failed = |error: &dyn std::fmt::Display| format!("cannot unpack {}: {error}", archive.display());
    let mut reader = ArchiveReader::open(archive, Password::empty()).map_err(|error| failed(&error))?;
    let mut found = Vec::new();
    reader
        .for_each_entries(|entry, data| {
            if let Some((_, name)) = wanted.iter().find(|(released, _)| *released == entry.name())
                && !entry.is_directory()
            {
                io::copy(data, &mut File::create(into.join(name))?)?;
                found.push(*name);
            }
            Ok(true)
        })
        .map_err(|error| failed(&error))?;
    match wanted.iter().find(|(_, name)| !found.contains(name)) {
        Some((missing, _)) => Err(failed(&format!("there is no {missing} in it"))),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_archive_installs_nothing() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/pikafish-install");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let archive = dir.join("not-an-archive.7z");
        fs::write(&archive, "nothing of the kind").unwrap();
        let into = dir.join("engine");
        assert!(install(&archive, &into).unwrap_err().contains("cannot unpack"));
        assert!(install(&dir.join("missing.7z"), &into).is_err());
        assert_eq!(fs::read_dir(&into).unwrap().count(), 0, "nothing is left behind");
    }
}
