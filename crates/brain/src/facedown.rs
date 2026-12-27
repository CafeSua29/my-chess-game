//! Playing with pieces that lie face down (`facedown`, cờ úp, roadmap 44) where everything else is in
//! sight. Nobody knows what lies under a piece, the bot no more than its opponent, but the view says
//! which pieces are left to lie there ([`chess_core::FaceDown`]). The bot deals them at random under
//! the pieces face down, many times, searches every move on each deal as if all were known, and
//! plays the move with the best average [`expectation`]. A capture is then worth what lies there on
//! average, and a piece is turned up where that does good whatever it turns out to be.
//!
//! In the fog the deal is part of each guess of the board ([`crate::belief`]).

use std::thread;
use std::time::Instant;

use chess_core::{Board, Color, Face, GameState, KindId, Move, Piece, PlayerView, Rng, Square, Variant, deal_under};

use crate::fog::{FogChoice, bounded, expectation, threads};
use crate::position::Position;
use crate::search::{Eval, Limits, score_and_count};

/// Deals for one move, two for each of the threads there may be. Twice as many, each searched less
/// deep, lost to it; half as many played about as well (measured in docs/rules/bots.md).
const DEALS: usize = 8;
/// Nodes that pay for one deal when the thinking is limited by nodes.
const NODES_PER_DEAL: u64 = 1_000;
/// Share of the thinking time spent on the deals, in percent.
const TIME_SHARE: u32 = 90;
/// What a move loses, in millionths like [`crate::fog::CERTAIN`], for each time the bot already
/// played it in this position: nothing else tells the deals that the game goes round in circles.
const REPEAT: i64 = 20_000;

/// Whether the piece on `square` lies face down.
pub(crate) fn lies(view: &PlayerView, square: Square) -> bool {
    view.facedown
        .as_ref()
        .is_some_and(|known| known.squares.contains(&square))
}

/// What may lie under the pieces of `color`, one entry for each piece.
pub(crate) fn pool(variant: &Variant, view: &PlayerView, color: Color) -> Vec<KindId> {
    view.facedown
        .iter()
        .flat_map(|known| &known.pools)
        .filter(|pool| pool.color == color)
        .flat_map(|pool| &pool.pieces)
        .filter_map(|piece| Some((variant.kind_by_id(&piece.kind)?, piece.count)))
        .flat_map(|(kind, count)| std::iter::repeat_n(kind, usize::from(count)))
        .collect()
}

/// What a piece of `color` that lies face down is worth on average, in centipawns.
pub(crate) fn average(variant: &Variant, view: &PlayerView, color: Color) -> u32 {
    let pool = pool(variant, view, color);
    let total: u32 = pool.iter().map(|&kind| variant.kind(kind).value).sum();
    total / u32::try_from(pool.len()).unwrap_or(u32::MAX).max(1)
}

/// A guess of what every covered piece on `board` is, and whose (banqi): the pieces left, dealt over
/// their squares.
fn deal_covered(variant: &Variant, view: &PlayerView, board: &mut Board, rng: &mut Rng) {
    let mut left: Vec<(Color, KindId)> = variant
        .players()
        .iter()
        .flat_map(|&color| pool(variant, view, color).into_iter().map(move |kind| (color, kind)))
        .collect();
    let covered: Vec<(Square, Piece)> = board.pieces().filter(|(_, piece)| piece.is_down()).collect();
    for (square, piece) in covered {
        if left.is_empty() {
            break;
        }
        let (color, kind) = left.swap_remove(rng.index(left.len()));
        board.set(
            square,
            Some(Piece {
                color,
                face: Face::Down(kind),
                ..piece
            }),
        );
    }
}

/// Puts what may lie there under the pieces of `color` face down on `board`.
pub(crate) fn deal(variant: &Variant, view: &PlayerView, board: &mut Board, color: Color, rng: &mut Rng) {
    if variant.facedown {
        deal_under(variant, board, color, &pool(variant, view, color), rng);
    }
}

