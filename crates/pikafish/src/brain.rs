//! The `pikafish` brain: Pikafish picks the move from the player's view.

use std::path::PathBuf;
use std::time::Duration;

use chess_brain::{AlphaBetaBrain, Brain, LEVELS, PLAYER_TIME};
use chess_core::{Color, GameState, Move, PlayerView, Rng, Variant, view_for};
use chess_fsf::{Budget, Engine, Line, Score};

use crate::notation::{Placement, find_move, plays, uci_move, view_fen};

/// Id of the brain.
pub const PIKAFISH_ID: &str = "pikafish";

/// Shown in the UI, hence Vietnamese.
pub const PIKAFISH_DESCRIPTION: &str = "Pikafish: engine cờ tướng mạnh nhất hiện nay, chạy thành chương trình riêng (giấy phép GPL-3, mạng nơ-ron chỉ dùng phi thương mại). Chỉ chơi cờ tướng không sương. Độ khó 4 nghĩ nửa giây, độ khó 5 nghĩ 1,5 giây mỗi nước với sức mạnh tối đa; độ khó thấp hơn nghĩ rất ít và cố ý chọn nước kém hơn.";

/// [`PIKAFISH_DESCRIPTION`] for the English interface.
pub const PIKAFISH_DESCRIPTION_EN: &str = "Pikafish: the strongest xiangqi engine of today, running as a separate program (GPL-3 licence, its network for non-commercial use only). Only plays xiangqi without fog. Level 4 thinks half a second a move and level 5 one and a half, at full strength; lower levels think very little and choose worse moves on purpose.";

/// How strongly the engine plays. It has no option for it, so a weaker one weighs several moves in a
/// short search and prefers them by their score with chance added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strength {
    pub budget: Budget,
    /// How many moves are weighed; 1 plays the best one.
    pub lines: usize,
    /// Up to how many centipawns chance adds to each of them.
    pub chance: u32,
    /// Out of every thousand moves, how many are any legal move.
    pub careless: u32,
}

impl Strength {
    /// Full strength within `budget`.
    pub const fn full(budget: Budget) -> Strength {
        Strength {
            budget,
            lines: 1,
            chance: 0,
            careless: 0,
        }
    }
}

/// How `pikafish` plays at each difficulty level of `chess_brain::LEVELS` (clamped).
pub fn pikafish_level(level: u32) -> Strength {
    let weak = |nodes, lines, chance, careless| Strength {
        budget: Budget::Nodes(nodes),
        lines,
        chance,
        careless,
    };
    match level.clamp(1, LEVELS) {
        1 => weak(200, 40, 500, 250),
        2 => weak(600, 20, 250, 80),
        3 => weak(3_000, 8, 90, 0),
        4 => Strength::full(Budget::Time(PLAYER_TIME)),
        _ => Strength::full(Budget::Time(Duration::from_millis(1_500))),
    }
}

/// Where the engine is. Its network lies next to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PikafishSetup {
    pub binary: PathBuf,
}

/// An engine that agrees with the core on the moves of the start position, and the game so far.
pub struct Session {
    setup: PikafishSetup,
    engine: Engine,
    /// The position the engine is told the game began at, and the moves since: it then knows what
    /// has been repeated.
    root: String,
    played: Vec<String>,
    /// The board after them and whose turn it is; none before the first position.
    now: Option<(Placement, Color)>,
}

/// Memory for the search, in MB.
const HASH: &str = "64";

fn boot(setup: &PikafishSetup) -> Result<Engine, String> {
    // It looks for its network in the directory it runs in.
    let home = setup.binary.parent().ok_or("the engine has no folder")?;
    let mut engine = Engine::start_as("Pikafish", &setup.binary, home)?;
    engine.set_option("Hash", HASH)?;
    Ok(engine)
}

/// What `question` gets from the engine. If that fails, the engine starts again and is asked once more.
fn ask<T>(
    setup: &PikafishSetup,
    engine: &mut Engine,
    question: impl Fn(&mut Engine) -> Result<T, String>,
) -> Result<T, String> {
    question(engine).or_else(|error| {
        eprintln!("pikafish: {error}; it starts again");
        *engine = boot(setup)?;
        question(engine)
    })
}

impl Session {
    pub fn start(setup: &PikafishSetup, variant: &Variant) -> Result<Session, String> {
        plays(variant)?;
        let mut engine = boot(setup)?;
        let start = GameState::new(variant);
        let view = view_for(variant, &start, start.to_move);
        let mut ours: Vec<String> = view.legal_moves.iter().map(uci_move).collect::<Result<_, _>>()?;
        let mut theirs = engine.legal_moves(&view_fen(&view)?)?;
        ours.sort();
        theirs.sort();
        if ours != theirs {
            return Err(format!(
                "Pikafish does not see the same moves in the start position of {}",
                variant.id
            ));
        }
        Ok(Session {
            setup: setup.clone(),
            engine,
            root: String::new(),
            played: Vec::new(),
            now: None,
        })
    }

