//! Roadmap 17: judging the turns of a game, and the analysis board. Both search the real position,
//! so the host only offers them once nothing is hidden any more: the game is over, or nothing in it
//! was ever hidden and it is played on this computer (see `Match::analysis_open`).
//! Roadmap 40: Fairy-Stockfish judges the variants it plays, which it does better than our search.
//! Roadmap 47: Pikafish judges xiangqi where it is installed. Stockfish judges chess likewise.
//! Roadmap 65: the turns that stand out (a sacrifice that works, the only move, a chance let go), and
//! the part of the game each turn belongs to.

use chess_brain::eval::{evaluate_for, standing};
use chess_brain::search::{Limits, MATE_BOUND, weigh};
use chess_core::{Color, GameState, KindId, Move, MoveEvent, Outcome, PlayerView, Variant, revealed_view, view_for};
use chess_fsf::{FSF_ID, Line, Score, Session};
use chess_pikafish::PIKAFISH_ID;
use chess_stockfish::STOCKFISH_ID;

use crate::engines::Engines;
use crate::notation::describe;
use crate::protocol::{Phase, SandboxView, TurnMark, Verdict, WrittenMove};

/// Positions the search visits for each judged position. A node limit, not a time limit: the same
/// game always gets the same verdicts.
pub const ANALYSIS_NODES: u64 = 40_000;

/// The same for Fairy-Stockfish, which goes through them faster: about a quarter of a second.
pub const FSF_NODES: u64 = 80_000;

/// The same for Pikafish.
pub const PIKAFISH_NODES: u64 = 150_000;

/// The same for Stockfish.
pub const STOCKFISH_NODES: u64 = 150_000;

/// Scores are kept within ±this; a forced win scores it.
pub const DECISIVE: i32 = 10_000;

/// With this chance to win, in percent, a game is won whatever is played: no move there is brilliant.
const WON: f64 = 90.0;
/// A move that stands out leaves its player at least this chance.
const HOLDS: f64 = 45.0;
/// The only move: the next best one gives this much of the chance away.
const ONLY_MOVE: f64 = 15.0;
/// A chance let go: this much of what the other side's mistake offered.
const MISSED: f64 = 10.0;
/// What giving a piece up must cost, in centipawns, to be a sacrifice: more than a pawn.
const SACRIFICE: i32 = 200;
/// The endgame: what is left on the board is worth at most this much of the start, in percent.
const ENDGAME_PERCENT: u32 = 40;
/// The opening lasts this many turns of each player at most.
const OPENING_ROUNDS: u32 = 10;

/// Who judges the positions of one game.
#[derive(Default)]
pub enum Analyst {
    /// Nothing was judged yet.
    #[default]
    Unsettled,
    /// Fairy-Stockfish, which plays the variant.
    Engine(Box<Session>),
    /// Pikafish: the game is xiangqi.
    Pikafish(Box<chess_pikafish::Session>),
    /// Stockfish: the game is chess.
    Stockfish(Box<chess_stockfish::Session>),
    /// Our own search: there is no engine, it does not play the variant, or it failed.
    Search,
}

impl Analyst {
    pub fn is_settled(&self) -> bool {
        !matches!(self, Analyst::Unsettled)
    }

    /// Settles who judges a game of `variant`: the strongest of `engines` that can.
    pub fn settle(&mut self, variant: &Variant, engines: &Engines) {
        if let Some(setup) = &engines.pikafish
            && chess_pikafish::plays(variant).is_ok()
        {
            match chess_pikafish::Session::start(setup, variant) {
                Ok(session) => {
                    *self = Analyst::Pikafish(Box::new(session));
                    return;
                }
                Err(error) => eprintln!("analysis: {error}"),
            }
        }
        if let Some(setup) = &engines.stockfish
            && chess_stockfish::plays(variant).is_ok()
        {
            match chess_stockfish::Session::start(setup, variant) {
                Ok(session) => {
                    *self = Analyst::Stockfish(Box::new(session));
                    return;
                }
                Err(error) => eprintln!("analysis: {error}"),
            }
        }
        let session = engines
            .fsf
            .as_ref()
            // It knows of one table, and of no partner.
            .filter(|_| !variant.teams && chess_fsf::fsf_variant(variant).is_ok())
            .and_then(|setup| match Session::start(setup, variant) {
                Ok(session) => Some(Box::new(session)),
                Err(error) => {
                    eprintln!("analysis: {error}");
                    None
                }
            });
        *self = session.map_or(Analyst::Search, Analyst::Engine);
    }

