use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::thread;
use std::time::{Duration, Instant};

use chess_core::{Board, Color, GameState, Move, PlayerView, Rng, Variant, ViewCell, movegen};

use crate::belief::{Belief, Beliefs};
use crate::facedown;
use crate::fog::{self, CERTAIN, FogChoice, Judge, bounded, expectation};
use crate::mate::{MateSolver, OutOfNodes};
use crate::partner::{Call, FarTable, whole_position, win_together};
use crate::position::{Position, PositionError, position_key, view_board};
use crate::search::{Limits, MATE, MATE_BOUND, SearchResult, search, search_beside};
use crate::sight;
use crate::{Brain, alphabeta_level};

/// Thinking time of the bot offered to players.
pub const PLAYER_TIME: Duration = Duration::from_millis(500);

/// Where checking or chasing for ever loses by what a player sees (roadmap 26), a move that would
/// lead to the last sight allowed counts as repeated this often: the bot plays it when the others
/// lose the game anyway.
const LAST_TIME: u32 = 25;

/// A move that wins this many percent less often than the best one is no alternative to it
/// ([`AlphaBetaBrain::ranked`]).
const NEARLY: u32 = 20;

/// The search of each move beside the best one gets one part in this many of the thinking.
const OTHERS_SHARE: u64 = 3;

/// `worth` on the scale of [`expectation`], in percent.
fn percent(worth: i64) -> Option<u32> {
    u32::try_from((100 * worth / CERTAIN).clamp(0, 100)).ok()
}

/// How likely the side to move wins after the best move of `result`, in percent; `None` when the search
/// did not finish a single move ahead.
fn searched_chance(result: &SearchResult) -> Option<u32> {
    if result.score >= MATE_BOUND {
        return Some(100);
    }
    (result.depth > 0)
        .then(|| percent(expectation(bounded(result.score))))
        .flatten()
}

/// Thinks ahead with [`search`] on the position its view shows. Under fog it keeps a [`Belief`]
/// about the enemy pieces out of sight and judges its moves over many guesses of the board
/// ([`fog`]), even when the enemy royal piece is in sight: a search of the visible board alone
/// would walk into the pieces the fog hides. If no guess can be searched in time it plays the
/// captures out on the visible board ([`sight`]). While pieces lie face down in the open it judges its
/// moves over many deals of what may lie there ([`facedown`]).
pub struct AlphaBetaBrain {
    rng: Rng,
    limits: Limits,
    /// Keys of the positions this game went through, as far as this bot saw them.
    seen: Vec<u64>,
    /// Under fog, where the whole position is never known: how many times the bot played each
    /// move from each sight ([`sight_key`]). See [`fog::choose`] for what a repeat costs.
    tried: HashMap<(u64, Move), u32>,
    last: Option<SearchResult>,
    belief: Belief,
    /// The same with more than two players.
    beliefs: Beliefs,
    last_fog: Option<FogChoice>,
    /// Out of every thousand moves, how many are a random legal move instead of the searched one.
    blunders: u32,
    /// Those who have a say on its guesses of the fog, one for each thread.
    judges: Vec<Box<dyn Judge>>,
    /// What its partner asks for, where two teams play.
    call: Call,
}

impl AlphaBetaBrain {
    /// The bot players meet: a time limit, so it may play differently from one run to the next.
    pub fn new(seed: u64) -> AlphaBetaBrain {
        AlphaBetaBrain::with_limits(seed, Limits::time(PLAYER_TIME))
    }

    /// With [`Limits::nodes`] and no time limit the bot plays the same moves every time.
    pub fn with_limits(seed: u64, limits: Limits) -> AlphaBetaBrain {
        AlphaBetaBrain {
            rng: Rng::new(seed),
            limits,
            seen: Vec::new(),
            tried: HashMap::new(),
            last: None,
            belief: Belief::new(),
            beliefs: Beliefs::new(),
            last_fog: None,
            blunders: 0,
            judges: Vec::new(),
            call: Call::default(),
        }
    }

    /// The same bot, whose guesses of the fog are judged by `judges` too (roadmap 41): one for each of
    /// [`fog::threads`], or some threads go without.
    pub fn with_judges(mut self, judges: Vec<Box<dyn Judge>>) -> AlphaBetaBrain {
        self.judges = judges;
        self
    }

