//! Playing in the fog (roadmap 03), whether the enemy royal piece is in sight or not: a search of
//! the visible board alone would walk into the pieces the fog hides. The bot guesses the
//! whole board many times from its [`Belief`], scores every legal move on each guess with a short
//! search ([`score_moves`]: the move, then the captures that follow), and plays the move with the
//! best average [`expectation`]. A guess in which the enemy royal piece stands where the move
//! attacks it scores high ([`crate::eval::evaluate_fog`]), so the bot goes where the enemy royal
//! piece probably is; a guess in which a hidden enemy piece takes the bot's own royal piece scores
//! as a loss, so the bot keeps it away from where enemy pieces probably are.
//!
//! The guesses are drawn in order from the bot's seed and searched on a few threads. Their scores
//! are added up in the order they were drawn: with a node limit the bot always picks the same move.
//!
//! A [`Judge`] from outside may have a say on every guess (roadmap 41): on a guess nothing is hidden,
//! so an engine that knows nothing of fog can look at it.

use std::ops::Range;
use std::thread;
use std::time::{Duration, Instant};

use chess_core::{
    Board, Color, GameState, Move, Outcome, Piece, PlayerView, Rng, Square, Variant, ViewCell, is_shot_down, movegen,
};

use crate::belief::Belief;
use crate::eval::evaluate_fog;
use crate::facedown;
use crate::position::{Position, cargo_at, view_board};
use crate::search::{Eval, Limits, MATE_BOUND, score_moves, stop_turn};
use crate::sight::moves_royal;

/// The score of a won or lost guess, in centipawns, before [`expectation`]: near the ends of its
/// scale, so that a loss in one guess out of ten costs about a tenth of a won game.
const DECISIVE: i32 = 20_000;
/// Cost of walking the royal piece about without taking anything: out of its corner it is easier
/// to find in the fog.
const ROYAL_WALK: i32 = 60;
/// The top of the scale of [`expectation`]: a won game.
pub(crate) const CERTAIN: i64 = 1_000_000;
/// The lead, in centipawns, at which [`expectation`] is three quarters of [`CERTAIN`].
const EVEN: i64 = 400;
/// Most guesses for one move with a node limit, and the fewest drawn with a time limit.
const MAX_GUESSES: usize = 48;
/// Guesses drawn per second of thinking time with a time limit. More than a slow machine gets
/// through: the guesses left when the time is up are not searched.
const GUESSES_PER_SECOND: u128 = 480;
/// Most guesses for one move with a time limit: they are all drawn before the search starts.
const MAX_TIMED_GUESSES: usize = 1_000;
/// Nodes each guess gets when the search is limited by nodes.
const NODES_PER_GUESS: u64 = 2_000;
/// Share of the thinking time spent on guesses, in percent; the rest is drawing them and slack.
const TIME_SHARE: u32 = 80;
/// Where there are far more moves than this (Cờ Tư Lệnh), all of them are judged on the first guess
/// of each thread, and only this many go on to the others.
const SHORTLIST: usize = 16;
/// With less time than this, the threads share the moves of the very first guess instead of taking a
/// guess each: one guess takes about a tenth of a second there, and a bot that finishes none falls
/// back on the board in sight.
const HURRY: Duration = Duration::from_millis(400);
/// Threads at most.
pub(crate) const MAX_THREADS: usize = 4;
/// What it costs when every enemy move would bring a piece onto the bot's royal piece; a share
/// of it when some do. The enemy then takes it on its next move unless the bot sees it coming.
const DANGER: i32 = 10_000;
/// Bonus when the bot will be able to attack the enemy royal piece on its next move.
const APPROACH: i32 = 200;
/// What a move loses, in millionths like [`CERTAIN`], for each time the bot already played it
/// from the same sight: it led back to what the bot sees now, so playing it again goes round in
/// circles. Pieces that come back after dying, or a move that a piece in the fog keeps blocking,
/// would otherwise repeat until the move limit. Larger than the small differences between quiet
/// moves; growing with every repeat, it ends any circle.
const REPEAT: i64 = 20_000;

