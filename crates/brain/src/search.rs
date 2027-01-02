//! Negamax with alpha-beta pruning over [`GameState`] positions rebuilt from a view: iterative
//! deepening, quiescence search, MVV-LVA and killer move ordering, and a transposition table.
//! Moves are made by the rules engine itself (`GameState::apply`), so the search can never
//! disagree with the rules. A move after which the same side moves again (a turn with several
//! moves) is searched like any other, without flipping the score; it costs one ply of depth.
//!
//! In a plain game ([`is_plain`]) the search also looks less at what is unlikely to matter: null
//! move, late move reductions, reverse futility, razoring, delta pruning, and it leaves out the
//! captures that lose material in the quiescence search. Each was kept because the bot won more
//! games with it (`docs/rules/bots.md`).

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use chess_core::{
    Color, GameState, LIFT_ACTION, Move, Outcome, PlayerView, STOP_ACTION, Variant, WinCondition, movegen,
    visible_squares,
};

use crate::duck;
use crate::eval::{evaluate_fog, evaluate_for, evaluate_within};
use crate::partner::FarTable;
use crate::position::{army_value, position_key};

/// Score of winning right now; a win `n` plies away scores `MATE - n`.
pub const MATE: i32 = 1_000_000;
const INFINITY: i32 = 2 * MATE;
/// Scores beyond this are wins or losses, not evaluations.
pub const MATE_BOUND: i32 = MATE - 10_000;
/// Value of capturing a royal piece when ordering moves.
const ROYAL_ORDER_VALUE: i32 = 100_000;
/// What a position that comes back is worth to a side in check, where perpetual check loses.
const PERPETUAL_CHECK: i32 = 2_000;
/// What a position that comes back is worth to the side with more points, where a drawn game goes
/// by points.
const POINTS_LEAD: i32 = 1_000;
/// Deepest quiescence line, counted from where the main search stopped.
const QUIESCENCE_DEPTH: u32 = 8;
/// How deep in the quiescence search the moves that take pieces aside (withdrawing, approaching,
/// pinching, coordinating) are looked at: finding them means trying every move of those pieces.
const ASIDE_DEPTH: u32 = 2;
/// Moves searched at full depth before the drops that follow are first tried one ply shallower; in
/// Cờ Tư Lệnh, with a hundred moves in a position, all the quiet ones that follow.
const FULL_DEPTH_MOVES: usize = 6;
/// A drop this close to the enemy royal piece (king steps) is tried before the quiet moves.
const NEAR_ROYAL: u8 = 2;
/// The transposition table is emptied when it reaches this many entries.
const TABLE_LIMIT: usize = 1 << 20;
/// Null move: a side needs this much in pieces that are neither royal nor pawns before its turn is
/// passed to see whether the position holds anyway (with less, having to move may be what loses).
const NULL_ARMY: u32 = 500;
/// The turn is passed from this depth on, and what follows is searched this many plies less (one
/// more for every four plies of depth).
const NULL_DEPTH: u32 = 3;
const NULL_LESS: u32 = 2;
/// Reverse futility: up to this depth, a side this far above what it needs, for each ply left, is
/// taken to stay above it.
const RFP_DEPTH: u32 = 3;
const RFP_MARGIN: i32 = 120;
/// Razoring: one ply from the end, a side this far below what it needs only looks at captures.
const RAZOR_MARGIN: i32 = 300;
/// Late move reductions: from this depth on, the quiet moves after this many are first tried less
/// deep.
const LMR_DEPTH: u32 = 3;
const LMR_MOVES: usize = 3;
/// Delta pruning: the quiescence search leaves out a capture that would still leave the side to
/// move this far below what it already has.
const DELTA_MARGIN: i32 = 200;
/// A capture gives more than it takes when the piece that takes is worth this much more than the
/// one taken, and can be taken back.
const UNEVEN_TRADE: i32 = 50;

/// Two sides, one move a turn, nothing hidden, a king to mate or take, a board that stays as it is:
/// the game the usual ways of looking less at unlikely moves were made for. They rest on what holds
/// there: a move can only help the side that makes it, a capture wins the piece taken and no more,
/// and the score of a quiet position says who is ahead. Elsewhere the search looks at everything.
fn is_plain(variant: &Variant) -> bool {
    variant.players().len() == 2
        && !variant.teams
        && matches!(variant.win, WinCondition::Checkmate | WinCondition::CaptureRoyal)
        && !variant.hides()
        && !variant.has_secrets()
        && !variant.has_combined_arms()
        && variant.duck.is_none()
        && variant.atomic == 0
        && !variant.forced_capture
        && !variant.stalemate_wins
        && !variant.pass
        && !variant.benedict
        && variant.moves_per_turn <= 1
        && variant.moves_by_side.is_none()
        && variant.progressive <= 1
        && variant.events().is_empty()
        && !variant.portals_move()
        // An item kills or turns a piece without a capture.
        && !variant.has_items()
}

