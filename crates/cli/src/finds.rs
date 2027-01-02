//! `chess-cli finds` (roadmap 47): has Pikafish make the exercises of xiangqi that need an engine to be
//! sure of: moves that win something (`data/puzzles/`), and endings to win or to hold
//! (`data/endgames/`). Each thread has an engine of its own.

use std::fmt::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use chess_core::{Color, GameState, Move, Outcome, Rng, Variant, view_for};
use chess_data::ENDGAME_THEMES;
use chess_fsf::{Line, Score};
use chess_pikafish::{PikafishSetup, Session, find_move};

use crate::puzzles::hash;

pub struct Wanted {
    /// Puzzles in all, or endings of each theme.
    pub count: usize,
    pub seed: u64,
    pub time: Duration,
    pub threads: usize,
}

/// A game is thought through this far when it is only played, looked at for a riddle, and settled.
const PLAY_NODES: u64 = 3_000;
const GLANCE_NODES: u64 = 60_000;
const SURE_NODES: u64 = 900_000;
/// A puzzle leaves the solver this far ahead, and any other move this much worse.
const AHEAD: i32 = 250;
const MARGIN: i32 = 250;
/// An ending is won from this score on, and held up to that one.
const WON: i32 = 500;
const HELD: i32 = 120;
/// Most moves of the solver.
const LONGEST: usize = 3;

struct Engine<'a> {
    variant: &'a Variant,
    session: Session,
}

impl Engine<'_> {
    fn lines(&mut self, state: &GameState, nodes: u64, count: usize) -> Result<Vec<Line>, String> {
        let view = view_for(self.variant, state, state.to_move);
        // What the final word is given on is thought about afresh.
        let lines = if nodes >= SURE_NODES {
            self.session.judge(&view, nodes, count)
        } else {
            self.session.glance(&view, nodes, count)
        };
        lines.map_err(|error| {
            let fen = state.to_fen(self.variant).unwrap_or_default();
            format!("{error} at {fen}")
        })
    }

    fn mv(&self, state: &GameState, line: &Line) -> Result<Move, String> {
        let view = view_for(self.variant, state, state.to_move);
        find_move(&view, &line.moves[0]).ok_or_else(|| format!("{} is not legal", line.moves[0]))
    }

    fn best(&mut self, state: &GameState, nodes: u64) -> Result<(Move, i32), String> {
        let lines = self.lines(state, nodes, 1)?;
        Ok((self.mv(state, &lines[0])?, worth(lines[0].score)))
    }
}

fn worth(score: Score) -> i32 {
    match score {
        Score::Centipawns(score) => score.clamp(-9_000, 9_000),
        Score::Mate(moves) if moves > 0 => 10_000 - moves,
        Score::Mate(moves) => -10_000 - moves,
    }
}

/// Runs `find` on every thread, each with its engine and random numbers of its own, until it says that
/// there is enough or the time is up.
fn search(
    variant: &Variant,
    setup: &PikafishSetup,
    wanted: &Wanted,
    find: &(dyn Fn(&mut Engine, &mut Rng) -> Result<bool, String> + Sync),
) -> Result<(), String> {
    let start = Instant::now();
    let next = AtomicU64::new(wanted.seed);
    let enough = AtomicBool::new(false);
    let failed: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..wanted.threads.max(1) {
            scope.spawn(|| {
                let run = || -> Result<(), String> {
                    let mut engine = Engine {
                        variant,
                        session: Session::start(setup, variant)?,
                    };
                    while start.elapsed() < wanted.time && !enough.load(Ordering::Relaxed) {
                        let mut rng = Rng::new(next.fetch_add(1, Ordering::Relaxed));
                        match find(&mut engine, &mut rng) {
                            Ok(done) => {
                                if done {
                                    enough.store(true, Ordering::Relaxed);
                                }
                            }
                            // One position too strange for the engine does not end a long run.
                            Err(error) => {
                                eprintln!("{error}: the engine starts again");
                                engine.session = Session::start(setup, variant)?;
                            }
                        }
                    }
                    Ok(())
                };
                if let Err(error) = run() {
                    *lock(&failed) = Some(error);
                }
            });
        }
    });
    failed.into_inner().unwrap_or_default().map_or(Ok(()), Err)
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Gain {
    fen: String,
    line: Vec<Move>,
    rating: u32,
    themes: Vec<&'static str>,
}

