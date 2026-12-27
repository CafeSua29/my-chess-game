//! Roadmap 47: positions that belong to no game, for the opening book, the opening trainer and the
//! game records. A position is a catalog variant without anything hidden, a start and the moves from
//! it; the app keeps those, the host only plays them out and judges them, so nothing here can tell a
//! secret of the game going on.

use chess_brain::search::{Eval, Limits, score_moves};
use chess_core::{
    DrawReason, GameState, Move, Outcome, PlacedPiece, PositionDef, Square, Variant, WinCondition, WinReason,
};
use chess_data::{Catalog, Opening};
use chess_fsf::{Line, Score};

use crate::analysis::{Analyst, DECISIVE, centipawns, everything, written};
use crate::engines::Engines;
use crate::import;
use crate::protocol::{
    EndgameGoal, EndgameInfo, OpeningInfo, StudyAt, StudyLine, StudyView, TriedMove, Verdict, WrittenMove,
};

/// Most moves of a studied position, and most lines asked for at once.
const MAX_MOVES: usize = 1_000;
pub const MAX_LINES: u32 = 5;
/// How many moves of the best play are told.
const FOLLOWED: usize = 8;

/// Positions visited to weigh the moves of one position: about a second. Our own search goes as deep
/// as it gets within its share.
const PIKAFISH_NODES: u64 = 700_000;
const STOCKFISH_NODES: u64 = 700_000;
const FSF_NODES: u64 = 250_000;
const SEARCH_NODES: u64 = 120_000;
const SEARCH_DEPTH: u32 = 6;

/// A position being studied.
pub struct Studied {
    pub variant: Variant,
    pub state: GameState,
    moves: Vec<WrittenMove>,
}

/// The variant `id`, when its positions can be studied.
pub fn variant(catalog: &Catalog, id: &str) -> Result<Variant, String> {
    let variant = catalog.variant(id).ok_or_else(|| format!("unknown variant '{id}'"))?;
    if variant.has_secrets() {
        return Err(format!("'{id}' hides something: only open games can be studied"));
    }
    if variant.players().len() != 2 {
        return Err(format!("'{id}' is not a game of two"));
    }
    if variant.scatter {
        return Err(format!("the map of '{id}' is another one in every game"));
    }
    Ok(variant.clone())
}

/// The position `fen` of `variant`, or its start.
pub fn start(variant: &Variant, fen: Option<&str>) -> Result<GameState, String> {
    let Some(fen) = fen else {
        return Ok(GameState::lined_up(variant));
    };
    let state = import::set_up(variant, &import::plain_fen(variant, fen))?;
    if variant.win == WinCondition::Checkmate && chess_fsf::can_take_royal(variant, &state) {
        return Err("the side to move could take the other king in this position".to_string());
    }
    Ok(state)
}

/// Plays `mv` at `state`, and how it is written.
pub fn step(variant: &Variant, state: &mut GameState, mv: &Move) -> Result<WrittenMove, String> {
    let text = written(variant, state, mv);
    state.apply(variant, mv).map_err(|error| error.to_string())?;
    // Only what stops a turn is not written down.
    Ok(text.unwrap_or_else(|| WrittenMove {
        mv: mv.clone(),
        notation: mv.to_string(),
        traditional: None,
    }))
}

/// Like [`step`], in a line that somebody wrote down. A position that came back or a long time without
/// a capture ends the games played here, but records of real games go on after it.
pub fn step_on(variant: &Variant, state: &mut GameState, mv: &Move) -> Result<WrittenMove, String> {
    let text = step(variant, state, mv)?;
    let by_what_went_before = match &state.outcome {
        Some(Outcome::Draw { reason }) => {
            matches!(
                reason,
                DrawReason::Repetition | DrawReason::FiftyMoves | DrawReason::MoveLimit
            )
        }
        Some(Outcome::Win { reason, .. }) => matches!(reason, WinReason::PerpetualCheck | WinReason::PerpetualChase),
        None => false,
    };
    if by_what_went_before {
        state.outcome = None;
    }
    Ok(text)
}

