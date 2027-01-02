//! `chess-host` on a thread of another program, over C. The apps of the other systems start the
//! program `chess-host`; iOS lets an app start no program, so there the same lines of JSON go through
//! these three functions (`include/chess_embed.h`).

use std::ffi::{CStr, OsString, c_char, c_void};
use std::io::{self, BufRead, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};

/// Gets each line the host says, on the thread of the host, and null once when it has stopped.
type Say = extern "C" fn(context: *mut c_void, line: *const c_char);

pub struct ChessHost {
    lines: Sender<Vec<u8>>,
    thread: JoinHandle<()>,
}

/// What the program sends, read as the host reads its stdin: it ends when the sender is dropped.
struct Heard {
    lines: Receiver<Vec<u8>>,
    line: Vec<u8>,
    read: usize,
}

impl Read for Heard {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let mut rest = self.fill_buf()?;
        let count = rest.read(into)?;
        self.consume(count);
        Ok(count)
    }
}

impl BufRead for Heard {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.read == self.line.len() {
            self.line = self.lines.recv().unwrap_or_default();
            self.read = 0;
        }
        Ok(&self.line[self.read..])
    }

    fn consume(&mut self, count: usize) {
        self.read += count;
    }
}

/// Says what the host writes, one line at each flush.
struct Said {
    say: Say,
    context: Context,
    line: Vec<u8>,
}

impl Write for Said {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.line.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.line.last() == Some(&b'\n') {
            self.line.pop();
        }
        self.line.push(0);
        (self.say)(self.context.0, self.line.as_ptr().cast());
        self.line.clear();
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Context(*mut c_void);

// SAFETY: only handed back to `say`, whose contract is to be called on the thread of the host.
unsafe impl Send for Context {}

/// Starts a host with the arguments of the program `chess-host`.
///
/// # Safety
///
/// `arguments` points to `count` C strings. `context` stays valid until [`chess_host_close`] returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chess_host_open(
    count: usize,
    arguments: *const *const c_char,
    say: Say,
    context: *mut c_void,
) -> *mut ChessHost {
    let arguments: Vec<OsString> = (0..count)
        // SAFETY: the caller gives `count` C strings.
        .map(|index| unsafe { text(*arguments.add(index)) }.into())
        .collect();
    let (lines, heard) = channel();
    let context = Context(context);
    let thread = thread::spawn(move || {
        let heard = Heard {
            lines: heard,
            line: Vec::new(),
            read: 0,
        };
        let said = Said {
            say,
            context,
            line: Vec::new(),
        };
        // A panic ends this host as it ends the program elsewhere, and must not leave this thread
        // without the last word.
        let _ = catch_unwind(AssertUnwindSafe(|| {
            chess_host::stdio::run(arguments.into_iter(), heard, said)
        }));
        let context = context;
        say(context.0, std::ptr::null());
    });
    Box::into_raw(Box::new(ChessHost { lines, thread }))
}

/// Gives the host a line of JSON. False when the host has stopped.
///
/// # Safety
///
/// `host` comes from [`chess_host_open`] and is not closed yet; `line` is a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chess_host_send(host: *const ChessHost, line: *const c_char) -> bool {
    // SAFETY: see above.
    let (host, line) = unsafe { (&*host, text(line)) };
    host.lines.send(format!("{line}\n").into_bytes()).is_ok()
}

/// Ends the host and waits until it has: `say` is not called after this.
///
/// # Safety
///
/// `host` comes from [`chess_host_open`]. It is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chess_host_close(host: *mut ChessHost) {
    // SAFETY: see above.
    let ChessHost { lines, thread } = *unsafe { Box::from_raw(host) };
    drop(lines);
    // The thread catches its own panics.
    let _ = thread.join();
}

/// # Safety
///
/// `text` is a C string.
unsafe fn text(text: *const c_char) -> String {
    // SAFETY: see above.
    unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    type Lines = mpsc::Sender<Option<String>>;

    extern "C" fn keep(context: *mut c_void, line: *const c_char) {
        let kept = unsafe { &*context.cast::<Lines>() };
        let line = (!line.is_null()).then(|| unsafe { text(line) });
        kept.send(line).unwrap();
    }

    fn open(arguments: &[&str], kept: &Lines) -> *mut ChessHost {
        let arguments: Vec<CString> = arguments.iter().map(|&text| CString::new(text).unwrap()).collect();
        let pointers: Vec<*const c_char> = arguments.iter().map(|text| text.as_ptr()).collect();
        let context = std::ptr::from_ref(kept).cast_mut().cast();
        unsafe { chess_host_open(pointers.len(), pointers.as_ptr(), keep, context) }
    }

    fn send(host: *const ChessHost, line: &str) -> bool {
        let line = CString::new(line).unwrap();
        unsafe { chess_host_send(host, line.as_ptr()) }
    }

    const WAIT: Duration = Duration::from_secs(60);

    #[test]
    fn a_host_in_this_program_plays_a_game_and_ends() {
        let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
        let (kept, lines) = mpsc::channel();
        let host = open(&["--data", data], &kept);
        let next = || -> serde_json::Value {
            serde_json::from_str(&lines.recv_timeout(WAIT).unwrap().expect("the host goes on")).unwrap()
        };

        assert!(send(host, r#"{"id":1,"req":{"type":"Hello"}}"#));
        let hello = next();
        assert_eq!(hello["id"], 1);
        assert_eq!(hello["res"]["type"], "Hello", "{hello}");

        assert!(send(host, "not json"));
        assert_eq!(next()["res"]["type"], "Error");

        // A line may hold letters of more than one byte.
        assert!(send(host, "{\"id\":2,\"req\":{\"type\":\"Cờ\"}}"));
        assert_eq!(next()["res"]["type"], "Error");

        unsafe { chess_host_close(host) };
        assert_eq!(lines.recv_timeout(WAIT).unwrap(), None, "the last word");
        assert!(lines.try_recv().is_err());
    }

    #[test]
    fn a_host_that_does_not_start_says_that_it_ended() {
        let (kept, lines) = mpsc::channel();
        let host = open(&["--no-such-thing"], &kept);
        assert_eq!(lines.recv_timeout(WAIT).unwrap(), None);
        // It hears nothing any more. The thread has dropped its end before it said so.
        assert!(!send(host, "{}"));
        unsafe { chess_host_close(host) };
    }
}
