//! Puzzles (roadmap 28): a position with one way to win, played against the best defence. It runs
//! beside the game going on, which it never touches. The app shows the board as the analysis board
//! shows it; whether a move is right is decided here.

use chess_brain::mate::{MateSolver, left_out};
use chess_core::{Color, GameState, Move, Variant, VariantInfo};
use chess_data::{Catalog, Puzzle};

use crate::analysis::{Sandbox, written};
use crate::protocol::{PuzzleSet, PuzzleState, PuzzleView, WrittenMove};
use crate::study::Studied;

/// Positions the solver may look at to judge one move. A win in two from a crowded board takes some
/// ten thousand; past this the move counts as wrong.
const JUDGE_NODES: u64 = 300_000;
/// A puzzle is drawn among the closest ones to the rating asked for.
const CLOSEST: usize = 12;

/// The puzzle the player is solving.
pub struct Running {
    puzzle: Puzzle,
    variant: Variant,
    board: Sandbox,
    solver: Color,
    /// Moves of the solver that were right.
    found: u32,
    state: PuzzleState,
}

/// How many puzzles there are for each variant, in the order of the catalog.
pub fn sets(catalog: &Catalog) -> Vec<PuzzleSet> {
    let mut sets: Vec<PuzzleSet> = Vec::new();
    for puzzle in catalog.puzzles() {
        let count = |set: &mut PuzzleSet| {
            set.count += 1;
            set.easiest = set.easiest.min(puzzle.rating);
            set.hardest = set.hardest.max(puzzle.rating);
            set.gains += u32::from(puzzle.gain);
            for theme in puzzle
                .themes
                .iter()
                .filter(|theme| !set.themes.contains(theme))
                .cloned()
                .collect::<Vec<_>>()
            {
                set.themes.push(theme);
            }
        };
        if let Some(set) = sets.iter_mut().find(|set| set.variant == puzzle.variant) {
            count(set);
            continue;
        }
        let Some(variant) = catalog.variant(&puzzle.variant) else {
            continue;
        };
        sets.push(PuzzleSet {
            variant: variant.id.clone(),
            name: variant.name.clone(),
            name_en: variant.name_en.clone(),
            count: 1,
            easiest: puzzle.rating,
            hardest: puzzle.rating,
            gains: u32::from(puzzle.gain),
            themes: puzzle.themes.clone(),
        });
    }
    sets.sort_by_key(|set| std::cmp::Reverse(set.count));
    sets
}

/// What the player asks for; what is `None` does not matter.
pub struct Wanted<'a> {
    pub variant: Option<&'a str>,
    pub rating: Option<u32>,
    pub gain: Option<bool>,
    pub theme: Option<&'a str>,
    pub skip: &'a [String],
}

/// The puzzle for `seed` among those `wanted`: one of the closest to the rating, or any of them, and
/// none of those to skip while there are others.
pub fn pick(catalog: &Catalog, wanted: &Wanted, seed: u32) -> Result<Running, String> {
    let fits = |puzzle: &&Puzzle| {
        wanted.variant.is_none_or(|variant| puzzle.variant == variant)
            && wanted.gain.is_none_or(|gain| puzzle.gain == gain)
            && wanted
                .theme
                .is_none_or(|theme| puzzle.themes.iter().any(|other| other == theme))
    };
    let all: Vec<&Puzzle> = catalog.puzzles().iter().filter(fits).collect();
    let mut open: Vec<&Puzzle> = all
        .iter()
        .copied()
        .filter(|puzzle| !wanted.skip.contains(&puzzle.id))
        .collect();
    if open.is_empty() {
        open = all;
    }
    if let Some(rating) = wanted.rating {
        open.sort_by_key(|puzzle| puzzle.rating.abs_diff(rating));
        open.truncate(CLOSEST);
    }
    if open.is_empty() {
        return Err("there are no such puzzles".to_string());
    }
    let mut rng = chess_core::Rng::new(u64::from(seed));
    start(catalog, open[rng.index(open.len())])
}

/// The puzzle `id`, to solve it once more (roadmap 65).
pub fn open(catalog: &Catalog, id: &str) -> Result<Running, String> {
    let puzzle = catalog
        .puzzles()
        .iter()
        .find(|puzzle| puzzle.id == id)
        .ok_or_else(|| format!("there is no puzzle '{id}'"))?;
    start(catalog, puzzle)
}

fn start(catalog: &Catalog, puzzle: &Puzzle) -> Result<Running, String> {
    let variant = catalog
        .variant(&puzzle.variant)
        .ok_or_else(|| format!("unknown variant '{}'", puzzle.variant))?;
    let state = GameState::from_fen(variant, &puzzle.fen).map_err(|error| error.to_string())?;
    Ok(Running {
        puzzle: puzzle.clone(),
        variant: variant.clone(),
        solver: state.to_move,
        board: Sandbox::new(0, state),
        found: 0,
        state: PuzzleState::Solving,
    })
}