/// When to stop thinking. The search stops at whichever limit comes first. Without a time limit
/// the result only depends on the position, the moves and the limits: same input, same move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Positions to visit at most.
    pub nodes: u64,
    /// Deepest full-width iteration.
    pub depth: u32,
    pub time: Option<Duration>,
    /// Not a limit but what is at stake: in the last game of a match for points, what White and
    /// Black brought from the earlier games ([`PlayerView::earlier_points`]). A finished game is then
    /// won, lost or drawn by the total (roadmap 30).
    pub earlier: Option<[u32; 2]>,
}

impl Limits {
    pub const fn nodes(nodes: u64) -> Limits {
        Limits {
            nodes,
            depth: 64,
            time: None,
            earlier: None,
        }
    }

    pub const fn time(time: Duration) -> Limits {
        Limits {
            nodes: u64::MAX,
            depth: 64,
            time: Some(time),
            earlier: None,
        }
    }

    /// These limits for the game `view` shows: with what the earlier games of a match brought.
    pub fn for_view(self, view: &PlayerView) -> Limits {
        Limits {
            earlier: <[u32; 2]>::try_from(view.earlier_points.as_slice()).ok(),
            ..self
        }
    }
}

/// How the search judges a quiet position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eval {
    /// [`evaluate`]: material, placement, mobility, cornering the enemy royal piece.
    Full,
    /// [`evaluate_fog`], for the guesses of a board in the fog: material, and royal pieces under
    /// attack.
    Fog,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    /// The move to play; `None` only when there was no move to choose from.
    pub best: Option<Move>,
    /// Score of `best` for the side to move, in centipawns, or near [`MATE`] for a forced result.
    pub score: i32,
    /// Deepest iteration that finished.
    pub depth: u32,
    pub nodes: u64,
}

/// Searches `root` and picks one of `moves` (all of which must be legal there). `history` holds the
/// keys of earlier positions of the game: reaching one again counts as a draw where the variant
/// counts repetitions.
pub fn search(variant: &Variant, root: &GameState, moves: &[Move], history: &[u64], limits: Limits) -> SearchResult {
    search_beside(variant, root, moves, history, limits, None)
}

/// [`search`] at one of two tables (bughouse), where `far` says what the pieces taken here are worth at
/// the other one.
pub(crate) fn search_beside(
    variant: &Variant,
    root: &GameState,
    moves: &[Move],
    history: &[u64],
    limits: Limits,
    far: Option<FarTable>,
) -> SearchResult {
    if moves.len() <= 1 {
        // Nothing to choose: the bot plays it without thinking.
        return SearchResult {
            best: moves.first().cloned(),
            score: 0,
            depth: 0,
            nodes: 0,
        };
    }
    let mut searcher = Searcher::new(variant, limits, Eval::Full, history);
    searcher.side = root.to_move;
    searcher.far = far;
    searcher.root(root, moves)
}

/// Like [`search`], for who wants the score and not only the move: a single move is searched too.
pub fn weigh(variant: &Variant, root: &GameState, moves: &[Move], limits: Limits) -> SearchResult {
    let mut searcher = Searcher::new(variant, limits, Eval::Full, &[]);
    searcher.side = root.to_move;
    searcher.root(root, moves)
}

/// The score of each of `moves` at `root`, for the side to move there: the move, `depth - 1` more
/// plies of search (at least 1), then the quiescence search. Unlike [`search`], every move gets an
/// exact score, so that moves can be compared over several guessed positions. A move the engine
/// refuses there scores `None`. The whole result is `None` when the limits stop the search first.
pub fn score_moves(
    variant: &Variant,
    root: &GameState,
    moves: &[Move],
    depth: u32,
    eval: Eval,
    limits: Limits,
) -> Option<Vec<Option<i32>>> {
    score_and_count(variant, root, moves, depth, eval, limits).0
}

/// [`score_moves`], and how many nodes that took.
pub(crate) fn score_and_count(
    variant: &Variant,
    root: &GameState,
    moves: &[Move],
    depth: u32,
    eval: Eval,
    limits: Limits,
) -> (Option<Vec<Option<i32>>>, u64) {
    let mut searcher = Searcher::new(variant, limits, eval, &[]);
    searcher.side = root.to_move;
    searcher.path.push(position_key(variant, root));
    let mut scores = Vec::with_capacity(moves.len());
    for mv in moves {
        let mut child = root.clone();
        if child.apply(variant, mv).is_err() {
            scores.push(None);
            continue;
        }
        let score = searcher.child(root, &child, depth.max(1) - 1, -INFINITY, INFINITY, 1);
        if searcher.aborted {
            return (None, searcher.nodes);
        }
        scores.push(Some(score));
    }
    (Some(scores), searcher.nodes)
}