/// How much the word of a [`Judge`] weighs against the bot's own score, in percent (measured in
/// docs/rules/bots.md).
const JUDGE_WEIGHT: i64 = 50;

/// Judges the moves of a guess from outside this crate (roadmap 41): an engine that plays the game
/// when nothing is hidden. It is given guesses only, never the game itself.
pub trait Judge: Send {
    /// The score of each of `moves` for the side to move in `guess`, in centipawns, or beyond
    /// [`MATE_BOUND`] when the game is won or lost; `None` for a move it has nothing to say about.
    /// `None` for all of them when it failed: the bot then goes by its own scores.
    fn judge(&mut self, variant: &Variant, guess: &GameState, moves: &[Move]) -> Option<Vec<Option<i32>>>;
}

/// How many guesses are searched at a time on this computer: a bot with that many judges has one for
/// each.
pub fn threads() -> usize {
    thread::available_parallelism()
        .map_or(1, |threads| threads.get())
        .clamp(1, MAX_THREADS)
}

/// What one guess says about every move: the scores of the bot's own search, and of its judge.
struct Row {
    own: Vec<Option<i32>>,
    theirs: Option<Vec<Option<i32>>>,
}

impl Row {
    /// How good the move `slot` is there, on the scale of [`expectation`], when playing it costs
    /// `walk`.
    fn worth(&self, slot: usize, walk: i32) -> Option<i64> {
        let own = expectation(bounded(self.own[slot]?) - walk);
        let theirs = self.theirs.as_ref().and_then(|theirs| theirs[slot]);
        Some(theirs.map_or(own, |score| {
            let theirs = expectation(bounded(score) - walk);
            (own * (100 - JUDGE_WEIGHT) + theirs * JUDGE_WEIGHT) / 100
        }))
    }
}

/// The move to play, how many guesses it was judged on, and the average [`expectation`] of every
/// move less [`REPEAT`] for each of its repeats, in millionths (`None` for a move no guess could
/// score), in the order of the moves given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FogChoice {
    pub best: Move,
    pub guesses: usize,
    /// How many of them a [`Judge`] had its say on.
    pub judged: usize,
    pub scores: Vec<(Move, Option<i64>)>,
}

