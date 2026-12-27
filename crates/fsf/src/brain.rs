//! The `fsf` brain: Fairy-Stockfish picks the move from the player's view.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use chess_brain::partner::{TO_KEEP, WANTED};
use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain, Call, LEVELS, PLAYER_TIME};
use chess_core::{Move, PlayerView, Square, Variant, ViewCell, view_for};

use crate::config::{FsfVariant, fsf_variant};
use crate::engine::{Budget, Engine, Line, Score};
use crate::judge::FsfJudge;
use crate::notation::{before_the_pass, find_move, uci_move, view_fen};

/// Id of the brain.
pub const FSF_ID: &str = "fsf";

/// Shown in the UI, hence Vietnamese.
pub const FSF_DESCRIPTION: &str = "Fairy-Stockfish: engine mạnh, chạy thành chương trình riêng (giấy phép GPL-3). Độ khó 4 nghĩ nửa giây mỗi nước với sức mạnh tối đa; độ khó thấp hơn dùng Skill Level của engine. Trong sương nó không thấy ván: nó chấm từng nước trên những bàn mà alphabeta đoán. Chỉ chơi các biến thể mà nó biểu diễn được.";

/// [`FSF_DESCRIPTION`] for the English interface.
pub const FSF_DESCRIPTION_EN: &str = "Fairy-Stockfish: a strong engine running as a separate program (GPL-3 licence). Level 4 thinks half a second a move at full strength; lower levels use the engine's Skill Level. In the fog it does not see the game: it judges every move on the boards alphabeta guesses. Only plays the variants that it can represent.";

/// Thinking time and Fairy-Stockfish `Skill Level` (0..=20, 20 = full strength) at each
/// difficulty level of `chess_brain::LEVELS` (clamped).
pub fn fsf_level(level: u32) -> (Duration, u32) {
    match level.clamp(1, LEVELS) {
        1 => (Duration::from_millis(100), 0),
        2 => (Duration::from_millis(200), 4),
        3 => (Duration::from_millis(300), 10),
        4 => (PLAYER_TIME, 20),
        _ => (Duration::from_millis(1_500), 20),
    }
}

/// The ratings Fairy-Stockfish can play at (`UCI_Elo`).
pub const RATINGS: std::ops::RangeInclusive<u32> = 500..=2850;

/// Where to find the engine and where it may write its temporary variant file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsfSetup {
    pub binary: PathBuf,
    /// A writable directory for the `variants.ini` handed to the engine.
    pub work_dir: PathBuf,
}

/// Writes `ini` to a fresh file in `work_dir` (the engine's own directory), loads it into
/// `engine`, deletes the file and selects the variant `name`.
pub(crate) fn load(engine: &mut Engine, ini: &str, name: &str, work_dir: &Path) -> Result<(), String> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let name_of_file = format!(
        "fog-chess-fsf-{}-{}.ini",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let file = work_dir.join(&name_of_file);
    fs::write(&file, ini).map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    let loaded = engine.load_variants(&name_of_file);
    let _ = fs::remove_file(&file);
    loaded?;
    engine.select_variant(name)
}

/// How many of its best moves the engine is asked for when a partner asked for something.
const CALL_LINES: usize = 6;

/// `percent` of `budget`.
fn share(budget: Budget, percent: u32) -> Budget {
    match budget {
        Budget::Time(time) => Budget::Time(time * percent / 100),
        Budget::Nodes(nodes) => Budget::Nodes((nodes * u64::from(percent) / 100).max(1)),
    }
}

/// A score to compare with others and to add to; a mate is beyond anything a partner asks for.
fn points(score: Score) -> i32 {
    match score {
        Score::Centipawns(points) => points,
        Score::Mate(moves) if moves > 0 => 1_000_000 - moves,
        Score::Mate(moves) => -1_000_000 - moves,
    }
}

/// The id of the kind of piece on `square`.
fn kind_on(view: &PlayerView, square: Square) -> Option<&str> {
    match view
        .cells
        .get(usize::from(square.rank) * usize::from(view.width) + usize::from(square.file))
    {
        Some(ViewCell::Piece { kind, .. }) => Some(kind),
        _ => None,
    }
}