/// The file of puzzles that win something, for data/puzzles/.
pub fn gains(variant: &Variant, setup: &PikafishSetup, wanted: &Wanted) -> Result<String, String> {
    let found: Mutex<Vec<Gain>> = Mutex::new(Vec::new());
    search(variant, setup, wanted, &|engine, rng| {
        for gain in played(engine, rng)? {
            let mut found = lock(&found);
            if found.len() < wanted.count && found.iter().all(|other| other.fen != gain.fen) {
                found.push(gain);
            }
        }
        Ok(lock(&found).len() >= wanted.count)
    })?;
    let mut found = found.into_inner().unwrap_or_default();
    found.sort_by(|a, b| (a.rating, &a.fen).cmp(&(b.rating, &b.fen)));
    let mut text = format!(
        "# Made by `chess-cli finds --kind gains --count {} --seed {}` with Pikafish: positions of games\n\
         # where one move wins something and every other one is much worse. Not written by hand.\n\
         variant = \"{}\"\ngain = true\n",
        wanted.count, wanted.seed, variant.id
    );
    for gain in &found {
        let moves: Vec<String> = gain.line.iter().map(ToString::to_string).collect();
        let _ = write!(
            text,
            "\n[[puzzles]]\nid = \"{}-gain-{:08x}\"\nfen = \"{}\"\nmoves = \"{}\"\nrating = {}\nthemes = {:?}\n",
            variant.id,
            hash(&gain.fen),
            gain.fen,
            moves.join(" "),
            gain.rating,
            gain.themes
        );
    }
    eprintln!("{} puzzles that win something", found.len());
    Ok(text)
}

/// One even game, and at most three riddles: what one side could have done about a slip of the other
/// that was not made.
fn played(engine: &mut Engine, rng: &mut Rng) -> Result<Vec<Gain>, String> {
    let variant = engine.variant;
    let mut state = GameState::new(variant);
    let mut out = Vec::new();
    for ply in 0..90 {
        if state.outcome.is_some() || out.len() == 3 {
            break;
        }
        let lines = engine.lines(&state, if ply < 14 { 800 } else { PLAY_NODES }, 14)?;
        let best = worth(lines[0].score);
        if best.abs() > 300 {
            break;
        }
        let slips: Vec<&Line> = lines
            .iter()
            .filter(|line| best - worth(line.score) >= AHEAD - 50)
            .collect();
        if ply >= 14 && !slips.is_empty() {
            let mv = engine.mv(&state, slips[rng.index(slips.len())])?;
            let mut after = state.clone();
            let event = after.apply(variant, &mv).map_err(|error| error.to_string())?;
            if after.outcome.is_none() {
                out.extend(gain(engine, &after, event.captured.is_some().then_some(mv.to))?);
            }
        }
        let sound: Vec<&Line> = lines.iter().filter(|line| best - worth(line.score) <= 60).collect();
        let mv = engine.mv(&state, sound[rng.index(sound.len())])?;
        state.apply(variant, &mv).map_err(|error| error.to_string())?;
    }
    Ok(out)
}

/// The best line is clearly ahead and the next one gives most of it away.
fn stands_out(best: &Line, other: &Line, margin: i32) -> bool {
    let (best, other) = (worth(best.score), worth(other.score));
    // In a won position any move will do.
    best - other >= margin && other < 350
}

fn gain(engine: &mut Engine, state: &GameState, taken_on: Option<chess_core::Square>) -> Result<Option<Gain>, String> {
    let variant = engine.variant;
    let Some(fen) = state.to_fen(variant) else {
        return Ok(None);
    };
    // The puzzle is what the FEN says, not the game it came from.
    let start = GameState::from_fen(variant, &fen).map_err(|error| error.to_string())?;
    if start.legal_moves(variant).len() < 12 {
        return Ok(None);
    }
    let mut now = start.clone();
    let mut line = Vec::new();
    while line.len() / 2 < LONGEST {
        for nodes in [PLAY_NODES, GLANCE_NODES, SURE_NODES] {
            let lines = engine.lines(&now, nodes, 2)?;
            let sure = match lines.as_slice() {
                [best, other] => {
                    worth(best.score) >= AHEAD
                        && !matches!(best.score, Score::Mate(1..=3))
                        && stands_out(best, other, MARGIN)
                }
                _ => false,
            };
            if !sure {
                // The last answer of the other side is no part of it.
                line.pop();
                return Ok((!line.is_empty())
                    .then(|| told(engine, &fen, &start, line))
                    .transpose()?
                    .flatten());
            }
            let best = engine.mv(&now, &lines[0])?;
            // Taking back is no riddle, nor is taking what is seen to hang at once.
            if line.is_empty()
                && nodes == PLAY_NODES
                && now.board.get(best.to).is_some()
                && (taken_on == Some(best.to) || engine.best(&now, 40)?.0 == best)
            {
                return Ok(None);
            }
            if nodes == SURE_NODES {
                line.push(best);
            }
        }
        now.apply(variant, &line[line.len() - 1])
            .map_err(|error| error.to_string())?;
        if now.outcome.is_some() || line.len() / 2 + 1 == LONGEST {
            break;
        }
        let (reply, _) = engine.best(&now, SURE_NODES)?;
        now.apply(variant, &reply).map_err(|error| error.to_string())?;
        line.push(reply);
        if now.outcome.is_some() {
            line.pop();
            break;
        }
    }
    told(engine, &fen, &start, line)
}