/// Picks one of `moves` (the legal moves of `view`, in the order to prefer among equals).
/// `repeats[i]` is how many times the bot already played `moves[i]` from the same sight. Each thread
/// asks one of `judges`, as far as they go. `None` when no guess could be built or searched in time.
#[allow(clippy::too_many_arguments)]
pub fn choose(
    variant: &Variant,
    view: &PlayerView,
    belief: &Belief,
    moves: &[Move],
    repeats: &[u32],
    limits: Limits,
    rng: &mut Rng,
    judges: &mut [Box<dyn Judge>],
) -> Option<FogChoice> {
    let started = Instant::now();
    let base = view_board(variant, view).ok()?;
    let (count, per_guess) = match limits.time {
        Some(time) => {
            let count = usize::try_from(time.as_millis() * GUESSES_PER_SECOND / 1000).unwrap_or(usize::MAX);
            (count.clamp(MAX_GUESSES, MAX_TIMED_GUESSES), u64::MAX)
        }
        None => {
            let count = usize::try_from(limits.nodes / NODES_PER_GUESS)
                .unwrap_or(MAX_GUESSES)
                .clamp(1, MAX_GUESSES);
            (count, limits.nodes / count as u64)
        }
    };
    let sampler = belief.sampler(variant, view, &base);
    let guesses: Vec<GameState> = (0..count)
        .filter_map(|_| {
            let (mut board, hand) = sampler.draw_with_hand(variant, rng);
            facedown::deal(variant, view, &mut board, view.perspective, rng);
            Position::from_view_and_board(variant, view, board)
                .ok()
                .map(|position| {
                    let mut state = position.state;
                    if variant.drops.is_some() {
                        state.hands[view.perspective.opposite().index()] = hand;
                    }
                    state
                })
        })
        .collect();
    if guesses.is_empty() {
        return None;
    }
    let deadline = limits.time.map(|time| started + time * TIME_SHARE / 100);
    let threads = threads().min(guesses.len());

    // Thread `t` searches guesses t, t + threads, t + 2 * threads… until the time is up.
    let mut judge_all = |moves: &[Move], range: Range<usize>| -> Vec<(usize, Row)> {
        thread::scope(|scope| {
            let judges = judges.iter_mut().map(Some).chain(std::iter::repeat_with(|| None));
            let workers: Vec<_> = (0..threads)
                .zip(judges)
                .map(|(first, mut outside)| {
                    let (guesses, range) = (&guesses, range.clone());
                    scope.spawn(move || {
                        let mut done = Vec::new();
                        for index in (range.start + first..range.end).step_by(threads) {
                            let guess_limits = match deadline {
                                Some(deadline) => {
                                    let now = Instant::now();
                                    if now >= deadline {
                                        break;
                                    }
                                    Limits {
                                        nodes: per_guess,
                                        depth: 64,
                                        time: Some(deadline - now),
                                        earlier: limits.earlier,
                                    }
                                }
                                None => Limits {
                                    earlier: limits.earlier,
                                    ..Limits::nodes(per_guess)
                                },
                            };
                            // A guess cut short by the limits is left out: every move must be compared
                            // on the same guesses.
                            if let Some(own) = judge(variant, &guesses[index], moves, guess_limits, deadline) {
                                let theirs = outside
                                    .as_mut()
                                    .and_then(|judge| judge.judge(variant, &guesses[index], moves));
                                done.push((index, Row { own, theirs }));
                            }
                        }
                        done
                    })
                })
                .collect();
            // A thread that panicked loses its guesses; the others still count.
            workers
                .into_iter()
                .filter_map(|worker| worker.join().ok())
                .flatten()
                .collect()
        })
    };

    let walks: Vec<i32> = moves
        .iter()
        .map(|mv| {
            if walks_the_royal_piece(variant, view, mv) {
                ROYAL_WALK
            } else {
                0
            }
        })
        .collect();
    // Few guesses are searched, but all of them tell whether a flight ends in anti-air fire.
    let downed: Vec<Vec<bool>> = moves
        .iter()
        .map(|mv| {
            guesses
                .iter()
                .map(|guess| is_shot_down(variant, &guess.board, mv))
                .collect()
        })
        .collect();
    let averages = |scored: &[(usize, Row)]| -> Vec<Option<i64>> {
        moves
            .iter()
            .enumerate()
            .map(|(slot, mv)| {
                let down = &downed[slot];
                let average = |fallen: bool| {
                    let scores: Vec<i64> = scored
                        .iter()
                        .filter(|(index, _)| down[*index] == fallen)
                        .filter_map(|(_, row)| row.worth(slot, walks[slot]))
                        .collect();
                    (!scores.is_empty()).then(|| scores.iter().sum::<i64>() / scores.len() as i64)
                };
                let (arrives, falls) = (average(false), average(true));
                let shot = down.iter().filter(|down| **down).count();
                let score = if shot == 0 {
                    arrives?
                } else {
                    let falls = falls.or_else(|| {
                        let guess = guesses.iter().zip(down).find(|(_, down)| **down)?.0;
                        wreck(variant, guess, mv)
                    })?;
                    let arrives = arrives.unwrap_or(falls);
                    weigh(arrives, falls, shot, guesses.len())
                };
                Some(score - REPEAT * i64::from(repeats.get(slot).copied().unwrap_or(0)))
            })
            .collect()
    };

    let shortlisted = limits.time.is_some() && variant.has_combined_arms() && moves.len() > 2 * SHORTLIST;
    let hurried = shortlisted && limits.time.is_some_and(|time| time < HURRY);
    let first = match (shortlisted, hurried) {
        (false, _) => guesses.len(),
        (true, false) => threads,
        (true, true) => 1,
    };
    let mut scored = if let (true, Some(deadline)) = (hurried, deadline) {
        // The threads share the moves of the first guess, the most promising first, and keep what
        // they judged when the time runs out (roadmap 30): a bot in a hurry that threw it all away
        // fell back on the board in sight about one time in five.
        let limits = Limits {
            nodes: per_guess,
            depth: 64,
            time: Some(deadline.saturating_duration_since(Instant::now())),
            earlier: limits.earlier,
        };
        let order = hurry_order(variant, view, moves, &downed);
        let shares: Vec<Vec<usize>> = (0..threads)
            .map(|first| order.iter().skip(first).step_by(threads).copied().collect())
            .collect();
        let mut row = vec![None; moves.len()];
        let first_guess = &guesses[0];
        thread::scope(|scope| {
            let workers: Vec<_> = shares
                .iter()
                .map(|share| {
                    let part: Vec<Move> = share.iter().map(|&slot| moves[slot].clone()).collect();
                    scope.spawn(move || judge_until(variant, first_guess, &part, limits, deadline))
                })
                .collect();
            for (share, worker) in shares.iter().zip(workers) {
                if let Ok(scores) = worker.join() {
                    for (&slot, score) in share.iter().zip(scores) {
                        row[slot] = score;
                    }
                }
            }
        });
        if row.iter().all(Option::is_none) {
            Vec::new()
        } else {
            vec![(0, Row { own: row, theirs: None })]
        }
    } else {
        judge_all(moves, 0..first)
    };
    scored.sort_by_key(|(index, _)| *index);
    if scored.is_empty() {
        return None;
    }
    let mut averages_now = averages(&scored);
    if shortlisted {
        // The most promising moves alone go on to the other guesses.
        let mut order: Vec<usize> = (0..moves.len()).filter(|&slot| averages_now[slot].is_some()).collect();
        order.sort_by_key(|&slot| std::cmp::Reverse(averages_now[slot]));
        order.truncate(SHORTLIST);
        let kept: Vec<Move> = order.iter().map(|&slot| moves[slot].clone()).collect();
        let everywhere = |scores: Vec<Option<i32>>| {
            let mut row = vec![None; moves.len()];
            for (&slot, score) in order.iter().zip(scores) {
                row[slot] = score;
            }
            row
        };
        for (index, row) in judge_all(&kept, first..guesses.len()) {
            let row = Row {
                own: everywhere(row.own),
                theirs: row.theirs.map(everywhere),
            };
            scored.push((index, row));
        }
        let every = averages(&scored);
        averages_now = (0..moves.len())
            .map(|slot| every[slot].filter(|_| order.contains(&slot)))
            .collect();
    }
    let averages = averages_now;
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
        guesses: scored.len(),
        judged: scored.iter().filter(|(_, row)| row.theirs.is_some()).count(),
        scores: moves.iter().cloned().zip(averages).collect(),
    })
}