impl Studied {
    /// A position that was played out already.
    pub fn of(variant: Variant, state: GameState) -> Studied {
        Studied {
            variant,
            state,
            moves: Vec::new(),
        }
    }

    pub fn open(catalog: &Catalog, at: &StudyAt) -> Result<Studied, String> {
        let variant = variant(catalog, &at.variant)?;
        if at.moves.len() > MAX_MOVES {
            return Err(format!("a position takes at most {MAX_MOVES} moves"));
        }
        let mut state = start(&variant, at.fen.as_deref())?;
        let mut moves = Vec::with_capacity(at.moves.len());
        for (index, mv) in at.moves.iter().enumerate() {
            moves.push(
                step_on(&variant, &mut state, mv).map_err(|error| format!("move {} ({mv}): {error}", index + 1))?,
            );
        }
        Ok(Studied { variant, state, moves })
    }

    pub fn view(self) -> StudyView {
        StudyView {
            fen: self.state.to_fen(&self.variant).unwrap_or_default(),
            view: everything(&self.variant, &self.state),
            moves: self.moves,
        }
    }

    /// The best moves here, at most `count` of them.
    pub fn lines(&self, analyst: &mut Analyst, count: usize) -> Result<Vec<StudyLine>, String> {
        lines(&self.variant, &self.state, analyst, count)
    }

    /// How good `mv` is here.
    pub fn try_move(&self, analyst: &mut Analyst, mv: &Move) -> Result<TriedMove, String> {
        let mut after = self.state.clone();
        let text = step(&self.variant, &mut after, mv)?;
        let best = self
            .lines(analyst, 1)?
            .into_iter()
            .next()
            .ok_or("there is no move to weigh")?;
        if best.moves[0].mv == *mv {
            return Ok(TriedMove {
                mv: text,
                verdict: Verdict::Best,
                points: 100,
                score: best.score,
                best,
                reply: None,
            });
        }
        let mut reply = None;
        let same_side = after.to_move == self.state.to_move;
        let score = match &after.outcome {
            Some(Outcome::Win { winner, .. }) if *winner == self.state.to_move => DECISIVE,
            Some(Outcome::Win { .. }) => -DECISIVE,
            Some(Outcome::Draw { .. }) => 0,
            None => {
                reply = lines(&self.variant, &after, analyst, 1)?.into_iter().next();
                let score = reply.as_ref().map_or(0, |line| line.score);
                if same_side { score } else { -score }
            }
        };
        // The two searches are not one: the move is never better than the best one.
        let score = score.min(best.score);
        let points = points(best.score, score);
        Ok(TriedMove {
            mv: text,
            verdict: verdict(points),
            points,
            score,
            best,
            reply,
        })
    }
}

/// The chance to win that a score stands for, in percent.
fn chance(score: i32) -> f64 {
    100.0 / (1.0 + (-0.004 * f64::from(score)).exp())
}

/// What a move is worth that took the position from `best` to `score`, both for the player: by the
/// chances it gives away, so that a slip in a won game costs less than one in an even game.
fn points(best: i32, score: i32) -> u32 {
    let lost = (chance(best) - chance(score)).max(0.0);
    let points = (103.2 * (-0.044 * lost).exp() - 3.2).clamp(0.0, 99.0).round();
    // Between 0 and 99.
    points as u32
}

fn verdict(points: u32) -> Verdict {
    match points {
        80.. => Verdict::Good,
        60..=79 => Verdict::Inaccuracy,
        35..=59 => Verdict::Mistake,
        _ => Verdict::Blunder,
    }
}

