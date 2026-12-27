//! `chess-cli appraise`: what a piece is worth in an army (roadmap 28), measured. The ordinary army
//! plays itself with one kind of piece swapped for the piece in question, from both sides of the
//! same random openings; how often that army wins says how much more, or less, the piece is worth
//! than the one it replaced.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use chess_brain::position::position_key;
use chess_brain::search::{Limits, search};
use chess_core::{
    Choices, Color, GameState, Outcome, PieceDef, PlacedPiece, PositionDef, Rng, Square, Variant, piece_cost,
    position_start,
};
use chess_data::Catalog;

pub struct Wanted {
    /// Piece ids; empty: every piece an army may have.
    pub pieces: Vec<String>,
    /// The piece they stand in for; `None`: the one closest in cost.
    pub place: Option<String>,
    /// Most games per piece. Fewer when the first ones already agree with the cost.
    pub games: u32,
    pub nodes: u64,
    pub seed: u64,
    pub threads: usize,
}

/// The game the pieces are tried in.
const MODE: &str = "classic";
const BOARD: &str = "square-8";
/// The pieces that make room for the one in question, and what they are worth: the closest to its
/// cost is taken.
const PLACES: [(&str, u32); 3] = [("knight", 300), ("rook", 500), ("queen", 900)];
/// Elo points a pawn is worth between two of these players, from pieces of known worth
/// (`docs/rules/pieces.md`).
const ELO_PER_PAWN: f64 = 60.0;
/// Random plies at the start of a game.
const OPENING: u32 = 4;
/// A lead that decides a game, in hundredths of a pawn, when it lasts this many plies.
const DECIDED: i32 = 1100;
const DECIDED_PLIES: u32 = 6;
const LONGEST: u32 = 200;
/// Games between two looks at the result, and how close to the cost the measure must be to stop.
const ROUND: u32 = 12;
const CLOSE: f64 = 100.0;

struct Trial<'a> {
    piece: &'a PieceDef,
    place: &'static str,
    worth: u32,
}

/// Prints a line per piece: id, cost, measured worth with its standard error, score, games.
pub fn run(catalog: &Catalog, wanted: &Wanted) -> Result<(), String> {
    let muster = catalog.muster(MODE, BOARD, 100)?;
    if let Some(id) = wanted
        .pieces
        .iter()
        .find(|id| !muster.pool.iter().any(|piece| piece.id == **id))
    {
        return Err(format!("no army of '{MODE}' on '{BOARD}' may have a '{id}'"));
    }
    if let Some(place) = wanted.place.as_deref()
        && !PLACES.iter().any(|(known, _)| *known == place)
    {
        return Err(format!(
            "'{place}' is not one of the pieces to stand in for: knight, rook, queen"
        ));
    }
    let trials: Vec<Trial> = muster
        .pool
        .iter()
        .copied()
        .filter(|piece| wanted.pieces.is_empty() || wanted.pieces.contains(&piece.id))
        .map(|piece| {
            let cost = piece_cost(piece);
            let (place, worth) = PLACES
                .into_iter()
                .filter(|(place, _)| match &wanted.place {
                    Some(only) => place == only,
                    None => *place != piece.id,
                })
                .min_by_key(|(_, worth)| worth.abs_diff(cost))
                .unwrap_or(PLACES[0]);
            Trial { piece, place, worth }
        })
        .collect();
    println!("piece\tcost\tworth\terror\tscore\tgames\tfor");
    let next = AtomicUsize::new(0);
    let failed: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..wanted.threads.max(1) {
            scope.spawn(|| {
                while let Some(trial) = trials.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match appraise(catalog, &muster.home, trial, wanted) {
                        Ok(line) => println!("{line}"),
                        Err(message) => {
                            *failed.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(message);
                        }
                    }
                }
            });
        }
    });
    match failed.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner()) {
        Some(message) => Err(message),
        None => Ok(()),
    }
}

