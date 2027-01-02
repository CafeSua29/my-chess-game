//! The Fairy-Stockfish process, spoken to in UCI. Pikafish (`chess-pikafish`, roadmap 47) speaks the
//! same language and uses this too.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

/// How long the engine may take to say its name after it was started. Longer than an answer: on a very
/// slow computer (seen in an emulated one) loading the program alone takes some ten seconds.
const START_TIME: Duration = Duration::from_secs(30);
/// How long the engine may take to answer a command that does no search.
const ANSWER_TIME: Duration = Duration::from_secs(10);
/// Extra time on top of a timed search before the engine counts as stuck.
const SEARCH_MARGIN: Duration = Duration::from_secs(10);

/// What bounds one search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Budget {
    /// Think this long (`go movetime`).
    Time(Duration),
    /// Visit this many nodes (`go nodes`): the same position gives the same move every run.
    Nodes(u64),
}

/// What the engine makes of a position, for the side to move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Score {
    Centipawns(i32),
    /// It wins in this many moves; when negative, it loses in as many.
    Mate(i32),
}

/// One of the moves a search for several of them found, with how the engine expects it to go on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub score: Score,
    pub depth: u32,
    /// UCI moves; the first is the move itself.
    pub moves: Vec<String>,
}

/// The number (`multipv`, 1 when absent) and the content of an `info` line with an exact score.
fn numbered_line(line: &str) -> Option<(usize, Line)> {
    if line.contains("bound ") {
        return None;
    }
    let score = score_in(line)?;
    let number_after = |name: &str| {
        let mut words = line.split_whitespace();
        words.find(|word| *word == name)?;
        words.next()?.parse::<u32>().ok()
    };
    let mut words = line.split_whitespace();
    words.find(|word| *word == "pv")?;
    let moves: Vec<String> = words.map(str::to_string).collect();
    let number = usize::try_from(number_after("multipv").unwrap_or(1)).ok()?;
    (number > 0 && !moves.is_empty()).then(|| {
        (
            number,
            Line {
                score,
                depth: number_after("depth").unwrap_or(0),
                moves,
            },
        )
    })
}

/// The first move and the exact score of a line of a search for several moves.
fn line_of(line: &str) -> Option<(&str, Score)> {
    if line.contains("bound ") {
        return None;
    }
    let score = score_in(line)?;
    let mut words = line.split_whitespace();
    words.find(|word| *word == "pv")?;
    Some((words.next()?, score))
}

/// The score of an `info` line of a search.
fn score_in(line: &str) -> Option<Score> {
    let mut words = line.split_whitespace();
    if words.next() != Some("info") {
        return None;
    }
    words.find(|word| *word == "score")?;
    let kind = words.next()?;
    let value = words.next()?.parse().ok()?;
    match kind {
        "cp" => Some(Score::Centipawns(value)),
        "mate" => Some(Score::Mate(value)),
        _ => None,
    }
}

/// An operating system an engine is released for. A package made for another system takes the
/// program of that system out of the release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Windows,
    Linux,
    MacOs,
    Android,
}

impl System {
    /// The one this program runs on.
    pub const HERE: System = if cfg!(windows) {
        System::Windows
    } else if cfg!(target_os = "macos") {
        System::MacOs
    } else if cfg!(target_os = "android") {
        System::Android
    } else {
        System::Linux
    };

    /// By the name Node has for it (`process.platform`), which the scripts pass on.
    pub fn named(name: &str) -> Option<System> {
        match name {
            "win32" => Some(System::Windows),
            "linux" => Some(System::Linux),
            "darwin" => Some(System::MacOs),
            "android" => Some(System::Android),
            _ => None,
        }
    }
}

/// A running engine. Dropping it asks the engine to quit and then kills it.
pub struct Engine {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Engine {
    /// Starts the binary in `work_dir` and completes the UCI handshake. Variant files are given
    /// to the engine by name, relative to `work_dir`: the engine opens files with narrow paths,
    /// which on Windows break on folders with non-ASCII names, such as a user's temp folder.
    pub fn start(binary: &Path, work_dir: &Path) -> Result<Engine, String> {
        Engine::start_as("Fairy-Stockfish", binary, work_dir)
    }