    /// The bot whose judgements these are.
    pub fn id(&self) -> &'static str {
        match self {
            Analyst::Engine(_) => FSF_ID,
            Analyst::Pikafish(_) => PIKAFISH_ID,
            Analyst::Stockfish(_) => STOCKFISH_ID,
            Analyst::Unsettled | Analyst::Search => "alphabeta",
        }
    }

    /// `uci`, a move of the engine, among the moves of `view`.
    pub fn find_move(&self, variant: &Variant, view: &PlayerView, uci: &str) -> Option<Move> {
        match self {
            Analyst::Engine(session) => chess_fsf::find_move(session.variant(), variant, view, uci),
            Analyst::Pikafish(_) => chess_pikafish::find_move(view, uci),
            Analyst::Stockfish(_) => chess_stockfish::find_move(view, uci),
            Analyst::Unsettled | Analyst::Search => None,
        }
    }

    /// What the best move at `state` other than `best` is worth to the side to move, on the scale of
    /// [`judge`]. `None` when there is no other move, or the engine does not tell.
    pub fn runner_up(&mut self, variant: &Variant, state: &GameState, best: &Move) -> Option<i32> {
        let mut others = state.legal_moves(variant);
        others.retain(|mv| mv != best);
        if others.is_empty() {
            return None;
        }
        let view = everything(variant, state);
        let lines: Result<Vec<Line>, String> = match self {
            Analyst::Engine(session) => session.lines(variant, &view, FSF_NODES, 2),
            Analyst::Pikafish(session) => session.judge(&view, PIKAFISH_NODES, 2),
            Analyst::Stockfish(session) => session.judge(&view, STOCKFISH_NODES, 2),
            Analyst::Unsettled | Analyst::Search => {
                let state = &state.at_its_table(variant);
                let result = weigh(variant, state, &others, Limits::nodes(ANALYSIS_NODES));
                return Some(told(variant, state, result.score));
            }
        };
        let lines = lines.map_err(|error| eprintln!("analysis: {error}")).ok()?;
        lines
            .iter()
            .find(|line| self.find_move(variant, &view, &line.moves[0]).as_ref() != Some(best))
            .map(|line| centipawns(line.score))
    }

    /// [`judge`], by the engine when it is the one. `Err` when it failed: our search does the rest, and
    /// what was judged before does not compare with it.
    pub fn judge(&mut self, variant: &Variant, state: &GameState) -> Result<(i32, Option<Move>), EngineFailed> {
        if matches!(self, Analyst::Unsettled | Analyst::Search)
            || state.outcome.is_some()
            || state.is_arranging()
            || state.legal_moves(variant).is_empty()
        {
            return Ok(judge(variant, state));
        }
        let view = everything(variant, state);
        let judged = match self {
            Analyst::Engine(session) => session.judge(variant, &view, FSF_NODES),
            Analyst::Pikafish(session) => session.judge(&view, PIKAFISH_NODES, 1).and_then(|lines| {
                let line = &lines[0];
                chess_pikafish::find_move(&view, &line.moves[0])
                    .map(|mv| (mv, line.score))
                    .ok_or_else(|| format!("Pikafish chose {}, which is not a legal move", line.moves[0]))
            }),
            Analyst::Stockfish(session) => session.judge(&view, STOCKFISH_NODES, 1).and_then(|lines| {
                let line = &lines[0];
                chess_stockfish::find_move(&view, &line.moves[0])
                    .map(|mv| (mv, line.score))
                    .ok_or_else(|| format!("Stockfish chose {}, which is not a legal move", line.moves[0]))
            }),
            Analyst::Unsettled | Analyst::Search => return Ok(judge(variant, state)),
        };
        match judged {
            Ok((best, score)) => Ok((centipawns(score), Some(best))),
            Err(error) => {
                eprintln!("analysis: {error}; alphabeta judges the rest");
                *self = Analyst::Search;
                Err(EngineFailed)
            }
        }
    }
}