/// The worth of a flight that ends in anti-air fire in `shot` of `guesses`: `falls` in those,
/// `arrives` in the others.
fn weigh(arrives: i64, falls: i64, shot: usize, guesses: usize) -> i64 {
    let share = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
    (arrives * share(guesses - shot) + falls * share(shot)) / share(guesses).max(1)
}

/// How good `guess` is for the bot, on the scale of [`expectation`], once its aircraft that plays `mv`
/// has been shot down there.
fn wreck(variant: &Variant, guess: &GameState, mv: &Move) -> Option<i64> {
    let me = guess.to_move;
    let mut after = guess.clone();
    after.apply(variant, mv).ok()?;
    let score = match after.outcome {
        Some(Outcome::Win { winner, .. }) if winner == me => DECISIVE,
        Some(Outcome::Win { .. }) => -DECISIVE,
        Some(Outcome::Draw { .. }) => 0,
        None if after.to_move == me => evaluate_fog(variant, &after),
        None => -evaluate_fog(variant, &after),
    };
    Some(expectation(bounded(score)))
}

/// Drops judged for one move: there may be hundreds, and every move is played out on every guess.
const MAX_DROPS: usize = 24;

/// `moves` with only the [`MAX_DROPS`] most promising drops: those that attack valuable pieces in
/// sight, or stand close to where the enemy royal piece is believed to be or to the bot's own.
/// The other moves stay, all in their order.
pub fn worth_trying(variant: &Variant, view: &PlayerView, belief: &Belief, moves: &[Move]) -> Vec<Move> {
    if moves.iter().filter(|mv| mv.is_drop()).count() <= MAX_DROPS {
        return moves.to_vec();
    }
    let board = crate::sight::visible_board(variant, view);
    let near = |at: Option<Square>, square: Square| {
        at.map_or(0, |at| {
            let distance = variant.nearness(at, square);
            60 / i64::from(distance.max(1))
        })
    };
    let theirs = belief
        .ghosts()
        .iter()
        .find(|ghost| variant.kind(ghost.kind).royal)
        .map(|ghost| ghost.square);
    let mine = board
        .pieces()
        .find(|(_, piece)| piece.color == view.perspective && variant.kind(piece.kind).royal)
        .map(|(square, _)| square);
    let mut ranked: Vec<(i64, usize)> = moves
        .iter()
        .enumerate()
        .filter(|(_, mv)| mv.is_drop())
        .map(|(index, mv)| {
            let Some(kind) = mv.promotion.as_deref().and_then(|id| variant.kind_by_id(id)) else {
                return (i64::MIN, index);
            };
            let mut after = board.clone();
            after.set(mv.to, Some(Piece::new(view.perspective, kind)));
            let attacked: i64 = movegen::destinations_from(variant, &after, mv.to)
                .into_iter()
                .filter_map(|square| after.get(square))
                .filter(|piece| piece.color != view.perspective)
                .map(|piece| {
                    let kind = variant.kind(piece.kind);
                    if kind.royal { 2_000 } else { i64::from(kind.value) }
                })
                .sum();
            (attacked + 2 * near(theirs, mv.to) + near(mine, mv.to), index)
        })
        .collect();
    // The order given breaks ties, so the choice only depends on the view and the bot's seed.
    ranked.sort_by_key(|&(worth, index)| (std::cmp::Reverse(worth), index));
    let kept: Vec<usize> = ranked.into_iter().take(MAX_DROPS).map(|(_, index)| index).collect();
    moves
        .iter()
        .enumerate()
        .filter(|(index, mv)| !mv.is_drop() || kept.contains(index))
        .map(|(_, mv)| mv.clone())
        .collect()
}

