//! Roadmap 17: judging the turns of a game, and the analysis board. Both search the real position,
//! so the host only offers them once nothing is hidden any more: the game is over, or nothing in it
//! was ever hidden and it is played on this computer (see `Match::analysis_open`).
//! Roadmap 40: Fairy-Stockfish judges the variants it plays, which it does better than our search.
//! Roadmap 47: Pikafish judges xiangqi where it is installed. Stockfish judges chess likewise.

use chess_brain::eval::{evaluate_for, standing};
use chess_brain::search::{Limits, MATE_BOUND, weigh};
use chess_core::{Color, GameState, Move, Outcome, PlayerView, Variant, revealed_view, view_for};
use chess_fsf::{FSF_ID, Score, Session};
use chess_pikafish::PIKAFISH_ID;
use chess_stockfish::STOCKFISH_ID;

use crate::engines::Engines;
use crate::notation::describe;
use crate::protocol::{SandboxView, Verdict, WrittenMove};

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
}