    /// [`Engine::start`] for a program that calls itself `name`; any other is refused.
    pub fn start_as(name: &str, binary: &Path, work_dir: &Path) -> Result<Engine, String> {
        Engine::start_within(name, binary, work_dir, START_TIME)
    }

    /// The same, for a program that may take `patience` to answer: the first start on a computer that is
    /// busy, or whose virus scanner reads the whole file first.
    pub fn start_within(name: &str, binary: &Path, work_dir: &Path, patience: Duration) -> Result<Engine, String> {
        // On Unix a relative program path is looked up after the change of directory below, so
        // `--fsf ./fairy-stockfish` would be searched for in `work_dir`.
        let binary = &std::path::absolute(binary).unwrap_or_else(|_| binary.to_path_buf());
        let mut command = Command::new(binary);
        command
            .current_dir(work_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("cannot start {}: {error}", binary.display()))?;
        let stdin = child.stdin.take().ok_or("engine stdin is not piped")?;
        let stdout = child.stdout.take().ok_or("engine stdout is not piped")?;
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut engine = Engine { child, stdin, lines };
        engine.send("uci")?;
        let answer = engine.wait_for(|line| line == "uciok", patience)?;
        if !answer.iter().any(|line| line.starts_with(&format!("id name {name}"))) {
            return Err(format!("the program is not {name}"));
        }
        Ok(engine)
    }

    pub(crate) fn send(&mut self, command: &str) -> Result<(), String> {
        writeln!(self.stdin, "{command}")
            .and_then(|()| self.stdin.flush())
            .map_err(|error| format!("engine stopped: {error}"))
    }