    /// The bot at a difficulty level of [`crate::LEVELS`]: weaker levels search less and now and
    /// then play a random move ([`alphabeta_level`]).
    pub fn with_level(seed: u64, level: u32) -> AlphaBetaBrain {
        let (limits, blunders) = alphabeta_level(level);
        AlphaBetaBrain {
            blunders,
            ..AlphaBetaBrain::with_limits(seed, limits)
        }
    }

    /// The result of the last search, when the last move was searched on the position of its view.
    pub fn last_search(&self) -> Option<&SearchResult> {
        self.last.as_ref()
    }

    /// How the last move was chosen over guesses of the fog, when it was.
    pub fn last_fog(&self) -> Option<&FogChoice> {
        self.last_fog.as_ref()
    }

    /// How likely the bot thinks it wins after its last move, in percent, as far as it can tell: under
    /// fog the average over its guesses. `None` when it did not think ahead.
    pub fn chance(&self) -> Option<u32> {
        match (&self.last_fog, &self.last) {
            (Some(choice), _) => percent(choice.scores.iter().find(|(mv, _)| *mv == choice.best)?.1?),
            (None, Some(result)) => searched_chance(result),
            _ => None,
        }
    }

    /// The move it would play from `view` and up to `more` others that do nearly as well, the best
    /// first, each with how likely it then wins, in percent (roadmap 39). Under fog these are the
    /// averages over the same guesses; on a board without secrets the others are searched on their
    /// own, for less time. An entry of its memory is made for the first move alone.
    pub fn ranked(&mut self, variant: &Variant, view: &PlayerView, more: usize) -> Vec<(Move, Option<u32>)> {
        let seen = self.seen.clone();
        let Some(best) = self.choose_move(variant, view) else {
            return Vec::new();
        };
        let chance = self.chance();
        let others = match (&self.last_fog, chance) {
            (_, None) => Vec::new(),
            (Some(choice), _) => {
                let mut scored: Vec<(&Move, i64)> = choice
                    .scores
                    .iter()
                    .filter_map(|(mv, worth)| Some((mv, (*worth)?)))
                    .filter(|(mv, _)| **mv != best)
                    .collect();
                scored.sort_by_key(|&(_, worth)| std::cmp::Reverse(worth));
                scored
                    .into_iter()
                    .take(more)
                    .map(|(mv, worth)| (mv.clone(), percent(worth)))
                    .collect()
            }
            (None, _) => self.search_others(variant, view, &best, &seen, more),
        };
        let close = |found: &Option<u32>| match (found, chance) {
            (Some(found), Some(chance)) => found + NEARLY >= chance,
            _ => false,
        };
        let others = others.into_iter().filter(|(_, found)| close(found));
        std::iter::once((best.clone(), chance)).chain(others).collect()
    }

    /// Up to `more` moves beside `best`, each the best of those that are left: see
    /// [`AlphaBetaBrain::ranked`]. `seen`: the positions of the game before this move.
    fn search_others(
        &self,
        variant: &Variant,
        view: &PlayerView,
        best: &Move,
        seen: &[u64],
        more: usize,
    ) -> Vec<(Move, Option<u32>)> {
        let Ok(position) = self.position(variant, view) else {
            return Vec::new();
        };
        let root = position.state;
        let mut history = seen.to_vec();
        history.push(position_key(variant, &root));
        let limits = Limits {
            nodes: self.limits.nodes / OTHERS_SHARE,
            time: self
                .limits
                .time
                .map(|time| time / u32::try_from(OTHERS_SHARE).unwrap_or(1)),
            ..self.limits
        }
        .for_view(view);
        let mut left: Vec<Move> = view.legal_moves.iter().filter(|mv| *mv != best).cloned().collect();
        let mut others = Vec::new();
        while others.len() < more && !left.is_empty() {
            let result = search(variant, &root, &left, &history, limits);
            let Some(next) = result.best.clone() else {
                break;
            };
            left.retain(|mv| *mv != next);
            others.push((next, searched_chance(&result)));
        }
        others
    }

    /// What the bot believes about the enemy pieces out of sight.
    pub fn belief(&self) -> &Belief {
        &self.belief
    }
}