/// The scores of `moves` on one guess: [`score_moves`] (the move and the captures that follow),
/// plus the [`outlook`] of the board after the move. `None` when the limits stop the search.
fn judge(
    variant: &Variant,
    guess: &GameState,
    moves: &[Move],
    limits: Limits,
    deadline: Option<Instant>,
) -> Option<Vec<Option<i32>>> {
    let me = guess.to_move;
    let scores = score_moves(variant, guess, moves, 1, Eval::Fog, limits)?;
    let mut judged = Vec::with_capacity(moves.len());
    for (mv, score) in moves.iter().zip(scores) {
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return None;
        }
        judged.push(score.map(|score| {
            if score.abs() >= MATE_BOUND {
                return score;
            }
            let mut child = guess.clone();
            if child.apply(variant, mv).is_err() {
                return score;
            }
            // The first step of a turn is judged as if the turn ended there.
            let after = stop_turn(variant, &child).unwrap_or(child);
            if after.to_move != me && after.outcome.is_none() {
                score + outlook(variant, &after.board, me)
            } else {
                score
            }
        }));
    }
    Some(judged)
}

/// Like [`judge`], one move after the other until `deadline`: the moves not reached by then score
/// `None`.
fn judge_until(
    variant: &Variant,
    guess: &GameState,
    moves: &[Move],
    limits: Limits,
    deadline: Instant,
) -> Vec<Option<i32>> {
    let mut judged = vec![None; moves.len()];
    for (slot, mv) in moves.iter().enumerate() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let limits = Limits {
            time: Some(left),
            ..limits
        };
        match judge(variant, guess, std::slice::from_ref(mv), limits, Some(deadline)) {
            Some(scores) => judged[slot] = scores[0],
            None => break,
        }
    }
    judged
}

