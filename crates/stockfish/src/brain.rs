//! The `stockfish` brain: Stockfish picks the move from the player's view.

use std::path::PathBuf;
use std::time::Duration;

use chess_brain::{AlphaBetaBrain, Brain, LEVELS, PLAYER_TIME};
use chess_core::{Color, Move, PlayerView, Variant};
use chess_fsf::{Budget, Engine, Line};

use crate::notation::{Placement, find_move, plays, uci_move, view_fen};

/// Id of the brain.
pub const STOCKFISH_ID: &str = "stockfish";

/// Shown in the UI, hence Vietnamese.
pub const STOCKFISH_DESCRIPTION: &str = "Stockfish: engine cờ vua mạnh nhất hiện nay, chạy thành chương trình riêng (giấy phép GPL-3). Chỉ chơi cờ vua thường và Chess960, không sương. Độ khó 4 nghĩ nửa giây, độ khó 5 nghĩ 1,5 giây mỗi nước với sức mạnh tối đa; độ khó thấp hơn dùng mức Elo giới hạn của chính engine.";

/// [`STOCKFISH_DESCRIPTION`] for the English interface.
pub const STOCKFISH_DESCRIPTION_EN: &str = "Stockfish: the strongest chess engine of today, running as a separate program (GPL-3 licence). Only plays chess and Chess960, without fog. Level 4 thinks half a second a move and level 5 one and a half, at full strength; lower levels are held to a rating by the engine itself.";

/// The ratings the engine can be held to (`UCI_Elo`).
pub const RATINGS: std::ops::RangeInclusive<u32> = 1320..=3190;

/// How strongly the engine plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strength {
    pub budget: Budget,
    /// The rating of its own scale it is held to (`UCI_LimitStrength`); none at full strength.
    pub rating: Option<u32>,
}

impl Strength {
    /// Full strength within `budget`.
    pub const fn full(budget: Budget) -> Strength {
        Strength { budget, rating: None }
    }

    /// Held to `rating`, within [`RATINGS`], thinking `time` a move.
    pub fn rated(rating: u32, time: Duration) -> Strength {
        Strength {
            budget: Budget::Time(time),
            rating: Some(rating.clamp(*RATINGS.start(), *RATINGS.end())),
        }
    }
}

/// How `stockfish` plays at each difficulty level of `chess_brain::LEVELS` (clamped). The first is
/// the weakest the engine can be made.
pub fn stockfish_level(level: u32) -> Strength {
    match level.clamp(1, LEVELS) {
        1 => Strength::rated(1320, Duration::from_millis(100)),
        2 => Strength::rated(1700, Duration::from_millis(200)),
        3 => Strength::rated(2200, Duration::from_millis(300)),
        4 => Strength::full(Budget::Time(PLAYER_TIME)),
        _ => Strength::full(Budget::Time(Duration::from_millis(1_500))),
    }
}

/// Where the engine is. Its network is inside the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockfishSetup {
    pub binary: PathBuf,
}

/// Memory for the search, in MB.
const HASH: &str = "64";

/// What the engine is told before it plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Options {
    /// Castling as in Chess960 (`UCI_Chess960`).
    fischer: bool,
    rating: Option<u32>,
}

fn boot(setup: &StockfishSetup, options: Options) -> Result<Engine, String> {
    let home = setup.binary.parent().ok_or("the engine has no folder")?;
    let mut engine = Engine::start_as("Stockfish", &setup.binary, home)?;
    engine.set_option("Hash", HASH)?;
    if options.fischer {
        engine.set_option("UCI_Chess960", "true")?;
    }
    if let Some(rating) = options.rating {
        engine.set_option("UCI_LimitStrength", "true")?;
        engine.set_option("UCI_Elo", &rating.to_string())?;
    }
    Ok(engine)
}

/// An engine for one variant, and the game so far.
pub struct Session {
    setup: StockfishSetup,
    options: Options,
    engine: Engine,
    fischer: Variant,
    /// The position the engine is told the game began at, and the moves since: it then knows what
    /// has been repeated.
    root: String,
    played: Vec<String>,
    /// The board after them and whose turn it is; none before the first position.
    now: Option<(Placement, Color)>,
}

impl Session {
    /// At full strength.
    pub fn start(setup: &StockfishSetup, variant: &Variant) -> Result<Session, String> {
        Session::start_at(setup, variant, None)
    }

