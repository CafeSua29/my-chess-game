//! The run of the PvE modes on this computer (roadmap 51). The host holds the [`Run`] and keeps it
//! in a file of the save folder after every step, so that it goes on after the app was closed.
//!
//! A battle of the run is a game against a bot like any other on this computer: `QuestFight` makes
//! it the game of the session, and the usual requests play it. Its moves are written into the run
//! as they are played, so a battle left in the middle is played on from there; once it is over the
//! host tells the run how it went, and the run moves on. Such a game is not saved as a game of its
//! own, and a move is only taken back where a relic of the run or a medal allows it.

use std::fs;
use std::path::Path;

use chess_brain::Alchemist;
use chess_core::{Choices, Color, GameState, Outcome, Variant};
use chess_data::Catalog;
use chess_quest::{Action, Composed, Fought, Report, Run, Stage, Start, compose};
use serde::{Deserialize, Serialize};

use crate::game::{Entry, Match, Mind, Seat};
use crate::protocol::{PuzzleState, Response};
use crate::{Events, Host, Session, Setup, mix_seed, puzzles, replay_all};

/// The file of the save folder the run is kept in.
pub const FILE: &str = "quest.json";
/// Written in the file, so that a stray JSON file is not taken for a run.
const FORMAT: &str = "fog-chess-quest";
/// Version of the file. A run of a newer version is left alone.
const VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    format: String,
    version: u32,
    run: Run,
}

/// The run of this computer's player.
#[derive(Default)]
pub(crate) struct Journey {
    run: Option<Run>,
    /// The file was looked for.
    read: bool,
    /// Set while the game of the session is a battle of the run.
    fight: Option<Fight>,
    /// The seed of the puzzle of the run that is on the board (roadmap 63): while the run stands
    /// at that puzzle, its moves are told to the run.
    puzzle: Option<u32>,
}

/// What the host remembers of the battle that is the game of the session.
struct Fight {
    /// The potions the player took into it.
    carried: Vec<String>,
    /// The pieces the enemy started with, each by the id of its kind.
    foes: Vec<String>,
    /// Those of them that were gone when a trial was last judged.
    taken: Vec<String>,
    /// The run was told how it ended.
    reported: bool,
}

/// What of `had` is not in `left`, each thing as often as it is missing.
fn missing(had: &[String], mut left: Vec<String>) -> Vec<String> {
    let mut gone = Vec::new();
    for thing in had {
        match left.iter().position(|other| other == thing) {
            Some(at) => {
                left.swap_remove(at);
            }
            None => gone.push(thing.clone()),
        }
    }
    gone
}

/// The pieces of the player (`mine`), or of the enemies, on the board of `state`, each by the id
/// of its kind. A pawn that promoted is still the unit it was.
fn standing(variant: &Variant, state: &GameState, mine: bool) -> Vec<String> {
    state
        .board
        .pieces()
        .filter(|(_, piece)| (piece.color == Color::White) == mine)
        .map(|(_, piece)| variant.kind(piece.origin.unwrap_or(piece.kind)).source_id().to_string())
        .collect()
}

impl Journey {
    /// The game of the session is a battle of the run, running or over.
    pub(crate) fn is_fought(&self) -> bool {
        self.fight.is_some()
    }

    /// The game of the session is a battle of the run that is still being fought.
    pub(crate) fn is_running(&self) -> bool {
        self.fight.as_ref().is_some_and(|fight| !fight.reported)
    }

    /// The session got another game.
    pub(crate) fn leave_battle(&mut self) {
        self.fight = None;
    }

    /// The puzzle on the board is the one the run stands at: it is solved without help.
    pub(crate) fn is_solving(&self) -> bool {
        matches!(
            self.run.as_ref().map(|run| &run.stage),
            Some(Stage::Puzzle { seed, .. }) if self.puzzle == Some(*seed)
        )
    }

    /// The board got a puzzle that is not of the run.
    pub(crate) fn leave_puzzle(&mut self) {
        self.puzzle = None;
    }