/// An engine with one variant loaded, checked against the rules of the core on the start position.
pub struct Session {
    engine: Engine,
    fsf: FsfVariant,
    /// Under `[perpetual]`: the positions it has moved in, with the move it chose. The engine only
    /// gets the position on the board, so it cannot see that it keeps repeating itself.
    chosen: Vec<(String, String)>,
}

impl Session {
    pub fn start(setup: &FsfSetup, variant: &Variant) -> Result<Session, String> {
        let fsf = fsf_variant(variant).map_err(|reasons| reasons.join(" "))?;
        let mut engine = Engine::start(&setup.binary, &setup.work_dir)?;
        if fsf.is_chess960() {
            engine.set_option("UCI_Chess960", "true")?;
        }
        if fsf.builtin {
            engine.select_variant(&fsf.name)?;
        } else {
            load(&mut engine, &fsf.ini, &fsf.name, &setup.work_dir)?;
        }
        let mut session = Session {
            engine,
            fsf,
            chosen: Vec::new(),
        };
        // The engine ignores a variant it could not read: make sure it plays ours. The lineups of
        // janggi come before the first move, and the FEN of any later position describes them.
        let start = chess_core::GameState::lined_up(variant);
        let view = view_for(variant, &start, start.to_move);
        let mut ours: Vec<String> = view
            .legal_moves
            .iter()
            .map(|mv| uci_move(&session.fsf, variant, &view, mv))
            .collect::<Result<_, _>>()?;
        let fen = view_fen(&session.fsf, variant, &view)?;
        let mut theirs = session.engine.legal_moves(&fen)?;
        ours.sort();
        theirs.sort();
        if ours != theirs {
            return Err(format!(
                "Fairy-Stockfish does not see the same moves in the start position of {}",
                variant.id
            ));
        }
        Ok(session)
    }

    pub fn engine(&mut self) -> &mut Engine {
        &mut self.engine
    }

    pub fn variant(&self) -> &FsfVariant {
        &self.fsf
    }

    /// What the engine makes of the position of `view`, for the side to move, with the move it would
    /// play there. It visits `nodes` nodes and starts afresh: the same position is always judged the
    /// same, whatever was judged before it.
    pub fn judge(&mut self, variant: &Variant, view: &PlayerView, nodes: u64) -> Result<(Move, Score), String> {
        let only = self.kept_to(variant, view)?;
        self.engine.forget()?;
        let budget = Budget::Nodes(nodes);
        let (answer, score) = match before_the_pass(&self.fsf, variant, view)? {
            Some((before, pass)) => self.engine.search(&before, &[pass], budget, &only)?,
            None => {
                let fen = view_fen(&self.fsf, variant, view)?;
                self.engine.search(&fen, &[], budget, &only)?
            }
        };
        let uci = answer.ok_or("Fairy-Stockfish found no move")?;
        let score = score.ok_or("Fairy-Stockfish gave no score")?;
        find_move(&self.fsf, variant, view, &uci)
            .map(|mv| (mv, score))
            .ok_or_else(|| format!("Fairy-Stockfish chose {uci}, which is not a legal move"))
    }

    /// The `count` best moves in the position of `view`, the best first, as far as `nodes` nodes tell.
    /// Starts afresh, like [`Session::judge`].
    pub fn lines(
        &mut self,
        variant: &Variant,
        view: &PlayerView,
        nodes: u64,
        count: usize,
    ) -> Result<Vec<Line>, String> {
        self.engine.forget()?;
        let budget = Budget::Nodes(nodes);
        let mut lines = match before_the_pass(&self.fsf, variant, view)? {
            Some((before, pass)) => self.engine.best_lines(&before, &[pass], budget, count)?,
            None => {
                let fen = view_fen(&self.fsf, variant, view)?;
                self.engine.best_lines(&fen, &[], budget, count)?
            }
        };
        // It lists a drop that mates against the rules, and scores it as a loss.
        lines.retain(|line| find_move(&self.fsf, variant, view, &line.moves[0]).is_some());
        if lines.is_empty() {
            return Err("Fairy-Stockfish found no move".to_string());
        }
        Ok(lines)
    }