impl Brain for AlphaBetaBrain {
    fn id(&self) -> &'static str {
        "alphabeta"
    }

    fn choose_move(&mut self, variant: &Variant, view: &PlayerView) -> Option<Move> {
        if view.legal_moves.is_empty() {
            return None;
        }
        // Equal moves are searched in an order drawn from the seed, so that games vary.
        let mut moves = view.legal_moves.clone();
        for index in (1..moves.len()).rev() {
            moves.swap(index, self.rng.index(index + 1));
        }
        // One way to set the pieces out is as good as another (roadmap 26).
        if view.arranging {
            return moves.into_iter().next();
        }
        let many = many_in_the_fog(variant);
        if many {
            self.beliefs.update(variant, view);
        } else if variant.fog || hides_in_the_open(variant) {
            self.belief.update(variant, view);
        }
        // A weaker level now and then plays the first of the shuffled moves without thinking.
        let chosen = if self.blunders > 0 && self.rng.below(1000) < self.blunders {
            self.last = None;
            self.last_fog = None;
            self.remember_position(variant, view, &moves[0]);
            Some(moves[0].clone())
        } else if many {
            self.choose_among_many(variant, view, &moves)
        } else {
            self.choose(variant, view, &moves)
        };
        if many {
            if let Some(chosen) = &chosen {
                self.beliefs.chose(variant, view, chosen);
            }
        } else if variant.fog
            && let Some(chosen) = &chosen
        {
            self.belief.chose(variant, view, chosen);
            self.remember_sight(view, chosen);
        } else if let Some(chosen) = &chosen {
            if hides_in_the_open(variant) {
                self.belief.chose(variant, view, chosen);
            }
            if some_lie_face_down(view) {
                self.remember_sight(view, chosen);
            }
        }
        chosen
    }

    fn observe(&mut self, variant: &Variant, view: &PlayerView, played: &Move) {
        if view.arranging {
            return;
        }
        if many_in_the_fog(variant) {
            self.beliefs.update(variant, view);
            self.beliefs.chose(variant, view, played);
        } else if variant.fog {
            self.belief.update(variant, view);
            self.belief.chose(variant, view, played);
            self.remember_sight(view, played);
        } else {
            if hides_in_the_open(variant) {
                self.belief.update(variant, view);
                self.belief.chose(variant, view, played);
            }
            if some_lie_face_down(view) {
                self.remember_sight(view, played);
            }
            self.remember_position(variant, view, played);
        }
    }

    fn hear(&mut self, call: &Call) {
        self.call = call.clone();
    }
}

impl AlphaBetaBrain {
    /// Records the position of `view` and the one after `played`, for the repetition checks of the
    /// search. Only possible without fog and pieces face down, where the view shows the whole position.
    fn remember_position(&mut self, variant: &Variant, view: &PlayerView, played: &Move) {
        if variant.fog || some_lie_face_down(view) {
            return;
        }
        let Ok(position) = Position::from_view(variant, view) else {
            return;
        };
        let mut state = position.state;
        self.seen.push(position_key(variant, &state));
        if state.apply(variant, played).is_ok() {
            self.seen.push(position_key(variant, &state));
        }
    }

    /// Records that the bot played `played` from the sight of `view`, under fog or with pieces face
    /// down.
    fn remember_sight(&mut self, view: &PlayerView, played: &Move) {
        *self.tried.entry((sight_key(view), played.clone())).or_default() += 1;
    }

    /// With more than two players in the fog the bot weighs what each move takes in sight against
    /// what it leaves to be taken (roadmap 32), on guesses of where the pieces of each opponent are
    /// (roadmap 35). A search of the captures in sight won fewer games (roadmap 29,
    /// docs/rules/bots.md).
    fn choose_among_many(&mut self, variant: &Variant, view: &PlayerView, moves: &[Move]) -> Option<Move> {
        self.last = None;
        self.last_fog = None;
        let started = Instant::now();
        let (count, deadline) = match self.limits.time {
            Some(time) => (MANY_GUESSES, Some(started + time * MANY_TIME_SHARE / 100)),
            None => {
                let count = usize::try_from(self.limits.nodes / NODES_PER_GUESS_OF_MANY).unwrap_or(MANY_GUESSES);
                (count.clamp(1, MANY_GUESSES), None)
            }
        };
        let board = sight::visible_board(variant, view);
        let guesses = self.beliefs.draw(variant, view, &board, count, &mut self.rng);
        among_many(variant, view, moves, &guesses, deadline)
    }