/// The best of `moves` over many deals of what lies under the pieces face down on `board`, what the
/// view shows. `repeats[i]` is how many times the bot already played `moves[i]` in this position.
/// `None` when no deal could be searched in time.
pub(crate) fn choose(
    variant: &Variant,
    view: &PlayerView,
    board: &Board,
    moves: &[Move],
    repeats: &[u32],
    limits: Limits,
    rng: &mut Rng,
) -> Option<FogChoice> {
    let started = Instant::now();
    let deals = match limits.time {
        Some(_) => DEALS,
        None => usize::try_from(limits.nodes / NODES_PER_DEAL)
            .unwrap_or(DEALS)
            .clamp(1, DEALS),
    };
    let pools: Vec<(Color, Vec<KindId>)> = variant
        .players()
        .iter()
        .map(|&color| (color, pool(variant, view, color)))
        .collect();
    let guesses: Vec<GameState> = (0..deals)
        .filter_map(|_| {
            let mut board = board.clone();
            if variant.covered.is_some() {
                deal_covered(variant, view, &mut board, rng);
            } else {
                for (color, pool) in &pools {
                    deal_under(variant, &mut board, *color, pool, rng);
                }
            }
            let position = Position::from_view_and_board(variant, view, board).ok()?;
            Some(position.state)
        })
        .collect();
    if guesses.is_empty() {
        return None;
    }
    let threads = threads().min(guesses.len());
    let rounds = u32::try_from(guesses.len().div_ceil(threads)).unwrap_or(1);
    let share = limits.time.map(|time| time * TIME_SHARE / 100 / rounds);
    let budget = limits.nodes / guesses.len() as u64;

    // Thread `t` searches deals t, t + threads, t + 2 * threads…, each for its share of the time: one
    // ply deeper as long as it lasts. What a deal says are the scores of its last whole iteration.
    let mut rows: Vec<(usize, Vec<Option<i32>>)> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|first| {
                let guesses = &guesses;
                scope.spawn(move || {
                    let mut done = Vec::new();
                    for (round, index) in (0u32..).zip((first..guesses.len()).step_by(threads)) {
                        let end = share.map(|share| started + share * (round + 1));
                        let row = deepen(variant, &guesses[index], moves, budget, end, limits);
                        if let Some(row) = row {
                            done.push((index, row));
                        }
                    }
                    done
                })
            })
            .collect();
        // A thread that panicked loses its deals; the others still count.
        workers
            .into_iter()
            .filter_map(|worker| worker.join().ok())
            .flatten()
            .collect()
    });
    // Added up in the order they were dealt: with a node limit the bot always picks the same move.
    rows.sort_by_key(|(index, _)| *index);
    if rows.is_empty() {
        return None;
    }
    let averages: Vec<Option<i64>> = (0..moves.len())
        .map(|slot| {
            let scores: Vec<i64> = rows
                .iter()
                .filter_map(|(_, row)| row[slot].map(|score| expectation(bounded(score))))
                .collect();
            let count = i64::try_from(scores.len()).ok().filter(|&count| count > 0)?;
            let again = i64::from(repeats.get(slot).copied().unwrap_or(0));
            Some(scores.iter().sum::<i64>() / count - REPEAT * again)
        })
        .collect();
    let mut best: Option<(usize, i64)> = None;
    for (slot, average) in averages.iter().enumerate() {
        if let Some(average) = *average
            && best.is_none_or(|(_, best)| average > best)
        {
            best = Some((slot, average));
        }
    }
    best.map(|(slot, _)| FogChoice {
        best: moves[slot].clone(),
        guesses: rows.len(),
        judged: 0,
        scores: moves.iter().cloned().zip(averages).collect(),
    })
}

/// The scores of `moves` on one deal, searched one ply deeper at a time until `nodes` are spent or the
/// time is up; `None` when not even the first ply was finished.
fn deepen(
    variant: &Variant,
    guess: &GameState,
    moves: &[Move],
    nodes: u64,
    end: Option<Instant>,
    limits: Limits,
) -> Option<Vec<Option<i32>>> {
    let mut best = None;
    let mut spent = 0;
    for depth in 1..=limits.depth {
        let time = end.map(|end| end.saturating_duration_since(Instant::now()));
        if time.is_some_and(|time| time.is_zero()) || spent >= nodes {
            break;
        }
        let within = Limits {
            nodes: nodes - spent,
            depth: limits.depth,
            time,
            earlier: limits.earlier,
        };
        let (row, used) = score_and_count(variant, guess, moves, depth, Eval::Full, within);
        spent = spent.saturating_add(used);
        match row {
            Some(row) => best = Some(row),
            None => break,
        }
    }
    best
}