    /// After a move of `game`, where it is a trial of the run (roadmap 63): once what the trial
    /// asks for is done the enemy gives up, which ends the game. The goal is judged on the board
    /// as it is; the player is only told that it was met.
    pub(crate) fn judge_trial(&mut self, catalog: &Result<Catalog, String>, game: &mut Match, now: u64) {
        let (Some(fight), Some(run)) = (self.fight.as_mut().filter(|fight| !fight.reported), self.run.as_mut()) else {
            return;
        };
        if game.is_over() || !run.battle().is_some_and(|battle| battle.trial.is_some()) {
            return;
        }
        let taken = missing(&fight.foes, standing(&game.variant, &game.state, false));
        // Nothing fell since it was last judged: the world of the runs is not built for every move.
        if taken == fight.taken {
            return;
        }
        let met = catalog
            .as_ref()
            .map_err(Clone::clone)
            .and_then(Catalog::quest_world)
            .is_ok_and(|world| run.judge_trial(&world, &taken));
        fight.taken = taken;
        if met && let Err(error) = game.resign(Color::Black, now) {
            eprintln!("chess-host: the trial is met, but its game goes on: {error}");
        }
    }
}

fn read(dir: &Path) -> Result<Option<Run>, String> {
    let path = dir.join(FILE);
    if !path.exists() {
        return Ok(None);
    }
    let damaged = |error: String| format!("the run in {} is damaged: {error}", path.display());
    let text = fs::read_to_string(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|error| damaged(error.to_string()))?;
    if value.get("format").and_then(serde_json::Value::as_str) != Some(FORMAT) {
        return Err(damaged("not a run of Fog Chess".to_string()));
    }
    let version = value.get("version").and_then(serde_json::Value::as_u64).unwrap_or(0);
    if version > u64::from(VERSION) {
        return Err(damaged(format!(
            "it was written by a newer version of the game (version {version}, this one reads {VERSION})"
        )));
    }
    let kept: Kept = serde_json::from_value(value).map_err(|error| damaged(error.to_string()))?;
    Ok(Some(kept.run))
}