    /// Reads lines until one satisfies `done`, and returns them all.
    fn wait_for(&mut self, done: impl Fn(&str) -> bool, limit: Duration) -> Result<Vec<String>, String> {
        let deadline = Instant::now() + limit;
        let mut seen = Vec::new();
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => {
                    let finished = done(&line);
                    seen.push(line);
                    if finished {
                        return Ok(seen);
                    }
                }
                Err(RecvTimeoutError::Timeout) => return Err("engine did not answer in time".to_string()),
                Err(RecvTimeoutError::Disconnected) => return Err("engine stopped".to_string()),
            }
        }
    }

    fn ready(&mut self) -> Result<(), String> {
        self.send("isready")?;
        self.wait_for(|line| line == "readyok", ANSWER_TIME).map(|_| ())
    }

    /// Loads the variants of the file `file_name` in the work directory. The engine reads the
    /// file while handling the command, so the file may be deleted once this returns. A variant
    /// whose name is already known keeps its first definition.
    pub fn load_variants(&mut self, file_name: &str) -> Result<(), String> {
        let plain = !file_name.is_empty()
            && file_name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.');
        if !plain {
            return Err(format!("'{file_name}' is not a plain ASCII file name"));
        }
        self.send(&format!("setoption name VariantPath value {file_name}"))?;
        self.ready()
    }

    /// Switches to the variant `name` and starts a new game. The engine silently keeps the old
    /// variant when it does not know `name`: callers check the moves it sees.
    pub fn select_variant(&mut self, name: &str) -> Result<(), String> {
        self.send(&format!("setoption name UCI_Variant value {name}"))?;
        self.send("ucinewgame")?;
        self.ready()
    }

    /// Forgets what earlier searches left behind, so that the next one with a node budget depends on
    /// its position alone. A new game is not enough: the engine keeps its tables of pawns and of
    /// material, which in crazyhouse change its scores. Setting the number of threads, even to what
    /// it was, makes it start its thread and all its tables anew.
    pub fn forget(&mut self) -> Result<(), String> {
        self.send("ucinewgame")?;
        self.set_option("Threads", "1")
    }

    /// Sets a UCI option.
    pub fn set_option(&mut self, name: &str, value: &str) -> Result<(), String> {
        self.send(&format!("setoption name {name} value {value}"))?;
        self.ready()
    }

    /// The legal moves of the position, in the engine's UCI notation (`go perft 1`).
    pub fn legal_moves(&mut self, fen: &str) -> Result<Vec<String>, String> {
        self.perft(&format!("position fen {fen}"))
    }

    /// The legal moves once `uci` has been played in the position.
    pub fn legal_moves_after(&mut self, fen: &str, uci: &str) -> Result<Vec<String>, String> {
        self.perft(&format!("position fen {fen} moves {uci}"))
    }

    fn perft(&mut self, position: &str) -> Result<Vec<String>, String> {
        self.send(position)?;
        self.send("go perft 1")?;
        let lines = self.wait_for(|line| line.starts_with("Nodes searched"), ANSWER_TIME)?;
        let mut moves = Vec::new();
        for line in &lines {
            if let Some((mv, count)) = line.split_once(": ")
                && count.trim() == "1"
                && !mv.contains(' ')
            {
                moves.push(mv.to_string());
            }
        }
        Ok(moves)
    }

    /// The move the engine picks in the position, or `None` when it finds no move. With a
    /// non-empty `only`, it picks among those moves.
    pub fn best_move(&mut self, fen: &str, budget: Budget, only: &[String]) -> Result<Option<String>, String> {
        self.best_move_after(fen, &[], budget, only)
    }

    /// [`Engine::best_move`] once `played` (UCI moves) have been played from `fen`: the engine
    /// then knows how the position came about, which a FEN cannot say.
    pub fn best_move_after(
        &mut self,
        fen: &str,
        played: &[String],
        budget: Budget,
        only: &[String],
    ) -> Result<Option<String>, String> {
        self.search(fen, played, budget, only).map(|(mv, _)| mv)
    }

    /// Everything the engine says while it searches, up to its `bestmove`.
    fn think(&mut self, fen: &str, played: &[String], budget: Budget, only: &[String]) -> Result<Vec<String>, String> {
        if played.is_empty() {
            self.send(&format!("position fen {fen}"))?;
        } else {
            self.send(&format!("position fen {fen} moves {}", played.join(" ")))?;
        }
        let only = if only.is_empty() {
            String::new()
        } else {
            format!(" searchmoves {}", only.join(" "))
        };
        let limit = match budget {
            Budget::Time(time) => {
                self.send(&format!("go movetime {}{only}", time.as_millis()))?;
                time + SEARCH_MARGIN
            }
            Budget::Nodes(nodes) => {
                self.send(&format!("go nodes {nodes}{only}"))?;
                // Generous: a node budget has no clock, but a stuck engine must not hang the game.
                Duration::from_secs(60)
            }
        };
        self.wait_for(|line| line.starts_with("bestmove"), limit)
    }

    /// The same search with what it thinks of the position (none when it did not say).
    pub fn search(
        &mut self,
        fen: &str,
        played: &[String],
        budget: Budget,
        only: &[String],
    ) -> Result<(Option<String>, Option<Score>), String> {
        let lines = self.think(fen, played, budget, only)?;
        let last = lines.last().map(String::as_str).unwrap_or_default();
        let mv = last.split_whitespace().nth(1).unwrap_or("(none)");
        let score = lines.iter().rev().find_map(|line| score_in(line));
        Ok(((mv != "(none)").then(|| mv.to_string()), score))
    }

    /// The `count` best moves of the position after `played`, the best first, each with how the engine
    /// expects it to go on. Fewer when there are fewer moves. Sets the option `MultiPV` for the search
    /// and puts it back to one.
    pub fn best_lines(
        &mut self,
        fen: &str,
        played: &[String],
        budget: Budget,
        count: usize,
    ) -> Result<Vec<Line>, String> {
        self.set_option("MultiPV", &count.max(1).to_string())?;
        let lines = self.think(fen, played, budget, &[])?;
        self.set_option("MultiPV", "1")?;
        Ok(latest(
            &lines.iter().filter_map(|line| numbered_line(line)).collect::<Vec<_>>(),
            count.max(1),
        ))
    }

    /// The score of every move of the position, as far as `nodes` nodes tell, by the move in UCI
    /// notation. The option `MultiPV` has to be as high as there are moves.
    pub fn score_moves(&mut self, fen: &str, nodes: u64) -> Result<HashMap<String, Score>, String> {
        self.send(&format!("position fen {fen}\ngo nodes {nodes}"))?;
        let lines = self.wait_for(|line| line.starts_with("bestmove"), ANSWER_TIME)?;
        // Deeper lines come later and take the place of the earlier ones.
        Ok(lines
            .iter()
            .filter_map(|line| line_of(line))
            .map(|(mv, score)| (mv.to_string(), score))
            .collect())
    }
}