    /// The position the bot searches where its view shows the whole of one: the board in sight and,
    /// without fog, the pieces that hid before its eyes (roadmap 39).
    fn position(&self, variant: &Variant, view: &PlayerView) -> Result<Position, PositionError> {
        if !hides_in_the_open(variant) {
            return Position::from_view(variant, view);
        }
        let board = self.belief.with_lurkers(variant, view, view_board(variant, view)?);
        Position::from_view_and_board(variant, view, board)
    }

    /// How many times the bot already played each of `moves` from what it sees now, more for one that
    /// would lose the game by coming back once again.
    fn repeats(&self, variant: &Variant, view: &PlayerView, moves: &[Move]) -> Vec<u32> {
        let sight = sight_key(view);
        let allowed = variant
            .perpetual
            .as_ref()
            .filter(|rules| rules.by_sight || variant.facedown)
            .map_or(u32::MAX, |rules| u32::from(rules.times) - 1);
        moves
            .iter()
            .map(|mv| self.tried.get(&(sight, mv.clone())).copied().unwrap_or(0))
            .map(|played| {
                if played >= allowed {
                    LAST_TIME.max(played)
                } else {
                    played
                }
            })
            .collect()
    }

    /// The move that does best over many deals of what lies under the pieces face down on `board`.
    fn choose_over_deals(&mut self, variant: &Variant, view: &PlayerView, moves: &[Move], board: &Board) -> Move {
        self.last = None;
        let repeats = self.repeats(variant, view, moves);
        let limits = self.limits.for_view(view);
        self.last_fog = facedown::choose(variant, view, board, moves, &repeats, limits, &mut self.rng);
        match &self.last_fog {
            Some(choice) => choice.best.clone(),
            None => sight::choose(variant, view, moves),
        }
    }

    /// Where two teams play: thinks about the own table, while another thread looks for a win of both
    /// partners together. A bot sees two plies ahead here, so time taken from its own thinking costs it
    /// more than such a win is worth (roadmap 48, measured in docs/rules/bots.md).
    fn choose_with_partner(
        &self,
        variant: &Variant,
        view: &PlayerView,
        root: &GameState,
        moves: &[Move],
        limits: Limits,
    ) -> SearchResult {
        let Some(whole) = whole_position(variant, view) else {
            return search(variant, root, moves, &self.seen, limits);
        };
        let far = FarTable::asked(variant, &whole, view.perspective, &self.call);
        thread::scope(|scope| {
            let together = scope.spawn(|| win_together(variant, &whole, moves, limits));
            let alone = search_beside(variant, root, moves, &self.seen, limits, far);
            together.join().ok().flatten().unwrap_or(alone)
        })
    }

    fn choose(&mut self, variant: &Variant, view: &PlayerView, moves: &[Move]) -> Option<Move> {
        // Nobody knows whose a covered piece is: there is no position before the deals (banqi).
        if variant.covered.is_some()
            && some_lie_face_down(view)
            && let Ok(board) = view_board(variant, view)
        {
            return Some(self.choose_over_deals(variant, view, moves, &board));
        }
        let position = match self.position(variant, view) {
            Ok(position) if !variant.fog && position.state.hides_kinds() => {
                return Some(self.choose_over_deals(variant, view, moves, &position.state.board));
            }
            Ok(position) if !variant.fog => position,
            _ => {
                self.last = None;
                let moves = &fog::worth_trying(variant, view, &self.belief, moves);
                let repeats = self.repeats(variant, view, moves);
                let limits = self.limits.for_view(view);
                self.last_fog = fog::choose(
                    variant,
                    view,
                    &self.belief,
                    moves,
                    &repeats,
                    limits,
                    &mut self.rng,
                    &mut self.judges,
                );
                return Some(match &self.last_fog {
                    Some(choice) => choice.best.clone(),
                    None => sight::choose(variant, view, moves),
                });
            }
        };
        self.last_fog = None;
        let root = position.state;
        self.seen.push(position_key(variant, &root));
        let limits = self.limits.for_view(view);
        let (mate, limits) = forced_mate(variant, &root, moves, limits);
        let result = match mate {
            Some(mate) => mate,
            None if variant.teams => self.choose_with_partner(variant, view, &root, moves, limits),
            None => search(variant, &root, moves, &self.seen, limits),
        };
        let chosen = result.best.clone()?;
        let mut after = root;
        if after.apply(variant, &chosen).is_ok() {
            self.seen.push(position_key(variant, &after));
        }
        self.last = Some(result);
        Some(chosen)
    }
}