/// In Cờ Tư Lệnh, the position once the side to move, in the middle of a turn, stops there. `None` when
/// no turn is in progress, or it may not stop, and in the other games: there the bot did not win more
/// games this way (measured in `docs/rules/bots.md`).
pub(crate) fn stop_turn(variant: &Variant, state: &GameState) -> Option<GameState> {
    let pending = state
        .pending
        .as_ref()
        .filter(|pending| pending.may_stop && variant.has_combined_arms())?;
    let mut stopped = state.clone();
    stopped
        .apply(variant, &Move::action(pending.square, STOP_ACTION))
        .ok()?;
    Some(stopped)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exact,
    /// The real score is at least this (the search failed high).
    Lower,
    /// The real score is at most this.
    Upper,
}

struct Entry {
    depth: u32,
    score: i32,
    bound: Bound,
    best: Option<Move>,
}

/// How many places for the duck the search looks at (`duck`, roadmap 45): at the root, inside the
/// tree, and where the depth runs out.
const ROOT_DUCKS: usize = 24;
const DUCKS: usize = 6;
const LEAF_DUCKS: usize = 3;

struct Searcher<'a> {
    variant: &'a Variant,
    limits: Limits,
    eval: Eval,
    started: Instant,
    nodes: u64,
    aborted: bool,
    table: HashMap<u64, Entry>,
    killers: Vec<[Option<Move>; 2]>,
    /// Keys of the positions from the root to the current node.
    path: Vec<u64>,
    history: HashSet<u64>,
    counts_repetition: bool,
    /// The side the search plays for. With more than two players everybody else is taken to
    /// play against it (paranoid search): the score changes sign between it and the others only.
    side: Color,
    /// Where two teams play: what the pieces taken here are worth at the other table.
    far: Option<FarTable>,
    /// [`is_plain`], and the full evaluation: the search may look less at unlikely moves.
    plain: bool,
    /// The node being entered follows a turn that was passed: the turn is not passed twice in a row.
    after_pass: bool,
    /// Depth of the iteration at the root.
    iteration: u32,
}

