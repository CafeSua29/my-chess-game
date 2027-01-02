//! Unpacking the archive Stockfish is released in: a zip for Windows, a gzipped tar elsewhere. Who
//! downloads it (the app, `scripts/`) checks its SHA-256 first; here only the few files we need are
//! taken out of it, by their exact names.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use flate2::Crc;
use flate2::read::{DeflateDecoder, GzDecoder};

use chess_fsf::{Engine, System};

/// File name of the binary once it is installed.
pub const BINARY_NAME: &str = if cfg!(windows) { "stockfish.exe" } else { "stockfish" };

/// A file of the archive by its name there, and the name it gets here.
type Wanted = [(&'static str, &'static str)];

/// What is taken out of the archive of `system`: the one program of the release that runs there (it
/// picks the instructions of the processor itself), and the licence, which stays with the program.
fn wanted(system: System) -> [(&'static str, &'static str); 3] {
    let program = match system {
        System::Windows => ("stockfish/stockfish-windows-x86-64-universal.exe", "stockfish.exe"),
        System::Linux => ("stockfish/stockfish-linux-x86-64-universal", "stockfish"),
        System::MacOs => ("stockfish/stockfish-macos-universal", "stockfish"),
        System::Android => ("stockfish/stockfish-android-arm64-universal", "stockfish"),
    };
    [
        program,
        ("stockfish/Copying.txt", "Copying.txt"),
        ("stockfish/AUTHORS", "AUTHORS"),
    ]
}

/// No file we take is larger than this: the program with its network is some 100 MB.
const LARGEST: u64 = 400_000_000;

/// Unpacks the release `archive` into the folder `into` (created when missing) and starts the engine
/// once. Returns where the binary is. When something fails, nothing under the final names has
/// changed unless the last step, giving the files their names, was already running.
pub fn install(archive: &Path, into: &Path) -> Result<PathBuf, String> {
    install_for(archive, into, System::HERE)
}

/// [`install`] for a package of `system`, out of the archive released for it. The engine of another
/// system cannot be started here: it is only put in place.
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
        Engine::start_as("Stockfish", &binary, &half).map(drop)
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

fn unpack(archive: &Path, wanted: &Wanted, into: &Path) -> Result<(), String> {
    let failed = |error: &dyn std::fmt::Display| format!("cannot unpack {}: {error}", archive.display());
    let mut start = [0u8; 4];
    File::open(archive)
        .and_then(|mut file| file.read_exact(&mut start))
        .map_err(|error| failed(&error))?;
    let found = if start == *b"PK\x03\x04" {
        let bytes = fs::read(archive).map_err(|error| failed(&error))?;
        unzip(&bytes, wanted, into)
    } else if start[..2] == [0x1f, 0x8b] {
        File::open(archive).and_then(|file| untar(GzDecoder::new(file), wanted, into))
    } else {
        return Err(failed(&"it is neither a zip nor a gzipped tar"));
    }
    .map_err(|error| failed(&error))?;
    match wanted.iter().find(|(_, name)| !found.contains(name)) {
        Some((missing, _)) => Err(failed(&format!("there is no {missing} in it"))),
        None => Ok(()),
    }
}

fn broken(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}

/// The name a file of the archive gets here, when it is one we take.
fn name_here(wanted: &Wanted, released: &[u8]) -> Option<&'static str> {
    wanted
        .iter()
        .find(|(name, _)| name.as_bytes() == released)
        .map(|(_, name)| *name)
}

/// Writes all of `data` to `file`, which must come to `size` bytes; returns their CRC-32.
fn copy(mut data: impl Read, file: &Path, size: u64) -> io::Result<u32> {
    if size > LARGEST {
        return Err(broken("a file in it is larger than the engine can be"));
    }
    let mut out = File::create(file)?;
    let mut crc = Crc::new();
    let mut buffer = vec![0u8; 1 << 16];
    let mut written = 0u64;
    loop {
        let read = data.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        written += read as u64;
        if written > size {
            return Err(broken("a file in it is longer than it says"));
        }
        crc.update(&buffer[..read]);
        out.write_all(&buffer[..read])?;
    }
    if written != size {
        return Err(broken("a file in it is shorter than it says"));
    }
    Ok(crc.sum())
}

fn u16_at(bytes: &[u8], at: usize) -> io::Result<usize> {
    let field = bytes.get(at..at + 2).ok_or_else(|| broken("the zip ends early"))?;
    Ok(usize::from(u16::from_le_bytes([field[0], field[1]])))
}

fn u32_at(bytes: &[u8], at: usize) -> io::Result<u32> {
    let field = bytes.get(at..at + 4).ok_or_else(|| broken("the zip ends early"))?;
    Ok(u32::from_le_bytes([field[0], field[1], field[2], field[3]]))
}

