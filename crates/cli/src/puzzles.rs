//! `chess-cli puzzles`: plays quick games of the search against itself and keeps the positions with
//! exactly one way to win in a few moves. With `--games` the positions are those the players of the
//! shipped games had on the board in their last moves (roadmap 61).

use std::collections::HashSet;
use std::fmt::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use chess_brain::mate::{MateSolver, attacks_rival, left_out};
use chess_brain::partner::needs;
use chess_brain::patterns::{PATTERNS, mate_patterns};
use chess_brain::search::{Limits, MATE_BOUND, search};
use chess_brain::{Brain, GreedyBrain};
use chess_core::{GameState, Move, Rng, Variant, view_for};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{LibraryHead, Request, Response};

pub struct Wanted {
    pub count: usize,
    /// Longest win.
    pub moves: u32,
    pub seed: u64,
    pub time: Duration,
    pub threads: usize,
}

struct Found {
    fen: String,
    mate: u32,
    line: Vec<Move>,
    rating: u32,
    themes: Vec<&'static str>,
    /// The game it comes from, where it comes from a shipped one.
    source: Option<String>,
}

/// Positions the solver may look at for one candidate: first to see whether there is a win by checks
/// alone, then to work out every way to win.
const GLANCE_NODES: u64 = 6_000;
const SOLVER_NODES: u64 = 400_000;
/// Positions the players of the games look at for a move.
const SEARCH_NODES: u64 = 800;
/// The score from which a position is worth a look, in centipawns.
const AHEAD: i32 = 300;
/// The moves at the end of a shipped game that are looked at: masters give up before the mate, so
/// the wins stand on the board in the last moves.
const TAIL: usize = 12;
/// What a puzzle of a shipped game is about, besides its mate.
const FROM_A_GAME: &str = "master";

/// The file for data/puzzles/.
pub fn make(variant: &Variant, wanted: &Wanted) -> String {
    let start = Instant::now();
    let found: Mutex<Vec<Found>> = Mutex::new(Vec::new());
    let next = AtomicU64::new(wanted.seed);
    let positions = AtomicU64::new(0);
    let share = wanted.count.div_ceil(usize::try_from(wanted.moves).unwrap_or(1).max(1));
    let full = |found: &[Found]| {
        (1..=wanted.moves).all(|mate| found.iter().filter(|entry| entry.mate == mate).count() >= share)
    };
    std::thread::scope(|scope| {
        for _ in 0..wanted.threads.max(1) {
            scope.spawn(|| {
                while start.elapsed() < wanted.time {
                    let mut rng = Rng::new(next.fetch_add(1, Ordering::Relaxed));
                    for entry in play(variant, wanted.moves, &mut rng, &positions) {
                        let mut found = found.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                        let same = found.iter().filter(|other| other.mate == entry.mate).count();
                        if same < share && !found.iter().any(|other| other.fen == entry.fen) {
                            found.push(entry);
                        }
                        if full(&found) {
                            return;
                        }
                    }
                }
            });
        }
    });
    let mut found = found.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
    found.sort_by(|a, b| (a.rating, &a.fen).cmp(&(b.rating, &b.fen)));
    let mut text = format!(
        "# Made by `chess-cli puzzles --variant {} --count {} --moves {} --seed {}`: positions with one\n\
         # way to win in the fewest moves. Not written by hand.\n\
         variant = \"{}\"\n",
        variant.id, wanted.count, wanted.moves, wanted.seed, variant.id
    );
    write_puzzles(&mut text, &format!("{}-", variant.id), &found);
    let count = |mate: u32| found.iter().filter(|entry| entry.mate == mate).count();
    let counts: Vec<String> = (1..=wanted.moves)
        .map(|mate| format!("{} in {mate}", count(mate)))
        .collect();
    let games = next.load(Ordering::Relaxed) - wanted.seed;
    let positions = positions.load(Ordering::Relaxed);
    eprintln!(
        "{}: {} from {games} games of {positions} moves ({:.0?})",
        variant.id,
        counts.join(", "),
        start.elapsed()
    );
    text
}