/// A score of an engine on the scale of [`judge`].
pub fn centipawns(score: Score) -> i32 {
    match score {
        Score::Centipawns(score) => score.clamp(-DECISIVE, DECISIVE),
        Score::Mate(moves) if moves > 0 => DECISIVE,
        Score::Mate(_) => -DECISIVE,
    }
}

/// The engine stopped in the middle of an analysis.
#[derive(Debug)]
pub struct EngineFailed;

/// The whole board at `state`, with the moves of the side to move.
pub fn everything(variant: &Variant, state: &GameState) -> PlayerView {
    let mut view = revealed_view(variant, state, state.to_move);
    if state.outcome.is_none() {
        let live = view_for(variant, state, state.to_move);
        view.legal_moves = state.legal_moves(variant);
        view.continuation = live.continuation;
    }
    view
}

/// The score of `state` for the side to move, in centipawns, and the move the search prefers there.
/// With more than two players it says how far that player is ahead of the average of the others,
/// were they all to play against it (roadmap 32); where two teams play, how that player's own table
/// stands, with what both partners hold (roadmap 46).
pub fn judge(variant: &Variant, state: &GameState) -> (i32, Option<Move>) {
    match &state.outcome {
        Some(Outcome::Win { winner, .. }) => {
            let ours = variant.same_side(*winner, state.to_move);
            return (if ours { DECISIVE } else { -DECISIVE }, None);
        }
        Some(Outcome::Draw { .. }) => return (0, None),
        None => {}
    }
    let moves = state.legal_moves(variant);
    if moves.is_empty() {
        return (0, None);
    }
    let state = &state.at_its_table(variant);
    let result = weigh(variant, state, &moves, Limits::nodes(ANALYSIS_NODES));
    (told(variant, state, result.score), result.best)
}

/// With more than two players: what playing `mv` at `state` is worth to the side to move, on the
/// scale of [`judge`]. The position after it belongs to somebody else, whose score says nothing
/// about this player's.
pub fn judge_played(variant: &Variant, state: &GameState, mv: &Move) -> i32 {
    let mover = state.to_move;
    let mut after = state.clone();
    if after.apply(variant, mv).is_err() {
        return 0;
    }
    match &after.outcome {
        Some(Outcome::Win { winner, .. }) if variant.same_side(*winner, mover) => return DECISIVE,
        Some(Outcome::Win { .. }) => return -DECISIVE,
        Some(Outcome::Draw { .. }) => return 0,
        None => {}
    }
    let state = &state.at_its_table(variant);
    let result = weigh(variant, state, std::slice::from_ref(mv), Limits::nodes(ANALYSIS_NODES));
    told(variant, state, result.score)
}

/// A score of the search at `state` as the analysis tells it.
fn told(variant: &Variant, state: &GameState, score: i32) -> i32 {
    if variant.players().len() <= 2 || variant.teams || score.abs() >= MATE_BOUND {
        return score.clamp(-DECISIVE, DECISIVE);
    }
    // The search counts one against all the others together: only what it gains or loses from here
    // is kept, on top of how the armies compare one to one.
    let gained = score - evaluate_for(variant, state, state.to_move);
    (standing(variant, &state.board, state.to_move) + gained).clamp(-DECISIVE, DECISIVE)
}