fn told(engine: &mut Engine, fen: &str, start: &GameState, line: Vec<Move>) -> Result<Option<Gain>, String> {
    let variant = engine.variant;
    let first = &line[0];
    let mut after = start.clone();
    let event = after.apply(variant, first).map_err(|error| error.to_string())?;
    let value = |kind| variant.kind(kind).value;
    let taken = event.captured.map_or(0, |captured| value(captured.kind));
    let given = after.legal_moves(variant).iter().any(|mv| mv.to == first.to) && value(event.piece) > taken;
    let check = after.in_check(variant);
    let mut themes = Vec::new();
    if given {
        themes.push("sacrifice");
    }
    if check {
        themes.push("check");
    }
    if taken > 0 {
        themes.push("capture");
    }
    if !check && taken == 0 {
        themes.push("quiet");
    }
    // The less the engine has to think to see it, the easier it is.
    let mut effort = 0;
    for nodes in [40, 250, 1_500, 9_000, 50_000] {
        if engine.best(start, nodes)?.0 == *first {
            break;
        }
        effort += 1;
    }
    let turns = u32::try_from(line.len() / 2 + 1).unwrap_or(1);
    let rating = 850 + effort * 240 + (turns - 1) * 180 + if given { 180 } else { 0 } + if check { 0 } else { 120 };
    Ok(Some(Gain {
        fen: fen.to_string(),
        line,
        rating: rating.min(2_800),
        themes,
    }))
}

struct Ending {
    theme: &'static str,
    win: bool,
    fen: String,
    rating: u32,
}

/// The attacking pieces of a theme.
fn attackers(theme: &str) -> &'static [&'static str] {
    match theme {
        "soldier" => &["soldier"],
        "two_soldiers" => &["soldier", "soldier"],
        "horse" => &["horse"],
        "cannon" => &["cannon", "advisor"],
        "chariot" => &["chariot"],
        "horse_soldier" => &["horse", "soldier"],
        "cannon_soldier" => &["cannon", "soldier", "advisor"],
        "horse_cannon" => &["horse", "cannon"],
        "two_horses" => &["horse", "horse"],
        "two_cannons" => &["cannon", "cannon", "advisor"],
        "chariot_horse" => &["chariot", "horse"],
        _ => &["chariot", "cannon"],
    }
}

/// What the other side may have to hold them with.
fn defenders(theme: &str) -> &'static [&'static [&'static str]] {
    match theme {
        "soldier" | "horse" | "cannon" => &[
            &[],
            &["advisor"],
            &["elephant"],
            &["advisor", "advisor"],
            &["elephant", "elephant"],
            &["advisor", "elephant"],
        ],
        "two_soldiers" => &[
            &["advisor"],
            &["elephant"],
            &["advisor", "advisor"],
            &["elephant", "elephant"],
            &["advisor", "elephant"],
            &["horse"],
            &["cannon"],
        ],
        "chariot" => &[
            &["advisor", "advisor"],
            &["elephant", "elephant"],
            &["horse"],
            &["cannon"],
            &["horse", "advisor"],
            &["cannon", "advisor", "advisor"],
            &["advisor", "advisor", "elephant", "elephant"],
            &["soldier", "soldier"],
        ],
        "horse_soldier" | "cannon_soldier" | "two_horses" | "two_cannons" | "horse_cannon" => &[
            &["advisor", "advisor"],
            &["elephant", "elephant"],
            &["advisor", "advisor", "elephant", "elephant"],
            &["advisor", "elephant", "elephant"],
            &["horse", "advisor", "advisor"],
            &["cannon", "advisor", "elephant"],
            &["horse", "elephant"],
            &["soldier", "advisor", "advisor"],
        ],
        _ => &[
            &["advisor", "advisor", "elephant", "elephant"],
            &["horse", "advisor", "advisor"],
            &["cannon", "elephant", "elephant"],
            &["horse", "cannon"],
            &["chariot"],
            &["chariot", "advisor"],
            &["chariot", "advisor", "advisor"],
            &["chariot", "elephant", "elephant"],
            &["horse", "cannon", "advisor", "advisor"],
            &["chariot", "advisor", "advisor", "elephant", "elephant"],
        ],
    }
}

