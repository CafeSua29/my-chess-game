//! The lessons for beginners (roadmap 45). Like a puzzle a lesson runs beside the game going on, which
//! it never touches. The app shows the board and sends the moves; whether a step is done is decided here.

use chess_core::{Color, GameState, Move, Outcome, PlayerView, Setup, Square, Variant, VariantInfo, view_for};
use chess_data::{Catalog, Lesson, LessonGoal, LessonStep};

use crate::analysis::written;
use crate::protocol::{LessonInfo, LessonView, PuzzleState, SandboxView, WrittenMove};

/// The step the student is at.
pub struct Running {
    lesson: Lesson,
    variant: Variant,
    /// Counted from 0.
    step: usize,
    student: Color,
    state: GameState,
    /// The squares still to reach.
    left: Vec<Square>,
    /// The moves played in this step, with their notation.
    played: Vec<WrittenMove>,
    verdict: PuzzleState,
}

pub fn list(catalog: &Catalog) -> Vec<LessonInfo> {
    catalog
        .lessons()
        .iter()
        .map(|lesson| LessonInfo {
            id: lesson.id.clone(),
            group: lesson.group.clone(),
            title: lesson.title.clone(),
            title_en: lesson.title_en.clone(),
            piece: lesson.piece.clone(),
            variant: lesson.variant.clone(),
            steps: u32::try_from(lesson.steps.len()).unwrap_or(u32::MAX),
        })
        .collect()
}

/// Opens the lesson `id` at `step`, counted from 1.
pub fn open(catalog: &Catalog, id: &str, step: u32) -> Result<Running, String> {
    let lesson = catalog
        .lessons()
        .iter()
        .find(|lesson| lesson.id == id)
        .ok_or_else(|| format!("unknown lesson '{id}'"))?;
    let index = usize::try_from(step)
        .ok()
        .and_then(|step| step.checked_sub(1))
        .filter(|index| *index < lesson.steps.len())
        .ok_or_else(|| format!("the lesson '{id}' has steps 1 to {}", lesson.steps.len()))?;
    let variant = catalog
        .variant(&lesson.variant)
        .ok_or_else(|| format!("unknown variant '{}'", lesson.variant))?;
    let state = start(variant, &lesson.steps[index])?;
    Ok(Running {
        student: state.to_move,
        left: targets(&lesson.steps[index]),
        lesson: lesson.clone(),
        variant: variant.clone(),
        step: index,
        state,
        played: Vec::new(),
        verdict: PuzzleState::Solving,
    })
}

fn start(variant: &Variant, step: &LessonStep) -> Result<GameState, String> {
    GameState::from_fen(variant, &step.fen).map_err(|error| error.to_string())
}

fn targets(step: &LessonStep) -> Vec<Square> {
    match &step.goal {
        LessonGoal::Reach { targets, .. } => targets.clone(),
        _ => Vec::new(),
    }
}

impl Running {
    pub fn info(&self) -> VariantInfo {
        crate::notation::info(&self.variant)
    }

    fn goal(&self) -> &LessonStep {
        &self.lesson.steps[self.step]
    }

    pub fn view(&self) -> LessonView {
        let step = self.goal();
        let number = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        LessonView {
            id: self.lesson.id.clone(),
            step: number(self.step + 1),
            steps: number(self.lesson.steps.len()),
            text: step.text.clone(),
            text_en: step.text_en.clone(),
            targets: self.left.clone(),
            moves_left: match &step.goal {
                LessonGoal::Reach { moves, .. } => Some(moves.saturating_sub(number(self.played.len()))),
                _ => None,
            },
            student: self.student,
            state: self.verdict,
            board: SandboxView {
                from_turn: 0,
                moves: self.played.iter().map(|text| text.notation.clone()).collect(),
                traditional: (self.played.iter().map(|text| text.traditional.clone()))
                    .collect::<Option<_>>()
                    .unwrap_or_default(),
                view: self.board(),
            },
        }
    }

    /// The board as the student sees it, in the fog too.
    fn board(&self) -> PlayerView {
        let mut view = view_for(&self.variant, &self.state, self.student);
        if self.verdict == PuzzleState::Solved {
            view.legal_moves.clear();
        }
        view
    }

    /// Plays `mv`. A move that does not do what the step asks for is taken back; so is everything once
    /// the moves of a step run out before its squares are reached.
    pub fn play(&mut self, mv: &Move) -> Result<(), String> {
        if self.verdict == PuzzleState::Solved {
            return Err("this step is done".to_string());
        }
        let mut next = self.state.clone();
        let event = next.apply(&self.variant, mv).map_err(|error| error.to_string())?;
        let text = written(&self.variant, &self.state, mv).unwrap_or_else(|| WrittenMove {
            mv: mv.clone(),
            notation: mv.to_string(),
            traditional: None,
        });
        let won = matches!(&next.outcome, Some(Outcome::Win { winner, .. }) if *winner == self.student);
        let done = match &self.goal().goal {
            LessonGoal::Check => won || next.in_check(&self.variant),
            LessonGoal::Win => won,
            LessonGoal::Play { accept } => accept.contains(mv),
            LessonGoal::Reach { moves, .. } => {
                let moves = usize::try_from(*moves).unwrap_or(usize::MAX);
                self.left.retain(|&square| square != event.landed && square != mv.to);
                if !self.left.is_empty() && self.played.len() + 1 >= moves {
                    return self.start_again();
                }
                if !self.left.is_empty() {
                    // The other side stands still: the student goes on.
                    let board = next.board.clone();
                    next = GameState::from_setup(&self.variant, Setup::new(board, self.student))
                        .map_err(|error| error.to_string())?;
                }
                self.state = next;
                self.played.push(text);
                self.verdict = if self.left.is_empty() {
                    PuzzleState::Solved
                } else {
                    PuzzleState::Solving
                };
                return Ok(());
            }
        };
        if !done {
            return self.start_again();
        }
        self.state = next;
        self.played.push(text);
        self.verdict = PuzzleState::Solved;
        Ok(())
    }

    fn start_again(&mut self) -> Result<(), String> {
        self.state = start(&self.variant, self.goal())?;
        self.left = targets(self.goal());
        self.played.clear();
        self.verdict = PuzzleState::Wrong;
        Ok(())
    }

    /// A move that helps: the next one of the solution as long as the student follows it, else one
    /// that reaches a square still open.
    pub fn hint(&self) -> Option<(Move, Option<WrittenMove>)> {
        if self.verdict == PuzzleState::Solved {
            return None;
        }
        let legal = self.state.legal_moves(&self.variant);
        let solution = &self.goal().solution;
        let follows = self.played.len() < solution.len()
            && self
                .played
                .iter()
                .zip(solution)
                .all(|(played, planned)| played.mv == *planned);
        let mv = if follows {
            solution[self.played.len()].clone()
        } else {
            legal
                .iter()
                .find(|mv| self.left.contains(&mv.to))
                .or_else(|| legal.first())?
                .clone()
        };
        let text = written(&self.variant, &self.state, &mv);
        Some((mv, text))
    }
}