/// The score of a judged position for `color`, in a game of two.
pub fn score_for(judged: i32, to_move: Color, color: Color) -> i32 {
    if to_move == color { judged } else { -judged }
}

/// What a turn that took the position from `before` to `after` (both for the mover) is worth.
pub fn verdict(before: i32, after: i32, best_played: bool) -> Verdict {
    if best_played {
        return Verdict::Best;
    }
    match (before - after).max(0) {
        0..=50 => Verdict::Good,
        51..=100 => Verdict::Inaccuracy,
        101..=300 => Verdict::Mistake,
        _ => Verdict::Blunder,
    }
}

/// The chance to win that a score stands for, in percent.
pub fn chance(score: i32) -> f64 {
    100.0 / (1.0 + (-0.004 * f64::from(score)).exp())
}

/// What stands out about `best`, the best move at `state`, in a game of two. `before` and `after` are
/// the scores around it for who played it; an `obvious` move is none to find (it takes the piece that
/// has just moved).
pub fn mark_of_best(
    analyst: &mut Analyst,
    (variant, state): (&Variant, &GameState),
    best: &Move,
    (before, after): (i32, i32),
    obvious: bool,
) -> Option<TurnMark> {
    if chance(after) < HOLDS {
        return None;
    }
    let sacrifice = sacrifices(variant, state, best);
    if obvious && !sacrifice {
        return None;
    }
    let others = chance(analyst.runner_up(variant, state, best)?);
    if sacrifice && others < WON {
        return Some(TurnMark::Brilliant);
    }
    (chance(before) - others >= ONLY_MOVE).then_some(TurnMark::Great)
}

/// Whether a turn that took its player from `before` to `after` let a chance go: the other side had
/// just gone wrong, and the player stood at `earlier` before that. Ending below it is an error of
/// the player's own.
pub fn lets_go(earlier: i32, before: i32, after: i32) -> bool {
    chance(before) - chance(after) >= MISSED && after >= earlier
}

/// Whether `mv` at `state` gives up the piece that moves: it can be taken where it lands, and that
/// costs more than a pawn once what it took itself and what takes it back are counted.
pub fn sacrifices(variant: &Variant, state: &GameState, mv: &Move) -> bool {
    let mut after = state.clone();
    let Ok(event) = after.apply(variant, mv) else {
        return false;
    };
    let Some(given) = after.board.get(event.landed).filter(|piece| piece.color == event.color) else {
        return false;
    };
    if after.outcome.is_some() || variant.kind(given.kind).royal {
        return false;
    }
    let lost = worth(variant, given.kind) - event.captured.map_or(0, |piece| worth(variant, piece.kind));
    lost >= SACRIFICE
        && captures(variant, &after).any(|(taker, then)| {
            if taker.captured_on != Some(event.landed) {
                return false;
            }
            let mut back = 0;
            for (answer, _) in captures(variant, &then) {
                // Taking it costs the other side the game: nothing was offered.
                if answer.captured.is_some_and(|piece| variant.kind(piece.kind).royal) {
                    return false;
                }
                if answer.captured_on == Some(event.landed) {
                    back = worth(variant, taker.piece);
                }
            }
            lost - back >= SACRIFICE
        })
}

/// Every move of the side to move at `state` that takes a piece, with the position after it.
fn captures<'a>(variant: &'a Variant, state: &'a GameState) -> impl Iterator<Item = (MoveEvent, GameState)> + 'a {
    state.legal_moves(variant).into_iter().filter_map(move |mv| {
        let mut after = state.clone();
        let event = after.apply(variant, &mv).ok()?;
        event.captured.is_some().then_some((event, after))
    })
}

fn worth(variant: &Variant, kind: KindId) -> i32 {
    i32::try_from(variant.kind(kind).value).unwrap_or(i32::MAX)
}