    /// The moves of `view` as the engine writes them.
    fn ours(&self, variant: &Variant, view: &PlayerView) -> Result<Vec<String>, String> {
        view.legal_moves
            .iter()
            .map(|mv| uci_move(&self.fsf, variant, view, mv))
            .collect()
    }

    /// The moves the engine has to choose among; empty when it may take any it knows. It lists a drop
    /// that mates against the rules and scores it as a loss: at a low Skill Level it might still pick
    /// it, so it only gets our moves.
    fn kept_to(&self, variant: &Variant, view: &PlayerView) -> Result<Vec<String>, String> {
        match &variant.drops {
            Some(drops) if drops.no_mate.contains(&true) => self.ours(variant, view),
            _ => Ok(Vec::new()),
        }
    }

    /// Where two teams play (roadmap 48): the engine's choice at the table of the side to move, with what
    /// the partner asked for. The engine plays by check and mate, so a king it could take is taken here.
    /// `None` when it has no move, since the king falls whatever is played.
    pub fn choose_at_table(
        &mut self,
        variant: &Variant,
        view: &PlayerView,
        budget: Budget,
        call: &Call,
    ) -> Result<Option<Move>, String> {
        let takes_king = |mv: &&Move| {
            !mv.is_drop()
                && kind_on(view, mv.to)
                    .is_some_and(|id| variant.kind_by_id(id).is_some_and(|id| variant.kind(id).royal))
        };
        if let Some(mv) = view.legal_moves.iter().find(takes_king) {
            return Ok(Some(mv.clone()));
        }
        let fen = view_fen(&self.fsf, variant, view)?;
        let named = |uci: &str| {
            find_move(&self.fsf, variant, view, uci)
                .ok_or_else(|| format!("Fairy-Stockfish chose {uci}, which is not a legal move"))
        };
        if call.is_empty() {
            let answer = self.engine.best_move(&fen, budget, &[])?;
            return answer.map(|uci| named(&uci)).transpose();
        }
        // Its best moves, less what the partner asked to keep and the answer takes.
        let lines = self.engine.best_lines(&fen, &[], share(budget, 65), CALL_LINES)?;
        let mut best: Option<(i32, Move)> = None;
        for line in &lines {
            let mv = named(&line.moves[0])?;
            let lost = line
                .moves
                .get(1)
                .and_then(|answer| self.taken(variant, view, &mv, answer));
            let asked = lost.is_some_and(|kind| call.keep.contains(&kind));
            let score = points(line.score) - if asked { TO_KEEP } else { 0 };
            if best.as_ref().is_none_or(|(other, _)| score > *other) {
                best = Some((score, mv));
            }
        }
        // The best way to take what it asked for, if that costs less than it is worth.
        let wanted: Vec<String> = view
            .legal_moves
            .iter()
            .filter(|mv| {
                !mv.is_drop()
                    && kind_on(view, mv.to).is_some_and(|kind| {
                        let original = view.promoted.iter().find(|promoted| promoted.square == mv.to);
                        call.wants
                            .iter()
                            .any(|wanted| wanted == original.map_or(kind, |promoted| &promoted.from))
                    })
            })
            .map(|mv| uci_move(&self.fsf, variant, view, mv))
            .collect::<Result<_, _>>()?;
        if !wanted.is_empty() {
            let (answer, score) = self.engine.search(&fen, &[], share(budget, 35), &wanted)?;
            if let (Some(uci), Some(score)) = (answer, score) {
                let score = points(score) + WANTED;
                if best.as_ref().is_none_or(|(other, _)| score > *other) {
                    best = Some((score, named(&uci)?));
                }
            }
        }
        Ok(best.map(|(_, mv)| mv))
    }