/// Most guesses for one move in a game of more than two in the fog.
const MANY_GUESSES: usize = 48;
/// Nodes that pay for one such guess when the thinking is limited by nodes.
const NODES_PER_GUESS_OF_MANY: u64 = 160;
/// Share of the thinking time spent on such guesses, in percent.
const MANY_TIME_SHARE: u32 = 80;

/// Pieces hide in a game of two where everything else is in sight.
fn hides_in_the_open(variant: &Variant) -> bool {
    !variant.fog && variant.players().len() == 2 && (variant.ambush.is_some() || variant.has_cover())
}

/// Whether pieces in sight lie face down, so that nobody knows the whole position.
fn some_lie_face_down(view: &PlayerView) -> bool {
    view.facedown.as_ref().is_some_and(|known| !known.squares.is_empty())
}

/// Whether the bot plays more than one opponent it cannot see all of.
fn many_in_the_fog(variant: &Variant) -> bool {
    variant.fog && variant.players().len() > 2
}

/// Share of the thinking time spent looking for a forced mate first, in percent, where pieces are
/// dropped.
const MATE_SHARE: u32 = 20;
/// The longest forced mate looked for, in moves of the bot.
const MATE_MOVES: u32 = 7;

/// Where captured pieces come back into play, a win by checks alone within [`MATE_MOVES`] moves, and
/// what is left of `limits` after looking for it. The search sees such mates late: each check can be
/// a drop, one of a hundred moves. Only for a bot that thinks by the clock: out of a few thousand
/// nodes the search misses the ones spent here (roadmap 35, measured in docs/rules/bots.md).
fn forced_mate(variant: &Variant, root: &GameState, moves: &[Move], limits: Limits) -> (Option<SearchResult>, Limits) {
    let Some(time) = limits.time else {
        return (None, limits);
    };
    let armed = root
        .hands
        .get(root.to_move.index())
        .is_some_and(|hand| hand.iter().any(|&count| count > 0));
    if variant.drops.is_none() || variant.teams || !armed {
        return (None, limits);
    }
    let started = Instant::now();
    let mut solver = MateSolver::new(variant, limits.nodes)
        .checks_only()
        .until(started + time * MATE_SHARE / 100);
    let mut found = None;
    for turns in 1..=MATE_MOVES {
        match solver.first(root, turns) {
            Ok(None) => {}
            Ok(first) => {
                found = first.filter(|mv| moves.contains(mv)).map(|mv| SearchResult {
                    best: Some(mv),
                    score: MATE - i32::try_from(2 * turns - 1).unwrap_or(0),
                    depth: 2 * turns - 1,
                    nodes: solver.nodes(),
                });
                break;
            }
            Err(OutOfNodes) => break,
        }
    }
    let left = Limits {
        time: Some(time.saturating_sub(started.elapsed())),
        ..limits
    };
    (found, left)
}

/// What `view` shows the bot, as a key: every cell (fog included), the map and the turn in
/// progress, but not the ply. The bot sees the same sight again when the moves played since then
/// changed nothing it can see.
fn sight_key(view: &PlayerView) -> u64 {
    let mut hasher = DefaultHasher::new();
    for cell in &view.cells {
        match cell {
            ViewCell::Fog => 0u8.hash(&mut hasher),
            ViewCell::Empty => 1u8.hash(&mut hasher),
            ViewCell::Piece { color, kind, hidden } => {
                2u8.hash(&mut hasher);
                (color, kind, hidden).hash(&mut hasher);
            }
        }
    }
    if let Some(known) = &view.facedown {
        for square in &known.squares {
            (square.file, square.rank).hash(&mut hasher);
        }
    }
    view.tiles.hash(&mut hasher);
    for carried in &view.carried {
        (carried.square, &carried.pieces).hash(&mut hasher);
    }
    for piece in &view.hand {
        (&piece.kind, piece.count).hash(&mut hasher);
    }
    view.continuation
        .as_ref()
        .map(|turn| (turn.square, turn.moves_left, turn.may_stop, &turn.spent))
        .hash(&mut hasher);
    hasher.finish()
}