/// What the pieces on the board are worth together, the royal ones left out.
pub fn material(variant: &Variant, state: &GameState) -> u32 {
    state
        .board
        .pieces()
        .map(|(_, piece)| variant.kind(piece.kind))
        .filter(|kind| !kind.royal)
        .map(|kind| kind.value)
        .sum()
}

/// The part of the game of a turn of round `round` (1 for the first turn of each player), played with
/// `material` on the board out of what stood there `at_start`.
pub fn phase(round: u32, material: u32, at_start: u32) -> Phase {
    if u64::from(material) * 100 <= u64::from(at_start) * u64::from(ENDGAME_PERCENT) {
        Phase::Endgame
    } else if round <= OPENING_ROUNDS {
        Phase::Opening
    } else {
        Phase::Middlegame
    }
}

/// `mv` at `state` as the move list writes it (as it really happened). `None` for what is not written
/// down.
pub fn written(variant: &Variant, state: &GameState, mv: &Move) -> Option<WrittenMove> {
    let legal = state.legal_moves(variant);
    let seen = view_for(variant, state, state.to_move);
    let mut after = state.clone();
    let event = after.apply(variant, mv).ok()?;
    describe(variant, state, &legal, &seen, &after, &event).map(|step| WrittenMove {
        mv: mv.clone(),
        notation: step.truth,
        traditional: step.traditional,
    })
}

/// A position of a game where any move of the side to move may be tried, nothing hidden.
pub struct Sandbox {
    from_turn: u32,
    /// The position it started from, then one per move tried.
    states: Vec<GameState>,
    moves: Vec<Move>,
    written: Vec<WrittenMove>,
}

impl Sandbox {
    pub fn new(from_turn: u32, state: GameState) -> Sandbox {
        Sandbox {
            from_turn,
            states: vec![state],
            moves: Vec::new(),
            written: Vec::new(),
        }
    }

    fn current(&self) -> &GameState {
        // Never empty: it starts with one state and `undo` keeps the first.
        &self.states[self.states.len() - 1]
    }

    pub fn play(&mut self, variant: &Variant, mv: &Move) -> Result<(), String> {
        let state = self.current();
        if state.outcome.is_some() {
            return Err("the game is over in this position".to_string());
        }
        let text = written(variant, state, mv);
        let mut next = state.clone();
        next.apply(variant, mv).map_err(|error| error.to_string())?;
        self.written.extend(text);
        self.states.push(next);
        self.moves.push(mv.clone());
        Ok(())
    }

    /// The position on the board.
    pub fn state(&self) -> &GameState {
        self.current()
    }

    /// How many moves have been played so far.
    pub fn played(&self) -> usize {
        self.moves.len()
    }

    /// Whether exactly `moves` have been played so far.
    pub fn follows(&self, moves: &[Move]) -> bool {
        self.moves == moves
    }

    pub fn undo(&mut self) -> Result<(), String> {
        if self.states.len() < 2 {
            return Err("there is no move to take back on the analysis board".to_string());
        }
        self.states.pop();
        self.moves.pop();
        // A step that was not written down (stopping a turn) has no notation to remove.
        let left = self.states.len() - 1;
        self.written.truncate(left.min(self.written.len()));
        Ok(())
    }

    /// Everything on the board, and the moves of the side to move.
    pub fn view(&self, variant: &Variant) -> SandboxView {
        SandboxView {
            from_turn: self.from_turn,
            moves: self.written.iter().map(|step| step.notation.clone()).collect(),
            // All of them or none: the two lists go side by side.
            traditional: self
                .written
                .iter()
                .map(|step| step.traditional.clone())
                .collect::<Option<_>>()
                .unwrap_or_default(),
            view: everything(variant, self.current()),
        }
    }