/// Writes the run in place of the one before it. The old file stays whole until the new one is.
fn write(dir: &Path, run: &Run) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("cannot create the save folder {}: {error}", dir.display()))?;
    let kept = Kept {
        format: FORMAT.to_string(),
        version: VERSION,
        run: run.clone(),
    };
    let text = serde_json::to_string(&kept).map_err(|error| error.to_string())?;
    let (path, fresh) = (dir.join(FILE), dir.join("quest.tmp"));
    fs::write(&fresh, text)
        .and_then(|()| fs::rename(&fresh, &path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn no_run() -> String {
    "no run is in progress: QuestBegin starts one".to_string()
}

impl Host {
    /// Reads the run kept in the save folder, once. A run the data of the game no longer has
    /// everything for is not gone on with.
    fn load_quest(&mut self) {
        if std::mem::replace(&mut self.quest.read, true) {
            return;
        }
        let Some(dir) = &self.saves else {
            return;
        };
        let run = match read(dir) {
            Ok(run) => run,
            Err(error) => {
                eprintln!("chess-host: {error}");
                return;
            }
        };
        // A run of an older version is brought up to the data of today before it is looked at.
        let renewed = |mut run: Run| {
            let catalog = self.catalog.as_ref().map_err(Clone::clone)?;
            let world = catalog.quest_world()?;
            run.renew(&world);
            run.check(&world).map(|()| run)
        };
        match run.map(renewed) {
            Some(Err(error)) => eprintln!("chess-host: the run in {FILE} cannot go on: {error}"),
            Some(Ok(run)) => self.quest.run = Some(run),
            None => {}
        }
    }

    /// Writes the run down, where there is a folder for it.
    fn keep_quest(&self) {
        if let (Some(dir), Some(run)) = (&self.saves, &self.quest.run)
            && let Err(error) = write(dir, run)
        {
            eprintln!("chess-host: the run could not be kept: {error}");
        }
    }

    /// The reply that shows the run as it stands.
    fn quest_reply(&self) -> Result<Response, String> {
        let world = self.catalog()?.quest_world()?;
        Ok(Response::Quest {
            quest: self.quest.run.as_ref().map(|run| Box::new(run.view(&world))),
        })
    }

    pub(crate) fn quest_codex(&self) -> Result<Response, String> {
        let world = self.catalog()?.quest_world()?;
        Ok(Response::QuestCodex {
            codex: Box::new(world.codex()),
        })
    }

    pub(crate) fn quest_state(&mut self) -> Result<Response, String> {
        self.load_quest();
        self.quest_reply()
    }

    /// The battle that is the game of the session ends with the run it belonged to.
    fn drop_battle(&mut self, events: &mut Events) {
        if self.quest.is_fought() {
            self.replace_session(Session::Idle, events);
        }
    }

    pub(crate) fn quest_begin(
        &mut self,
        start: &Start,
        endless: bool,
        events: &mut Events,
    ) -> Result<Response, String> {
        self.quest.read = true;
        let run = {
            let world = self.catalog()?.quest_world()?;
            let run = Run::start(&world, start)?;
            if endless { run.without_end(&world)? } else { run }
        };
        self.drop_battle(events);
        self.quest.run = Some(run);
        self.keep_quest();
        self.quest_reply()
    }

    pub(crate) fn quest_act(&mut self, action: &Action) -> Result<Response, String> {
        self.load_quest();
        {
            let catalog = self
                .catalog
                .as_ref()
                .map_err(|reason| format!("game data is not available: {reason}"))?;
            let world = catalog.quest_world()?;
            let run = self.quest.run.as_mut().ok_or_else(no_run)?;
            run.act(&world, action)?;
        }
        self.keep_quest();
        self.quest_reply()
    }

    pub(crate) fn quest_abandon(&mut self, events: &mut Events) -> Result<Response, String> {
        self.load_quest();
        self.quest.run.as_mut().ok_or_else(no_run)?.abandon();
        self.drop_battle(events);
        self.keep_quest();
        self.quest_reply()
    }

    /// The game of the battle the run stands at, with the moves played in it so far. A battle not
    /// started yet whose game cannot be set up as the army stands gets another enemy first.
    fn quest_battle(&mut self) -> Result<(Composed, Vec<String>, u32), String> {
        let catalog = self
            .catalog
            .as_ref()
            .map_err(|reason| format!("game data is not available: {reason}"))?;
        let world = catalog.quest_world()?;
        let run = self.quest.run.as_mut().ok_or_else(no_run)?;
        let not_there = || "the run is not at a battle".to_string();
        let battle = run.battle().ok_or_else(not_there)?;
        if !battle.started && compose(&world, run, battle).is_err() {
            run.rearm(&world)?;
        }
        let battle = run.battle().ok_or_else(not_there)?;
        let composed = compose(&world, run, battle)?;
        Ok((composed, battle.moves.clone(), battle.seed))
    }

    /// The seat of a bot of the battle `composed`. One that carries potions uses them (roadmap 57).
    fn quest_bot(&mut self, composed: &Composed, seed: u32, potions: bool) -> Result<Seat, String> {
        let seat = self.bot_seat(&composed.variant, composed.bot, composed.level.max(1), mix_seed(seed))?;
        Ok(match seat {
            Seat::Bot {
                mind: Mind::Brain(brain),
                id,
                level,
            } if potions => Seat::Bot {
                mind: Mind::Brain(Box::new(Alchemist::new(brain))),
                id,
                level,
            },
            seat => seat,
        })
    }

    /// A game of `composed` before its first move: the player has White, a bot the enemy. Where
    /// the army fights by itself (roadmap 60) a bot like the enemy's has White too, and the game is
    /// watched a turn at a time.
    /// The game of a battle. It is not `played_here`: nothing analyses it before it is over, since
    /// a run is fought without help.
    fn quest_match(&mut self, composed: &Composed, seed: u32) -> Result<Match, String> {
        let mut seats = vec![if composed.auto {
            self.quest_bot(composed, seed.wrapping_sub(1), !composed.satchel.is_empty())?
        } else {
            Seat::Local
        }];
        for rival in 0..composed.enemies {
            // Each enemy thinks for itself: two of them with one seed would mirror each other.
            let seed = seed.wrapping_add(u32::try_from(rival).unwrap_or(0));
            seats.push(self.quest_bot(composed, seed, !composed.enemy_satchel.is_empty())?);
        }
        let game = Match::from_position(composed.variant.clone(), composed.start.clone(), seats, None);
        Ok(game.watched_here(composed.auto))
    }

    /// Makes the battle the run stands at the game of the session: from its start, or from where
    /// it was left.
    pub(crate) fn quest_fight(&mut self, events: &mut Events) -> Result<Response, String> {
        self.load_quest();
        let now = self.now();
        let (composed, moves, seed) = self.quest_battle()?;
        let mut game = self.quest_match(&composed, seed)?;
        let played = moves
            .iter()
            .map(|text| Entry::parse(text))
            .collect::<Result<Vec<Entry>, String>>()
            .and_then(|log| replay_all(&mut game, &log, now));
        if let Err(error) = played {
            // Better a battle fought again than a run that cannot go on.
            eprintln!("chess-host: the battle starts again: {error}");
            game = self.quest_match(&composed, seed)?;
        }
        game.play_bots(self.now.as_ref());
        let setup = Setup {
            variant: composed.variant.id.clone(),
            mode: None,
            board: None,
            human: Color::White,
            people: if composed.auto { Vec::new() } else { vec![Color::White] },
            bot: composed.bot.to_string(),
            level: composed.level.max(1),
            bots: Vec::new(),
            seed,
            deal: None,
            fen: None,
            prepared: Choices::default(),
            series: None,
        };
        let foes = standing(&composed.variant, &composed.start, false);
        let info = crate::notation::info(&game.variant);
        let snapshot = game.snapshot(Color::White, self.now());
        self.replace_session(
            Session::Solo {
                game: Box::new(game),
                setup: Box::new(setup),
            },
            events,
        );
        self.quest.fight = Some(Fight {
            carried: composed.satchel,
            foes,
            taken: Vec::new(),
            reported: false,
        });
        if let Some(battle) = self.quest.run.as_mut().and_then(Run::battle_mut) {
            battle.started = true;
        }
        self.keep_quest();
        self.settle_quest();
        Ok(Response::Game { info, game: snapshot })
    }

    /// After a request that may have moved the battle on: its moves go into the run, and once it
    /// is over the run is told how it ended.
    pub(crate) fn settle_quest(&mut self) {
        let Some(fight) = self.quest.fight.as_mut().filter(|fight| !fight.reported) else {
            return;
        };
        let (Session::Solo { game, .. }, Some(run)) = (&self.session, self.quest.run.as_mut()) else {
            self.quest.fight = None;
            return;
        };
        let Some(battle) = run.battle_mut() else {
            fight.reported = true;
            return;
        };
        let moves: Vec<String> = game.log().iter().map(ToString::to_string).collect();
        let moved = battle.moves != moves;
        battle.moves = moves;
        let Some(outcome) = game.state.outcome else {
            if moved {
                self.keep_quest();
            }
            return;
        };
        fight.reported = true;
        let variant = &game.variant;
        let result = match outcome {
            Outcome::Win {
                winner: Color::White, ..
            } => Fought::Won,
            Outcome::Win { .. } => Fought::Lost,
            // Where three armies met and the leader fell, the game ended without the player in it,
            // however the two others were then told apart.
            Outcome::Draw { .. } if !game.state.in_game(variant, Color::White) => Fought::Lost,
            Outcome::Draw { .. } => Fought::Drawn,
        };
        let taken = missing(&fight.foes, standing(variant, &game.state, false));
        let report = Report {
            result,
            survivors: standing(variant, &game.state, true),
            taken: u32::try_from(taken.len()).unwrap_or(u32::MAX),
            used: missing(&fight.carried, game.state.satchel(variant, Color::White)),
        };
        let told = self
            .catalog
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|catalog| catalog.quest_world())
            .and_then(|world| run.finish_battle(&world, &report));
        if let Err(error) = told {
            eprintln!("chess-host: the run could not go on after its battle: {error}");
        }
        self.keep_quest();
    }

    /// Puts the puzzle the run stands at on the board (roadmap 63): the same one however often it
    /// is asked for, from its first move.
    pub(crate) fn quest_puzzle(&mut self) -> Result<Response, String> {
        self.load_quest();
        let run = self.quest.run.as_ref().ok_or_else(no_run)?;
        let Stage::Puzzle {
            variant, rating, seed, ..
        } = &run.stage
        else {
            return Err("the run is not at a puzzle".to_string());
        };
        let wanted = puzzles::Wanted {
            variant: Some(variant),
            rating: Some(*rating),
            gain: None,
            theme: None,
            skip: &[],
        };
        let puzzle = puzzles::pick(self.catalog()?, &wanted, *seed)?;
        self.quest.puzzle = Some(*seed);
        let puzzle = self.puzzle.insert(Box::new(puzzle));
        Ok(Response::Puzzle {
            info: puzzle.info(),
            puzzle: puzzle.view(),
        })
    }

    /// After a move of the puzzle on the board: where it is the one the run stands at, the run is
    /// told of the move that solved it and of every wrong one.
    pub(crate) fn settle_puzzle(&mut self, state: PuzzleState) -> Result<(), String> {
        if !self.quest.is_solving() {
            return Ok(());
        }
        let solved = match state {
            PuzzleState::Solving => return Ok(()),
            PuzzleState::Solved => true,
            PuzzleState::Wrong => false,
        };
        {
            let catalog = self
                .catalog
                .as_ref()
                .map_err(|reason| format!("game data is not available: {reason}"))?;
            let world = catalog.quest_world()?;
            let run = self.quest.run.as_mut().ok_or_else(no_run)?;
            run.answer_puzzle(&world, solved)?;
        }
        self.keep_quest();
        Ok(())
    }

    /// Takes the player's last turn of the battle back, where a relic of the run or the medal of a
    /// unit lets them and the enemy does not forbid it.
    pub(crate) fn quest_takeback(&mut self) -> Result<Response, String> {
        if !self.quest.is_running() {
            return Err("the battle is over".to_string());
        }
        let now = self.now();
        let allowed = {
            let world = self.catalog()?.quest_world()?;
            let run = self.quest.run.as_ref().ok_or_else(no_run)?;
            let taken = run.battle().map_or(0, |battle| u32::from(battle.taken_back));
            run.takebacks(&world) > taken
        };
        if !allowed {
            return Err(
                "no move is taken back in a run, but as often as its relics and the medals of its units \
                 allow in each battle, and never where the enemy forbids it"
                    .to_string(),
            );
        }
        let (composed, _, seed) = self.quest_battle()?;
        let (game, setup) = self.solo("taking a move back")?;
        game.check_paused()?;
        let (keep, _) = game.takeback_of(&setup.people)?;
        let log = game.log()[..keep].to_vec();
        let mut fresh = self.quest_match(&composed, seed)?;
        replay_all(&mut fresh, &log, now)?;
        fresh.play_bots(self.now.as_ref());
        let snapshot = fresh.snapshot(Color::White, self.now());
        if let Session::Solo { game, .. } = &mut self.session {
            **game = fresh;
        }
        if let Some(battle) = self.quest.run.as_mut().and_then(Run::battle_mut) {
            battle.taken_back = battle.taken_back.saturating_add(1);
        }
        Ok(Response::View { game: snapshot })
    }
}