    /// The kind of piece that `answer` of the opponent takes after `mv`, by its id.
    fn taken(&self, variant: &Variant, view: &PlayerView, mv: &Move, answer: &str) -> Option<String> {
        let to = answer.get(2..4).filter(|_| !answer.contains('@'))?;
        let table = variant.table(view.to_move);
        let to: Square = to.parse().ok()?;
        let to = variant.square_at_table(table, to.file, to.rank);
        if to == mv.to {
            return match (mv.is_drop(), &mv.promotion) {
                (true, dropped) => dropped.clone(),
                // Once it is taken it is the pawn it was.
                (false, Some(_)) => Some("pawn".to_string()),
                (false, None) => kind_on(view, mv.from).map(str::to_string),
            };
        }
        if to == mv.from {
            return None;
        }
        match view
            .cells
            .get(usize::from(to.rank) * usize::from(view.width) + usize::from(to.file))
        {
            Some(ViewCell::Piece { color, kind, .. }) if *color == view.to_move => Some(
                view.promoted
                    .iter()
                    .find(|promoted| promoted.square == to)
                    .map_or_else(|| kind.clone(), |promoted| promoted.from.clone()),
            ),
            _ => None,
        }
    }

    /// The engine's choice among `view.legal_moves`.
    pub fn choose(&mut self, variant: &Variant, view: &PlayerView, budget: Budget) -> Result<Option<Move>, String> {
        if view.legal_moves.is_empty() {
            return Ok(None);
        }
        let fen = view_fen(&self.fsf, variant, view)?;
        let mut only = self.kept_to(variant, view)?;
        // The pieces, the hands and the side to move, without the counters.
        let position: String = fen.split(' ').take(2).collect::<Vec<_>>().join(" ");
        let stale = self.stale_moves(variant, &position);
        if !stale.is_empty() {
            let mut others = if only.is_empty() {
                self.ours(variant, view)?
            } else {
                only.clone()
            };
            others.retain(|mv| !stale.contains(mv));
            if !others.is_empty() {
                only = others;
            }
        }
        let answer = match before_the_pass(&self.fsf, variant, view)? {
            Some((before, pass)) => self.engine.best_move_after(&before, &[pass], budget, &only)?,
            None => self.engine.best_move(&fen, budget, &only)?,
        };
        let Some(uci) = answer else {
            return Err("Fairy-Stockfish found no move".to_string());
        };
        if variant.perpetual.is_some() {
            self.chosen.push((position, uci.clone()));
        }
        find_move(&self.fsf, variant, view, &uci)
            .map(Some)
            .ok_or_else(|| format!("Fairy-Stockfish chose {uci}, which is not a legal move"))
    }

    /// The moves already played from `position` so often that playing one again would bring the
    /// repetition that loses the game to the side that forced it (`[perpetual]`).
    fn stale_moves(&self, variant: &Variant, position: &str) -> Vec<String> {
        if variant.perpetual.is_none() {
            return Vec::new();
        }
        let past: Vec<&String> = self
            .chosen
            .iter()
            .filter(|(seen, _)| seen == position)
            .map(|(_, mv)| mv)
            .collect();
        if past.len() + 2 < usize::from(variant.repetition) {
            return Vec::new();
        }
        past.into_iter().cloned().collect()
    }
}

/// Plays with Fairy-Stockfish. If the engine fails, it says so on stderr and lets `alphabeta`
/// finish the game.
pub struct FsfBrain {
    setup: FsfSetup,
    budget: Budget,
    /// The engine's `Skill Level`; full strength (20) is not set at all.
    skill: u32,
    session: Option<Session>,
    /// Plays at this rating of the engine's own scale instead of at `skill` (`UCI_Elo`).
    rating: Option<u32>,
    /// Set after a failure: the rest of the game is played by the fallback.
    failed: bool,
    fallback: AlphaBetaBrain,
    seed: u64,
    /// The level it was made for, which in the fog is that of the bot that guesses.
    level: Option<u32>,
    /// In the fog: `alphabeta`, with engines to judge its guesses.
    guesser: Option<AlphaBetaBrain>,
    /// What its partner asked for last, where two teams play.
    call: Call,
}

impl FsfBrain {
    /// Thinks [`PLAYER_TIME`] per move.
    pub fn new(setup: FsfSetup, seed: u64) -> FsfBrain {
        FsfBrain::with_budget(setup, seed, Budget::Time(PLAYER_TIME))
    }

    pub fn with_budget(setup: FsfSetup, seed: u64, budget: Budget) -> FsfBrain {
        FsfBrain {
            setup,
            budget,
            skill: 20,
            rating: None,
            session: None,
            failed: false,
            fallback: AlphaBetaBrain::new(seed),
            seed,
            level: None,
            guesser: None,
            call: Call::default(),
        }
    }

