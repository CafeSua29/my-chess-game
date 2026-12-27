//! Lessons for beginners (roadmap 45): `data/lessons/*.toml`, one file each. A lesson is a row of small
//! boards with something to do on each of them. The host judges the moves; the test
//! `every_lesson_is_solved_by_its_solution` plays each step through.

use std::path::Path;

use chess_core::{CoreError, GameState, Move, Square, Variant};
use serde::Deserialize;

use crate::{DataError, invalid, read, toml_files};

/// The groups lessons are listed under, in this order.
pub const LESSON_GROUPS: [&str; 5] = ["pieces", "rules", "mates", "xiangqi", "special"];
/// Most moves a step may take.
const MAX_STEP_MOVES: u32 = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lesson {
    pub id: String,
    pub group: String,
    pub title: String,
    pub title_en: String,
    /// The piece shown beside the title.
    pub piece: String,
    /// The variant it is played in.
    pub variant: String,
    pub steps: Vec<LessonStep>,
}

/// One board of a lesson.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonStep {
    /// What to know and to do.
    pub text: String,
    pub text_en: String,
    /// The position; the side to move is the student's.
    pub fen: String,
    pub goal: LessonGoal,
    /// Moves that solve it.
    pub solution: Vec<Move>,
}

/// When a step is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LessonGoal {
    /// The student's pieces have been on every one of these squares, within so many moves. The other
    /// side stands still.
    Reach { targets: Vec<Square>, moves: u32 },
    /// The move gives check.
    Check,
    /// The move wins the game.
    Win,
    /// One of these moves was played.
    Play { accept: Vec<Move> },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LessonDef {
    id: String,
    group: String,
    /// Place in the group.
    order: u32,
    title: String,
    title_en: String,
    piece: String,
    variant: String,
    steps: Vec<StepDef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StepDef {
    text: String,
    text_en: String,
    fen: String,
    goal: String,
    /// `reach`: squares, separated by spaces.
    #[serde(default)]
    targets: String,
    /// `reach`: how many moves it may take; the length of the solution when absent.
    #[serde(default)]
    moves: Option<u32>,
    /// `play`: the moves that are right, besides the solution.
    #[serde(default)]
    accept: String,
    solution: String,
}

fn moves_of(text: &str) -> Result<Vec<Move>, String> {
    text.split_whitespace()
        .map(|mv| Move::parse(mv).map_err(|error| error.to_string()))
        .collect()
}

impl StepDef {
    fn build(self, variant: &Variant) -> Result<LessonStep, String> {
        GameState::from_fen(variant, &self.fen).map_err(|error| error.to_string())?;
        let solution = moves_of(&self.solution)?;
        if solution.is_empty() {
            return Err("it has no solution".to_string());
        }
        let length = u32::try_from(solution.len()).unwrap_or(u32::MAX);
        let goal = match self.goal.as_str() {
            "reach" => {
                let targets: Vec<Square> = self
                    .targets
                    .split_whitespace()
                    .map(|square| square.parse::<Square>().map_err(|error| error.to_string()))
                    .collect::<Result<_, String>>()?;
                let moves = self.moves.unwrap_or(length);
                if targets.is_empty() || !(length..=MAX_STEP_MOVES).contains(&moves) {
                    return Err(format!(
                        "reach needs targets, and moves between those of the solution and {MAX_STEP_MOVES}"
                    ));
                }
                LessonGoal::Reach { targets, moves }
            }
            "check" => LessonGoal::Check,
            "win" => LessonGoal::Win,
            "play" => LessonGoal::Play {
                accept: solution.iter().cloned().chain(moves_of(&self.accept)?).collect(),
            },
            other => return Err(format!("unknown goal '{other}'")),
        };
        let reaches = matches!(goal, LessonGoal::Reach { .. });
        if !reaches && (length != 1 || !self.targets.is_empty() || self.moves.is_some()) {
            return Err(format!(
                "the goal '{}' takes one move, and neither targets nor moves",
                self.goal
            ));
        }
        if !self.accept.is_empty() && self.goal != "play" {
            return Err("accept is for the goal 'play'".to_string());
        }
        Ok(LessonStep {
            text: self.text,
            text_en: self.text_en,
            fen: self.fen,
            goal,
            solution,
        })
    }
}

/// Every lesson under `dir`, which may be missing, in the order they are taught.
pub(crate) fn load(dir: &Path, variants: &[Variant]) -> Result<Vec<Lesson>, DataError> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out: Vec<((usize, u32), Lesson)> = Vec::new();
    for path in toml_files(dir)? {
        let fail = |message: String| invalid(&path, CoreError::InvalidData(message));
        let def: LessonDef = toml::from_str(&read(&path)?).map_err(|error| fail(error.to_string()))?;
        let group = LESSON_GROUPS
            .iter()
            .position(|group| *group == def.group)
            .ok_or_else(|| fail(format!("unknown group '{}'", def.group)))?;
        let variant = variants
            .iter()
            .find(|variant| variant.id == def.variant)
            .ok_or_else(|| fail(format!("unknown variant '{}'", def.variant)))?;
        if variant.kind_by_id(&def.piece).is_none() {
            return Err(fail(format!("'{}' has no piece '{}'", def.variant, def.piece)));
        }
        if def.steps.is_empty() {
            return Err(fail("a lesson needs steps".to_string()));
        }
        if out.iter().any(|(_, other)| other.id == def.id) {
            return Err(fail(format!("two lessons are called '{}'", def.id)));
        }
        let steps = (1u32..)
            .zip(def.steps)
            .map(|(number, step)| {
                step.build(variant)
                    .map_err(|error| fail(format!("step {number}: {error}")))
            })
            .collect::<Result<Vec<LessonStep>, DataError>>()?;
        out.push((
            (group, def.order),
            Lesson {
                id: def.id,
                group: def.group,
                title: def.title,
                title_en: def.title_en,
                piece: def.piece,
                variant: def.variant,
                steps,
            },
        ));
    }
    out.sort_by_key(|(place, _)| *place);
    Ok(out.into_iter().map(|(_, lesson)| lesson).collect())
}