    /// Held to `rating` of the engine's own scale, when there is one.
    pub fn start_at(setup: &StockfishSetup, variant: &Variant, rating: Option<u32>) -> Result<Session, String> {
        plays(variant)?;
        let options = Options {
            fischer: variant.fischer_castling,
            rating,
        };
        Ok(Session {
            setup: setup.clone(),
            options,
            engine: boot(setup, options)?,
            fischer: variant.clone(),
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

    /// What `question` gets from the engine. If that fails, the engine starts again and is asked once
    /// more.
    fn ask<T>(&mut self, question: impl Fn(&mut Engine) -> Result<T, String>) -> Result<T, String> {
        question(&mut self.engine).or_else(|error| {
            eprintln!("stockfish: {error}; it starts again");
            self.engine = boot(&self.setup, self.options)?;
            question(&mut self.engine)
        })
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
        self.root = view_fen(&self.fischer, view)?;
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

    /// The engine's choice among `view.legal_moves` within `budget`, and its place in the game
    /// remembered.
    pub fn choose(&mut self, view: &PlayerView, budget: Budget) -> Result<Option<Move>, String> {
        if view.legal_moves.is_empty() {
            return Ok(None);
        }
        // The position must be one the engine can be told, even when it is reached by a move.
        view_fen(&self.fischer, view)?;
        self.follow(view)?;
        let (root, played) = (self.root.clone(), self.played.clone());
        let answer = self.ask(|engine| engine.best_move_after(&root, &played, budget, &[]))?;
        let uci = answer.ok_or("Stockfish found no move")?;
        let mv = find_move(view, &uci).ok_or_else(|| format!("Stockfish chose {uci}, which is not a legal move"))?;
        self.note(view, &mv)?;
        Ok(Some(mv))
    }

    /// The `count` best moves in the position of `view`, the best first, as far as `nodes` nodes tell.
    /// Starts afresh: the same position is always judged the same, whatever was judged before it.
    pub fn judge(&mut self, view: &PlayerView, nodes: u64, count: usize) -> Result<Vec<Line>, String> {
        let fen = view_fen(&self.fischer, view)?;
        found(self.ask(|engine| {
            engine.forget()?;
            engine.best_lines(&fen, &[], Budget::Nodes(nodes), count)
        })?)
    }

    /// Like [`Session::judge`], but it builds on what earlier searches found, so the same position
    /// may get another score.
    pub fn glance(&mut self, view: &PlayerView, nodes: u64, count: usize) -> Result<Vec<Line>, String> {
        let fen = view_fen(&self.fischer, view)?;
        found(self.ask(|engine| engine.best_lines(&fen, &[], Budget::Nodes(nodes), count))?)
    }
}

fn found(lines: Vec<Line>) -> Result<Vec<Line>, String> {
    if lines.is_empty() {
        return Err("Stockfish found no move".to_string());
    }
    Ok(lines)
}

/// Plays with Stockfish. If the engine fails, it says so on stderr and lets `alphabeta` finish the
/// game.
pub struct StockfishBrain {
    setup: StockfishSetup,
    strength: Strength,
    session: Option<Session>,
    /// Set after a failure: the rest of the game is played by the fallback.
    failed: bool,
    fallback: AlphaBetaBrain,
}

impl StockfishBrain {
    pub fn new(setup: StockfishSetup, seed: u64, strength: Strength) -> StockfishBrain {
        StockfishBrain {
            setup,
            strength,
            session: None,
            failed: false,
            fallback: AlphaBetaBrain::new(seed),
        }
    }

    /// At a difficulty level of `chess_brain::LEVELS` ([`stockfish_level`]).
    pub fn with_level(setup: StockfishSetup, seed: u64, level: u32) -> StockfishBrain {
        StockfishBrain::new(setup, seed, stockfish_level(level))
    }

    /// Starts the engine for `variant` now, so that a problem shows up before the game starts.
    pub fn prepare(&mut self, variant: &Variant) -> Result<(), String> {
        self.session = Some(Session::start_at(&self.setup, variant, self.strength.rating)?);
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
        session.choose(view, self.strength.budget)
    }
}

impl Brain for StockfishBrain {
    fn id(&self) -> &'static str {
        STOCKFISH_ID
    }

    fn choose_move(&mut self, variant: &Variant, view: &PlayerView) -> Option<Move> {
        if !self.failed {
            match self.engine_move(variant, view) {
                Ok(choice) => return choice,
                Err(error) => {
                    eprintln!("stockfish: {error}; alphabeta plays the rest of the game");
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
            eprintln!("stockfish: {error}");
            session.now = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_get_stronger() {
        let levels: Vec<Strength> = (1..=LEVELS).map(stockfish_level).collect();
        let rating = |strength: &Strength| strength.rating.unwrap_or(u32::MAX);
        for pair in levels.windows(2) {
            assert!(rating(&pair[0]) <= rating(&pair[1]));
        }
        assert_eq!(levels[0].rating, Some(*RATINGS.start()), "the weakest it can be made");
        assert_eq!(levels[3], Strength::full(Budget::Time(PLAYER_TIME)));
        assert_eq!(stockfish_level(0), stockfish_level(1));
        assert_eq!(stockfish_level(99), stockfish_level(LEVELS));
        assert_eq!(Strength::rated(100, PLAYER_TIME).rating, Some(1320));
        assert_eq!(Strength::rated(9_999, PLAYER_TIME).rating, Some(3190));
    }
}