impl Running {
    pub fn info(&self) -> VariantInfo {
        crate::notation::info(&self.variant)
    }

    /// The position on the board, to be judged by an engine.
    pub fn studied(&self) -> Result<Studied, String> {
        if self.variant.players().len() != 2 {
            return Err("only a puzzle of two sides can be judged".to_string());
        }
        Ok(Studied::of(self.variant.clone(), self.board.state().clone()))
    }

    pub fn view(&self) -> PuzzleView {
        PuzzleView {
            id: self.puzzle.id.clone(),
            variant: self.puzzle.variant.clone(),
            rating: self.puzzle.rating,
            mate: self.puzzle.mate,
            gain: self.puzzle.gain,
            solver: self.solver,
            themes: self.puzzle.themes.clone(),
            source: self.puzzle.source.clone(),
            found: self.found,
            state: self.state,
            board: self.board.view(&self.variant),
        }
    }

    /// Moves the solver still needs, with those the puzzle does not ask for.
    fn left(&self) -> u32 {
        self.puzzle.mate.saturating_sub(self.found) + left_out(&self.variant)
    }

    /// Whether the player moves `color`: the solver, or its partner where two teams play.
    fn plays(&self, color: Color) -> bool {
        self.variant.same_side(color, self.solver)
    }

    /// Plays `mv` for the solver. A move that still wins in time is right, whether or not it is the
    /// one of the solution, and the best defence answers it; any other is taken back at once. A turn
    /// that ends with the duck is played, and judged, in two steps. Where two teams play the player
    /// moves for both partners (roadmap 48).
    pub fn play(&mut self, mv: &Move) -> Result<(), String> {
        if self.state == PuzzleState::Solved {
            return Err("the puzzle is solved".to_string());
        }
        let first = self.board.played() == 0;
        self.board.play(&self.variant, mv)?;
        let after = self.board.state().clone();
        let mut solver = MateSolver::new(&self.variant, JUDGE_NODES);
        if solver.decided(&after, self.solver) == Ok(true) {
            self.found += 1;
            self.state = PuzzleState::Solved;
            return Ok(());
        }
        if self.puzzle.gain {
            return self.play_gain();
        }
        let goes_on = self.plays(after.to_move);
        let left = self.left().saturating_sub(u32::from(!goes_on));
        // The first move of a puzzle is the only right one: nothing to work out.
        let right = if first {
            *mv == self.puzzle.moves[0]
        } else if goes_on {
            solver.wins(&after, left) == Ok(true)
        } else {
            left > 0 && solver.lost(&after, left) == Ok(true)
        };
        if !right {
            self.board.undo()?;
            self.state = PuzzleState::Wrong;
            return Ok(());
        }
        self.state = PuzzleState::Solving;
        if goes_on {
            return Ok(());
        }
        self.found += 1;
        while self.board.state().outcome.is_none() && !self.plays(self.board.state().to_move) {
            let state = self.board.state();
            // The defence of the solution, as long as the game follows it.
            let reply = self
                .next_of_solution()
                .or_else(|| solver.best_defence(state, left).unwrap_or_default())
                .or_else(|| state.legal_moves(&self.variant).into_iter().next());
            let Some(reply) = reply else { break };
            self.board.play(&self.variant, &reply)?;
        }
        Ok(())
    }

    /// The rest of [`Running::play`] where something is won: only the moves of the solution are right,
    /// each being far better than any other, and it is done with the last of them.
    fn play_gain(&mut self) -> Result<(), String> {
        let played = self.board.played();
        if !self
            .puzzle
            .moves
            .get(..played)
            .is_some_and(|line| self.board.follows(line))
        {
            self.board.undo()?;
            self.state = PuzzleState::Wrong;
            return Ok(());
        }
        self.found += 1;
        self.state = PuzzleState::Solving;
        match self.next_of_solution() {
            Some(reply) => self.board.play(&self.variant, &reply)?,
            None => self.state = PuzzleState::Solved,
        }
        Ok(())
    }

    /// The step of the solution that comes next, while the game follows it.
    fn next_of_solution(&self) -> Option<Move> {
        let (played, rest) = self.puzzle.moves.split_at_checked(self.board.played())?;
        rest.first().filter(|_| self.board.follows(played)).cloned()
    }

    /// The next move of the solution, with its notation.
    pub fn hint(&self) -> Option<(Move, Option<WrittenMove>)> {
        if self.state == PuzzleState::Solved {
            return None;
        }
        let state = self.board.state();
        let mv = self.next_of_solution().or_else(|| {
            let mut solver = MateSolver::new(&self.variant, JUDGE_NODES);
            solver.solutions(state, self.left()).ok()?.into_iter().next()
        })?;
        let text = written(&self.variant, state, &mv);
        Some((mv, text))
    }
}