/// The best moves at `state`, by the engine of `analyst`, or by our search when it has none or fails.
fn lines(variant: &Variant, state: &GameState, analyst: &mut Analyst, count: usize) -> Result<Vec<StudyLine>, String> {
    let legal = state.legal_moves(variant);
    if state.outcome.is_some() || legal.is_empty() {
        return Ok(Vec::new());
    }
    let view = everything(variant, state);
    let found = match analyst {
        Analyst::Pikafish(session) => Some(session.judge(&view, PIKAFISH_NODES, count)),
        Analyst::Stockfish(session) => Some(session.judge(&view, STOCKFISH_NODES, count)),
        Analyst::Engine(session) => Some(session.lines(variant, &view, FSF_NODES, count)),
        Analyst::Unsettled | Analyst::Search => None,
    };
    match found {
        Some(Ok(found)) => {
            let told: Vec<StudyLine> = found
                .iter()
                .filter_map(|line| told(variant, state, analyst, line))
                .collect();
            if !told.is_empty() {
                return Ok(told);
            }
        }
        Some(Err(error)) => eprintln!("study: {error}; alphabeta judges instead"),
        None => return Ok(searched(variant, state, &legal, count)),
    }
    *analyst = Analyst::Search;
    Ok(searched(variant, state, &legal, count))
}

/// A line of an engine in our moves; it is cut where the engine and the core do not agree.
fn told(variant: &Variant, state: &GameState, analyst: &Analyst, line: &Line) -> Option<StudyLine> {
    let mut state = state.clone();
    let mut moves = Vec::new();
    for uci in line.moves.iter().take(FOLLOWED) {
        let view = everything(variant, &state);
        let mv = match analyst {
            Analyst::Pikafish(_) => chess_pikafish::find_move(&view, uci),
            Analyst::Stockfish(_) => chess_stockfish::find_move(&view, uci),
            Analyst::Engine(session) => chess_fsf::find_move(session.variant(), variant, &view, uci),
            Analyst::Unsettled | Analyst::Search => None,
        };
        let Some(text) = mv.and_then(|mv| step(variant, &mut state, &mv).ok()) else {
            break;
        };
        moves.push(text);
        if state.outcome.is_some() {
            break;
        }
    }
    (!moves.is_empty()).then_some(StudyLine {
        moves,
        score: centipawns(line.score),
        mate: match line.score {
            Score::Mate(mate) => Some(mate),
            Score::Centipawns(_) => None,
        },
        depth: line.depth,
    })
}

/// The best moves by our own search: every move gets a score of its own, one ply deeper each time while
/// the nodes last.
fn searched(variant: &Variant, state: &GameState, legal: &[Move], count: usize) -> Vec<StudyLine> {
    let mut scored: Vec<(i32, &Move)> = Vec::new();
    let mut depth = 0;
    let mut left = SEARCH_NODES;
    for deeper in 1..=SEARCH_DEPTH {
        let limits = Limits::nodes(left);
        let Some(scores) = score_moves(variant, state, legal, deeper, Eval::Full, limits) else {
            break;
        };
        scored = scores
            .into_iter()
            .zip(legal)
            .filter_map(|(score, mv)| score.map(|score| (score, mv)))
            .collect();
        depth = deeper;
        // The next one takes several times as long as all before it.
        left = left.saturating_sub(left / 8);
    }
    scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    scored
        .into_iter()
        .take(count)
        .filter_map(|(score, mv)| {
            Some(StudyLine {
                moves: vec![written(variant, state, mv)?],
                score: score.clamp(-DECISIVE, DECISIVE),
                mate: None,
                depth,
            })
        })
        .collect()
}

/// The engine that judges the positions of one variant, kept from one question to the next: starting
/// one takes longer than an answer.
#[derive(Default)]
pub struct Tutor {
    variant: String,
    analyst: Analyst,
}

impl Tutor {
    /// The judge for `variant`; `engines` is asked for the engines there are when a new one is needed.
    pub fn of(&mut self, variant: &Variant, engines: impl FnOnce() -> Engines) -> &mut Analyst {
        if self.variant != variant.id || !self.analyst.is_settled() {
            self.variant.clone_from(&variant.id);
            self.analyst.settle(variant, &engines());
        }
        &mut self.analyst
    }