/// Takes the files of `wanted` out of a zip archive: stored or deflated, no zip64, no encryption.
/// Returns the names they got.
fn unzip(bytes: &[u8], wanted: &Wanted, into: &Path) -> io::Result<Vec<&'static str>> {
    const END: [u8; 4] = *b"PK\x05\x06";
    const ENTRY: u32 = 0x0201_4b50;
    const LOCAL: u32 = 0x0403_4b50;
    // The directory of the archive is at its end, before a comment of at most 64 KiB.
    let tail = bytes.len().saturating_sub(22 + 65_535);
    let end = bytes[tail..]
        .windows(4)
        .rposition(|window| window == END)
        .map(|at| tail + at)
        .ok_or_else(|| broken("the zip has no directory"))?;
    let entries = u16_at(bytes, end + 10)?;
    let mut at = u32_at(bytes, end + 16)? as usize;
    let mut found = Vec::new();
    for _ in 0..entries {
        if u32_at(bytes, at)? != ENTRY {
            return Err(broken("the directory of the zip is broken"));
        }
        let flags = u16_at(bytes, at + 8)?;
        let method = u16_at(bytes, at + 10)?;
        let crc = u32_at(bytes, at + 16)?;
        let packed = u32_at(bytes, at + 20)?;
        let size = u32_at(bytes, at + 24)?;
        let (name, extra, comment) = (
            u16_at(bytes, at + 28)?,
            u16_at(bytes, at + 30)?,
            u16_at(bytes, at + 32)?,
        );
        let local = u32_at(bytes, at + 42)? as usize;
        let released = bytes
            .get(at + 46..at + 46 + name)
            .ok_or_else(|| broken("the zip ends early"))?;
        at += 46 + name + extra + comment;
        let Some(target) = name_here(wanted, released) else {
            continue;
        };
        if flags & 1 != 0 || packed == u32::MAX || size == u32::MAX {
            return Err(broken("the zip is of a kind that is not read here"));
        }
        if u32_at(bytes, local)? != LOCAL {
            return Err(broken("a file of the zip is not where the directory says"));
        }
        let data = local + 30 + u16_at(bytes, local + 26)? + u16_at(bytes, local + 28)?;
        let data = bytes
            .get(data..data + packed as usize)
            .ok_or_else(|| broken("the zip ends early"))?;
        let file = into.join(target);
        let sum = match method {
            0 => copy(data, &file, u64::from(size))?,
            8 => copy(DeflateDecoder::new(data), &file, u64::from(size))?,
            _ => return Err(broken("a file of the zip is packed in a way that is not read here")),
        };
        if sum != crc {
            return Err(broken("a file of the zip is damaged"));
        }
        found.push(target);
    }
    Ok(found)
}