    /// At a difficulty level of `chess_brain::LEVELS` ([`fsf_level`]).
    pub fn with_level(setup: FsfSetup, seed: u64, level: u32) -> FsfBrain {
        let (time, skill) = fsf_level(level);
        FsfBrain {
            skill,
            level: Some(level),
            ..FsfBrain::with_budget(setup, seed, Budget::Time(time))
        }
    }

    /// At a rating of the engine's own scale, within [`RATINGS`]: the yardstick for the other bots.
    pub fn with_rating(setup: FsfSetup, seed: u64, rating: u32, time: Duration) -> FsfBrain {
        FsfBrain {
            rating: Some(rating.clamp(*RATINGS.start(), *RATINGS.end())),
            ..FsfBrain::with_budget(setup, seed, Budget::Time(time))
        }
    }

    /// Starts the engine for `variant` now, so that a problem shows up before the game starts.
    pub fn prepare(&mut self, variant: &Variant) -> Result<(), String> {
        if variant.fog {
            if self.rating.is_some() {
                return Err(
                    "In the fog the engine only judges guesses, so it cannot play at a rating of its own.".to_string(),
                );
            }
            let judges = FsfJudge::start_all(&self.setup, variant)?;
            let guesser = match (self.level, self.budget) {
                (Some(level), _) => AlphaBetaBrain::with_level(self.seed, level),
                (None, Budget::Time(time)) => AlphaBetaBrain::with_limits(self.seed, Limits::time(time)),
                (None, Budget::Nodes(nodes)) => AlphaBetaBrain::with_limits(self.seed, Limits::nodes(nodes)),
            };
            self.guesser = Some(guesser.with_judges(judges));
            return Ok(());
        }
        let mut session = Session::start(&self.setup, variant)?;
        if let Some(rating) = self.rating {
            session.engine().set_option("UCI_LimitStrength", "true")?;
            session.engine().set_option("UCI_Elo", &rating.to_string())?;
        } else if self.skill < 20 {
            session.engine().set_option("Skill Level", &self.skill.to_string())?;
        }
        self.session = Some(session);
        Ok(())
    }

    /// True once the engine has failed and `alphabeta` plays instead.
    pub fn fell_back(&self) -> bool {
        self.failed
    }

    /// In the fog: the bot that guesses the board and has the engine judge its guesses.
    pub fn guesser(&self) -> Option<&AlphaBetaBrain> {
        self.guesser.as_ref()
    }

    fn engine_move(&mut self, variant: &Variant, view: &PlayerView) -> Result<Option<Move>, String> {
        if self.session.is_none() && self.guesser.is_none() {
            self.prepare(variant)?;
        }
        if let Some(guesser) = &mut self.guesser {
            return Ok(guesser.choose_move(variant, view));
        }
        let session = self.session.as_mut().expect("the session was just started");
        if variant.teams {
            return Ok(session
                .choose_at_table(variant, view, self.budget, &self.call)?
                .or_else(|| self.fallback.choose_move(variant, view)));
        }
        session.choose(variant, view, self.budget)
    }
}

impl Brain for FsfBrain {
    fn id(&self) -> &'static str {
        FSF_ID
    }

    fn choose_move(&mut self, variant: &Variant, view: &PlayerView) -> Option<Move> {
        // How the pieces stand before the game (janggi) is not a move: the engine has no say. In the fog
        // the bot that guesses remembers its own choice.
        if !self.failed && (!view.arranging || self.guesser.is_some()) {
            match self.engine_move(variant, view) {
                Ok(choice) => return choice,
                Err(error) => {
                    eprintln!("fsf: {error}; alphabeta plays the rest of the game");
                    self.failed = true;
                    self.session = None;
                }
            }
        }
        self.fallback.choose_move(variant, view)
    }

    /// In the fog it remembers what it has seen, as `alphabeta` does; elsewhere the board is all it
    /// needs.
    fn observe(&mut self, variant: &Variant, view: &PlayerView, played: &Move) {
        if let Some(guesser) = &mut self.guesser {
            guesser.observe(variant, view, played);
        }
    }

    fn hear(&mut self, call: &Call) {
        self.call = call.clone();
        self.fallback.hear(call);
    }
}