/// The slots of `moves` in the order a bot in a hurry judges them: first the moves whose aircraft
/// is shot down on the fewest guesses (`downed`), and among those the best captures in sight, as
/// `greedy` sees them; otherwise in the order given.
fn hurry_order(variant: &Variant, view: &PlayerView, moves: &[Move], downed: &[Vec<bool>]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..moves.len()).collect();
    order.sort_by_key(|&slot| {
        let shot = downed[slot].iter().filter(|down| **down).count();
        (
            shot,
            std::cmp::Reverse(crate::greedy::score(variant, view, &moves[slot])),
        )
    });
    order
}

/// What the board after a move of `me` promises beyond the captures: minus [`DANGER`] times the
/// share of the enemy moves after which an enemy piece attacks the royal piece of `me`, plus
/// [`APPROACH`] when `me` has a move to a square the enemy does not attack, from which it attacks
/// the enemy royal piece.
fn outlook(variant: &Variant, board: &Board, me: Color) -> i32 {
    let enemy = me.opposite();
    let royal = |color: Color| {
        board
            .pieces()
            .find(|(_, piece)| piece.color == color && variant.holds_royal(*piece))
            .map(|(square, _)| square)
    };
    let (Some(mine), Some(theirs)) = (royal(me), royal(enemy)) else {
        return 0;
    };
    let (enemy_moves, dangerous) = movegen::threats(variant, board, enemy, mine);
    let danger = i64::from(DANGER) * dangerous.len() as i64 / enemy_moves.max(1) as i64;
    // The attacker must be safe where it lands: on the board after its move, no enemy piece may
    // take it there.
    let approach = movegen::threats(variant, board, me, theirs)
        .1
        .into_iter()
        .any(|(from, landing)| {
            let mut after = board.clone();
            // A piece that shoots stays where it is (roadmap 23).
            if landing != from {
                after.set(landing, after.get(from));
                after.set(from, None);
            }
            !movegen::is_attacked(variant, &after, landing, enemy)
        });
    i32::from(approach) * APPROACH - i32::try_from(danger).unwrap_or(DANGER)
}

/// How good a score is, between 0 (lost) and [`CERTAIN`] (won), half of it for an even score.
/// The guesses are averaged on this scale rather than in centipawns: it flattens out as the score
/// grows, so a gamble that wins big in a few guesses and loses a queen in the others does not
/// outweigh a quiet move that keeps a clear lead in all of them.
pub(crate) fn expectation(score: i32) -> i64 {
    let score = i64::from(score);
    CERTAIN / 2 + CERTAIN / 2 * score / (score.abs() + EVEN)
}

/// A score with wins and losses brought down to [`DECISIVE`], so that averages stay meaningful.
pub(crate) fn bounded(score: i32) -> i32 {
    if score >= MATE_BOUND {
        DECISIVE
    } else if score <= -MATE_BOUND {
        -DECISIVE
    } else {
        score.clamp(1 - DECISIVE, DECISIVE - 1)
    }
}

/// `mv` moves a royal piece of the bot without taking a piece in sight, in a game where that
/// piece does not win by walking to a goal.
fn walks_the_royal_piece(variant: &Variant, view: &PlayerView, mv: &Move) -> bool {
    if let Some(goal) = variant.goal()
        && variant
            .kinds()
            .iter()
            .zip(&goal.kinds)
            .any(|(kind, counts)| kind.royal && *counts)
    {
        return false;
    }
    let at = |square: chess_core::Square| {
        &view.cells[usize::from(square.rank) * usize::from(view.width) + usize::from(square.file)]
    };
    let royal = matches!(at(mv.from), ViewCell::Piece { color, kind, .. }
    if *color == view.perspective && variant.kind_by_id(kind).is_some_and(|kind| {
        let piece = Piece {
            cargo: cargo_at(variant, view, mv.from),
            ..Piece::new(*color, kind)
        };
        moves_royal(variant, piece, mv)
    }));
    let takes = matches!(at(mv.to), ViewCell::Piece { color, .. } if *color != view.perspective);
    royal && !mv.is_in_place() && !takes
}