    /// The best move here, its notation, and the score for the side to move.
    pub fn best(&self, variant: &Variant, analyst: &mut Analyst) -> (Option<Move>, Option<WrittenMove>, i32) {
        let state = self.current();
        let (score, best) = analyst
            .judge(variant, state)
            .unwrap_or_else(|EngineFailed| judge(variant, state));
        let text = best.as_ref().and_then(|mv| written(variant, state, mv));
        (best, text, score)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts_follow_the_centipawns_lost() {
        assert_eq!(verdict(100, -400, true), Verdict::Best);
        assert_eq!(verdict(100, 60, false), Verdict::Good);
        assert_eq!(verdict(100, 120, false), Verdict::Good, "a gain is no loss");
        assert_eq!(verdict(100, 10, false), Verdict::Inaccuracy);
        assert_eq!(verdict(100, -150, false), Verdict::Mistake);
        assert_eq!(verdict(100, -400, false), Verdict::Blunder);
        assert_eq!(score_for(30, Color::White, Color::Black), -30);
    }

    fn sacrificed(variant: &str, fen: &str, mv: &str) -> bool {
        let catalog = chess_data::Catalog::load_default(None).unwrap();
        let variant = catalog.variant(variant).unwrap();
        let state = GameState::from_fen(variant, fen).unwrap();
        sacrifices(variant, &state, &Move::parse(mv).unwrap())
    }

    #[test]
    fn a_sacrifice_costs_more_than_a_pawn() {
        // The queen goes where the rook takes it, and the knight only takes a rook back.
        assert!(sacrificed(
            "standard",
            "r4r1k/p5pp/7N/8/2Q5/8/1q4PP/7K w - - 0 1",
            "c4g8"
        ));
        // A bishop for a pawn, taken by the king.
        assert!(sacrificed("standard", "5rk1/5ppp/8/8/8/3B4/8/6K1 w - - 0 1", "d3h7"));
        // A knight for a pawn, though a pawn takes back.
        assert!(sacrificed("standard", "6k1/8/4p3/8/4P3/2N5/8/6K1 w - - 0 1", "c3d5"));
        // Nothing takes it there.
        assert!(!sacrificed("standard", "6k1/8/4p3/8/4P3/2N5/8/6K1 w - - 0 1", "c3b5"));
        // A knight for a knight is a trade, and so is a rook that takes a defended rook.
        assert!(!sacrificed("standard", "6k1/8/2n5/8/8/5N2/4N3/6K1 w - - 0 1", "f3d4"));
        assert!(!sacrificed("standard", "3r2k1/3r4/8/8/8/8/3R4/3R2K1 w - - 0 1", "d2d7"));
        // A pawn is not enough.
        assert!(!sacrificed("standard", "6k1/8/3p4/8/4P3/8/8/6K1 w - - 0 1", "e4e5"));
    }

    #[test]
    fn a_piece_that_costs_the_king_to_take_is_not_given_up() {
        // Where the king may be taken, the pawn may take the knight: without the rook behind it.
        assert!(sacrificed("open", "4k3/4p3/8/8/4N3/8/8/5K2 w - - 0 1", "e4d6"));
        assert!(!sacrificed("open", "4k3/4p3/8/8/4N3/8/8/4RK2 w - - 0 1", "e4d6"));
    }

    #[test]
    fn a_chance_let_go_is_not_an_error_of_ones_own() {
        assert!(lets_go(20, 600, 80), "the gift was given back, no more");
        assert!(!lets_go(20, 600, -300), "worse off than before the gift: an error");
        assert!(!lets_go(20, 600, 560), "most of it was kept");
    }

    #[test]
    fn the_phase_goes_by_the_turn_and_by_what_is_left() {
        assert_eq!(phase(1, 7_800, 7_800), Phase::Opening);
        assert_eq!(phase(10, 7_000, 7_800), Phase::Opening);
        assert_eq!(phase(11, 7_000, 7_800), Phase::Middlegame);
        assert_eq!(phase(40, 3_200, 7_800), Phase::Middlegame);
        assert_eq!(phase(40, 3_120, 7_800), Phase::Endgame);
        assert_eq!(phase(6, 2_000, 7_800), Phase::Endgame, "an early one, after a massacre");
    }
}