/// A random square for `piece` of the side at the bottom, as file and rank from its own corner.
fn place(piece: &str, rng: &mut Rng) -> (usize, usize) {
    const ADVISOR: [(usize, usize); 5] = [(3, 0), (5, 0), (4, 1), (3, 2), (5, 2)];
    const ELEPHANT: [(usize, usize); 7] = [(2, 0), (6, 0), (0, 2), (4, 2), (8, 2), (2, 4), (6, 4)];
    match piece {
        "general" => (3 + rng.index(3), rng.index(3)),
        "advisor" => ADVISOR[rng.index(ADVISOR.len())],
        "elephant" => ELEPHANT[rng.index(ELEPHANT.len())],
        // Across the river: before that it does not matter where it stands.
        "soldier" => (rng.index(9), 5 + rng.index(4)),
        _ => (rng.index(9), rng.index(10)),
    }
}

/// A random position of `theme`; `None` when the pieces do not fit or it is no quiet start.
fn position(variant: &Variant, theme: &str, attacker_moves: bool, rng: &mut Rng) -> Option<GameState> {
    let mut board = [[None::<char>; 9]; 10];
    let mut put = |piece: &str, color: Color, rng: &mut Rng| -> Option<()> {
        let kind = variant.kind(variant.kind_by_id(piece)?);
        for _ in 0..20 {
            let (file, rank) = place(piece, rng);
            let (file, rank, letter) = match color {
                Color::White => (file, rank, kind.symbol.to_ascii_uppercase()),
                _ => (8 - file, 9 - rank, kind.symbol.to_ascii_lowercase()),
            };
            if board[rank][file].is_none() {
                board[rank][file] = Some(letter);
                return Some(());
            }
        }
        None
    };
    // The attacker is Red when it wins; the one who holds the draw is Red too: the player.
    let (strong, weak) = if attacker_moves {
        (Color::White, Color::Black)
    } else {
        (Color::Black, Color::White)
    };
    put("general", strong, rng)?;
    put("general", weak, rng)?;
    for piece in attackers(theme) {
        put(piece, strong, rng)?;
    }
    let held = defenders(theme);
    for piece in held[rng.index(held.len())] {
        put(piece, weak, rng)?;
    }
    let rows: Vec<String> = board
        .iter()
        .rev()
        .map(|row| {
            let mut text = String::new();
            let mut empty = 0;
            for cell in row {
                match cell {
                    None => empty += 1,
                    Some(letter) => {
                        if empty > 0 {
                            text.push_str(&empty.to_string());
                            empty = 0;
                        }
                        text.push(*letter);
                    }
                }
            }
            if empty > 0 {
                text.push_str(&empty.to_string());
            }
            text
        })
        .collect();
    let state = GameState::from_fen(variant, &format!("{} w - - 0 1", rows.join("/"))).ok()?;
    let quiet = !state.in_check(variant)
        && !chess_fsf::can_take_royal(variant, &state)
        && state.outcome.is_none()
        && state.legal_moves(variant).len() >= 4;
    quiet.then_some(state)
}

/// Plays `state` out, both sides at their best. How it ended, and after how many moves.
fn play_out(engine: &mut Engine, state: &GameState, plies: u32) -> Result<(Option<Outcome>, u32), String> {
    let mut now = state.clone();
    for ply in 0..plies {
        if now.outcome.is_some() {
            return Ok((now.outcome, ply));
        }
        let (mv, _) = engine.best(&now, 40_000)?;
        now.apply(engine.variant, &mv).map_err(|error| error.to_string())?;
    }
    Ok((now.outcome, plies))
}