    pub fn engine(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// The position the engine is told the game began at, and the moves since.
    pub fn game(&self) -> (&str, &[String]) {
        (&self.root, &self.played)
    }

    /// Follows the game to the position of `view`: the opponent's move is added when that is all that
    /// happened since, else the game is taken to begin here.
    fn follow(&mut self, view: &PlayerView) -> Result<(), String> {
        let here = Placement::of(view)?;
        if let Some((placement, to_move)) = &self.now {
            if (placement, *to_move) == (&here, view.to_move) {
                return Ok(());
            }
            if let Some(mv) = &view.opponent_last_move
                && *to_move != view.to_move
                && placement.after(mv) == here
            {
                self.played.push(uci_move(mv)?);
                self.now = Some((here, view.to_move));
                return Ok(());
            }
        }
        self.root = view_fen(view)?;
        self.played.clear();
        self.now = Some((here, view.to_move));
        Ok(())
    }

    /// Adds `mv`, played in the position of `view`, to the game.
    fn note(&mut self, view: &PlayerView, mv: &Move) -> Result<(), String> {
        self.follow(view)?;
        self.played.push(uci_move(mv)?);
        self.now = Some((Placement::of(view)?.after(mv), view.to_move.opposite()));
        Ok(())
    }

    /// The engine's choice among `view.legal_moves`, and its place in the game remembered.
    pub fn choose(&mut self, view: &PlayerView, strength: Strength, rng: &mut Rng) -> Result<Option<Move>, String> {
        if view.legal_moves.is_empty() {
            return Ok(None);
        }
        self.follow(view)?;
        let mv = if rng.below(1000) < strength.careless {
            view.legal_moves[rng.index(view.legal_moves.len())].clone()
        } else {
            let (root, played) = (&self.root, &self.played);
            let answer = if strength.lines > 1 {
                let lines = ask(&self.setup, &mut self.engine, |engine| {
                    engine.best_lines(root, played, strength.budget, strength.lines)
                })?;
                pick(&lines, strength.chance, rng)
            } else {
                ask(&self.setup, &mut self.engine, |engine| {
                    engine.best_move_after(root, played, strength.budget, &[])
                })?
            };
            let uci = answer.ok_or("Pikafish found no move")?;
            find_move(view, &uci).ok_or_else(|| format!("Pikafish chose {uci}, which is not a legal move"))?
        };
        self.note(view, &mv)?;
        Ok(Some(mv))
    }

    /// The `count` best moves in the position of `view`, the best first, as far as `nodes` nodes tell.
    /// Starts afresh: the same position is always judged the same, whatever was judged before it.
    pub fn judge(&mut self, view: &PlayerView, nodes: u64, count: usize) -> Result<Vec<Line>, String> {
        let fen = view_fen(view)?;
        found(ask(&self.setup, &mut self.engine, |engine| {
            engine.forget()?;
            engine.best_lines(&fen, &[], Budget::Nodes(nodes), count)
        })?)
    }

    /// Like [`Session::judge`], but ten times as fast to start: it builds on what earlier searches
    /// found, so the same position may get another score.
    pub fn glance(&mut self, view: &PlayerView, nodes: u64, count: usize) -> Result<Vec<Line>, String> {
        let fen = view_fen(view)?;
        found(ask(&self.setup, &mut self.engine, |engine| {
            engine.best_lines(&fen, &[], Budget::Nodes(nodes), count)
        })?)
    }
}

fn found(lines: Vec<Line>) -> Result<Vec<Line>, String> {
    if lines.is_empty() {
        return Err("Pikafish found no move".to_string());
    }
    Ok(lines)
}

/// What a score is worth in centipawns: a forced win more than any other score, the sooner the more.
fn worth(score: Score) -> i64 {
    const WIN: i64 = 100_000;
    match score {
        Score::Centipawns(score) => i64::from(score),
        Score::Mate(moves) if moves > 0 => WIN - i64::from(moves),
        Score::Mate(moves) => -WIN - i64::from(moves),
    }
}

/// The first move of the line that is worth most with up to `chance` centipawns of luck.
fn pick(lines: &[Line], chance: u32, rng: &mut Rng) -> Option<String> {
    lines
        .iter()
        .map(|line| (worth(line.score) + i64::from(rng.below(chance + 1)), line))
        // The earlier of two that come out equal.
        .fold(None, |best: Option<(i64, &Line)>, next| match best {
            Some(best) if best.0 >= next.0 => Some(best),
            _ => Some(next),
        })
        .and_then(|(_, line)| line.moves.first().cloned())
}

/// Plays with Pikafish. If the engine fails, it says so on stderr and lets `alphabeta` finish the
/// game.
pub struct PikafishBrain {
    setup: PikafishSetup,
    strength: Strength,
    session: Option<Session>,
    rng: Rng,
    /// Set after a failure: the rest of the game is played by the fallback.
    failed: bool,
    fallback: AlphaBetaBrain,
}

impl PikafishBrain {
    pub fn new(setup: PikafishSetup, seed: u64, strength: Strength) -> PikafishBrain {
        PikafishBrain {
            setup,
            strength,
            session: None,
            rng: Rng::new(seed),
            failed: false,
            fallback: AlphaBetaBrain::new(seed),
        }
    }