fn appraise(catalog: &Catalog, home: &[(Square, &PieceDef)], trial: &Trial, wanted: &Wanted) -> Result<String, String> {
    let copies = home.iter().filter(|(_, piece)| piece.id == trial.place).count();
    let usual = catalog.compose(MODE, BOARD, 1)?;
    // The game with the new army as White, and as Black.
    let games: Vec<(Variant, GameState)> = [Color::White, Color::Black]
        .into_iter()
        .map(|tried| {
            let mut pieces = Vec::new();
            for color in [Color::White, Color::Black] {
                for &(square, piece) in home {
                    let id = if color == tried && piece.id == trial.place {
                        &trial.piece.id
                    } else {
                        &piece.id
                    };
                    pieces.push(PlacedPiece {
                        square: if color == Color::White {
                            square
                        } else {
                            Square::new(square.file, 7 - square.rank)
                        },
                        color,
                        piece: id.clone(),
                    });
                }
            }
            let position = PositionDef {
                pieces,
                to_move: Color::White,
                tiles: Vec::new(),
            };
            let choices = Choices {
                position: Some(position.clone()),
                ..Choices::default()
            };
            let variant = catalog.compose_with(MODE, BOARD, 1, &choices)?;
            let start = position_start(&variant, &position, &usual).map_err(|error| error.to_string())?;
            Ok((variant, start))
        })
        .collect::<Result<_, String>>()
        .map_err(|message| format!("'{}': {message}", trial.piece.id))?;
    let cost = f64::from(piece_cost(trial.piece));
    let mut scores: Vec<f64> = Vec::new();
    let mut found = (0.0, 0.0);
    for number in 0..wanted.games {
        let (variant, start) = &games[usize::from(number % 2 == 1)];
        let mut rng = Rng::new(wanted.seed + u64::from(number / 2));
        let white = play(variant, start, wanted.nodes, &mut rng);
        scores.push(if number % 2 == 0 { white } else { 1.0 - white });
        if (number + 1) % ROUND == 0 || number + 1 == wanted.games {
            found = worth(&scores, trial.worth, copies);
            if (found.0 - cost).abs() + found.1 < CLOSE {
                break;
            }
        }
    }
    let score = scores.iter().sum::<f64>() / scores.len() as f64;
    Ok(format!(
        "{}\t{cost}\t{:.0}\t{:.0}\t{score:.2}\t{}\t{}",
        trial.piece.id,
        found.0,
        found.1,
        scores.len(),
        trial.place
    ))
}

/// What one of `copies` pieces is worth that were swapped for pieces worth `replaced`, by the
/// scores of their army, with the standard error.
fn worth(scores: &[f64], replaced: u32, copies: usize) -> (f64, f64) {
    let games = scores.len() as f64;
    // Half a game each way keeps a clean sweep finite.
    let score = (scores.iter().sum::<f64>() + 0.5) / (games + 1.0);
    let spread = scores.iter().map(|one| (one - score).powi(2)).sum::<f64>() / games;
    let per_copy = 100.0 / ELO_PER_PAWN / copies.max(1) as f64;
    let elo = 400.0 * (score / (1.0 - score)).log10();
    let slope = 400.0 / std::f64::consts::LN_10 / (score * (1.0 - score));
    let error = slope * (spread.max(0.05) / games).sqrt();
    (f64::from(replaced) + elo * per_copy, error * per_copy)
}

/// One game of the search against itself; what White scored.
fn play(variant: &Variant, start: &GameState, nodes: u64, rng: &mut Rng) -> f64 {
    let mut state = start.clone();
    let mut decided = 0;
    let mut last = 0;
    // Told to the search, so that whoever is ahead does not repeat the position.
    let mut seen: Vec<u64> = Vec::new();
    for ply in 0..LONGEST {
        if state.outcome.is_some() {
            break;
        }
        let legal = state.legal_moves(variant);
        if legal.is_empty() {
            break;
        }
        seen.push(position_key(variant, &state));
        let mv = if ply < OPENING {
            legal[rng.index(legal.len())].clone()
        } else {
            let result = search(variant, &state, &legal, &seen, Limits::nodes(nodes));
            last = if state.to_move == Color::White {
                result.score
            } else {
                -result.score
            };
            decided = if last.abs() >= DECIDED { decided + 1 } else { 0 };
            if decided >= DECIDED_PLIES {
                break;
            }
            result.best.unwrap_or_else(|| legal[0].clone())
        };
        if state.apply(variant, &mv).is_err() {
            break;
        }
    }
    match state.outcome {
        Some(Outcome::Win { winner, .. }) => f64::from(u8::from(winner == Color::White)),
        Some(Outcome::Draw { .. }) => 0.5,
        // Broken off: whoever was clearly ahead.
        None if last >= 300 => 1.0,
        None if last <= -300 => 0.0,
        None => 0.5,
    }
}