/// Takes the files of `wanted` out of a tar archive. Returns the names they got.
fn untar(mut data: impl Read, wanted: &Wanted, into: &Path) -> io::Result<Vec<&'static str>> {
    const BLOCK: u64 = 512;
    let mut found = Vec::new();
    let mut header = [0u8; BLOCK as usize];
    loop {
        match data.read_exact(&mut header) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(error) => return Err(error),
        }
        // Two empty blocks end the archive.
        if header.iter().all(|&byte| byte == 0) {
            break;
        }
        let text = |field: &[u8]| field.split(|&byte| byte == 0).next().unwrap_or_default().to_vec();
        let size = std::str::from_utf8(&text(&header[124..136]))
            .ok()
            .and_then(|digits| u64::from_str_radix(digits.trim(), 8).ok())
            .ok_or_else(|| broken("the tar is broken"))?;
        let mut released = text(&header[345..500]);
        if !released.is_empty() {
            released.push(b'/');
        }
        released.extend(text(&header[..100]));
        let regular = matches!(header[156], b'0' | 0);
        let padded = size.div_ceil(BLOCK) * BLOCK;
        match name_here(wanted, &released).filter(|_| regular) {
            Some(target) => {
                copy((&mut data).take(size), &into.join(target), size)?;
                io::copy(&mut (&mut data).take(padded - size), &mut io::sink())?;
                found.push(target);
            }
            None => {
                if io::copy(&mut (&mut data).take(padded), &mut io::sink())? != padded {
                    return Err(broken("the tar ends early"));
                }
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WANTED: [(&str, &str); 3] = [
        ("stockfish/stockfish-linux-x86-64-universal", "stockfish"),
        ("stockfish/Copying.txt", "Copying.txt"),
        ("stockfish/AUTHORS", "AUTHORS"),
    ];

    fn folder(name: &str) -> PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp/stockfish-install")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn what_is_no_archive_installs_nothing() {
        let dir = folder("none");
        let archive = dir.join("not-an-archive.zip");
        fs::write(&archive, "nothing of the kind").unwrap();
        let into = dir.join("engine");
        assert!(install(&archive, &into).unwrap_err().contains("cannot unpack"));
        assert!(install(&dir.join("missing.zip"), &into).is_err());
        assert_eq!(fs::read_dir(&into).unwrap().count(), 0, "nothing is left behind");
    }

    /// A zip with one stored file, as any zip program writes it.
    fn zip_of(name: &str, content: &[u8], crc: u32) -> Vec<u8> {
        let mut out = Vec::new();
        let sizes = |out: &mut Vec<u8>| {
            out.extend(crc.to_le_bytes());
            out.extend((content.len() as u32).to_le_bytes());
            out.extend((content.len() as u32).to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
        };
        out.extend(b"PK\x03\x04");
        out.extend([20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        sizes(&mut out);
        out.extend([0, 0]);
        out.extend(name.as_bytes());
        out.extend(content);
        let directory = out.len() as u32;
        out.extend(b"PK\x01\x02");
        out.extend([20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        sizes(&mut out);
        out.extend([0; 12]);
        out.extend(0u32.to_le_bytes());
        out.extend(name.as_bytes());
        let length = out.len() as u32 - directory;
        out.extend(b"PK\x05\x06");
        out.extend([0, 0, 0, 0, 1, 0, 1, 0]);
        out.extend(length.to_le_bytes());
        out.extend(directory.to_le_bytes());
        out.extend([0, 0]);
        out
    }

    #[test]
    fn a_zip_gives_the_files_that_are_asked_for_and_no_others() {
        let dir = folder("zip");
        let content = b"GNU GENERAL PUBLIC LICENSE";
        let mut crc = Crc::new();
        crc.update(content);
        let found = unzip(&zip_of("stockfish/Copying.txt", content, crc.sum()), &WANTED, &dir).unwrap();
        assert_eq!(found, ["Copying.txt"]);
        assert_eq!(fs::read(dir.join("Copying.txt")).unwrap(), content);

        // A file that is not what the archive says it is.
        assert!(unzip(&zip_of("stockfish/Copying.txt", content, 1), &WANTED, &dir).is_err());
        // A name we do not take, even one that points out of the folder.
        let other = folder("zip-other");
        let found = unzip(&zip_of("../Copying.txt", content, crc.sum()), &WANTED, &other).unwrap();
        assert!(found.is_empty());
        assert_eq!(fs::read_dir(&other).unwrap().count(), 0);
        assert!(!other.parent().unwrap().join("Copying.txt").exists());
        assert!(unzip(b"PK\x03\x04 and then nothing", &WANTED, &other).is_err());
    }

    /// One file of a tar archive: its header and its content, padded.
    fn tar_entry(name: &str, content: &[u8]) -> Vec<u8> {
        let mut header = [0u8; 512];
        header[..name.len()].copy_from_slice(name.as_bytes());
        let size = format!("{:011o}", content.len());
        header[124..135].copy_from_slice(size.as_bytes());
        header[156] = b'0';
        let mut out = header.to_vec();
        out.extend(content);
        out.resize(out.len().div_ceil(512) * 512, 0);
        out
    }

    #[test]
    fn a_tar_gives_the_files_that_are_asked_for_and_no_others() {
        let dir = folder("tar");
        let mut archive = tar_entry("stockfish/README.md", &[b'x'; 700]);
        archive.extend(tar_entry("stockfish/AUTHORS", b"the Stockfish developers"));
        archive.extend(tar_entry("../../AUTHORS", b"somebody else"));
        archive.extend([0u8; 1024]);
        assert_eq!(untar(&archive[..], &WANTED, &dir).unwrap(), ["AUTHORS"]);
        assert_eq!(fs::read(dir.join("AUTHORS")).unwrap(), b"the Stockfish developers");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        // Cut off in the middle of a file.
        assert!(untar(&archive[..600], &WANTED, &folder("tar-short")).is_err());
    }

    /// A package for another system than this one gets the program of that system, under the name it
    /// has there, and nothing is started: it would not run here.
    #[test]
    fn the_program_of_another_system_is_put_in_place_without_being_started() {
        use std::io::Write;
        let other = if System::HERE == System::Linux {
            System::Windows
        } else {
            System::Linux
        };
        let dir = folder("other-system");
        let wanted = wanted(other);
        let mut tar = Vec::new();
        for (released, _) in wanted {
            tar.extend(tar_entry(released, released.as_bytes()));
        }
        // The program of this system is in the archive too, and stays there.
        tar.extend(tar_entry(super::wanted(System::HERE)[0].0, b"not asked for"));
        tar.extend([0u8; 1024]);
        let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        packed.write_all(&tar).unwrap();
        let archive = dir.join("release.tar.gz");
        fs::write(&archive, packed.finish().unwrap()).unwrap();
        let into = dir.join("engine");
        let binary = install_for(&archive, &into, other).unwrap();
        assert_eq!(binary, into.join(wanted[0].1));
        assert_eq!(fs::read(&binary).unwrap(), wanted[0].0.as_bytes());
        let mut names: Vec<String> = fs::read_dir(&into)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let mut expected: Vec<&str> = wanted.iter().map(|(_, name)| *name).collect();
        expected.sort();
        assert_eq!(names, expected);
        // The same archive for this system: what is in it is no engine, so nothing is installed.
        let here = dir.join("here");
        assert!(install(&archive, &here).is_err());
        assert_eq!(fs::read_dir(&here).unwrap().count(), 0, "nothing is left behind");
        // Nor does it hold the program of a third system.
        assert!(
            install_for(&archive, &here, System::MacOs)
                .unwrap_err()
                .contains("there is no stockfish/stockfish-macos-universal in it")
        );
    }
}