    /// Our own search is judging: an engine may have been installed since.
    pub fn forget_search(&mut self) {
        if matches!(self.analyst, Analyst::Search) {
            self.analyst = Analyst::Unsettled;
        }
    }
}

/// `square` in a mirror that swaps left and right.
fn mirrored(variant: &Variant, square: Square) -> Square {
    Square::new(variant.width - 1 - square.file, square.rank)
}

/// Whether the start position looks the same in a mirror.
fn is_symmetric(variant: &Variant) -> bool {
    let board = variant.initial_board();
    board.pieces().all(|(square, piece)| {
        board
            .get(mirrored(variant, square))
            .is_some_and(|other| (other.kind, other.color) == (piece.kind, piece.color))
    })
}

/// The openings with their moves written out.
pub fn openings(catalog: &Catalog) -> Result<Vec<OpeningInfo>, String> {
    let play = |variant: &Variant, moves: &[Move]| -> Result<Vec<WrittenMove>, String> {
        let mut state = GameState::lined_up(variant);
        moves.iter().map(|mv| step(variant, &mut state, mv)).collect()
    };
    let info = |opening: &Opening| -> Result<OpeningInfo, String> {
        let variant = variant(catalog, &opening.variant)?;
        let turned: Vec<Move> = opening
            .moves
            .iter()
            .map(|mv| Move {
                from: mirrored(&variant, mv.from),
                to: mirrored(&variant, mv.to),
                ..mv.clone()
            })
            .collect();
        Ok(OpeningInfo {
            id: opening.id.clone(),
            variant: opening.variant.clone(),
            name: opening.name.clone(),
            name_en: opening.name_en.clone(),
            about: opening.about.clone(),
            about_en: opening.about_en.clone(),
            moves: play(&variant, &opening.moves)?,
            mirrored: if is_symmetric(&variant) {
                play(&variant, &turned)?
            } else {
                Vec::new()
            },
        })
    };
    catalog
        .openings()
        .iter()
        .map(|opening| info(opening).map_err(|error| format!("opening '{}': {error}", opening.id)))
        .collect()
}

/// The endings, as positions of `NewGame.prepare`.
pub fn endgames(catalog: &Catalog) -> Result<Vec<EndgameInfo>, String> {
    catalog
        .endgames()
        .iter()
        .map(|endgame| {
            let variant = variant(catalog, &endgame.variant)?;
            let state =
                start(&variant, Some(&endgame.fen)).map_err(|error| format!("ending '{}': {error}", endgame.id))?;
            Ok(EndgameInfo {
                id: endgame.id.clone(),
                variant: endgame.variant.clone(),
                theme: endgame.theme.clone(),
                goal: if endgame.win {
                    EndgameGoal::Win
                } else {
                    EndgameGoal::Draw
                },
                color: state.to_move,
                rating: endgame.rating,
                position: PositionDef {
                    pieces: state
                        .board
                        .pieces()
                        .map(|(square, piece)| PlacedPiece {
                            square,
                            color: piece.color,
                            piece: variant.kind(piece.kind).id.clone(),
                        })
                        .collect(),
                    to_move: state.to_move,
                    tiles: Vec::new(),
                },
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_go_by_the_chances_given_away() {
        assert_eq!(points(30, 30), 99, "only the best move itself gets all of them");
        assert!(points(30, 10) >= 85);
        assert_eq!(verdict(points(30, -20)), Verdict::Good);
        assert_eq!(verdict(points(30, -70)), Verdict::Inaccuracy);
        assert_eq!(verdict(points(30, -150)), Verdict::Mistake);
        assert_eq!(verdict(points(30, -600)), Verdict::Blunder);
        // In a won game the same step down hardly matters.
        assert!(points(1500, 1100) > points(300, -100));
        assert_eq!(points(DECISIVE, -DECISIVE), 0);
    }
}