    /// At a difficulty level of `chess_brain::LEVELS` ([`pikafish_level`]).
    pub fn with_level(setup: PikafishSetup, seed: u64, level: u32) -> PikafishBrain {
        PikafishBrain::new(setup, seed, pikafish_level(level))
    }

    /// Starts the engine for `variant` now, so that a problem shows up before the game starts.
    pub fn prepare(&mut self, variant: &Variant) -> Result<(), String> {
        self.session = Some(Session::start(&self.setup, variant)?);
        Ok(())
    }

    /// True once the engine has failed and `alphabeta` plays instead.
    pub fn fell_back(&self) -> bool {
        self.failed
    }

    fn engine_move(&mut self, variant: &Variant, view: &PlayerView) -> Result<Option<Move>, String> {
        if self.session.is_none() {
            self.prepare(variant)?;
        }
        let session = self.session.as_mut().expect("the session was just started");
        session.choose(view, self.strength, &mut self.rng)
    }
}

impl Brain for PikafishBrain {
    fn id(&self) -> &'static str {
        PIKAFISH_ID
    }

    fn choose_move(&mut self, variant: &Variant, view: &PlayerView) -> Option<Move> {
        if !self.failed {
            match self.engine_move(variant, view) {
                Ok(choice) => return choice,
                Err(error) => {
                    eprintln!("pikafish: {error}; alphabeta plays the rest of the game");
                    self.failed = true;
                    self.session = None;
                }
            }
        }
        self.fallback.choose_move(variant, view)
    }

    /// The game so far is what it needs to know about repetitions.
    fn observe(&mut self, _variant: &Variant, view: &PlayerView, played: &Move) {
        if let Some(session) = &mut self.session
            && let Err(error) = session.note(view, played)
        {
            eprintln!("pikafish: {error}");
            session.now = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(mv: &str, score: Score) -> Line {
        Line {
            score,
            depth: 1,
            moves: vec![mv.to_string()],
        }
    }

    #[test]
    fn chance_only_mixes_moves_that_are_close() {
        let lines = [
            line("a", Score::Centipawns(50)),
            line("b", Score::Centipawns(20)),
            line("c", Score::Centipawns(-400)),
        ];
        let mut rng = Rng::new(1);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..200 {
            seen.insert(pick(&lines, 100, &mut rng).unwrap());
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), ["a", "b"]);
        for _ in 0..20 {
            assert_eq!(pick(&lines, 0, &mut rng).as_deref(), Some("a"));
        }
        assert_eq!(pick(&[], 100, &mut rng), None);
    }

    #[test]
    fn a_forced_win_is_never_left_to_chance() {
        let lines = [
            line("slow", Score::Mate(5)),
            line("fast", Score::Mate(1)),
            line("won", Score::Centipawns(2_000)),
            line("lost", Score::Mate(-1)),
        ];
        let mut rng = Rng::new(2);
        assert_eq!(pick(&lines, 0, &mut rng).as_deref(), Some("fast"));
        for _ in 0..50 {
            let picked = pick(&lines, 500, &mut rng).unwrap();
            assert!(["slow", "fast"].contains(&picked.as_str()), "{picked}");
        }
        assert!(
            worth(Score::Mate(-9)) > worth(Score::Mate(-1)),
            "the later loss is the better one"
        );
    }

    #[test]
    fn levels_get_stronger() {
        let levels: Vec<Strength> = (1..=LEVELS).map(pikafish_level).collect();
        for pair in levels.windows(2) {
            assert!(pair[0].chance >= pair[1].chance && pair[0].careless >= pair[1].careless);
            assert!(pair[0].lines >= pair[1].lines);
        }
        assert_eq!(levels[3], Strength::full(Budget::Time(PLAYER_TIME)));
        assert_eq!(pikafish_level(0), pikafish_level(1));
        assert_eq!(pikafish_level(99), pikafish_level(LEVELS));
    }
}