fn ending(engine: &mut Engine, theme: &'static str, win: bool, rng: &mut Rng) -> Result<Option<Ending>, String> {
    let variant = engine.variant;
    let Some(state) = position(variant, theme, win, rng) else {
        return Ok(None);
    };
    let legal = state.legal_moves(variant).len();
    // Cheap looks first: most positions are lost at once, or any move will do.
    let mut good = 0;
    for nodes in [4_000, 60_000, SURE_NODES] {
        let lines = engine.lines(&state, nodes, 40)?;
        let best = worth(lines[0].score);
        good = lines
            .iter()
            .filter(|line| worth(line.score) >= if win { WON } else { -HELD })
            .count();
        // Not every move may do, and not only taking a piece that was left standing.
        if good * 3 > legal * 2 || win && best < WON || !win && best.abs() > HELD {
            return Ok(None);
        }
        let first = engine.mv(&state, &lines[0])?;
        if state.board.get(first.to).is_some() {
            return Ok(None);
        }
    }
    let (outcome, plies) = play_out(engine, &state, if win { 90 } else { 60 })?;
    let holds = !matches!(outcome, Some(Outcome::Win { .. }));
    let wins = matches!(
        outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    );
    // A win in three or fewer is a puzzle, not an ending.
    if win && (!wins || plies < 7) || !win && !holds {
        return Ok(None);
    }
    let Some(fen) = state.to_fen(variant) else {
        return Ok(None);
    };
    let few = u32::try_from((legal - good.min(legal)) * 500 / legal).unwrap_or(0);
    let rating = if win { 600 + plies * 11 + few } else { 900 + few * 2 };
    Ok(Some(Ending {
        theme,
        win,
        fen,
        rating: rating / 10 * 10,
    }))
}

/// The file of endings, for data/endgames/: `count` of each theme, two thirds of them to win.
pub fn endgames(variant: &Variant, setup: &PikafishSetup, wanted: &Wanted) -> Result<String, String> {
    let to_hold = wanted.count / 3;
    let share = |win: bool| if win { wanted.count - to_hold } else { to_hold };
    let found: Mutex<Vec<Ending>> = Mutex::new(Vec::new());
    search(variant, setup, wanted, &|engine, rng| {
        let missing: Vec<(&'static str, bool)> = {
            let found = lock(&found);
            let have = |theme, win| {
                found
                    .iter()
                    .filter(|ending| (ending.theme, ending.win) == (theme, win))
                    .count()
            };
            ENDGAME_THEMES
                .iter()
                .flat_map(|&theme| [(theme, true), (theme, false)])
                .filter(|&(theme, win)| have(theme, win) < share(win))
                .collect()
        };
        if missing.is_empty() {
            return Ok(true);
        }
        let (theme, win) = missing[rng.index(missing.len())];
        if let Some(ending) = ending(engine, theme, win, rng)? {
            let mut found = lock(&found);
            let have = found
                .iter()
                .filter(|other| (other.theme, other.win) == (theme, win))
                .count();
            if have < share(win) && found.iter().all(|other| other.fen != ending.fen) {
                found.push(ending);
            }
        }
        Ok(false)
    })?;
    let mut found = found.into_inner().unwrap_or_default();
    let order = |theme: &str| ENDGAME_THEMES.iter().position(|other| *other == theme);
    found.sort_by(|a, b| (order(a.theme), !a.win, a.rating, &a.fen).cmp(&(order(b.theme), !b.win, b.rating, &b.fen)));
    let mut text = format!(
        "# Made by `chess-cli finds --kind endgames --count {} --seed {}` with Pikafish, which weighed each\n\
         # position and played it out. Red is the player. Not written by hand.\n\
         variant = \"{}\"\n",
        wanted.count, wanted.seed, variant.id
    );
    for ending in &found {
        let _ = write!(
            text,
            "\n[[endgames]]\nid = \"{}-{}-{:08x}\"\ntheme = \"{}\"\ngoal = \"{}\"\nfen = \"{}\"\nrating = {}\n",
            variant.id,
            ending.theme.replace('_', "-"),
            hash(&ending.fen),
            ending.theme,
            if ending.win { "win" } else { "draw" },
            ending.fen,
            ending.rating
        );
    }
    eprintln!("{} endings", found.len());
    Ok(text)
}