/// The puzzles as tables of a file of data/puzzles, each position once.
fn write_puzzles(text: &mut String, prefix: &str, found: &[Found]) {
    let mut ids = HashSet::new();
    for entry in found {
        let id = format!("{prefix}{:08x}", hash(&entry.fen));
        if !ids.insert(id.clone()) {
            continue;
        }
        let moves: Vec<String> = entry.line.iter().map(ToString::to_string).collect();
        let _ = write!(
            text,
            "\n[[puzzles]]\nid = \"{id}\"\nfen = \"{}\"\nmoves = \"{}\"\nrating = {}\nthemes = {:?}\n",
            entry.fen,
            moves.join(" "),
            entry.rating,
            entry.themes
        );
        if let Some(source) = &entry.source {
            let _ = writeln!(
                text,
                "source = \"{}\"",
                source.replace('\\', "\\\\").replace('"', "\\\"")
            );
        }
    }
}

/// The file for data/puzzles/ with positions of the games shipped with the app (roadmap 61): wins the
/// players had on the board in their last moves, as many of each length as of any other, taken from all
/// the games alike.
pub fn mine(catalog: Catalog, variant: &str, wanted: &Wanted) -> Result<String, String> {
    let start = Instant::now();
    let rules = catalog
        .variant(variant)
        .ok_or_else(|| format!("unknown variant '{variant}'"))?
        .clone();
    let mut host = Host::new(catalog);
    let heads = match host.handle(Request::Library {
        variant: variant.to_string(),
    }) {
        Response::Library { games } => games,
        Response::Error { message } => return Err(message),
        other => return Err(format!("unexpected reply from the host: {other:?}")),
    };
    let mut games: Vec<Vec<Move>> = Vec::with_capacity(heads.len());
    for index in 0..heads.len() {
        let index = u32::try_from(index).map_err(|_| "too many games".to_string())?;
        match host.handle(Request::LibraryGame {
            variant: variant.to_string(),
            index,
        }) {
            Response::Records { records } => {
                games.push(
                    records
                        .into_iter()
                        .flat_map(|record| record.nodes)
                        .map(|node| node.mv.mv)
                        .collect(),
                );
            }
            Response::Error { message } => return Err(message),
            other => return Err(format!("unexpected reply from the host: {other:?}")),
        }
    }
    let next = AtomicUsize::new(0);
    let found: Mutex<Vec<Found>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..wanted.threads.max(1) {
            scope.spawn(|| {
                while start.elapsed() < wanted.time {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(moves) = games.get(index) else { return };
                    let puzzles = wins_at_the_end(&rules, moves, wanted.moves, &source_of(&heads[index]));
                    let mut found = found.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                    found.extend(puzzles);
                }
            });
        }
    });
    let looked = next.load(Ordering::Relaxed).min(games.len());
    let mut found = found.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
    // In no order of the games, and the same every time: the puzzles come from all the years.
    found.sort_by(|a, b| (hash(&a.fen), &a.fen).cmp(&(hash(&b.fen), &b.fen)));
    let share = wanted.count.div_ceil(usize::try_from(wanted.moves).unwrap_or(1).max(1));
    let mut kept: Vec<Found> = Vec::new();
    for entry in found {
        let same = kept.iter().filter(|other| other.mate == entry.mate).count();
        if same < share && !kept.iter().any(|other| other.fen == entry.fen) {
            kept.push(entry);
        }
    }
    kept.sort_by(|a, b| (a.rating, &a.fen).cmp(&(b.rating, &b.fen)));
    let mut text = format!(
        "# Made by `chess-cli puzzles --variant {variant} --games --count {} --moves {}`: positions of the games in\n\
         # data/games/{variant} with one way to win in the fewest moves. Not written by hand.\n\
         variant = \"{variant}\"\n",
        wanted.count, wanted.moves
    );
    write_puzzles(&mut text, &format!("{variant}-game-"), &kept);
    let counts: Vec<String> = (1..=wanted.moves)
        .map(|mate| format!("{} in {mate}", kept.iter().filter(|entry| entry.mate == mate).count()))
        .collect();
    eprintln!(
        "{variant}: {} from {looked} of {} games ({:.0?})",
        counts.join(", "),
        games.len(),
        start.elapsed()
    );
    Ok(text)
}

/// Who played a shipped game and where, as a puzzle tells it.
fn source_of(head: &LibraryHead) -> String {
    let name = |name: &str| {
        if name.is_empty() {
            "?".to_string()
        } else {
            name.to_string()
        }
    };
    let players = format!("{} – {}", name(&head.white), name(&head.black));
    if head.event.is_empty() {
        players
    } else {
        format!("{players}, {}", head.event)
    }
}