/// The `count` best moves of a search, from every line it told with its place, in order. Deeper lines
/// come later and take the place of the earlier ones. A search that stopped in the middle of a depth has
/// told some lines of it and the others of the depth before, so a move may stand in two places and
/// another in none: that one is found among the earlier lines.
fn latest(told: &[(usize, Line)], count: usize) -> Vec<Line> {
    let mut seen = std::collections::HashSet::new();
    let mut found: Vec<Line> = (1..=count)
        .filter_map(|place| told.iter().rev().find(|(number, _)| *number == place))
        .filter(|(_, line)| seen.insert(line.moves[0].clone()))
        .map(|(_, line)| line.clone())
        .collect();
    let places = told.iter().map(|(number, _)| *number).max().unwrap_or(0).min(count);
    for (_, line) in told.iter().rev() {
        if found.len() >= places {
            break;
        }
        if seen.insert(line.moves[0].clone()) {
            found.push(line.clone());
        }
    }
    found
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.send("quit");
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(_) => break,
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_that_stopped_halfway_still_tells_every_move() {
        let line = |mv: &str, score: i32, depth: u32| Line {
            score: Score::Centipawns(score),
            depth,
            moves: vec![mv.to_string()],
        };
        // At depth 2 the second move has become the best one, and the search stopped there.
        let told = [
            (1, line("a", 20, 1)),
            (2, line("b", 10, 1)),
            (3, line("c", 0, 1)),
            (1, line("b", 30, 2)),
        ];
        let moves = |count: usize| -> Vec<(String, u32)> {
            latest(&told, count)
                .into_iter()
                .map(|line| (line.moves[0].clone(), line.depth))
                .collect()
        };
        let named = |text: &str, depth: u32| (text.to_string(), depth);
        assert_eq!(moves(3), [named("b", 2), named("c", 1), named("a", 1)]);
        assert_eq!(moves(1), [named("b", 2)]);
        assert_eq!(latest(&[], 3), []);
    }

    #[test]
    fn scores_are_read_from_the_info_lines_only() {
        let line = "info depth 12 seldepth 17 multipv 1 score cp -31 nodes 40013 nps 800000 pv e7e5";
        assert_eq!(score_in(line), Some(Score::Centipawns(-31)));
        let bound = "info depth 9 score cp 55 lowerbound nodes 9000";
        assert_eq!(score_in(bound), Some(Score::Centipawns(55)));
        assert_eq!(score_in("info depth 7 score mate -3 nodes 512"), Some(Score::Mate(-3)));
        for other in [
            "info string variant xiangqi",
            "bestmove e2e4 ponder e7e5",
            "info depth 1 score cp",
            "",
        ] {
            assert_eq!(score_in(other), None, "{other}");
        }
    }

    #[test]
    fn a_line_has_its_number_and_all_its_moves() {
        let line = "info depth 12 seldepth 20 multipv 3 score cp -8 nodes 9 pv g3g4 h7i7 c3c4";
        let (number, line) = numbered_line(line).expect("a line");
        assert_eq!((number, line.depth, line.score), (3, 12, Score::Centipawns(-8)));
        assert_eq!(line.moves, ["g3g4", "h7i7", "c3c4"]);
        assert_eq!(
            numbered_line("info depth 2 score mate 1 pv a1a2").map(|(number, _)| number),
            Some(1)
        );
        for other in [
            "info depth 9 multipv 1 score cp 55 lowerbound nodes 9000 pv a1a2",
            "info depth 9 multipv 1 score cp 55 nodes 9000",
            "info string pv",
        ] {
            assert_eq!(numbered_line(other), None, "{other}");
        }
    }
}