impl<'a> Searcher<'a> {
    fn new(variant: &'a Variant, limits: Limits, eval: Eval, history: &[u64]) -> Searcher<'a> {
        Searcher {
            variant,
            limits,
            eval,
            started: Instant::now(),
            nodes: 0,
            aborted: false,
            table: HashMap::new(),
            killers: Vec::new(),
            path: Vec::new(),
            history: history.iter().copied().collect(),
            counts_repetition: variant.repetition > 0,
            side: Color::White,
            far: None,
            plain: is_plain(variant) && eval == Eval::Full,
            after_pass: false,
            iteration: 0,
        }
    }

    /// Whether the side to move has more than a king and pawns: passing the turn then tells
    /// something, as a move can only make things better.
    fn has_pieces(&self, state: &GameState) -> bool {
        let mut value = 0;
        for (_, piece) in state.board.pieces() {
            let kind = self.variant.kind(piece.kind);
            if piece.color == state.to_move && !kind.royal && kind.promotes_to.is_empty() {
                value += kind.value;
                if value >= NULL_ARMY {
                    return true;
                }
            }
        }
        false
    }

    /// Whether `a` and `b` are on the same side of the search.
    fn allies(&self, a: Color, b: Color) -> bool {
        if self.variant.teams {
            return self.variant.same_side(a, b);
        }
        (a == self.side) == (b == self.side)
    }

    /// Score of a finished game for the side to move in `state`. In the last game of a match the
    /// total decides: taking the enemy Commander may still lose the match, and losing one's own
    /// may still win it.
    fn terminal(&self, outcome: Outcome, state: &GameState, ply: u32) -> i32 {
        if let Some(lead) = self.match_lead(state) {
            let distance = i32::try_from(ply).unwrap_or(MATE);
            return match lead.signum() {
                1 => MATE - distance,
                -1 => -(MATE - distance),
                _ => 0,
            };
        }
        let ours = match outcome {
            Outcome::Win { winner, .. } => self.allies(winner, state.to_move),
            Outcome::Draw { .. } => false,
        };
        terminal_score(outcome, ours, ply)
    }

    /// Score of a position that has come back, for the side to move: a draw, unless that side is in
    /// check where perpetual check loses (roadmap 24), or a drawn game goes by points (roadmap 26).
    /// The run of moves may still end, so this is less than a win.
    fn repeated(&self, state: &GameState) -> i32 {
        if self.variant.perpetual.is_some() && state.in_check(self.variant) {
            return PERPETUAL_CHECK;
        }
        let lead = match self.match_lead(state) {
            Some(lead) => lead,
            None => {
                let lead = state.points_lead(self.variant).unwrap_or(0);
                if state.to_move == Color::White { lead } else { -lead }
            }
        };
        match lead.signum() {
            1 => POINTS_LEAD,
            -1 => -POINTS_LEAD,
            _ => 0,
        }
    }

    /// In the last game of a match for points: by how much the side to move in `state` leads the
    /// match, once this game has brought what it has so far (all of it when it is over).
    fn match_lead(&self, state: &GameState) -> Option<i64> {
        let earlier = self.limits.earlier?;
        let scored = state.match_points(self.variant);
        let total = |side: usize| i64::from(earlier[side]) + i64::from(scored[side]);
        let lead = total(0) - total(1);
        Some(if state.to_move == Color::White { lead } else { -lead })
    }

    fn evaluate(&self, state: &GameState) -> i32 {
        match self.eval {
            Eval::Full => {
                let score = evaluate_for(self.variant, state, self.side);
                match &self.far {
                    Some(far) if self.allies(state.to_move, self.side) => score + far.swing(state),
                    Some(far) => score - far.swing(state),
                    None => score,
                }
            }
            Eval::Fog => evaluate_fog(self.variant, state),
        }
    }

    /// [`Searcher::evaluate`] for a node that only asks on which side of `alpha..beta` the score is:
    /// in a plain game, a score that the mobility of the pieces cannot bring back between the two
    /// comes without it.
    fn evaluate_near(&self, state: &GameState, alpha: i32, beta: i32) -> i32 {
        if self.plain {
            evaluate_within(self.variant, state, Some((alpha, beta)))
        } else {
            self.evaluate(state)
        }
    }

    fn root(&mut self, root: &GameState, moves: &[Move]) -> SearchResult {
        let mut result = SearchResult {
            best: moves.first().cloned(),
            score: 0,
            depth: 0,
            nodes: 0,
        };
        if moves.is_empty() || root.outcome.is_some() {
            return result;
        }
        let mut order: Vec<Move> = if root.moves_duck() {
            duck::places(self.variant, &root.board, root.to_move, moves, ROOT_DUCKS)
        } else {
            moves.to_vec()
        };
        self.path.push(position_key(self.variant, root));
        for depth in 1..=self.limits.depth {
            self.iteration = depth;
            let mut alpha = -INFINITY;
            let mut best: Option<(Move, i32)> = None;
            let mut scores: Vec<(Move, i32)> = Vec::with_capacity(order.len());
            for (index, mv) in order.iter().enumerate() {
                let mut child = root.clone();
                if child.apply(self.variant, mv).is_err() {
                    scores.push((mv.clone(), -INFINITY));
                    continue;
                }
                // The first move gets a full window; the others first have to prove they are better.
                let score = if index == 0 {
                    self.child(root, &child, depth - 1, alpha, INFINITY, 1)
                } else {
                    let probe = self.child(root, &child, depth - 1, alpha, alpha + 1, 1);
                    if probe > alpha && !self.aborted {
                        self.child(root, &child, depth - 1, alpha, INFINITY, 1)
                    } else {
                        probe
                    }
                };
                if self.aborted {
                    break;
                }
                scores.push((mv.clone(), score));
                if score > alpha {
                    alpha = score;
                    best = Some((mv.clone(), score));
                }
            }
            // An unfinished iteration still counts when the previous best move was searched in
            // full: whatever beat it is better at this depth too.
            if let Some((mv, score)) = best
                && (!self.aborted || !scores.is_empty())
            {
                result.best = Some(mv);
                result.score = score;
            }
            if self.aborted {
                break;
            }
            result.depth = depth;
            // Next iteration: best moves first, the rest in their previous order.
            scores.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
            order = scores.into_iter().map(|(mv, _)| mv).collect();
            if alpha.abs() >= MATE_BOUND || self.out_of_time_for_next_iteration() {
                break;
            }
        }
        result.nodes = self.nodes;
        result
    }

    /// Score of `child`, reached by one move from `parent`, for the side to move in `parent`,
    /// searched with the window `alpha..beta` of that side.
    fn child(&mut self, parent: &GameState, child: &GameState, depth: u32, alpha: i32, beta: i32, ply: u32) -> i32 {
        if self.allies(child.to_move, parent.to_move) {
            self.negamax(child, depth, alpha, beta, ply)
        } else {
            -self.negamax(child, depth, -beta, -alpha, ply)
        }
    }

    /// Like [`Searcher::child`], for the quiescence search.
    fn quiet_child(
        &mut self,
        parent: &GameState,
        child: &GameState,
        alpha: i32,
        beta: i32,
        ply: u32,
        depth: u32,
    ) -> i32 {
        if self.allies(child.to_move, parent.to_move) {
            self.quiescence(child, alpha, beta, ply, depth, None)
        } else {
            -self.quiescence(child, -beta, -alpha, ply, depth, None)
        }
    }

    fn negamax(&mut self, state: &GameState, mut depth: u32, mut alpha: i32, beta: i32, ply: u32) -> i32 {
        let after_pass = std::mem::take(&mut self.after_pass);
        if let Some(outcome) = state.outcome {
            return self.terminal(outcome, state, ply);
        }
        let key = position_key(self.variant, state);
        if self.counts_repetition && (self.history.contains(&key) || self.path.contains(&key)) {
            return self.repeated(state);
        }
        // A side in check has few answers: seeing them through costs little and finds the mates.
        // Not without end: a line of checks may be as long as the game.
        let in_check = self.plain && state.in_check(self.variant);
        if in_check && ply < 2 * self.iteration.max(1) {
            depth += 1;
        }
        // The duck belongs to the move before it: it takes no depth, and a move is not judged before
        // the duck has had its say.
        let ducking = state.moves_duck();
        if depth == 0 && !ducking {
            return self.quiescence(state, alpha, beta, ply, 0, self.plain.then_some(in_check));
        }
        if self.tick() {
            return 0;
        }

        let original_alpha = alpha;
        let mut table_move = None;
        if let Some(entry) = self.table.get(&key) {
            table_move = entry.best.clone();
            if entry.depth >= depth {
                let score = from_table(entry.score, ply);
                match entry.bound {
                    Bound::Exact => return score,
                    Bound::Lower if score >= beta => return score,
                    Bound::Upper if score <= alpha => return score,
                    _ => {}
                }
            }
        }

        // Away from the line the search believes in, a position that already looks decided is not
        // looked into as deeply.
        let narrow = beta - alpha == 1;
        if self.plain
            && narrow
            && !in_check
            && state.pending.is_none()
            && beta.abs() < MATE_BOUND
            && alpha.abs() < MATE_BOUND
        {
            let stand = self.evaluate_near(
                state,
                alpha.saturating_sub(RAZOR_MARGIN),
                beta.saturating_add(RFP_MARGIN * RFP_DEPTH as i32),
            );
            // Far enough above what it needs this close to the end: the side to move stays there.
            if depth <= RFP_DEPTH && stand - RFP_MARGIN * depth as i32 >= beta {
                return stand;
            }
            // Far below it with one ply left: only a capture could bring it back.
            if depth == 1 && stand + RAZOR_MARGIN <= alpha {
                return self.quiescence(state, alpha, beta, ply, 0, Some(in_check));
            }
            if !after_pass && depth >= NULL_DEPTH && stand >= beta && self.has_pieces(state) {
                // Passing the turn: when even that holds, a move will.
                let mut passed = state.clone();
                passed.to_move = state.to_move.opposite();
                passed.en_passant = None;
                let less = NULL_LESS + depth / 4;
                self.path.push(key);
                self.after_pass = true;
                let score = -self.negamax(&passed, depth.saturating_sub(1 + less), -beta, -beta + 1, ply + 1);
                self.after_pass = false;
                self.path.pop();
                if self.aborted {
                    return 0;
                }
                if score >= beta {
                    return if score >= MATE_BOUND { beta } else { score };
                }
            }
        }

        // Out of check most moves are legal, and finding out which are not costs more than the
        // rest of the node: the engine refuses those when they are tried.
        let mut moves = if self.plain && !in_check {
            state.moves_to_try(self.variant)
        } else {
            state.legal_moves(self.variant)
        };
        let left = if ducking {
            let most = if depth == 0 { LEAF_DUCKS } else { DUCKS };
            moves = duck::places(self.variant, &state.board, state.to_move, &moves, most);
            depth
        } else {
            self.order(state, &mut moves, table_move.as_ref(), ply, true);
            depth - 1
        };
        self.path.push(key);
        let mut best_score = -INFINITY;
        let mut best_move = None;
        // Moves the engine accepted so far.
        let mut tried = 0;
        for mv in &moves {
            let mut child = state.clone();
            if child.apply(self.variant, mv).is_err() {
                continue;
            }
            let index = tried;
            tried += 1;
            let score = if index == 0 {
                self.child(state, &child, left, alpha, beta, ply + 1)
            } else {
                // There are many drops and few good ones: after the first moves they have to
                // prove themselves one ply shallower.
                let late = index >= FULL_DEPTH_MOVES
                    && if self.variant.has_combined_arms() {
                        depth >= 2 && !self.is_capture(state, mv)
                    } else {
                        mv.is_drop() && depth >= 3
                    };
                let mut probe = if late {
                    self.child(state, &child, depth - 2, alpha, alpha + 1, ply + 1)
                } else if self.is_dull(state, mv, &child, depth, index, in_check) {
                    // The later in the list, the less likely: one ply less, two, then three. On
                    // the line the search believes in, one fewer of those, but never none.
                    let mut less = 1 + u32::from(index >= 10) + u32::from(index >= 24 && depth >= 6);
                    if !narrow {
                        less = less.max(2) - 1;
                    }
                    self.child(state, &child, left.saturating_sub(less), alpha, alpha + 1, ply + 1)
                } else {
                    alpha + 1
                };
                if probe > alpha && !self.aborted {
                    probe = self.child(state, &child, left, alpha, alpha + 1, ply + 1);
                }
                if probe > alpha && probe < beta && !self.aborted {
                    self.child(state, &child, left, alpha, beta, ply + 1)
                } else {
                    probe
                }
            };
            if self.aborted {
                self.path.pop();
                return 0;
            }
            if score > best_score {
                best_score = score;
                best_move = Some(mv.clone());
            }
            if score > alpha {
                alpha = score;
            }
            if alpha >= beta {
                if !self.is_capture(state, mv) {
                    self.remember_killer(mv, ply);
                }
                break;
            }
        }
        self.path.pop();
        if best_move.is_none() {
            // Every generated move was refused: treat it like a position without moves.
            return 0;
        }

        let bound = if best_score <= original_alpha {
            Bound::Upper
        } else if best_score >= beta {
            Bound::Lower
        } else {
            Bound::Exact
        };
        if self.table.len() >= TABLE_LIMIT {
            self.table.clear();
        }
        self.table.insert(
            key,
            Entry {
                depth,
                score: to_table(best_score, ply),
                bound,
                best: best_move,
            },
        );
        best_score
    }

    /// In a plain game, whether `mv`, which led from `state` to `child`, is a move to try less deep
    /// first: a quiet move late in the list, with depth to spare, that neither answers a check nor
    /// gives one.
    fn is_dull(
        &self,
        state: &GameState,
        mv: &Move,
        child: &GameState,
        depth: u32,
        index: usize,
        in_check: bool,
    ) -> bool {
        self.plain
            && depth >= LMR_DEPTH
            && index >= LMR_MOVES
            && !in_check
            && !mv.is_drop()
            && !mv.is_in_place()
            && mv.promotion.is_none()
            && child.to_move != state.to_move
            && child.outcome.is_none()
            && !self.is_capture(state, mv)
            && !child.in_check(self.variant)
    }

    /// Plays out captures (and every move when in check) until the position is quiet. `in_check`: whether
    /// the side to move is in check, when the caller knows.
    fn quiescence(
        &mut self,
        state: &GameState,
        mut alpha: i32,
        beta: i32,
        ply: u32,
        depth: u32,
        in_check: Option<bool>,
    ) -> i32 {
        if let Some(outcome) = state.outcome {
            return self.terminal(outcome, state, ply);
        }
        if self.tick() {
            return 0;
        }
        // The best looking place for the duck, and on: standing pat here would let a piece take
        // another without anybody taking it back.
        if state.moves_duck() && depth < QUIESCENCE_DEPTH {
            let legal = state.legal_moves(self.variant);
            let place = duck::places(self.variant, &state.board, state.to_move, &legal, 1);
            let mut child = state.clone();
            if place.first().is_some_and(|mv| child.apply(self.variant, mv).is_ok()) {
                return self.quiet_child(state, &child, alpha, beta, ply + 1, depth + 1);
            }
        }
        let in_check = in_check.unwrap_or_else(|| state.in_check(self.variant));
        let mut best = -INFINITY;
        let mut moves = if in_check {
            if depth >= QUIESCENCE_DEPTH {
                return self.evaluate(state);
            }
            state.legal_moves(self.variant)
        } else if let Some(forced) = self.forced_captures(state) {
            // Capturing is forced: there is no standing pat.
            if depth >= QUIESCENCE_DEPTH {
                return self.evaluate(state);
            }
            forced
        } else {
            // In the middle of a turn, standing pat is stopping there: the enemy still answers
            // ([`stop_turn`]).
            let stand_pat = match stop_turn(self.variant, state).filter(|_| depth < QUIESCENCE_DEPTH) {
                Some(stopped) => self.quiet_child(state, &stopped, alpha, beta, ply + 1, depth + 1),
                None => self.evaluate_near(state, alpha, beta),
            };
            if self.aborted {
                return 0;
            }
            if stand_pat >= beta || depth >= QUIESCENCE_DEPTH {
                return stand_pat;
            }
            alpha = alpha.max(stand_pat);
            best = stand_pat;
            // In the middle of a turn only one piece may move.
            let moves = if state.pending.is_some() {
                state.legal_moves(self.variant)
            } else {
                self.bare_captures(state)
            };
            let mut moves: Vec<Move> = moves
                .into_iter()
                .filter(|mv| self.is_capture(state, mv) || (mv.promotion.is_some() && mv.action.is_none()))
                .collect();
            if depth < ASIDE_DEPTH && state.pending.is_none() && self.variant.has_side_captures() {
                self.add_side_captures(state, &mut moves);
            }
            moves
        };
        self.order(state, &mut moves, None, ply, false);
        // The side to move may stand pat: a capture is only worth a look when it may bring more.
        let choosy = self.plain && !in_check && best > -INFINITY && state.pending.is_none();
        for mv in &moves {
            // Taking this piece would still leave the side to move well below what it already has.
            if choosy
                && mv.promotion.is_none()
                && self
                    .victim_value(state, mv)
                    .is_some_and(|victim| best + victim + DELTA_MARGIN <= alpha)
            {
                continue;
            }
            if choosy && self.gives_more_than_it_takes(state, mv) {
                continue;
            }
            let mut child = state.clone();
            // Moves generated on the bare board may leave the royal piece attacked: the engine
            // refuses those.
            if child.apply(self.variant, mv).is_err() {
                continue;
            }
            let score = self.quiet_child(state, &child, alpha, beta, ply + 1, depth + 1);
            if self.aborted {
                return 0;
            }
            if score > best {
                best = score;
            }
            if score > alpha {
                alpha = score;
            }
            if alpha >= beta {
                break;
            }
        }
        if best == -INFINITY {
            // In check with every move refused: no better guess than the static score.
            return self.evaluate(state);
        }
        best
    }

    /// Under `forced_capture`, the captures the side to move has to choose from; `None` when it is
    /// free to move.
    fn forced_captures(&self, state: &GameState) -> Option<Vec<Move>> {
        if !self.variant.forced_capture {
            return None;
        }
        if state.pending.is_none() && self.bare_captures(state).is_empty() {
            return None;
        }
        let moves = state.legal_moves(self.variant);
        // The list then has nothing but captures.
        moves
            .first()
            .is_some_and(|mv| self.is_capture(state, mv))
            .then_some(moves)
    }

    /// Adds to `moves` the quiet moves that take pieces aside.
    fn add_side_captures(&self, state: &GameState, moves: &mut Vec<Move>) {
        for (from, piece) in state.board.pieces() {
            if piece.color != state.to_move || !self.variant.kind(piece.kind).takes_aside() {
                continue;
            }
            for mv in movegen::moves_from(self.variant, &state.board, from) {
                if !moves.contains(&mv) && !state.side_victims(self.variant, &mv).is_empty() {
                    moves.push(mv);
                }
            }
        }
    }

    /// Counts a node; true when the search must stop.
    fn tick(&mut self) -> bool {
        self.nodes += 1;
        if self.nodes >= self.limits.nodes {
            self.aborted = true;
        } else if let Some(time) = self.limits.time
            && self.nodes % 256 == 0
            && self.started.elapsed() >= time
        {
            self.aborted = true;
        }
        self.aborted
    }

    /// A new iteration takes a few times longer than the last one: do not start one that cannot finish.
    fn out_of_time_for_next_iteration(&self) -> bool {
        self.limits.time.is_some_and(|time| self.started.elapsed() * 2 >= time)
    }

    /// The captures and promotions of the side to move on the bare board. Under fog the bare board
    /// also offers teleport captures onto pieces out of sight, which the engine refuses, each
    /// refusal costing about a move list; every other capture lands on a square the mover sees, so
    /// leaving those out changes nothing.
    fn bare_captures(&self, state: &GameState) -> Vec<Move> {
        // Nothing is taken under benedict.
        if self.variant.benedict {
            return Vec::new();
        }
        let mut moves = movegen::captures_for(self.variant, &state.board, state.to_move);
        let teleports = |mv: &Move| {
            state
                .board
                .get(mv.from)
                .is_some_and(|piece| self.variant.kind(piece.kind).teleports)
        };
        if self.variant.fog && moves.iter().any(teleports) {
            let seen = visible_squares(self.variant, &state.board, state.to_move);
            moves.retain(|mv| !teleports(mv) || seen[state.board.index(mv.to)]);
        }
        moves
    }

    /// Whether `mv` takes a piece with one worth more, on a square where it can be taken back: the
    /// quiescence search leaves such a capture out, and the main search tries it after the quiet
    /// moves.
    fn gives_more_than_it_takes(&self, state: &GameState, mv: &Move) -> bool {
        let Some(victim) = self.victim_value(state, mv) else {
            return false;
        };
        if mv.promotion.is_some() || self.attacker_value(state, mv) <= victim + UNEVEN_TRADE {
            return false;
        }
        let mut board = state.board.clone();
        movegen::play(self.variant, &mut board, mv).is_ok()
            && board.get(mv.to).is_some_and(|piece| piece.color == state.to_move)
            && movegen::is_attacked(self.variant, &board, mv.to, state.to_move.opposite())
    }

    fn is_capture(&self, state: &GameState, mv: &Move) -> bool {
        self.victim_value(state, mv).is_some()
    }

    /// Value of the enemy piece `mv` takes, as far as the board shows. A move onto a free portal
    /// takes what stands on its exit.
    fn victim_value(&self, state: &GameState, mv: &Move) -> Option<i32> {
        if mv.action.as_deref() == Some(LIFT_ACTION) {
            let value: u32 = self.variant.lifted_kinds().map(|kind| kind.value).sum();
            return i32::try_from(value).ok();
        }
        if mv.is_in_place() {
            return None;
        }
        let board = &state.board;
        let target = match (board.get(mv.to), self.variant.portal_exit(board.portal_stop(), mv.to)) {
            (None, Some(exit)) => board.get(exit),
            // A jump takes the piece it goes over; a long leap the first one and maybe more.
            (None, None) => board.get(mv.from).and_then(|mover| {
                movegen::jumped_squares(self.variant, mover, mv.from, mv.to)
                    .into_iter()
                    .find_map(|over| board.get(over))
            }),
            (piece, _) => piece,
        }?;
        if target.color == state.to_move {
            return None;
        }
        Some(if self.variant.holds_royal(target) {
            ROYAL_ORDER_VALUE
        } else {
            i32::try_from(army_value(self.variant, target)).unwrap_or(ROYAL_ORDER_VALUE)
        })
    }

    /// What `mv` puts at risk to make a capture: the value of the piece that moves, or of those the
    /// move names when they leave a stack (roadmap 23).
    fn attacker_value(&self, state: &GameState, mv: &Move) -> i32 {
        let value = match &mv.unit {
            Some(_) => mv
                .unit_ids()
                .filter_map(|unit| self.variant.kind_by_id(unit))
                .map(|unit| self.variant.kind(unit).value)
                .sum(),
            None => state.board.get(mv.from).map_or(0, |piece| {
                if piece.is_down() {
                    army_value(self.variant, piece)
                } else {
                    self.variant.piece_value(piece)
                }
            }),
        };
        i32::try_from(value).unwrap_or(0)
    }

    /// Best first: the table move, captures of valuable pieces by cheap ones, promotions, the
    /// killers of this ply, drops next to the enemy royal piece, quiet moves, the other drops, then
    /// ambush actions. In the main search (`tree`) of a plain game the captures that give more than
    /// they take come after the quiet moves.
    fn order(&self, state: &GameState, moves: &mut [Move], table_move: Option<&Move>, ply: u32, tree: bool) {
        let killers = self.killers.get(ply as usize).cloned().unwrap_or_default();
        let enemy_royal = moves.iter().any(Move::is_drop).then(|| {
            state
                .board
                .pieces()
                .find(|(_, piece)| piece.color != state.to_move && self.variant.kind(piece.kind).royal)
                .map(|(square, _)| square)
        });
        let rank = |mv: &Move| -> i32 {
            if table_move == Some(mv) {
                return 4 * MATE;
            }
            if mv.is_drop() {
                if killers.iter().any(|killer| killer.as_ref() == Some(mv)) {
                    return MATE / 2;
                }
                let near = enemy_royal
                    .flatten()
                    .is_some_and(|royal| self.variant.nearness(royal, mv.to) <= NEAR_ROYAL);
                return if near { 1 } else { -1 };
            }
            let mut score = 0;
            if let Some(victim) = self.victim_value(state, mv) {
                if tree && self.plain && self.gives_more_than_it_takes(state, mv) {
                    return -1;
                }
                score += 2 * MATE + 16 * victim - self.attacker_value(state, mv) / 16;
            }
            if let Some(id) = &mv.promotion {
                let value = self
                    .variant
                    .kind_by_id(id)
                    .map_or(0, |kind| i32::try_from(self.variant.kind(kind).value).unwrap_or(0));
                score += MATE + value;
            }
            if score == 0 && killers.iter().any(|killer| killer.as_ref() == Some(mv)) {
                score = MATE / 2;
            }
            if mv.is_in_place() && mv.action.as_deref() != Some(LIFT_ACTION) {
                score = -2;
            }
            score
        };
        // A stable sort keeps the engine's order among equals, so the search stays reproducible.
        moves.sort_by_cached_key(|mv| std::cmp::Reverse(rank(mv)));
    }

    fn remember_killer(&mut self, mv: &Move, ply: u32) {
        let ply = ply as usize;
        if self.killers.len() <= ply {
            self.killers.resize(ply + 1, [None, None]);
        }
        let slot = &mut self.killers[ply];
        if slot[0].as_ref() != Some(mv) {
            slot[1] = slot[0].take();
            slot[0] = Some(mv.clone());
        }
    }
}

/// Score of a finished game for the side to move in `state`, `ply` plies below the root, given
/// whether the winner is on its side.
fn terminal_score(outcome: Outcome, ours: bool, ply: u32) -> i32 {
    let distance = i32::try_from(ply).unwrap_or(MATE);
    match outcome {
        Outcome::Win { .. } if ours => MATE - distance,
        Outcome::Win { .. } => -(MATE - distance),
        Outcome::Draw { .. } => 0,
    }
}

/// Wins and losses are stored relative to the node, so that they mean the same at any depth.
fn to_table(score: i32, ply: u32) -> i32 {
    let ply = i32::try_from(ply).unwrap_or(0);
    if score >= MATE_BOUND {
        score + ply
    } else if score <= -MATE_BOUND {
        score - ply
    } else {
        score
    }
}

fn from_table(score: i32, ply: u32) -> i32 {
    let ply = i32::try_from(ply).unwrap_or(0);
    if score >= MATE_BOUND {
        score - ply
    } else if score <= -MATE_BOUND {
        score + ply
    } else {
        score
    }
}