/// The puzzles in the last moves of a game, one of each length at most.
fn wins_at_the_end(variant: &Variant, moves: &[Move], most: u32, source: &str) -> Vec<Found> {
    let mut state = GameState::lined_up(variant);
    let mut out: Vec<Found> = Vec::new();
    for ply in 0..=moves.len() {
        if ply + TAIL >= moves.len()
            && let Some(mut found) = puzzle(variant, &state, most, false)
            && !out.iter().any(|other| other.mate == found.mate)
        {
            found.themes.insert(0, FROM_A_GAME);
            found.source = Some(source.to_string());
            out.push(found);
        }
        let Some(mv) = moves.get(ply) else { break };
        if state.outcome.is_some() || state.apply(variant, mv).is_err() {
            break;
        }
    }
    out
}

/// The text of a file of data/puzzles with the names of its mates written again: for when
/// [`mate_patterns`] learns something. Nothing else of the file changes.
pub fn retag(variant: &Variant, text: &str) -> Result<String, String> {
    let value = |line: &str, name: &str| -> Option<String> {
        let rest = line.strip_prefix(name)?.trim_start().strip_prefix('=')?.trim();
        Some(rest.trim_matches('"').to_string())
    };
    let mut out = String::with_capacity(text.len());
    let (mut fen, mut moves) = (String::new(), String::new());
    for line in text.lines() {
        if let Some(found) = value(line, "fen") {
            fen = found;
        } else if let Some(found) = value(line, "moves") {
            moves = found;
        }
        let Some(themes) = value(line, "themes") else {
            out.push_str(line);
            out.push('\n');
            continue;
        };
        let fail = |error: chess_core::CoreError| format!("{fen}: {error}");
        let mut state = GameState::from_fen(variant, &fen).map_err(fail)?;
        let mut last = None;
        for word in moves.split_whitespace() {
            let mv = Move::parse(word).map_err(fail)?;
            state.apply(variant, &mv).map_err(fail)?;
            last = Some(mv);
        }
        let last = last.ok_or_else(|| format!("{fen}: a puzzle without moves"))?;
        let mut kept: Vec<&str> = themes
            .split('"')
            .skip(1)
            .step_by(2)
            .filter(|theme| !PATTERNS.contains(theme))
            .collect();
        kept.extend(mate_patterns(variant, &state, &last));
        let _ = writeln!(out, "themes = {kept:?}");
    }
    Ok(out)
}