/// The move for a game of more than two in the fog: what `greedy` sees in it, less the most valuable
/// piece of ours that an enemy could take after it (half of that piece when we could take back), and
/// a share of the best piece we threaten then. The last two are averaged over `guesses` of the whole
/// board (roadmap 35), as many as get done before `deadline`; without any, the pieces in sight must
/// do. The first of equal moves.
fn among_many(
    variant: &Variant,
    view: &PlayerView,
    moves: &[Move],
    guesses: &[Board],
    deadline: Option<Instant>,
) -> Option<Move> {
    let threads = thread::available_parallelism()
        .map_or(1, |threads| threads.get())
        .clamp(1, fog::MAX_THREADS)
        .min(guesses.len().max(1));
    // Thread `t` looks at guesses t, t + threads, t + 2 * threads… A guess the time cuts short is
    // left out: every move must be compared on the same guesses.
    let judged: Vec<Vec<i64>> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|first| {
                scope.spawn(move || {
                    let mut done = Vec::new();
                    for guess in guesses.iter().skip(first).step_by(threads) {
                        let row: Option<Vec<i64>> = moves
                            .iter()
                            .map(|mv| {
                                let late = deadline.is_some_and(|deadline| Instant::now() >= deadline);
                                (!late).then(|| leaves(variant, guess, view.perspective, mv))
                            })
                            .collect();
                        let Some(row) = row else { break };
                        done.push(row);
                    }
                    done
                })
            })
            .collect();
        workers
            .into_iter()
            .filter_map(|worker| worker.join().ok())
            .flatten()
            .collect()
    });
    let judged = if judged.is_empty() {
        let board = sight::visible_board(variant, view);
        vec![
            moves
                .iter()
                .map(|mv| leaves(variant, &board, view.perspective, mv))
                .collect(),
        ]
    } else {
        judged
    };
    let score = |(slot, mv): (usize, &Move)| -> i64 {
        let gain = i64::try_from(crate::greedy::score(variant, view, mv)).unwrap_or(i64::MAX / 2);
        let total: i64 = judged.iter().map(|row| row[slot]).sum();
        gain + total / i64::try_from(judged.len()).unwrap_or(1)
    };
    let scores: Vec<i64> = moves.iter().enumerate().map(score).collect();
    let best = scores.iter().max()?;
    let index = scores.iter().position(|score| score == best)?;
    Some(moves[index].clone())
}

/// What `mv` leaves on `board` in a game of more than two, for `us`: a share of the best piece it then
/// threatens to take, less what the enemies could take.
fn leaves(variant: &Variant, board: &Board, us: Color, mv: &Move) -> i64 {
    let mut after = board.clone();
    if movegen::play(variant, &mut after, mv).is_err() {
        return 0;
    }
    let mut hit = vec![false; after.area()];
    for &color in variant.players().iter().filter(|&&color| color != us) {
        for (hit, takes) in hit.iter_mut().zip(movegen::takeable(variant, &after, color)) {
            *hit |= takes;
        }
    }
    let mut lost = 0;
    for (square, piece) in after.pieces().filter(|(_, piece)| piece.color == us) {
        if !hit[after.index(square)] {
            continue;
        }
        if variant.holds_royal(piece) {
            return -ROYAL_LOST;
        }
        let worth = i64::from(variant.piece_value(piece));
        if worth <= lost {
            continue;
        }
        let mut without = after.clone();
        without.set(square, None);
        let covered = movegen::is_attacked(variant, &without, square, us);
        lost = lost.max(if covered { worth / 2 } else { worth });
    }
    let threatened = movegen::takeable(variant, &after, us);
    let threat = after
        .pieces()
        .filter(|&(square, piece)| piece.color != us && threatened[after.index(square)])
        .map(|(_, piece)| {
            if variant.holds_royal(piece) {
                ROYAL_THREATENED
            } else {
                i64::from(variant.piece_value(piece))
            }
        })
        .max()
        .unwrap_or(0);
    threat / THREAT_SHARE - lost
}

/// More than any capture is worth, for [`among_many`].
const ROYAL_LOST: i64 = 100_000;
/// What a royal piece under attack is worth to the attacker, for [`among_many`]: more than any other
/// piece, but its owner moves before we do.
const ROYAL_THREATENED: i64 = 1_500;
/// A threat counts for one part in this many of the piece it is aimed at: there are others to move
/// first. Fifth, third and half were measured (docs/rules/bots.md).
const THREAT_SHARE: i64 = 2;