/// FNV-1a: the same position gets the same id every time the file is made.
pub fn hash(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

/// One quick game, with a random start so that no two are alike; the puzzles in it.
fn play(variant: &Variant, most: u32, rng: &mut Rng, positions: &AtomicU64) -> Vec<Found> {
    let mut state = if variant.covered.is_some() {
        GameState::dealt(variant, rng.next_u64())
    } else {
        GameState::lined_up(variant)
    };
    let mut out: Vec<Found> = Vec::new();
    let opening = 4 + rng.index(8);
    // Where everything is taken off the board in the end, the end is what to look at.
    let crowded = if variant.covered.is_some() {
        0
    } else {
        state.board.pieces().count() / 4
    };
    for ply in 0..240 {
        if state.outcome.is_some() {
            break;
        }
        let legal = state.legal_moves(variant);
        if legal.is_empty() {
            break;
        }
        positions.fetch_add(1, Ordering::Relaxed);
        // Now and then a bad move: puzzles come from mistakes.
        let mv = if ply < opening || rng.index(12) == 0 {
            legal[rng.index(legal.len())].clone()
        } else if state.board.pieces().any(|(_, piece)| piece.is_down()) {
            // Nothing to work out before all lies open.
            let mut greedy = GreedyBrain::new(rng.next_u64());
            let chosen = greedy.choose_move(variant, &view_for(variant, &state, state.to_move));
            chosen.unwrap_or_else(|| legal[0].clone())
        } else {
            let result = search(variant, &state, &legal, &[], Limits::nodes(SEARCH_NODES));
            // Far ahead, with an army still on the board: a win may be near.
            if (result.score >= AHEAD || feeds_the_partner(variant, &state))
                && state.board.pieces().count() >= crowded
                && let Some(found) = puzzle(variant, &state, most, result.score >= MATE_BOUND)
                && !out.iter().any(|other| other.mate == found.mate)
            {
                out.push(found);
            }
            result.best.unwrap_or_else(|| legal[0].clone())
        };
        if state.apply(variant, &mv).is_err() {
            break;
        }
    }
    out
}

/// Whether the side to move can take a piece now that wins the table of its partner.
fn feeds_the_partner(variant: &Variant, state: &GameState) -> bool {
    let Some(partner) = variant.partner(state.to_move) else {
        return false;
    };
    let wanted = needs(variant, &view_for(variant, state, partner)).wants;
    !wanted.is_empty()
        && state.legal_moves(variant).iter().any(|mv| {
            let taken = state.board.get(mv.to).filter(|piece| piece.color != state.to_move);
            taken.is_some_and(|piece| wanted.contains(&variant.kind(piece.origin.unwrap_or(piece.kind)).id))
        })
}

/// The position as a puzzle, when it is one: a win by checks, or any that the search `sees`, with a
/// single first move.
fn puzzle(variant: &Variant, state: &GameState, most: u32, sees: bool) -> Option<Found> {
    let fen = state.to_fen(variant)?;
    // The puzzle is what the FEN says, not the game it came from.
    let state = GameState::from_fen(variant, &fen).ok()?;
    // No check is given in duck chess and banqi: a win there is only found by looking at everything.
    let ducks = variant.duck.is_some();
    let checks = !ducks && variant.covered.is_none();
    let left_out = left_out(variant);
    let glance = MateSolver::new(variant, GLANCE_NODES)
        .checks_only()
        .distance(&state, most + left_out);
    let most = match glance {
        Ok(Some(moves)) => moves,
        _ if sees => most + left_out,
        _ if !checks => most.min(2),
        _ => return None,
    };
    let mut solver = MateSolver::new(variant, SOLVER_NODES);
    let whole = solver.distance(&state, most).ok()??;
    // A king that cannot be saved as it stands is no riddle.
    let mate = whole.checked_sub(left_out).filter(|&mate| mate > 0)?;
    let solutions = solver.solutions(&state, whole).ok()?;
    let [first] = solutions.as_slice() else { return None };
    let legal = state.legal_moves(variant);
    // One legal move is no riddle.
    if legal.len() < 6 {
        return None;
    }
    let mut line = solver.line(&state, whole).ok()?;
    let round = if ducks { 4 } else { 2 };
    let length = usize::try_from(mate - 1).ok()? * round + 1;
    if left_out > 0 {
        line.truncate(length);
    }
    if line.len() != length || line[0] != *first {
        return None;
    }
    let mut end = state.clone();
    for mv in &line {
        end.apply(variant, mv).ok()?;
    }
    if !solver.decided(&end, state.to_move).ok()? {
        return None;
    }
    let mut after = state.clone();
    let event = after.apply(variant, first).ok()?;
    if after.moves_duck() {
        after.apply(variant, line.get(1)?).ok()?;
    }
    let mut themes = Vec::new();
    let taken = |mv: &Move| {
        let mut next = after.at_table(variant, variant.table(state.to_move));
        next.apply(variant, mv)
            .is_ok_and(|event| event.captured.is_some() && event.captured_on.unwrap_or(mv.to) == first.to)
    };
    // Only the opponent at the same table takes it back.
    let answers = after.at_table(variant, variant.table(state.to_move));
    let sacrifice = after.outcome.is_none() && answers.legal_moves(variant).iter().any(taken);
    let checked = if variant.teams {
        attacks_rival(variant, &after, state.to_move)
    } else {
        after.in_check(variant)
    };
    let quiet = checks && after.outcome.is_none() && !checked;
    // One takes what the other mates with.
    let partners = variant.teams && line.iter().skip(2).step_by(2).any(Move::is_drop) && event.captured.is_some();
    if sacrifice {
        themes.push("sacrifice");
    }
    if quiet {
        themes.push("quiet");
    }
    if event.promoted_to.is_some() {
        themes.push("promotion");
    }
    if first.is_drop() {
        themes.push("drop");
    }
    if partners {
        themes.push("partner");
    }
    themes.extend(mate_patterns(variant, &end, line.last()?));
    let base = [500, 1_050, 1_600, 2_000][usize::try_from(mate - 1).unwrap_or(0).min(3)];
    let crowd = u32::try_from(legal.len()).unwrap_or(u32::MAX).min(120) * 4;
    let rating = base
        + crowd
        + if sacrifice { 180 } else { 0 }
        + if quiet { 260 } else { 0 }
        + if event.promoted_to.is_some() { 60 } else { 0 };
    let rating = if event.captured.is_some() {
        rating.saturating_sub(100)
    } else {
        rating
    };
    Some(Found {
        fen,
        mate,
        line,
        rating: rating / 10 * 10,
        themes,
        source: None,
    })
}
