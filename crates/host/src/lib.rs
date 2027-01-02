//! The game authority. [`Host`] owns the full [`chess_core::GameState`] and is the only thing that
//! does: every reply carries a [`protocol::Snapshot`] built for the player who receives it, and a
//! bot is given its own view.
//!
//! A host serves this computer ([`Client::Local`], where one person plays or several take turns at
//! the screen) and, while an online room is open, the guests of that room ([`Client::Peer`]). It
//! knows nothing about transport: [`stdio`] drives it with lines of JSON, and the creator's app
//! forwards what a guest sends with `peer` set.

mod analysis;
pub mod clock;
mod engines;
mod game;
mod import;
mod lessons;
mod library;
mod notation;
mod offers;
mod prepare;
pub mod protocol;
mod puzzles;
mod quest;
mod records;
mod room_draft;
mod saves;
mod series;
pub mod stdio;
mod study;
mod watch;
mod wxf;

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::PathBuf;
use std::time::Instant;

use chess_brain::search::Limits;
use chess_brain::seer::SeeingSearch;
use chess_brain::{AlphaBetaBrain, Brain, Call, LEVELS, UNFAIR_LEVEL, UNFAIR_TIME};
use chess_core::{
    ARRANGE_ACTION, ArmySlot, Board, BoardShape, Carried, Choices, Color, DrawReason, GameState, Geometry, Ground,
    Move, NOBODY, Outcome, Rng, Square, TraitDef, Variant, ViewCell, WinReason,
};
use chess_data::Catalog;
use chess_fsf::{FSF_DESCRIPTION, FSF_DESCRIPTION_EN, FSF_ID, FsfBrain, FsfSetup};
use chess_pikafish::{PIKAFISH_DESCRIPTION, PIKAFISH_DESCRIPTION_EN, PIKAFISH_ID, PikafishBrain, PikafishSetup};
use chess_stockfish::{STOCKFISH_DESCRIPTION, STOCKFISH_DESCRIPTION_EN, STOCKFISH_ID, StockfishBrain, StockfishSetup};

use clock::Clock;
use game::{Entry, Match, Mind, Seat, TakebackAsk};
use protocol::{
    ArmySource, BotSeat, BrainInfo, Event, EventEnvelope, HintLine, PROTOCOL_VERSION, PieceEntry, Preparation, Request,
    RequestEnvelope, Response, ResponseEnvelope, RoomOdds, RoomPerson, RoomView, SaveInfo, StudyAt, TimeControl,
    TimeOdds,
};

use room_draft::{MAX_BAN_TURNS, RoomDraft};
use series::Series;
use watch::Watchers;

pub use saves::{FORMAT as SAVE_FORMAT, VERSION as SAVE_VERSION};

/// Who sent a request, and who a message goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    /// The UI of this computer.
    Local,
    /// A guest of the open room, by the connection number the creator's app gave it.
    Peer(u32),
}

impl Client {
    fn peer(self) -> Option<u32> {
        match self {
            Client::Local => None,
            Client::Peer(peer) => Some(peer),
        }
    }
}

/// Longest player name in a room, in characters.
pub const MAX_PLAYER_NAME: usize = 24;
/// Longest message of a room, in characters.
pub const MAX_CHAT: usize = 200;
/// How many messages one person may send within how long.
const CHAT_BURST: usize = 6;
const CHAT_WINDOW_MS: u64 = 10_000;

/// Whether the `fsf` bot can be offered. The engine is tried once, when first needed.
enum Fsf {
    /// No engine was given.
    Absent,
    Unchecked(FsfSetup),
    /// It was started for the first time and has not answered yet.
    Starting(FsfSetup, engines::Trial),
    /// The engine answers; `variants` are the ids of the catalog variants it can play, and of the games
    /// of the menu ([`offers::composed_games`]).
    Ready {
        setup: FsfSetup,
        variants: Vec<String>,
    },
    /// The engine did not start.
    Broken(String),
}

/// How a game on this computer was set up, for saving it.
#[derive(Clone)]
struct Setup {
    /// Id of the variant played; for a game of a mode, the id of the composed variant.
    variant: String,
    /// Mode and board of a composed game (roadmap 14).
    mode: Option<String>,
    board: Option<String>,
    /// The person at the screen: whom the snapshots are for.
    human: Color,
    /// Every person of the game, in turn order; `human` is one of them (roadmap 24). None: only bots
    /// play, watched from the side of `human` (roadmap 45).
    people: Vec<Color>,
    /// The bot of the seats without a person, and the seats that have another one.
    bot: String,
    level: u32,
    bots: Vec<BotSeat>,
    seed: u32,
    /// What the pieces face down are dealt from, when that is not `seed` (roadmap 44): the games of
    /// a room keep their map and are dealt anew.
    deal: Option<u32>,
    /// The position an imported game started from (roadmap 17); `None`: the variant's.
    fen: Option<String>,
    /// What was chosen before the game (roadmap 28).
    prepared: Choices,
    /// The match this is a game of (roadmap 27).
    series: Option<Series>,
}

impl Setup {
    /// Checks who sits where in `variant`, and puts the people in turn order.
    fn check_seats(&mut self, variant: &Variant) -> Result<(), String> {
        let plays = |color: Color| {
            if variant.plays(color) {
                Ok(())
            } else {
                Err(format!("{color} does not play in '{}'", variant.id))
            }
        };
        plays(self.human)?;
        for &color in &self.people {
            plays(color)?;
        }
        if !self.people.is_empty() && !self.people.contains(&self.human) {
            return Err(format!(
                "{} has the first view but is not one of the people",
                self.human
            ));
        }
        self.people = variant
            .players()
            .iter()
            .copied()
            .filter(|color| self.people.contains(color))
            .collect();
        for (index, seat) in self.bots.iter().enumerate() {
            plays(seat.color)?;
            if self.people.contains(&seat.color) {
                return Err(format!("{} is a person: it has no bot", seat.color));
            }
            if self.bots[..index].iter().any(|other| other.color == seat.color) {
                return Err(format!("{} has two bots", seat.color));
            }
        }
        for level in std::iter::once(self.level).chain(self.bots.iter().map(|seat| seat.level)) {
            if !(1..=UNFAIR_LEVEL).contains(&level) {
                return Err(format!("the level must be between 1 and {UNFAIR_LEVEL}"));
            }
        }
        Ok(())
    }

    /// An error when only bots play (roadmap 45).
    fn check_somebody_plays(&self) -> Result<(), String> {
        if self.people.is_empty() {
            return Err("only bots play this game: there is nothing to do but watch".to_string());
        }
        Ok(())
    }

    /// The bot and level of the seat of `color`.
    fn bot_of(&self, color: Color) -> (&str, u32) {
        self.bots
            .iter()
            .find(|seat| seat.color == color)
            .map_or((self.bot.as_str(), self.level), |seat| (seat.bot.as_str(), seat.level))
    }

    /// The next game of a match of two players: everybody plays the other colour, and the bots draw
    /// from another seed.
    fn swap_colors(&mut self) {
        self.human = self.human.opposite();
        for color in &mut self.people {
            *color = color.opposite();
        }
        for seat in &mut self.bots {
            seat.color = seat.color.opposite();
        }
        self.seed = self.seed.wrapping_add(1);
    }

    /// Several people take turns at the screen of a game that hides nothing from one of them: the one
    /// to move sits down by itself. Elsewhere they say so ([`Request::TakeSeat`]).
    fn seat_next(&mut self, game: &Match) {
        if self.people.len() > 1 && game.variant.shows_all_the_same() {
            self.seat_mover(game);
        }
    }

    /// Seats the person to move, if the turn is a person's.
    fn seat_mover(&mut self, game: &Match) {
        if !game.is_over() && self.people.contains(&game.state.to_move) {
            self.human = game.state.to_move;
        }
    }
}

/// A guest of a room.
struct Guest {
    name: String,
    /// Lets the guest take its seat back after its connection dropped.
    token: String,
    /// The connection it is on; `None` while disconnected.
    peer: Option<u32>,
    /// The army it brings (roadmap 31); empty for none.
    army: Vec<ArmySlot>,
    /// It confirmed its army for the coming match.
    armed: bool,
    /// It lets those who watch see what it sees (roadmap 39).
    shows: bool,
}

/// An online room. Its people are numbered: 0 is the creator, `i + 1` the guest of the seat
/// `guests[i]`. Person `i` plays the `i`-th colour after the creator's; where two teams play, person 1
/// is the creator's partner ([`Room::color_at`]).
struct Room {
    /// What its current (or first) game is played by: `whole` without the pieces given away in it.
    variant: Variant,
    whole: Variant,
    /// What one of the two people gives the other in every game (roadmap 46).
    odds: Option<RoomOdds>,
    /// The position its games start from, when it is one set up by hand (roadmap 28).
    start: Option<GameState>,
    clock: Option<TimeControl>,
    /// The creator's colour in the current game (or the first one).
    creator_color: Color,
    creator_name: String,
    /// The guest seats, free ones included.
    guests: Vec<Option<Guest>>,
    game: Option<Box<Match>>,
    /// Who asked for a rematch, by person.
    rematch: Vec<bool>,
    /// With more than two players: the bot and level of the seats nobody takes, and where
    /// their seeds come from (a new set for every game of the room).
    bot: String,
    level: u32,
    bot_seeds: Rng,
    /// The seeds of the bots of the current game, to set it up again when a move is taken back.
    game_seeds: Vec<u64>,
    /// The match the current game belongs to, in a room for matches of two games (roadmap 27).
    series: Option<Series>,
    /// Who said something lately, and when, so that nobody floods the others.
    said: Vec<(Speaker, u64)>,
    /// Armies and bans chosen before each match (roadmap 31); `None` in a room with neither.
    draft: Option<RoomDraft>,
    /// The army the creator brings; empty for none. Everybody who brings none plays it.
    creator_army: Vec<ArmySlot>,
    /// The creator confirmed their army for the coming match.
    creator_armed: bool,
    /// The creator lets those who watch see what they see (roadmap 39).
    creator_shows: bool,
    /// Those who only watch.
    watchers: Watchers,
    /// What `variant` was made from, to save the game (roadmap 35).
    source: Source,
    /// The saved game the room plays on once its people are here (roadmap 35).
    resumed: Option<Resumed>,
}

/// Somebody in a room, by number: a person who plays, or one who watches.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Speaker {
    Player(usize),
    Watcher(u32),
}

/// What the variant of a room was made from: the same as in [`Setup`].
struct Source {
    mode: Option<String>,
    board: Option<String>,
    seed: u32,
    /// As [`Setup::deal`]. It never leaves the host.
    deal: Option<u32>,
    prepared: Choices,
}

/// A saved game of a room, waiting for its people.
struct Resumed {
    save: Box<saves::SaveFile>,
    /// Who had each guest seat; `None` for a seat of a bot or of somebody who is out of the game.
    names: Vec<Option<String>>,
}

/// The games of the menu that are chess: the classic army, as it stands or shuffled (Chess960), on
/// the board of eight by eight. The window is told that the `stockfish` bot plays them.
const STOCKFISH_MODES: [&str; 2] = ["classic", "classic+shuffle"];
const STOCKFISH_BOARD: &str = "square-8";
/// Bot of the seats nobody takes in a room of more than two, unless `OpenRoom` names one.
const ROOM_BOT: &str = "alphabeta";
const ROOM_BOT_LEVEL: u32 = 3;

enum Session {
    Idle,
    /// A game on this computer: one person or several, and bots.
    Solo {
        game: Box<Match>,
        setup: Box<Setup>,
    },
    Room(Box<Room>),
}

type Events = Vec<(Client, Event)>;

pub struct Host {
    /// The loaded data, or the reason it could not be loaded.
    catalog: Result<Catalog, String>,
    fsf: Fsf,
    pikafish: engines::Installed,
    stockfish: engines::Installed,
    /// Folder of the saved games; saving is refused without one.
    saves: Option<PathBuf>,
    /// Milliseconds on a monotonic clock. Tests replace it.
    now: Box<dyn Fn() -> u64 + Send>,
    session: Session,
    /// The game of the session is the one in the file of the unfinished game (roadmap 45).
    kept: bool,
    /// The puzzle this computer's player is solving (roadmap 28).
    puzzle: Option<Box<puzzles::Running>>,
    /// The lesson this computer's player is at (roadmap 45).
    lesson: Option<Box<lessons::Running>>,
    /// Judges the positions this computer's player studies (roadmap 47).
    tutor: study::Tutor,
    /// The games shipped with the app (roadmap 61).
    library: library::Library,
    /// Draws room colours and reconnection tokens.
    random: RandomState,
    draws: u64,
    /// The run of the PvE modes this computer's player is on (roadmap 51).
    quest: quest::Journey,
}

impl Host {
    pub fn new(catalog: Catalog) -> Host {
        Host::with_catalog(Ok(catalog))
    }

    /// A host whose data failed to load. It still answers `Hello`; everything that needs data
    /// replies with an error carrying `reason`, so the client can show it.
    pub fn without_data(reason: impl Into<String>) -> Host {
        Host::with_catalog(Err(reason.into()))
    }

    fn with_catalog(catalog: Result<Catalog, String>) -> Host {
        let start = Instant::now();
        Host {
            catalog,
            fsf: Fsf::Absent,
            pikafish: engines::Installed::nowhere("Pikafish"),
            stockfish: engines::Installed::nowhere("Stockfish"),
            saves: None,
            now: Box::new(move || u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX)),
            session: Session::Idle,
            kept: false,
            puzzle: None,
            lesson: None,
            tutor: study::Tutor::default(),
            library: library::Library::default(),
            random: RandomState::new(),
            draws: 0,
            quest: quest::Journey::default(),
        }
    }

    /// Offers the `fsf` bot, played by the Fairy-Stockfish binary of `setup`. The bot is only
    /// listed once the engine has answered.
    pub fn with_fsf(mut self, setup: FsfSetup) -> Host {
        self.fsf = Fsf::Unchecked(setup);
        self
    }

    /// Offers the `pikafish` bot (roadmap 47) once its binary is at one of `places` and answers. It
    /// may be put there while the host runs.
    pub fn with_pikafish(mut self, places: Vec<PathBuf>) -> Host {
        self.pikafish = engines::Installed::at("Pikafish", places);
        self
    }

    /// Offers the `stockfish` bot once its binary is at one of `places` and answers. It may be put
    /// there while the host runs.
    pub fn with_stockfish(mut self, places: Vec<PathBuf>) -> Host {
        self.stockfish = engines::Installed::at("Stockfish", places);
        self
    }

    /// Pikafish, when it is installed and answers.
    fn pikafish(&mut self) -> Result<PikafishSetup, String> {
        self.pikafish.get().map(|binary| PikafishSetup { binary })
    }

    /// Stockfish, when it is installed and answers.
    fn stockfish(&mut self) -> Result<StockfishSetup, String> {
        self.stockfish.get().map(|binary| StockfishSetup { binary })
    }

    /// Games are saved in `dir` (created when the first game is saved).
    pub fn with_saves(mut self, dir: PathBuf) -> Host {
        self.saves = Some(dir);
        self
    }

    /// Replaces the clock: `now` returns milliseconds and must never go back. For tests.
    pub fn with_time(mut self, now: impl Fn() -> u64 + Send + 'static) -> Host {
        self.now = Box::new(now);
        self
    }

    fn now(&self) -> u64 {
        (self.now)()
    }

    fn random_u64(&mut self) -> u64 {
        self.draws += 1;
        let mut hasher = self.random.build_hasher();
        hasher.write_u64(self.draws);
        hasher.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |time| time.as_nanos()),
        );
        hasher.finish()
    }

    /// The engine setup and the games it plays, trying the engine the first time.
    fn fsf(&mut self) -> Result<(&FsfSetup, &[String]), String> {
        if let Fsf::Unchecked(setup) = &self.fsf {
            let trial = engines::Trial::engine("Fairy-Stockfish", setup.binary.clone(), setup.work_dir.clone());
            self.fsf = Fsf::Starting(setup.clone(), trial);
        }
        if let Fsf::Starting(setup, trial) = &mut self.fsf {
            let catalog = self
                .catalog
                .as_ref()
                .map_err(|reason| format!("game data is not available: {reason}"))?;
            let Some(started) = trial.outcome() else {
                return Err("Fairy-Stockfish is still starting".to_string());
            };
            self.fsf = match started {
                Ok(()) => {
                    let plays = |variant: &Variant| chess_fsf::plays(variant).is_ok();
                    let ready_made = catalog.variants().iter().filter(|variant| plays(variant));
                    let mut variants: Vec<String> = ready_made.map(|variant| variant.id.clone()).collect();
                    // On the board of another game the plain game is that game, and is there already.
                    for id in offers::composed_games(catalog, plays) {
                        if !variants.contains(&id) {
                            variants.push(id);
                        }
                    }
                    Fsf::Ready {
                        setup: setup.clone(),
                        variants,
                    }
                }
                Err(error) => {
                    eprintln!("chess-host: Fairy-Stockfish is not usable: {error}");
                    Fsf::Broken(error)
                }
            };
        }
        match &self.fsf {
            Fsf::Ready { setup, variants } => Ok((setup, variants)),
            Fsf::Broken(error) => Err(format!("Fairy-Stockfish is not usable: {error}")),
            Fsf::Starting(..) => Err("Fairy-Stockfish is still starting".to_string()),
            Fsf::Absent | Fsf::Unchecked(_) => Err("Fairy-Stockfish is not installed".to_string()),
        }
    }

    /// The engines that judge positions: those that are there. Whether one plays a variant is found out
    /// when it is asked.
    fn engines(&mut self) -> engines::Engines {
        engines::Engines {
            fsf: self.fsf().ok().map(|(setup, _)| setup.clone()),
            pikafish: self.pikafish().ok(),
            stockfish: self.stockfish().ok(),
        }
    }

    /// Lets Pikafish (roadmap 47), Stockfish or Fairy-Stockfish (roadmap 40), when it is there, judge the game of
    /// `client`.
    fn offer_analyst(&mut self, client: Client) -> Result<(), String> {
        if !self.game_of(client)?.0.has_analyst() {
            let engines = self.engines();
            self.game_of(client)?.0.settle_analyst(&engines);
        }
        Ok(())
    }

    /// Asks the judge of studied positions about the one of `at` (roadmap 47), and says who it was.
    fn with_tutor<T>(
        &mut self,
        at: &StudyAt,
        ask: impl FnOnce(&study::Studied, &mut analysis::Analyst) -> Result<T, String>,
    ) -> Result<(T, String), String> {
        let studied = study::Studied::open(self.catalog()?, at)?;
        self.judged(&studied, ask)
    }

    /// The same about a position that is there already.
    fn judged<T>(
        &mut self,
        studied: &study::Studied,
        ask: impl FnOnce(&study::Studied, &mut analysis::Analyst) -> Result<T, String>,
    ) -> Result<(T, String), String> {
        let mut tutor = std::mem::take(&mut self.tutor);
        let judge = tutor.of(&studied.variant, || self.engines());
        let answer = ask(studied, judge);
        let by = judge.id().to_string();
        tutor.forget_search();
        self.tutor = tutor;
        Ok((answer?, by))
    }

    /// Handles one request of the local UI. Never panics on bad input: failures come back as
    /// [`Response::Error`]. Events for the room guests are dropped; use [`Host::handle_from`] or
    /// [`Host::handle_line`] when a room may be open.
    pub fn handle(&mut self, request: Request) -> Response {
        self.handle_from(Client::Local, request).0
    }

    /// Handles one request of `client`: the reply for it, and the events for the other people.
    pub fn handle_from(&mut self, client: Client, request: Request) -> (Response, Vec<(Client, Event)>) {
        let mut events = Vec::new();
        let plays_on = client == Client::Local
            && matches!(
                request,
                Request::MakeMove { .. }
                    | Request::PlayBots
                    | Request::Takeback
                    | Request::Resign
                    | Request::OfferDraw
                    | Request::GetView
                    | Request::Pause { .. }
                    | Request::LoadGame { .. }
                    | Request::ImportGame { .. }
            );
        let response = self
            .try_handle(client, request, &mut events)
            .unwrap_or_else(|message| Response::Error { message });
        if plays_on && !matches!(response, Response::Error { .. }) {
            // A battle of a run is kept with the run, not as a game of its own.
            self.settle_quest();
            self.keep_current();
        }
        (response, events)
    }

    /// Writes the game on this computer down as it goes on, so that it is not lost when the app is
    /// closed (roadmap 45); once it is over the file goes. Nothing is written before the first move:
    /// until then the unfinished game before it is still there.
    fn keep_current(&mut self) {
        let Some(dir) = self.saves.clone() else {
            return;
        };
        let Session::Solo { game, .. } = &self.session else {
            return;
        };
        if self.quest.is_fought() {
            return;
        }
        if game.is_over() {
            if std::mem::take(&mut self.kept) {
                saves::forget_current(&dir);
            }
            return;
        }
        if game.log().is_empty() && !self.kept {
            return;
        }
        match self.written("").and_then(|save| saves::write_current(&dir, &save)) {
            Ok(()) => self.kept = true,
            Err(error) => eprintln!("chess-host: the game could not be kept: {error}"),
        }
    }

    /// Handles one line of JSON and returns the lines to write (without trailing newlines): the
    /// reply first, then the events.
    pub fn handle_line(&mut self, line: &str) -> Vec<String> {
        let (id, peer, response, events) = match serde_json::from_str::<RequestEnvelope>(line) {
            Ok(RequestEnvelope { id, req, peer }) => {
                let client = peer.map_or(Client::Local, Client::Peer);
                let (response, events) = self.handle_from(client, req);
                (id, peer, response, events)
            }
            Err(error) => (
                salvage_id(line),
                salvage_peer(line),
                Response::Error {
                    message: format!("bad request: {error}"),
                },
                Vec::new(),
            ),
        };
        let mut lines = vec![serde_json::to_string(&ResponseEnvelope { id, res: response, peer }).unwrap_or_else(|_| {
            format!(r#"{{"id":{id},"res":{{"type":"Error","message":"internal error: response could not be serialized"}}}}"#)
        })];
        for (to, event) in events {
            let envelope = EventEnvelope { event, peer: to.peer() };
            match serde_json::to_string(&envelope) {
                Ok(text) => lines.push(text),
                Err(error) => eprintln!("chess-host: an event could not be serialized: {error}"),
            }
        }
        lines
    }

    /// Puts `puzzle` on the board beside the game, in place of the one that was there.
    fn set_puzzle(&mut self, puzzle: puzzles::Running) -> Response {
        self.quest.leave_puzzle();
        let puzzle = self.puzzle.insert(Box::new(puzzle));
        Response::Puzzle {
            info: puzzle.info(),
            puzzle: puzzle.view(),
        }
    }

    fn catalog(&self) -> Result<&Catalog, String> {
        self.catalog
            .as_ref()
            .map_err(|reason| format!("game data is not available: {reason}"))
    }

    fn catalog_and_library(&mut self) -> Result<(&Catalog, &mut library::Library), String> {
        let catalog = self.catalog.as_ref();
        let catalog = catalog.map_err(|reason| format!("game data is not available: {reason}"))?;
        Ok((catalog, &mut self.library))
    }

    fn variant(&self, id: &str) -> Result<Variant, String> {
        self.catalog()?
            .variant(id)
            .cloned()
            .ok_or_else(|| format!("unknown variant '{id}'"))
    }

    fn try_handle(&mut self, client: Client, request: Request, events: &mut Events) -> Result<Response, String> {
        if let Client::Peer(_) = client
            && !matches!(
                request,
                Request::Hello
                    | Request::JoinRoom { .. }
                    // Roadmap 39: to watch, and to be watched.
                    | Request::WatchRoom { .. }
                    | Request::WatchFrom { .. }
                    | Request::ShowWatchers { .. }
                    | Request::Reconnect { .. }
                    | Request::MakeMove { .. }
                    | Request::Resign
                    | Request::GetView
                    | Request::OfferDraw
                    | Request::DeclineDraw
                    | Request::Takeback
                    | Request::DeclineTakeback
                    // Roadmap 48: heard by the partner alone.
                    | Request::CallPartner { .. }
                    | Request::GetPosition { .. }
                    // Roadmap 28: from what the guest sees, and what everybody knows.
                    | Request::Explain { .. }
                    // Roadmap 64: from the guest's own view.
                    | Request::Threats { .. }
                    | Request::Foresee { .. }
                    | Request::GameStart
                    // Roadmap 17: only once the game is over, which `Match` checks.
                    | Request::AnalyzeGame { .. }
                    | Request::AnalysisStart { .. }
                    | Request::AnalysisMove { .. }
                    | Request::AnalysisUndo
                    | Request::AnalysisBest
                    | Request::AnalysisStop
                    | Request::GetFen { .. }
                    | Request::Rematch
                    | Request::Say { .. }
                    // Roadmap 31: the guest's own army and bans, checked by the room.
                    | Request::BringArmy { .. }
                    | Request::RoomBan { .. }
                    | Request::LeaveRoom
            )
        {
            return Err("this request is not allowed for a remote player".to_string());
        }
        match request {
            Request::Hello => Ok(Response::Hello {
                protocol: PROTOCOL_VERSION,
                version: env!("CARGO_PKG_VERSION").to_string(),
            }),
            Request::ListVariants => Ok(Response::Variants {
                variants: self.catalog()?.summaries(),
            }),
            Request::ListBrains => Ok(Response::Brains { brains: self.brains() }),
            Request::ListModes => {
                let catalog = self.catalog()?;
                Ok(Response::Modes {
                    modes: catalog.mode_infos(),
                    boards: catalog.board_infos(),
                })
            }
            Request::ListPieces => {
                let pieces = self.piece_entries()?;
                let traits = self.catalog()?.traits().iter().map(TraitDef::info).collect();
                Ok(Response::Pieces { pieces, traits })
            }
            Request::PieceSheet { id } => {
                let catalog = self.catalog()?;
                let sheet = chess_core::piece_sheet(catalog.pieces(), catalog.tiles(), &id)
                    .map_err(|error| error.to_string())?;
                Ok(Response::Sheet { sheet })
            }
            Request::ListTiles => Ok(Response::Tiles {
                tiles: self
                    .catalog()?
                    .tiles()
                    .iter()
                    .map(chess_core::TileInfo::from_def)
                    .collect(),
            }),
            Request::PreviewVariant { variant } => {
                let variant = self.variant(&variant)?;
                Ok(preview(&variant, &variant.initial_board()))
            }
            Request::PreviewGame {
                mode,
                board,
                seed,
                prepare,
            } => {
                let prepared = self.settle(Some(&mode), Some(&board), seed, prepare.as_ref())?;
                let (variant, start) = self.resolve_game("", Some(&mode), Some(&board), seed, &prepared)?;
                Ok(match start {
                    Some(start) => preview(&variant, &start.board),
                    None => preview(&variant, &variant.initial_board()),
                })
            }
            Request::GetArmyRules { mode, board, budget } => Ok(Response::ArmyRules {
                rules: prepare::rules(self.catalog()?, &mode, &board, budget)?,
            }),
            Request::DrawArmy {
                mode,
                board,
                budget,
                bans,
                seed,
            } => Ok(Response::Army {
                army: prepare::draw(self.catalog()?, &mode, &board, budget, &bans, seed)?,
            }),
            Request::DraftBan {
                mode,
                board,
                budget,
                bans,
                seed,
            } => Ok(Response::Ban {
                piece: prepare::ban(self.catalog()?, &mode, &board, budget, &bans, seed)?,
            }),
            Request::Explain { from, to } => {
                let (game, color) = self.game_of(client)?;
                Ok(Response::Explained {
                    obstacle: game.obstacle(color, from, to),
                })
            }
            Request::Threats { of } => {
                let (game, color) = self.game_of(client)?;
                Ok(Response::Threats {
                    squares: game.threats(color, of)?,
                })
            }
            Request::Foresee { mv } => {
                let (game, color) = self.game_of(client)?;
                let foresight = game.foresee(color, &mv)?;
                Ok(Response::Foresight {
                    gains: foresight.gains,
                    losses: foresight.losses,
                    exposed: foresight.exposed,
                })
            }
            Request::GameStart => {
                if let Session::Room(room) = &self.session
                    && room.watchers.of(client).is_some()
                {
                    return Ok(room.game.as_ref().ok_or_else(not_started)?.preview_start());
                }
                let (game, _) = self.game_of(client)?;
                Ok(game.preview_start())
            }
            Request::NewGame {
                variant,
                mode,
                board,
                human,
                bot,
                seed,
                level,
                clock,
                people,
                bots,
                series,
                prepare,
            } => {
                self.check_offered(mode.as_deref())?;
                let prepared = self.settle(mode.as_deref(), board.as_deref(), seed, prepare.as_ref())?;
                let mut setup = Setup {
                    variant,
                    mode,
                    board,
                    human,
                    people: people.unwrap_or_else(|| vec![human]),
                    bot,
                    level,
                    bots: bots.unwrap_or_default(),
                    seed,
                    deal: None,
                    fen: None,
                    prepared,
                    series: series.then(Series::new),
                };
                let mut game = self.solo_game(&mut setup, clock)?;
                // Saves name the variant played, the composed one for a game of a mode.
                setup.variant.clone_from(&game.variant.id);
                let now = &self.now;
                game.play_bots(now.as_ref());
                // Nobody has seen anything yet: of several people the first to move sits down.
                if setup.people.len() > 1 {
                    setup.seat_mover(&game);
                }
                let info = notation::info(&game.variant);
                let snapshot = game.snapshot(setup.human, self.now());
                self.replace_session(
                    Session::Solo {
                        game: Box::new(game),
                        setup: Box::new(setup),
                    },
                    events,
                );
                Ok(Response::Game { info, game: snapshot })
            }
            Request::MakeMove { mv, hold_bots } => self.make_move(client, &mv, hold_bots, events),
            Request::PlayBots => self.play_bots(),
            Request::Pause { paused } => self.pause(paused),
            Request::TakeSeat { color } => self.take_seat(color),
            Request::Resign => self.resign(client, events),
            Request::GetView => self.get_view(client, events),
            Request::OfferDraw => self.offer_draw(client, events),
            Request::DeclineDraw => self.decline_draw(client, events),
            Request::Takeback => self.takeback(client, events),
            Request::DeclineTakeback => self.decline_takeback(client, events),
            Request::CallPartner { wants, keep } => self.call_partner(client, Call { wants, keep }, events),
            Request::AnalyzeGame { from, count } => {
                self.offer_analyst(client)?;
                let (game, _) = self.game_of(client)?;
                let (turns, total) = game.analyze(from, count)?;
                let by = game.analyst().to_string();
                Ok(Response::Analysis { turns, total, by })
            }
            Request::AnalysisStart { turn } => {
                let (game, color) = self.game_of(client)?;
                Ok(Response::Sandbox {
                    sandbox: game.open_sandbox(color, turn)?,
                })
            }
            Request::AnalysisMove { mv } => {
                let (game, color) = self.game_of(client)?;
                let (variant, sandbox) = game.sandbox(color)?;
                sandbox.play(variant, &mv)?;
                Ok(Response::Sandbox {
                    sandbox: sandbox.view(variant),
                })
            }
            Request::AnalysisUndo => {
                let (game, color) = self.game_of(client)?;
                let (variant, sandbox) = game.sandbox(color)?;
                sandbox.undo()?;
                Ok(Response::Sandbox {
                    sandbox: sandbox.view(variant),
                })
            }
            Request::AnalysisBest => {
                self.offer_analyst(client)?;
                let (game, color) = self.game_of(client)?;
                let (mv, text, score) = game.best_in_sandbox(color)?;
                Ok(Response::Best {
                    mv,
                    traditional: text.as_ref().and_then(|text| text.traditional.clone()),
                    notation: text.map(|text| text.notation),
                    score,
                })
            }
            Request::AnalysisStop => {
                let (game, color) = self.game_of(client)?;
                game.close_sandbox(color);
                Ok(Response::Done)
            }
            Request::ListPuzzles => Ok(Response::Puzzles {
                sets: puzzles::sets(self.catalog()?),
            }),
            Request::GetPuzzle {
                variant,
                rating,
                gain,
                theme,
                skip,
                seed,
            } => {
                let wanted = puzzles::Wanted {
                    variant: variant.as_deref(),
                    rating,
                    gain,
                    theme: theme.as_deref(),
                    skip: &skip,
                };
                let puzzle = puzzles::pick(self.catalog()?, &wanted, seed)?;
                Ok(self.set_puzzle(puzzle))
            }
            Request::OpenPuzzle { id } => {
                let puzzle = puzzles::open(self.catalog()?, &id)?;
                Ok(self.set_puzzle(puzzle))
            }
            Request::PuzzleMove { mv } => {
                let puzzle = self.puzzle.as_mut().ok_or("there is no puzzle: send GetPuzzle first")?;
                puzzle.play(&mv)?;
                let puzzle = puzzle.view();
                self.settle_puzzle(puzzle.state)?;
                Ok(Response::PuzzleBoard { puzzle })
            }
            Request::PuzzleHint | Request::PuzzleTry { .. } if self.quest.is_solving() => {
                Err("the puzzle of a run is solved without help".to_string())
            }
            Request::PuzzleHint => {
                let puzzle = self.puzzle.as_ref().ok_or("there is no puzzle: send GetPuzzle first")?;
                let (mv, text) = puzzle.hint().ok_or("the puzzle is solved")?;
                Ok(Response::Best {
                    mv: Some(mv),
                    traditional: text.as_ref().and_then(|text| text.traditional.clone()),
                    notation: text.map(|text| text.notation),
                    score: analysis::DECISIVE,
                })
            }
            Request::PuzzleTry { mv } => {
                let puzzle = self.puzzle.as_ref().ok_or("there is no puzzle: send GetPuzzle first")?;
                let studied = puzzle.studied()?;
                let (tried, by) = self.judged(&studied, |studied, judge| studied.try_move(judge, &mv))?;
                Ok(Response::Tried { tried, by })
            }
            Request::ListLessons => Ok(Response::Lessons {
                lessons: lessons::list(self.catalog()?),
            }),
            Request::StartLesson { id, step } => {
                let lesson = lessons::open(self.catalog()?, &id, step)?;
                let lesson = self.lesson.insert(Box::new(lesson));
                Ok(Response::Lesson {
                    info: lesson.info(),
                    lesson: lesson.view(),
                })
            }
            Request::LessonMove { mv } => {
                let lesson = self
                    .lesson
                    .as_mut()
                    .ok_or("there is no lesson: send StartLesson first")?;
                lesson.play(&mv)?;
                Ok(Response::LessonBoard { lesson: lesson.view() })
            }
            Request::LessonHint => {
                let lesson = self
                    .lesson
                    .as_ref()
                    .ok_or("there is no lesson: send StartLesson first")?;
                let (mv, text) = lesson.hint().ok_or("this step is done")?;
                Ok(Response::Best {
                    mv: Some(mv),
                    traditional: text.as_ref().and_then(|text| text.traditional.clone()),
                    notation: text.map(|text| text.notation),
                    score: 0,
                })
            }
            Request::ListOpenings => Ok(Response::Openings {
                openings: study::openings(self.catalog()?)?,
            }),
            Request::ListEndgames => Ok(Response::Endgames {
                endgames: study::endgames(self.catalog()?)?,
            }),
            Request::Study { at } => {
                let studied = study::Studied::open(self.catalog()?, &at)?;
                Ok(Response::Study {
                    info: notation::info(&studied.variant),
                    study: studied.view(),
                })
            }
            Request::StudyLines { at, count } => {
                if !(1..=study::MAX_LINES).contains(&count) {
                    return Err(format!("between 1 and {} lines can be asked for", study::MAX_LINES));
                }
                let (lines, by) = self.with_tutor(&at, |studied, judge| {
                    studied.lines(judge, count.try_into().unwrap_or(1))
                })?;
                Ok(Response::Lines { lines, by })
            }
            Request::StudyTry { at, mv } => {
                let (tried, by) = self.with_tutor(&at, |studied, judge| studied.try_move(judge, &mv))?;
                Ok(Response::Tried { tried, by })
            }
            Request::ReadRecords { text, variant } => Ok(Response::Records {
                records: records::read(self.catalog()?, &text, &variant)?,
            }),
            Request::Library { variant } => {
                let (catalog, library) = self.catalog_and_library()?;
                Ok(Response::Library {
                    games: library.heads(catalog, &variant)?,
                })
            }
            Request::LibraryGame { variant, index } => {
                let (catalog, library) = self.catalog_and_library()?;
                Ok(Response::Records {
                    records: vec![library.game(catalog, &variant, index)?],
                })
            }
            Request::GetFen { turn } => {
                let (game, _) = self.game_of(client)?;
                Ok(Response::Fen { fen: game.fen(turn)? })
            }
            Request::ImportGame {
                text,
                human,
                bot,
                seed,
                level,
            } => self.import_game(&text, human, bot, seed, level, events),
            Request::Hint => self.hint(),
            Request::GetPosition { turn, eyes: None } => self.get_position(client, turn),
            Request::GetPosition { turn, eyes: Some(eyes) } => self.position_through(client, turn, eyes),
            Request::QuestCodex => self.quest_codex(),
            Request::QuestState => self.quest_state(),
            Request::QuestBegin {
                mode,
                warband,
                seed,
                endless,
                level,
                perks,
            } => {
                let start = chess_quest::Start {
                    mode: &mode,
                    warband: &warband,
                    seed,
                    level,
                    perks: &perks,
                };
                self.quest_begin(&start, endless, events)
            }
            Request::QuestAct { action } => self.quest_act(&action),
            Request::QuestFight => self.quest_fight(events),
            Request::QuestPuzzle => self.quest_puzzle(),
            Request::QuestAbandon => self.quest_abandon(events),
            Request::SaveGame { name } => self.save_game(&name),
            Request::ListSaves => self.saves(),
            Request::LoadGame { file } => self.load_game(&file, events),
            Request::ResumeRoom { file, name } => self.resume_room(&file, &name, events),
            Request::DeleteSave { file } => {
                let dir = self.saves_dir()?;
                saves::delete(&dir, &file)?;
                self.kept &= file != saves::AUTOSAVE;
                self.saves()
            }
            Request::OpenRoom {
                variant,
                mode,
                board,
                color,
                clock,
                name,
                bot,
                level,
                guests,
                series,
                prepare,
                own_armies,
                ban_turns,
                odds,
            } => {
                self.check_offered(mode.as_deref())?;
                // A room draws the map of its mode itself: the seed of the game is the host's.
                let seed = u32::try_from(self.random_u64() & u64::from(u32::MAX)).unwrap_or_default();
                if let Some(prepare) = &prepare
                    && !prepare.armies.is_empty()
                    && (prepare.armies.len() > 1 || prepare.others.is_some_and(|others| others != ArmySource::Same))
                {
                    return Err("in a room everybody plays the army that is brought".to_string());
                }
                let prepared = self.settle(mode.as_deref(), board.as_deref(), seed, prepare.as_ref())?;
                let (variant, start) =
                    self.resolve_game(&variant, mode.as_deref(), board.as_deref(), seed, &prepared)?;
                let draft = self.room_draft(
                    mode.as_deref(),
                    board.as_deref(),
                    seed,
                    prepare.as_ref(),
                    own_armies,
                    ban_turns.unwrap_or(0),
                    variant.players().len(),
                )?;
                // Until its first game, a room that drafts shows nobody an army: its variant is
                // the plain one of the mode, on the map of the coming game.
                let variant = match (&draft, mode.as_deref(), board.as_deref()) {
                    (Some(draft), Some(mode), Some(board)) => {
                        let plain = Choices {
                            map: draft.map.clone(),
                            ..Choices::default()
                        };
                        self.catalog()?.compose_with(mode, board, u64::from(seed), &plain)?
                    }
                    _ => variant,
                };
                let creator_army = prepare
                    .as_ref()
                    .and_then(|prepare| prepare.armies.first())
                    .map(|brought| brought.army.clone())
                    .unwrap_or_default();
                if let Some(control) = &clock {
                    clock::validate(control)?;
                    if control.odds.is_some() {
                        return Err(
                            "the clock of a room is the same for both: who gives time goes in 'odds'".to_string(),
                        );
                    }
                }
                if !prepared.handicap.is_empty() {
                    return Err("the colours change hands in a room: pieces given away go in 'odds'".to_string());
                }
                let guests = usize::try_from(guests.unwrap_or(1)).unwrap_or(usize::MAX);
                if !(1..variant.players().len()).contains(&guests) {
                    return Err(format!(
                        "a room of '{}' is for 1 to {} guests",
                        variant.id,
                        variant.players().len() - 1
                    ));
                }
                if let Some(color) = color
                    && !variant.plays(color)
                {
                    return Err(format!("{color} does not play in '{}'", variant.id));
                }
                let series = series.then(Series::new);
                if let Some(series) = &series {
                    series.check(&variant)?;
                }
                if let Some(odds) = &odds {
                    check_room_odds(odds, &variant, clock.as_ref())?;
                    if draft.is_some() || start.is_some() || !prepared.armies.is_empty() {
                        return Err(
                            "pieces or time are given in games of ordinary armies, not of chosen ones".to_string(),
                        );
                    }
                }
                // The extra seats of a game of more than two are bots; never the unfair level,
                // which only plays against the person at this computer.
                let bot = bot.unwrap_or_else(|| ROOM_BOT.to_string());
                let level = level.unwrap_or(ROOM_BOT_LEVEL);
                if variant.players().len() > 2 {
                    if !(1..=LEVELS).contains(&level) {
                        return Err(format!(
                            "the level of the bots of a room must be between 1 and {LEVELS}"
                        ));
                    }
                    if chess_brain::create_level(&bot, 0, level).is_none() {
                        return Err(format!("the bot '{bot}' cannot sit in a room"));
                    }
                }
                let players = variant.players();
                let creator_color = color.unwrap_or_else(|| {
                    let count = u64::try_from(players.len()).unwrap_or(2);
                    players[usize::try_from(self.random_u64() % count).unwrap_or(0)]
                });
                let bot_seeds = Rng::new(self.random_u64());
                let source = Source {
                    mode,
                    board,
                    seed,
                    deal: None,
                    prepared,
                };
                let mut room = Room {
                    whole: variant.clone(),
                    odds,
                    variant,
                    start,
                    clock,
                    creator_color,
                    creator_name: player_name(&name),
                    guests: (0..guests).map(|_| None).collect(),
                    game: None,
                    rematch: vec![false; guests + 1],
                    bot,
                    level,
                    bot_seeds,
                    game_seeds: Vec::new(),
                    series,
                    said: Vec::new(),
                    draft,
                    creator_army,
                    creator_armed: false,
                    creator_shows: false,
                    watchers: Watchers::default(),
                    source,
                    resumed: None,
                };
                room.settle_odds()?;
                let view = room.view(0);
                self.replace_session(Session::Room(Box::new(room)), events);
                Ok(Response::Room { room: view })
            }
            Request::JoinRoom { name } => self.join_room(client, &name, events),
            Request::WatchRoom { name } => self.watch_room(client, &name, events),
            Request::WatchFrom { color } => self.watch_from(client, color),
            Request::ShowWatchers { shown } => self.show_watchers(client, shown, events),
            Request::RemoveWatcher { id } => self.remove_watcher(id, events),
            Request::Reconnect { token } => self.reconnect(client, &token, events),
            Request::Rematch => self.rematch(client, events),
            Request::Say { text } => self.say(client, &text, events),
            Request::BringArmy { army } => self.bring_army(client, army, events),
            Request::RoomBan { piece } => self.room_ban(client, piece, events),
            Request::LeaveRoom => self.leave_room(client, events),
            Request::StartRoom => self.start_room(events),
            Request::RemoveGuest { color } => self.remove_guest(color, events),
            Request::PeerLeft { peer } => {
                let now = self.now();
                if let Session::Room(room) = &mut self.session {
                    if let Some(person) = room.seated(Client::Peer(peer)) {
                        room.set_connection(person, None, now);
                        room.tell_room(None, events);
                        room.tell_clocks(None, now, events);
                    } else if room.watchers.drop_connection(Client::Peer(peer)) {
                        room.tell_room(None, events);
                    }
                }
                Ok(Response::Done)
            }
        }
    }

    /// Every piece of the catalog with the variants that have it, in file order.
    fn piece_entries(&self) -> Result<Vec<PieceEntry>, String> {
        let catalog = self.catalog()?;
        catalog
            .pieces()
            .iter()
            .map(|piece| {
                let card = chess_core::piece_card(catalog.pieces(), catalog.tiles(), &piece.id)
                    .map_err(|error| error.to_string())?;
                let variants = catalog
                    .variants()
                    .iter()
                    .filter(|variant| variant.kind_by_id(&piece.id).is_some())
                    .map(|variant| variant.id.clone())
                    .collect();
                let mut grounds = Ground::ALL.to_vec();
                grounds.retain(|ground| !piece.traits.is_empty() && ground.has(piece));
                Ok(PieceEntry {
                    card,
                    variants,
                    grounds,
                })
            })
            .collect()
    }

    fn brains(&mut self) -> Vec<BrainInfo> {
        let mut brains: Vec<BrainInfo> = chess_brain::AVAILABLE
            .iter()
            .map(|(id, description)| BrainInfo {
                id: id.to_string(),
                description: description.to_string(),
                description_en: chess_brain::DESCRIPTIONS_EN
                    .iter()
                    .find(|(other, _)| other == id)
                    .map(|(_, text)| text.to_string())
                    .unwrap_or_default(),
                levels: chess_brain::has_levels(id),
                variants: None,
            })
            .collect();
        if let Ok((_, variants)) = self.fsf() {
            brains.push(BrainInfo {
                id: FSF_ID.to_string(),
                description: FSF_DESCRIPTION.to_string(),
                description_en: FSF_DESCRIPTION_EN.to_string(),
                levels: true,
                variants: Some(variants.to_vec()),
            });
        }
        if self.stockfish().is_ok()
            && let Ok(catalog) = self.catalog()
        {
            let plays = |variant: &&Variant| chess_stockfish::plays(variant).is_ok();
            let mut variants: Vec<String> = catalog
                .variants()
                .iter()
                .filter(plays)
                .map(|variant| variant.id.clone())
                .collect();
            // Chess as the menu composes it, and Chess960, are chess too: the window asks by the id
            // of the composed game. Which rights there are to castle depends on the seed, and is
            // looked at when the game starts.
            for mode in STOCKFISH_MODES {
                if let Ok(variant) = catalog.compose(mode, STOCKFISH_BOARD, 0)
                    && chess_stockfish::plays(&variant).is_ok()
                {
                    variants.push(variant.id);
                }
            }
            brains.push(BrainInfo {
                id: STOCKFISH_ID.to_string(),
                description: STOCKFISH_DESCRIPTION.to_string(),
                description_en: STOCKFISH_DESCRIPTION_EN.to_string(),
                levels: true,
                variants: Some(variants),
            });
        }
        if self.pikafish().is_ok()
            && let Ok(catalog) = self.catalog()
        {
            let plays = |variant: &&Variant| chess_pikafish::plays(variant).is_ok();
            brains.push(BrainInfo {
                id: PIKAFISH_ID.to_string(),
                description: PIKAFISH_DESCRIPTION.to_string(),
                description_en: PIKAFISH_DESCRIPTION_EN.to_string(),
                levels: true,
                variants: Some(
                    catalog
                        .variants()
                        .iter()
                        .filter(plays)
                        .map(|variant| variant.id.clone())
                        .collect(),
                ),
            });
        }
        brains
    }

    /// The variant a game is played in: the catalog variant `variant`, or the variant of `mode`
    /// on `board` drawn from `seed` (roadmap 14).
    fn resolve_variant(
        &self,
        variant: &str,
        mode: Option<&str>,
        board: Option<&str>,
        seed: u32,
    ) -> Result<Variant, String> {
        match (mode, board) {
            // The terrain of `[scatter]` is drawn from the seed (roadmap 33).
            (None, None) => self.catalog()?.variant_for(variant, u64::from(seed)),
            (Some(mode), Some(board)) => self.catalog()?.compose(mode, board, u64::from(seed)),
            _ => Err("mode and board go together: give both or neither".to_string()),
        }
    }

    /// What `prepare` asks for, made exact (roadmap 28).
    fn settle(
        &self,
        mode: Option<&str>,
        board: Option<&str>,
        seed: u32,
        prepare: Option<&Preparation>,
    ) -> Result<Choices, String> {
        settle_with(self.catalog()?, mode, board, seed, prepare, false)
    }

    /// Refuses a new game of two rules that are not offered together (roadmap 34). Saved games and
    /// games in PGN are not asked: they load as they were.
    fn check_offered(&self, mode: Option<&str>) -> Result<(), String> {
        match mode {
            Some(mode) => self.catalog()?.check_offered(mode),
            None => Ok(()),
        }
    }

    /// The armies and bans a room chooses before its matches (roadmap 31), checked; `None` for a
    /// room with neither.
    #[allow(clippy::too_many_arguments)]
    fn room_draft(
        &self,
        mode: Option<&str>,
        board: Option<&str>,
        seed: u32,
        prepare: Option<&Preparation>,
        own_armies: bool,
        ban_turns: u32,
        players: usize,
    ) -> Result<Option<RoomDraft>, String> {
        if !own_armies && ban_turns == 0 {
            return Ok(None);
        }
        let (Some(mode), Some(board)) = (mode, board) else {
            return Err("armies and bans are chosen in a room of a mode on a board".to_string());
        };
        if let Some(prepare) = prepare {
            if prepare.position.is_some() {
                return Err("a position is played as it was set up: no armies or bans are chosen".to_string());
            }
            if !prepare.bans.is_empty() {
                return Err("the bans of a room are chosen in turns, with RoomBan".to_string());
            }
        }
        let budget = prepare
            .and_then(|prepare| prepare.budget)
            .unwrap_or(chess_core::DEFAULT_BUDGET);
        let rules = prepare::rules(self.catalog()?, mode, board, Some(budget))?;
        if own_armies && !rules.builds {
            return Err("this mode draws its pieces itself: nobody brings an army".to_string());
        }
        let most = (rules.max_bans / u32::try_from(players).unwrap_or(u32::MAX).max(1)).min(MAX_BAN_TURNS);
        if ban_turns > most {
            return Err(format!("each player bans at most {most} pieces here"));
        }
        Ok(Some(RoomDraft {
            mode: mode.to_string(),
            board: board.to_string(),
            seed,
            budget,
            map: prepare.map(|prepare| prepare.map.clone()).unwrap_or_default(),
            own_armies,
            ban_turns,
            turns: Vec::new(),
            drafting: false,
            problem: None,
        }))
    }

    /// As [`Host::resolve_variant`], with what was chosen before the game, and the position it
    /// starts from when that is not the start of the variant.
    fn resolve_game(
        &self,
        variant: &str,
        mode: Option<&str>,
        board: Option<&str>,
        seed: u32,
        prepared: &Choices,
    ) -> Result<(Variant, Option<GameState>), String> {
        if prepared.is_empty() {
            return Ok((self.resolve_variant(variant, mode, board, seed)?, None));
        }
        if !prepared.handicap.is_empty() {
            let whole = Choices {
                handicap: Vec::new(),
                ..prepared.clone()
            };
            let (variant, start) = self.resolve_game(variant, mode, board, seed, &whole)?;
            if start.is_some() || !prepared.armies.is_empty() {
                return Err("pieces are left out of an ordinary army, not of one that was chosen".to_string());
            }
            let variant = variant
                .with_handicap(&prepared.handicap)
                .map_err(|error| error.to_string())?;
            chess_core::check_start(&variant, &GameState::new(&variant), true).map_err(|error| error.to_string())?;
            return Ok((variant, None));
        }
        let files = self.catalog()?.for_choices(prepared);
        let catalog = files.as_ref();
        // A ready-made variant from a position of Chess960 (roadmap 32), or with the map it had
        // before roadmap 34, the rules it had before roadmap 35 and the sea where it was before
        // roadmap 38.
        let ready_made = Choices {
            fischer_castling: prepared.fischer_castling,
            legacy_maps: prepared.legacy_maps,
            legacy_rules: prepared.legacy_rules,
            legacy_sea: prepared.legacy_sea,
            legacy_starts: prepared.legacy_starts,
            legacy_guests: prepared.legacy_guests,
            legacy_round: prepared.legacy_round,
            ..Choices::default()
        };
        if mode.is_none() && *prepared == ready_made {
            let seed = u64::from(seed);
            let plain = if prepared.legacy_maps {
                catalog.mirrored_variant_for(variant, seed)?
            } else {
                catalog.variant_for(variant, seed)?
            };
            let plain = if prepared.legacy_rules {
                plain.with_old_rules()
            } else {
                plain
            };
            if !prepared.fischer_castling {
                return Ok((plain, None));
            }
            let fischer = plain
                .with_fischer_castling()
                .ok_or_else(|| format!("'{variant}' has no castling as in Chess960"))?;
            return Ok((fischer, None));
        }
        let (Some(mode), Some(board)) = (mode, board) else {
            return Err("bans, armies, positions and maps are for a game of a mode on a board".to_string());
        };
        let variant = catalog.compose_with(mode, board, u64::from(seed), prepared)?;
        let start = prepare::start(catalog, mode, board, seed, &variant, prepared)?;
        Ok((variant, start))
    }

    /// The bot of the hidden level "Unfair": the strongest the host has for `variant`. Where
    /// something is hidden (fog, ambush) that is the search that sees the whole game; elsewhere
    /// Pikafish, Stockfish or Fairy-Stockfish at its top level when it plays the variant, else a longer
    /// alpha-beta search.
    /// Only for a game against the person at this computer: rooms never get a bot.
    fn unfair_mind(&mut self, variant: &Variant, seed: u64) -> (Mind, &'static str) {
        if variant.fog || variant.ambush.is_some() || variant.facedown {
            return (Mind::Seer(Box::new(SeeingSearch::new(seed))), "alphabeta");
        }
        if let Ok(pikafish) = self.pikafish() {
            let mut brain = PikafishBrain::with_level(pikafish, seed, LEVELS);
            if brain.prepare(variant).is_ok() {
                return (Mind::Brain(Box::new(brain)), PIKAFISH_ID);
            }
        }
        if chess_stockfish::plays(variant).is_ok()
            && let Ok(stockfish) = self.stockfish()
        {
            let mut brain = StockfishBrain::with_level(stockfish, seed, LEVELS);
            if brain.prepare(variant).is_ok() {
                return (Mind::Brain(Box::new(brain)), STOCKFISH_ID);
            }
        }
        if let Ok((fsf, _)) = self.fsf() {
            let mut brain = FsfBrain::with_level(fsf.clone(), seed, LEVELS);
            if brain.prepare(variant).is_ok() {
                return (Mind::Brain(Box::new(brain)), FSF_ID);
            }
        }
        let brain = AlphaBetaBrain::with_limits(seed, Limits::time(UNFAIR_TIME));
        (Mind::Brain(Box::new(brain)), "alphabeta")
    }

    /// A new game on this computer as `setup` describes, before the first bot's move. Checks who
    /// sits where.
    fn solo_game(&mut self, setup: &mut Setup, clock: Option<TimeControl>) -> Result<Match, String> {
        if let Some(control) = &clock {
            clock::validate(control)?;
        }
        let (variant, position) = self.resolve_game(
            &setup.variant,
            setup.mode.as_deref(),
            setup.board.as_deref(),
            setup.seed,
            &setup.prepared,
        )?;
        setup.check_seats(&variant)?;
        if let Some(odds) = clock.and_then(|control| control.odds)
            && !variant.plays(odds.color)
        {
            return Err(format!("{} does not play in '{}'", odds.color, variant.id));
        }
        let start = match (&setup.fen, position) {
            (Some(fen), _) => import::set_up(&variant, fen)?,
            (None, Some(position)) => position,
            (None, None) => GameState::dealt(&variant, u64::from(setup.deal.unwrap_or(setup.seed))),
        };
        if let Some(series) = &setup.series {
            series.check(&variant)?;
        }
        // One bot per seat no person takes; with more than two players each has its own seed.
        let mut seeds = Rng::new(mix_seed(setup.seed));
        let mut seats = Vec::with_capacity(variant.players().len());
        for &color in variant.players() {
            let seed = if variant.players().len() == 2 {
                mix_seed(setup.seed)
            } else {
                seeds.next_u64()
            };
            let (bot, level) = setup.bot_of(color);
            if setup.people.contains(&color) {
                seats.push(Seat::Local);
            } else if level == UNFAIR_LEVEL {
                let (mind, id) = self.unfair_mind(&variant, seed);
                seats.push(Seat::Bot {
                    mind,
                    id: id.to_string(),
                    level: Some(UNFAIR_LEVEL),
                });
            } else {
                seats.push(self.bot_seat(&variant, bot, level, seed)?);
            }
        }
        Ok(Match::from_position(variant, start, seats, clock)
            .played_here()
            .watched_here(setup.people.is_empty())
            .with_series(setup.series.clone()))
    }

    /// A seat for the bot `bot` at `level`, for `variant`.
    fn bot_seat(&mut self, variant: &Variant, bot: &str, level: u32, seed: u64) -> Result<Seat, String> {
        let (brain, leveled): (Box<dyn Brain>, bool) = if bot == FSF_ID {
            let (fsf, _) = self.fsf()?;
            let mut brain = FsfBrain::with_level(fsf.clone(), seed, level);
            brain
                .prepare(variant)
                .map_err(|error| format!("fsf cannot play '{}': {error}", variant.id))?;
            (Box::new(brain), true)
        } else if bot == PIKAFISH_ID {
            let mut brain = PikafishBrain::with_level(self.pikafish()?, seed, level);
            brain
                .prepare(variant)
                .map_err(|error| format!("pikafish cannot play '{}': {error}", variant.id))?;
            (Box::new(brain), true)
        } else if bot == STOCKFISH_ID {
            let mut brain = StockfishBrain::with_level(self.stockfish()?, seed, level);
            brain
                .prepare(variant)
                .map_err(|error| format!("stockfish cannot play '{}': {error}", variant.id))?;
            (Box::new(brain), true)
        } else {
            let brain = chess_brain::create_level(bot, seed, level).ok_or_else(|| format!("unknown bot '{bot}'"))?;
            (brain, chess_brain::has_levels(bot))
        };
        Ok(Seat::Bot {
            mind: Mind::Brain(brain),
            id: bot.to_string(),
            level: leveled.then_some(level),
        })
    }

    /// Ends the current session for the new one. The guests of a room are told it is gone.
    fn replace_session(&mut self, next: Session, events: &mut Events) {
        self.kept = false;
        self.quest.leave_battle();
        let previous = std::mem::replace(&mut self.session, next);
        if let Session::Room(room) = previous {
            let guests = room.guests.iter().flatten().filter_map(|guest| guest.peer);
            let watchers = room.watchers.here().map(|(_, client)| client);
            for client in guests.map(Client::Peer).chain(watchers) {
                events.push((
                    client,
                    Event::Closed {
                        reason: "the room was closed".to_string(),
                    },
                ));
            }
        }
    }

    fn make_move(
        &mut self,
        client: Client,
        mv: &Move,
        hold_bots: bool,
        events: &mut Events,
    ) -> Result<Response, String> {
        let now = self.now();
        match &mut self.session {
            Session::Idle => Err(no_game()),
            Session::Solo { game, setup } => {
                setup.check_somebody_plays()?;
                game.play(setup.human, mv, now)?;
                // A trial of a run ends with the move that meets its goal, before anybody answers.
                self.quest.judge_trial(&self.catalog, game, now);
                if !hold_bots {
                    game.play_bots(self.now.as_ref());
                    self.quest.judge_trial(&self.catalog, game, now);
                }
                setup.seat_next(game);
                Ok(Response::View {
                    game: game.snapshot(setup.human, (self.now)()),
                })
            }
            Session::Room(room) => {
                let color = room.color_of(client)?;
                let game = room.game.as_mut().ok_or_else(not_started)?;
                let to_move = game.state.to_move;
                game.play(color, mv, now)?;
                game.play_bots(self.now.as_ref());
                if game.state.to_move != to_move || game.is_over() {
                    room.tell_others(client, now, events);
                }
                Ok(Response::View {
                    game: room.snapshot(color, now)?,
                })
            }
        }
    }

    fn resign(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        match &mut self.session {
            Session::Idle => Err(no_game()),
            Session::Solo { game, setup } => {
                setup.check_somebody_plays()?;
                game.resign(setup.human, now)?;
                // With more than two players the other people play on.
                game.play_bots(self.now.as_ref());
                setup.seat_next(game);
                Ok(Response::View {
                    game: game.snapshot(setup.human, (self.now)()),
                })
            }
            Session::Room(room) => {
                let color = room.color_of(client)?;
                let game = room.game.as_mut().ok_or_else(not_started)?;
                game.resign(color, now)?;
                game.play_bots(self.now.as_ref());
                room.tell_others(client, now, events);
                Ok(Response::View {
                    game: room.snapshot(color, now)?,
                })
            }
        }
    }

    /// The game `client` plays and its colour in it: the game on this computer, or the room's.
    fn game_of(&mut self, client: Client) -> Result<(&mut Match, Color), String> {
        match &mut self.session {
            Session::Idle => Err(no_game()),
            Session::Solo { game, setup } => Ok((game, setup.human)),
            Session::Room(room) => {
                let color = room.color_of(client)?;
                Ok((room.game.as_mut().ok_or_else(not_started)?, color))
            }
        }
    }

    /// The game against a bot, or an error naming what the request needs.
    fn solo(&mut self, what: &str) -> Result<(&mut Match, &mut Setup), String> {
        match &mut self.session {
            Session::Solo { game, setup } => Ok((game, setup)),
            Session::Idle => Err(no_game()),
            Session::Room(_) => Err(format!("{what} is only available in a game against a bot")),
        }
    }

    fn play_bots(&mut self) -> Result<Response, String> {
        let now = self.now.as_ref();
        let Session::Solo { game, setup } = &mut self.session else {
            return Err(match self.session {
                Session::Room(_) => "the bots of a room answer at once".to_string(),
                _ => no_game(),
            });
        };
        game.check_paused()?;
        if setup.people.is_empty() {
            game.play_bot_turn(now);
        } else {
            game.play_bots(now);
        }
        self.quest.judge_trial(&self.catalog, game, now());
        setup.seat_next(game);
        Ok(Response::View {
            game: game.snapshot(setup.human, now()),
        })
    }

    /// Stops the clock of the game on this computer, or lets it go on (roadmap 45).
    fn pause(&mut self, paused: bool) -> Result<Response, String> {
        let now = self.now();
        let (game, setup) = self.solo("a pause")?;
        game.set_paused(paused, now)?;
        Ok(Response::View {
            game: game.snapshot(setup.human, now),
        })
    }

    /// Several people at this computer: `color` sits down at the screen. Where something is
    /// hidden the screen only shows the person to move, unless the game is over.
    fn take_seat(&mut self, color: Color) -> Result<Response, String> {
        // An army that fights by itself is watched from its own side: the other one hides its own.
        if self.quest.is_fought() && color != Color::White {
            return Err("a battle of a run is watched from the side of the player".to_string());
        }
        let now = self.now();
        let (game, setup) = self.solo("taking a seat at the screen")?;
        if setup.people.is_empty() {
            // Only bots play: whose side they are watched from is nobody's secret.
            if !game.variant.plays(color) {
                return Err(format!("{color} does not play in '{}'", game.variant.id));
            }
            setup.human = color;
            return Ok(Response::View {
                game: game.snapshot(color, now),
            });
        }
        if !setup.people.contains(&color) {
            return Err(format!("nobody at this computer plays {color}"));
        }
        if color != setup.human && !game.variant.shows_all_the_same() && !game.is_over() && game.state.to_move != color
        {
            return Err(format!("it is not {color}'s turn: the screen would show a hidden game"));
        }
        setup.human = color;
        Ok(Response::View {
            game: game.snapshot(color, now),
        })
    }

    /// Passes what somebody says on to the whole room. The words are theirs alone: nothing of the
    /// game goes with them.
    fn say(&mut self, client: Client, text: &str, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        let room = self.room()?;
        let watcher = room
            .watchers
            .of(client)
            .map(|watcher| (watcher.id(), watcher.name.clone()));
        let (speaker, color, name) = if let Some((id, name)) = watcher {
            (Speaker::Watcher(id), None, name)
        } else {
            let person = room.person_of(client)?;
            let name = match person.checked_sub(1).and_then(|seat| room.guests.get(seat)) {
                Some(guest) => guest.as_ref().map(|guest| guest.name.clone()).unwrap_or_default(),
                None => room.creator_name.clone(),
            };
            (Speaker::Player(person), Some(room.color_at(person)), name)
        };
        let text = one_line(text, MAX_CHAT);
        if text.is_empty() {
            return Err("there is nothing to say".to_string());
        }
        room.said.retain(|(_, at)| now.saturating_sub(*at) < CHAT_WINDOW_MS);
        if room.said.iter().filter(|(who, _)| *who == speaker).count() >= CHAT_BURST {
            return Err("too many messages at once: wait a moment".to_string());
        }
        room.said.push((speaker, now));
        // Nobody who watches helps a player during a game.
        let quiet = color.is_none() && room.game.as_ref().is_some_and(|game| !game.is_over());
        let players = room.everybody().into_iter().map(|(_, to)| to).filter(|_| !quiet);
        for to in players.chain(room.watchers.here().map(|(_, to)| to)) {
            events.push((
                to,
                Event::Said {
                    color,
                    name: name.clone(),
                    text: text.clone(),
                },
            ));
        }
        Ok(Response::Done)
    }

    fn offer_draw(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        match &mut self.session {
            Session::Idle => Err(no_game()),
            Session::Solo { game, setup } => {
                setup.check_somebody_plays()?;
                let human = setup.human;
                // The bots answer at once, from what they see: the game is drawn or the offer gone.
                game.offer_draw(human, now)?;
                Ok(Response::View {
                    game: game.snapshot(human, now),
                })
            }
            Session::Room(room) => {
                let color = room.color_of(client)?;
                let game = room.game.as_mut().ok_or_else(not_started)?;
                game.offer_draw(color, now)?;
                room.tell_others(client, now, events);
                Ok(Response::View {
                    game: room.snapshot(color, now)?,
                })
            }
        }
    }

    /// Tells the partner of `client` what it asks for. Nobody else hears of it: not even that something
    /// was said (roadmap 48).
    fn call_partner(&mut self, client: Client, call: Call, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        match &mut self.session {
            Session::Idle => Err(no_game()),
            Session::Solo { game, setup } => {
                setup.check_somebody_plays()?;
                game.call_partner(setup.human, call)?;
                Ok(Response::View {
                    game: game.snapshot(setup.human, now),
                })
            }
            Session::Room(room) => {
                let color = room.color_of(client)?;
                let game = room.game.as_mut().ok_or_else(not_started)?;
                game.call_partner(color, call)?;
                let partner = game.variant.partner(color);
                for (person, other) in room.others(client) {
                    if Some(room.color_at(person)) == partner {
                        let game = room.snapshot(room.color_at(person), now)?;
                        events.push((other, Event::View { game }));
                    }
                }
                Ok(Response::View {
                    game: room.snapshot(color, now)?,
                })
            }
        }
    }

    fn decline_draw(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        if let Session::Solo { game, setup } = &mut self.session
            && setup.people.len() > 1
        {
            game.decline_draw(setup.human)?;
            return Ok(Response::View {
                game: game.snapshot(setup.human, now),
            });
        }
        let room = self
            .room()
            .map_err(|_| "a bot answers a draw offer at once: there is none to decline".to_string())?;
        let color = room.color_of(client)?;
        room.game.as_mut().ok_or_else(not_started)?.decline_draw(color)?;
        room.tell_others(client, now, events);
        Ok(Response::View {
            game: room.snapshot(color, now)?,
        })
    }

    /// On this computer: takes back the last turn a person played. In a room: asks the other
    /// people, or agrees to a request of theirs (roadmap 17).
    fn takeback(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        if let Session::Room(_) = self.session {
            return self.room_takeback(client, events);
        }
        if self.quest.is_fought() {
            return self.quest_takeback();
        }
        self.solo_takeback()
    }

    /// Takes back the last turn a person played: the game is played again from the start up to that
    /// turn, as when a saved game is loaded, so the bots remember it as it now went. The clocks keep
    /// the time they show. Several people may only do so where nothing is hidden: elsewhere the
    /// player would take what the turn showed back with them.
    fn solo_takeback(&mut self) -> Result<Response, String> {
        let now = self.now();
        let (game, setup) = self.solo("taking a move back")?;
        setup.check_somebody_plays()?;
        game.check_paused()?;
        if setup.people.len() > 1 && game.variant.has_secrets() {
            return Err("with several people in a game that hides something no move is taken back".to_string());
        }
        let (keep, mover) = game.takeback_of(&setup.people)?;
        let log = game.log()[..keep].to_vec();
        let clock = game.clock().map(|clock| clock.view(game.state.to_move, now));
        let mut setup = setup.clone();
        setup.human = mover;
        let arranges = game.arranges();
        let mut fresh = self.solo_game(&mut setup, clock.as_ref().map(|clock| clock.control))?;
        if !arranges {
            fresh.skip_arranging();
        }
        replay_all(&mut fresh, &log, now)?;
        if let Some(clock) = clock {
            fresh.set_clock(Clock::with_times(clock.control, &clock.left_ms, &clock.periods));
            fresh.resume_clock(now);
        }
        if let Session::Solo { game, .. } = &self.session {
            fresh = fresh.with_calls_of(game);
        }
        fresh.play_bots(self.now.as_ref());
        setup.seat_next(&fresh);
        let snapshot = fresh.snapshot(setup.human, self.now());
        if let Session::Solo { game, setup: current } = &mut self.session {
            **game = fresh;
            **current = setup;
        }
        Ok(Response::View { game: snapshot })
    }

    /// In a room: a request to take back, or an answer to one. Once everybody agreed the room's game
    /// is played again up to the asker's last turn, its bots made again from the same seeds.
    fn room_takeback(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        let room = self.room()?;
        let color = room.color_of(client)?;
        let game = room.game.as_mut().ok_or_else(not_started)?;
        if game.is_over() {
            return Err("the game is over: there is nothing to take back".to_string());
        }
        if let TakebackAsk::Agreed { asker } = game.ask_takeback(color, now)? {
            let keep = game.takeback_point(asker)?;
            let log = game.log()[..keep].to_vec();
            let clock = game.clock().cloned().map(|mut clock| {
                clock.stop(game.state.to_move, now);
                clock
            });
            let mut fresh = room.new_game();
            replay_all(&mut fresh, &log, now)?;
            if let Some(game) = &room.game {
                fresh = fresh.with_calls_of(game);
            }
            if let Some(clock) = clock {
                fresh.set_clock(clock);
                fresh.resume_clock(now);
            }
            fresh.play_bots(self.now.as_ref());
            let room = self.room()?;
            room.game = Some(Box::new(fresh));
        }
        let room = self.room()?;
        room.tell_others(client, now, events);
        Ok(Response::View {
            game: room.snapshot(color, now)?,
        })
    }

    fn decline_takeback(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        let room = self
            .room()
            .map_err(|_| "a bot never asks to take back: there is nothing to decline".to_string())?;
        let color = room.color_of(client)?;
        room.game.as_mut().ok_or_else(not_started)?.decline_takeback(color)?;
        room.tell_others(client, now, events);
        Ok(Response::View {
            game: room.snapshot(color, now)?,
        })
    }

    /// Roadmap 17: a game against a bot from a FEN or a PGN game.
    fn import_game(
        &mut self,
        text: &str,
        human: Option<Color>,
        bot: String,
        seed: u32,
        level: u32,
        events: &mut Events,
    ) -> Result<Response, String> {
        let imported = import::read(text)?;
        let catalog = self.catalog()?;
        let (variant_id, mode, board) = match (&imported.mode, &imported.board) {
            (Some(mode), Some(board)) => (String::new(), Some(mode.clone()), Some(board.clone())),
            _ => {
                let named = imported
                    .variant_id
                    .as_deref()
                    .or(imported.variant.as_deref())
                    .or(imported.game.as_deref());
                let variant = match named {
                    None => import::DEFAULT_VARIANT.to_string(),
                    Some(name) => import::named_variant(catalog, name)?,
                };
                (variant, None, None)
            }
        };
        let seed = imported.seed.unwrap_or(seed);
        let open = |prepared: &Choices| -> Result<_, String> {
            let (variant, position) =
                self.resolve_game(&variant_id, mode.as_deref(), board.as_deref(), seed, prepared)?;
            let (start, actions) = match (&imported.fen, position) {
                (Some(fen), _) => (import::set_up(&variant, &import::plain_fen(&variant, fen))?, Vec::new()),
                (None, Some(position)) => (position, Vec::new()),
                (None, None) if variant.facedown && imported.seed.is_none() && !imported.moves.is_empty() => {
                    return Err("nothing says what lay under the pieces face down: the Seed header is missing".into());
                }
                (None, None) => import::set_out(&variant, &imported.lineups, seed)?,
            };
            let moves = import::play(&variant, &start, &imported.moves)?;
            Ok((variant, start, actions, moves))
        };
        let fischer_castling = if mode.is_none() {
            let (plain, _) = self.resolve_game(&variant_id, None, None, seed, &Choices::default())?;
            import::is_chess960(&plain, &imported)
        } else {
            false
        };
        // What was chosen before the game, on the board of today or, for an older game, on that of
        // before roadmap 38: the squares of an army of Cờ Tư Lệnh are named on one of the two.
        let round = match &board {
            Some(board) => catalog
                .board(board)
                .is_some_and(|board| board.shape == BoardShape::Round),
            None => catalog
                .variant(&variant_id)
                .is_some_and(|variant| variant.geometry() == Geometry::Round),
        };
        // `before`: the game was played before the roadmap of that number.
        let settled = |legacy_sea: bool, before: u32| -> Result<Choices, String> {
            let legacy_starts = before <= 39 && mode.is_some();
            let legacy_guests = before <= 40 && mode.is_some();
            let legacy_round = before <= 43 && round;
            let board_of = Choices {
                legacy_sea,
                legacy_guests,
                legacy_round,
                ..Choices::default()
            };
            let files = self.catalog()?.for_choices(&board_of);
            let (mode, board) = (mode.as_deref(), board.as_deref());
            Ok(Choices {
                fischer_castling,
                legacy_sea,
                legacy_starts,
                legacy_guests,
                legacy_round,
                ..settle_with(&files, mode, board, seed, imported.prepare.as_ref(), legacy_starts)?
            })
        };
        // The `Edition` header names the roadmap the game was copied in, 43 for the ones up to 49. Before
        // 43 round boards had fewer
        // pieces and Byzantine chess fewer rules. Before 40 only pieces that
        // leap and slide were drawn for the board of Cờ Tư Lệnh. Before 39 a
        // drawn army could take a king with its first move. Before 38 the sea of Cờ Tư Lệnh was on
        // White's left. Before 35 a hexagon for two was won by taking the king and a game
        // went on when nobody could mate any more. A game copied before roadmap 34 has no header and
        // its map mirrored; one copied before roadmap 33 left out the lineups and the points of the
        // pieces kept where something was hidden; one copied before roadmap 32 castled in another way
        // on a shuffled rank as well, and one copied before roadmap 28 had its portals laid out in
        // another way too, with nothing chosen beforehand. A text without the header may still be of
        // today (a saved game that was loaded and copied), or of another program: the sea is then
        // looked for where it is now first. Round boards came in roadmap 41, so nothing older is tried
        // on them, and the rules of today first: they allow all that the older ones did, but for going
        // on after a king was bared.
        let mut ways: Vec<Choices> = Vec::new();
        // One of a later version of the app is opened as if it were of this one.
        let edition = imported.edition.min(import::EDITION);
        let seas: &[bool] = match edition {
            _ if round => &[],
            39.. => &[],
            38 => &[false],
            0 => &[false, true],
            _ => &[true],
        };
        for prepared in seas.iter().filter_map(|&legacy_sea| settled(legacy_sea, 39).ok()) {
            let mut older = Choices {
                legacy_maps: edition < 34,
                legacy_rules: edition < 35 && mode.is_some(),
                ..prepared.clone()
            };
            ways.push(older.clone());
            if mode.is_none() && edition < 35 {
                older.legacy_rules = true;
                ways.push(older);
            } else if mode.is_some() && edition < 34 {
                older.legacy_lineups = true;
                ways.push(older.clone());
                older.legacy_castling = true;
                ways.push(older.clone());
                if prepared.brings_nothing() {
                    older.legacy_portals = true;
                    ways.push(older);
                }
            }
        }
        if round {
            if edition == 0 {
                ways.extend(settled(false, u32::MAX));
            }
            if edition < 43 {
                ways.extend(settled(false, 43));
            }
        } else if edition == 0 {
            // Of roadmap 35 to 38, loaded and copied again.
            ways.extend(settled(false, 39));
            ways.extend(settled(false, 40));
        } else if edition == 39 {
            ways.extend(settled(false, 40));
        }
        // Before 50 a game of a mode with ambush was won by taking the king. A text without the header is
        // tried by the rule of today first, which refuses the moves of a king left in check.
        let hidden = match &mode {
            Some(mode) => catalog.mode(mode).is_ok_and(|mode| mode.ambush > 0),
            None => false,
        };
        let taken = |way: Choices| Choices {
            legacy_ambush: hidden,
            ..way
        };
        if hidden && edition == 0 {
            ways.extend(settled(false, u32::MAX));
            ways = ways.into_iter().flat_map(|way| [way.clone(), taken(way)]).collect();
        } else if hidden && edition < 50 {
            ways = ways.into_iter().map(taken).collect();
        }
        let known = ways
            .into_iter()
            .find_map(|way| open(&way).ok().map(|opened| (way, opened)));
        let (prepared, opened) = match known {
            Some(known) => known,
            None => {
                let mut today = settled(false, u32::MAX)?;
                today.legacy_ambush = hidden && (1..50).contains(&edition);
                let opened = open(&today)?;
                (today, opened)
            }
        };
        let (variant, start, actions, moves) = opened;
        // Saved games keep the FEN in the letters of the variant.
        let fen = imported.fen.as_deref().map(|fen| import::plain_fen(&variant, fen));
        let mut end = start.clone();
        for mv in &moves {
            // `import::play` played each of them already.
            let _ = end.apply(&variant, mv);
        }
        let human = human.filter(|color| variant.plays(*color)).unwrap_or(end.to_move);
        let mut setup = Setup {
            variant: variant_id,
            mode,
            board,
            human,
            people: vec![human],
            bot,
            level,
            bots: Vec::new(),
            seed,
            deal: None,
            fen,
            prepared,
            series: None,
        };
        let mut game = self.solo_game(&mut setup, None)?;
        setup.variant.clone_from(&game.variant.id);
        let now = self.now();
        if actions.is_empty() {
            game.skip_arranging();
        }
        let log: Vec<Entry> = actions.into_iter().chain(moves).map(Entry::Move).collect();
        replay_all(&mut game, &log, now)?;
        game.play_bots(self.now.as_ref());
        let info = notation::info(&game.variant);
        let snapshot = game.snapshot(setup.human, self.now());
        self.replace_session(
            Session::Solo {
                game: Box::new(game),
                setup: Box::new(setup),
            },
            events,
        );
        Ok(Response::Game { info, game: snapshot })
    }

    fn hint(&mut self) -> Result<Response, String> {
        if self.quest.is_running() {
            return Err("a battle of a run is fought without hints".to_string());
        }
        let (game, setup) = self.solo("a hint")?;
        setup.check_somebody_plays()?;
        game.check_paused()?;
        let ply = u64::from(game.state.ply);
        let seed = mix_seed(setup.seed).wrapping_add(ply);
        let mut lines = game
            .hint(setup.human, seed)?
            .into_iter()
            .map(|(mv, chance)| HintLine { mv, chance });
        let HintLine { mv, chance } = lines.next().ok_or_else(|| "you have no move to play".to_string())?;
        Ok(Response::Hint {
            mv,
            chance,
            others: lines.collect(),
        })
    }

    fn get_position(&mut self, client: Client, turn: u32) -> Result<Response, String> {
        let view = match &mut self.session {
            Session::Idle => return Err(no_game()),
            Session::Solo { game, setup } => game.position(setup.human, turn)?,
            Session::Room(room) => {
                if let Some((from, shown)) = room.watches_from(client) {
                    let game = room.game.as_mut().ok_or_else(not_started)?;
                    game.watched_position(from, shown, turn)?
                } else {
                    let color = room.color_of(client)?;
                    room.game.as_mut().ok_or_else(not_started)?.position(color, turn)?
                }
            }
        };
        Ok(Response::Position { turn, view })
    }

    /// `GetPosition` with `eyes` (roadmap 64): what that player saw, once the game is over.
    fn position_through(&mut self, client: Client, turn: u32, eyes: Color) -> Result<Response, String> {
        let (game, asker) = match &mut self.session {
            Session::Idle => return Err(no_game()),
            Session::Solo { game, setup } => (game.as_mut(), Some(setup.human)),
            Session::Room(room) => {
                let asker = match room.watches_from(client) {
                    Some(_) => None,
                    None => Some(room.color_of(client)?),
                };
                (room.game.as_deref_mut().ok_or_else(not_started)?, asker)
            }
        };
        Ok(Response::Position {
            turn,
            view: game.position_through(eyes, asker, turn)?,
        })
    }

    fn get_view(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        match &mut self.session {
            Session::Idle => Err(no_game()),
            Session::Solo { game, setup } => {
                if game.check_flag(now) {
                    // With more than two players the others play on.
                    game.play_bots(self.now.as_ref());
                    setup.seat_next(game);
                }
                Ok(Response::View {
                    game: game.snapshot(setup.human, now),
                })
            }
            Session::Room(room) => {
                let watches = room.watchers.of(client).is_some();
                if !watches {
                    room.person_of(client)?;
                }
                let game = room.game.as_mut().ok_or_else(not_started)?;
                if game.check_flag(now) {
                    game.play_bots(self.now.as_ref());
                    room.tell_others(client, now, events);
                }
                Ok(Response::View {
                    game: match room.watchers.of(client) {
                        Some(watcher) => room.watched(watcher, now)?,
                        None => room.snapshot(room.color_of(client)?, now)?,
                    },
                })
            }
        }
    }

    fn saves_dir(&self) -> Result<PathBuf, String> {
        self.saves
            .clone()
            .ok_or_else(|| "saving is not available: the host was started without a save folder".to_string())
    }

    /// `ListSaves`: the saved games, and the unfinished one the host keeps by itself.
    fn saves(&self) -> Result<Response, String> {
        let dir = self.saves_dir()?;
        Ok(Response::Saves {
            saves: saves::list(&dir, |file, save| self.save_info(file, &save))?,
            current: saves::current(&dir).map(|save| self.save_info(saves::AUTOSAVE, &save)),
        })
    }

    /// What the UI is told of `save`, with the name its variant has now.
    fn save_info(&self, file: &str, save: &saves::SaveFile) -> SaveInfo {
        let catalog = self.catalog.as_ref().ok();
        {
            let variant = catalog.and_then(|catalog| catalog.variant(&save.variant));
            let composed = || {
                let (catalog, mode, board) = (catalog?, save.mode.as_deref()?, save.board.as_deref()?);
                let board = catalog.board(board)?;
                Some(catalog.mode(mode).ok()?.title_on(board, catalog.variant(&board.base)))
            };
            let (variant_name, variant_name_en) = variant
                .map(|variant| (variant.name.clone(), variant.name_en.clone()))
                .or_else(composed)
                .unwrap_or_else(|| (save.variant.clone(), String::new()));
            SaveInfo {
                variant_name,
                variant_name_en,
                ..described(file, save)
            }
        }
    }

    fn save_game(&mut self, name: &str) -> Result<Response, String> {
        if self.quest.is_fought() {
            return Err("a battle of a run is kept with the run: it is not saved as a game of its own".to_string());
        }
        let dir = self.saves_dir()?;
        let save = self.written(name)?;
        let file = saves::write(&dir, &save)?;
        let (name, name_en) = match &self.session {
            Session::Solo { game, .. } => (game.variant.name.clone(), game.variant.name_en.clone()),
            _ => self
                .room()?
                .game
                .as_ref()
                .map(|game| (game.variant.name.clone(), game.variant.name_en.clone()))
                .unwrap_or_default(),
        };
        Ok(Response::Saved {
            save: SaveInfo {
                variant_name: name,
                variant_name_en: name_en,
                ..described(&file, &save)
            },
        })
    }

    /// The game going on as a save called `name`, or as its variant is without one.
    fn written(&mut self, name: &str) -> Result<saves::SaveFile, String> {
        let now = self.now();
        let from_room;
        let (game, setup, room) = match &mut self.session {
            Session::Idle => return Err(no_game()),
            Session::Solo { game, setup } => (game, &**setup, None),
            // Asked for by the creator, whose computer holds the whole game anyway.
            Session::Room(room) => {
                let (setup, people) = room.setup()?;
                from_room = setup;
                (room.game.as_mut().ok_or_else(not_started)?, &from_room, Some(people))
            }
        };
        game.check_flag(now);
        let clock = game.clock().map(|clock| {
            let view = clock.view(game.state.to_move, now);
            saves::SavedClock::new(view.control, view.left_ms, view.periods)
        });
        let name = saves::clamp_name(name);
        Ok(saves::SaveFile {
            format: saves::FORMAT.to_string(),
            version: saves::VERSION,
            name: if name.is_empty() {
                game.variant.name.clone()
            } else {
                name
            },
            saved_at: saves::now_seconds(),
            variant: setup.variant.clone(),
            mode: setup.mode.clone(),
            board: setup.board.clone(),
            human: setup.human,
            people: if setup.people.len() > 1 {
                setup.people.clone()
            } else {
                Vec::new()
            },
            watched: setup.people.is_empty(),
            // Empty when every seat is a person's.
            bot: if setup.people.len() < game.variant.players().len() {
                setup.bot.clone()
            } else {
                String::new()
            },
            level: setup.level,
            bots: setup.bots.clone(),
            seed: setup.seed,
            deal: setup.deal,
            prepared: setup.prepared.clone(),
            fen: setup.fen.clone(),
            series: setup.series.clone(),
            clock,
            moves: game.log().iter().map(ToString::to_string).collect(),
            outcome: game.state.outcome,
            room,
        })
    }

    fn load_game(&mut self, file: &str, events: &mut Events) -> Result<Response, String> {
        let dir = self.saves_dir()?;
        let save = saves::read(&dir, file)?;
        if save.room.is_some() && save.outcome.is_none() {
            return Err(format!(
                "the saved game '{file}' was played in a room: it goes on in a room, with ResumeRoom"
            ));
        }
        let mut setup = Setup {
            variant: save.variant.clone(),
            mode: save.mode.clone(),
            board: save.board.clone(),
            human: save.human,
            people: save.people(),
            bot: save.bot.clone(),
            level: save.level,
            bots: save.bots.clone(),
            seed: save.seed,
            deal: save.deal,
            fen: save.fen.clone(),
            prepared: save.choices(),
            series: save.series.clone(),
        };
        let mut game = self
            .solo_game(&mut setup, save.clock.as_ref().map(|clock| clock.control))
            .map_err(|error| format!("the saved game '{file}' cannot be loaded: {error}"))?;
        let now = self.now();
        replay_save(&mut game, &save, now).map_err(|error| format!("the saved game '{file}' {error}"))?;
        // Saves of version 1 did not write down who left the game: the outcome tells.
        if !game.is_over()
            && let Some(Outcome::Win { winner, reason }) = save.outcome
        {
            match reason {
                WinReason::Resignation => game
                    .state
                    .resign(&game.variant, winner.opposite())
                    .map_err(|error| error.to_string())?,
                WinReason::Timeout => game
                    .state
                    .time_out(&game.variant, winner.opposite())
                    .map_err(|error| error.to_string())?,
                // A game of more than two: the person resigned, or was out, and the bots left
                // were ranked. Resigning fails when the person was already out.
                WinReason::Adjudicated => {
                    let _ = game.state.resign(&game.variant, setup.human);
                    game.end_without_people(now);
                }
                WinReason::RoyalCaptured
                | WinReason::Checkmate
                | WinReason::Goal
                | WinReason::Stalemate
                | WinReason::Extinction
                | WinReason::GroupLost
                | WinReason::AllCaptured
                | WinReason::GaveAway
                | WinReason::Checks
                | WinReason::Points
                | WinReason::PerpetualCheck
                | WinReason::PerpetualChase
                | WinReason::BareKing => {}
            }
        }
        if !game.is_over()
            && let Some(Outcome::Draw {
                reason: DrawReason::Agreement,
            }) = save.outcome
        {
            game.state
                .agree_draw(&game.variant)
                .map_err(|error| error.to_string())?;
        }
        restore_clock(&mut game, &save, now)?;
        game.play_bots(self.now.as_ref());
        setup.seat_next(&game);
        let info = notation::info(&game.variant);
        let snapshot = game.snapshot(setup.human, self.now());
        self.replace_session(
            Session::Solo {
                game: Box::new(game),
                setup: Box::new(setup),
            },
            events,
        );
        // Playing the unfinished game on: it stays the one that is kept.
        self.kept = file == saves::AUTOSAVE;
        Ok(Response::Game { info, game: snapshot })
    }

    /// Opens a room for the people of a game saved in one, to play it on (roadmap 35). The saved
    /// game is replayed at once, so that one that does not is refused before anybody is invited.
    fn resume_room(&mut self, file: &str, name: &str, events: &mut Events) -> Result<Response, String> {
        let dir = self.saves_dir()?;
        let save = saves::read(&dir, file)?;
        let refuse = |error: String| format!("the saved game '{file}' cannot be loaded: {error}");
        let Some(people) = save.room.clone() else {
            return Err(format!(
                "the saved game '{file}' was played on this computer: load it with LoadGame"
            ));
        };
        if save.outcome.is_some() {
            return Err(format!(
                "the saved game '{file}' is over: load it with LoadGame to look at it"
            ));
        }
        let source = Source {
            mode: save.mode.clone(),
            board: save.board.clone(),
            seed: save.seed,
            deal: save.deal,
            prepared: save.choices(),
        };
        let (variant, start) = self
            .resolve_game(
                &save.variant,
                source.mode.as_deref(),
                source.board.as_deref(),
                source.seed,
                &source.prepared,
            )
            .map_err(refuse)?;
        if !variant.plays(save.human) {
            return Err(refuse(format!("{} does not play in '{}'", save.human, variant.id)));
        }
        // The games after this one give the pieces away anew, for the colours of then.
        let whole = if source.prepared.handicap.is_empty() {
            variant.clone()
        } else {
            let whole = Choices {
                handicap: Vec::new(),
                ..source.prepared.clone()
            };
            self.resolve_game(
                &save.variant,
                source.mode.as_deref(),
                source.board.as_deref(),
                source.seed,
                &whole,
            )
            .map_err(refuse)?
            .0
        };
        if let Some(odds) = &people.odds {
            check_room_odds(odds, &whole, save.clock.as_ref().map(|clock| &clock.control)).map_err(refuse)?;
        }
        if let Some(series) = &save.series {
            series.check(&variant).map_err(refuse)?;
        }
        if let Some(clock) = &save.clock {
            clock::validate(&clock.control).map_err(refuse)?;
        }
        let bot_seeds = Rng::new(self.random_u64());
        // A game without bots names none.
        let (bot, level) = if chess_brain::create_level(&save.bot, 0, save.level).is_some() && save.level <= LEVELS {
            (save.bot.clone(), save.level)
        } else {
            (ROOM_BOT.to_string(), ROOM_BOT_LEVEL)
        };
        let mut room = Room {
            whole,
            odds: people.odds.clone(),
            start,
            clock: save.clock.as_ref().map(|clock| clock.control),
            creator_color: save.human,
            creator_name: player_name(name),
            guests: (1..variant.players().len()).map(|_| None).collect(),
            variant,
            game: None,
            rematch: Vec::new(),
            bot,
            level,
            bot_seeds,
            game_seeds: Vec::new(),
            series: save.series.clone(),
            said: Vec::new(),
            draft: None,
            creator_army: Vec::new(),
            creator_armed: false,
            creator_shows: false,
            watchers: Watchers::default(),
            source,
            resumed: None,
        };
        let mut trial = room.new_game();
        replay_save(&mut trial, &save, self.now()).map_err(refuse)?;
        restore_clock(&mut trial, &save, self.now()).map_err(refuse)?;
        let mut names: Vec<Option<String>> = (1..=room.guests.len())
            .map(|person| {
                let color = room.color_at(person);
                let guest = people.guests.iter().find(|guest| guest.color == color)?;
                trial
                    .state
                    .in_game(&trial.variant, color)
                    .then(|| player_name(&guest.name))
            })
            .collect();
        while names.last().is_some_and(Option::is_none) {
            names.pop();
        }
        if names.is_empty() || trial.is_over() {
            return Err(format!("the saved game '{file}' has no guest left to play it on with"));
        }
        room.guests.truncate(names.len());
        room.rematch = vec![false; names.len() + 1];
        room.resumed = Some(Resumed {
            save: Box::new(save),
            names,
        });
        let view = room.view(0);
        self.replace_session(Session::Room(Box::new(room)), events);
        Ok(Response::Room { room: view })
    }

    /// Lets the bots of the room's game move while it is their turn.
    fn play_room_bots(&mut self) {
        if let Session::Room(room) = &mut self.session
            && let Some(game) = &mut room.game
        {
            game.play_bots(self.now.as_ref());
        }
    }

    fn room(&mut self) -> Result<&mut Room, String> {
        match &mut self.session {
            Session::Room(room) => Ok(room),
            _ => Err("no room is open".to_string()),
        }
    }

    /// The data and the open room, borrowed together.
    fn catalog_and_room(&mut self) -> Result<(&Catalog, &mut Room), String> {
        let catalog = self
            .catalog
            .as_ref()
            .map_err(|reason| format!("game data is not available: {reason}"))?;
        match &mut self.session {
            Session::Room(room) => Ok((catalog, room)),
            _ => Err("no room is open".to_string()),
        }
    }

    /// A match starts in the room: at once, or once its bans are done and everybody confirmed an
    /// army (roadmap 31). Whether its first game started; if not, everybody but `client` is told
    /// how the room stands.
    fn open_match(&mut self, client: Client, events: &mut Events) -> Result<bool, String> {
        let room = self.room()?;
        if room.draft.is_none() {
            self.start_game(client, events)?;
            return Ok(true);
        }
        room.restart_draft();
        self.bot_bans()?;
        if self.try_start(client, events)? {
            return Ok(true);
        }
        self.room()?.tell_room(Some(client), events);
        Ok(false)
    }

    /// The bots of the room ban on their turns.
    fn bot_bans(&mut self) -> Result<(), String> {
        let (catalog, room) = self.catalog_and_room()?;
        let players = room.variant.players();
        loop {
            let Some(draft) = &room.draft else {
                return Ok(());
            };
            let Some(color) = draft.banning(players) else {
                return Ok(());
            };
            if room.person_at(color).is_some() {
                return Ok(());
            }
            let seed = u32::try_from(room.bot_seeds.next_u64() & u64::from(u32::MAX)).unwrap_or_default();
            let piece = prepare::ban(
                catalog,
                &draft.mode,
                &draft.board,
                Some(draft.budget),
                &draft.bans(),
                seed,
            )?;
            if let Some(draft) = &mut room.draft {
                draft.turns.push(piece);
            }
        }
    }

    /// Starts the room's game once its bans are done and everybody confirmed an army. Armies that
    /// cannot start together (a king to be taken at once) are refused: everybody confirms again.
    fn try_start(&mut self, client: Client, events: &mut Events) -> Result<bool, String> {
        let (catalog, room) = self.catalog_and_room()?;
        let Some(draft) = &room.draft else {
            return Ok(false);
        };
        let players = room.variant.players();
        if !draft.drafting || draft.banning(players).is_some() || !room.all_armed() {
            return Ok(false);
        }
        let prepare = draft.preparation(players, &room.creator_army, |color| room.army_at(color));
        let seed = u64::from(draft.seed);
        let composed =
            prepare::settle(catalog, &draft.mode, &draft.board, draft.seed, &prepare, false).and_then(|choices| {
                let variant = if choices.is_empty() {
                    catalog.compose(&draft.mode, &draft.board, seed)
                } else {
                    catalog.compose_with(&draft.mode, &draft.board, seed, &choices)
                };
                Ok((variant?, choices))
            });
        match composed {
            Ok((variant, choices)) => {
                room.whole = variant.clone();
                room.variant = variant;
                room.source.prepared = choices;
                room.start = None;
                if let Some(draft) = &mut room.draft {
                    draft.drafting = false;
                    draft.problem = None;
                }
                self.start_game(client, events)?;
                Ok(true)
            }
            Err(problem) => {
                room.unarm();
                if let Some(draft) = &mut room.draft {
                    draft.problem = Some(problem);
                }
                Ok(false)
            }
        }
    }

    /// The army `client` plays in the coming match (roadmap 31), once the bans are done.
    fn bring_army(&mut self, client: Client, army: Vec<ArmySlot>, events: &mut Events) -> Result<Response, String> {
        let (catalog, room) = self.catalog_and_room()?;
        let person = room.person_of(client)?;
        let draft = room
            .draft
            .as_ref()
            .ok_or_else(|| "this room chooses no armies".to_string())?;
        if person > 0 && !draft.own_armies {
            return Err("in this room the guests play the creator's army".to_string());
        }
        if !draft.drafting {
            return Err("armies are brought before a match, once everybody is here".to_string());
        }
        if draft.banning(room.variant.players()).is_some() {
            return Err("the bans are not done yet".to_string());
        }
        prepare::check_army(
            catalog,
            &draft.mode,
            &draft.board,
            Some(draft.budget),
            &draft.bans(),
            &army,
        )?;
        match person.checked_sub(1) {
            None => {
                room.creator_army = army;
                room.creator_armed = true;
            }
            Some(seat) => {
                if let Some(guest) = room.guests[seat].as_mut() {
                    guest.army = army;
                    guest.armed = true;
                }
            }
        }
        self.after_draft_step(client, person, events)
    }

    /// `client` bans a piece, or lets the turn go, on their turn of the ban phase (roadmap 31).
    fn room_ban(&mut self, client: Client, piece: Option<String>, events: &mut Events) -> Result<Response, String> {
        let (catalog, room) = self.catalog_and_room()?;
        let person = room.person_of(client)?;
        let color = room.color_at(person);
        let players = room.variant.players();
        let draft = room
            .draft
            .as_mut()
            .ok_or_else(|| "nobody bans pieces in this room".to_string())?;
        match draft.banning(players) {
            None => return Err("nobody bans now".to_string()),
            Some(turn) if turn != color => return Err("it is not your turn to ban".to_string()),
            Some(_) => {}
        }
        if let Some(piece) = &piece {
            prepare::check_ban(
                catalog,
                &draft.mode,
                &draft.board,
                Some(draft.budget),
                &draft.bans(),
                piece,
            )?;
        }
        draft.turns.push(piece);
        self.bot_bans()?;
        self.after_draft_step(client, person, events)
    }

    /// After a ban or an army: the game starts when everything is chosen; until then everybody is
    /// told how far the room is.
    fn after_draft_step(&mut self, client: Client, person: usize, events: &mut Events) -> Result<Response, String> {
        if self.try_start(client, events)? {
            let now = self.now();
            let room = self.room()?;
            events.push((
                client,
                Event::Room {
                    room: room.view(person),
                },
            ));
            return Ok(Response::Game {
                info: notation::info(&room.variant),
                game: room.snapshot(room.color_at(person), now)?,
            });
        }
        let room = self.room()?;
        room.tell_room(Some(client), events);
        Ok(Response::Room {
            room: room.view(person),
        })
    }

    /// A guest takes a free seat. The game starts at once when it was the last one; until then the
    /// guest waits, and everybody is told who is here.
    fn join_room(&mut self, client: Client, name: &str, events: &mut Events) -> Result<Response, String> {
        let Client::Peer(peer) = client else {
            return Err("only a guest can join a room".to_string());
        };
        let token = format!("{:016x}{:016x}", self.random_u64(), self.random_u64());
        let room = self.room()?;
        if room.seated(client).is_some() {
            return Err("you are already in this room".to_string());
        }
        let Some(seat) = room.seat_for(name) else {
            return Err("the room is full".to_string());
        };
        if room.game.as_ref().is_some_and(|game| !game.is_over()) {
            return Err("a game is being played in this room: try again when it is over".to_string());
        }
        // Whoever was here before took the match with them.
        if room.resumed.is_none() {
            room.restart_series();
        }
        room.guests[seat] = Some(Guest {
            name: player_name(name),
            token: token.clone(),
            peer: Some(peer),
            army: Vec::new(),
            armed: false,
            shows: false,
        });
        // Somebody who watched so far sits down.
        room.watchers.remove(client);
        let person = seat + 1;
        let started = if room.free_seats().is_empty() {
            self.open_match(client, events)?
        } else {
            room.tell_room(Some(client), events);
            false
        };
        let now = self.now();
        let room = self.room()?;
        Ok(Response::Joined {
            token,
            room: Box::new(room.view(person)),
            info: notation::info(&room.variant),
            game: if started {
                Some(room.snapshot(room.color_at(person), now)?)
            } else {
                None
            },
        })
    }

    /// Starts a game with the people in the room and tells everybody but `client`, who gets it in
    /// the reply.
    fn start_game(&mut self, client: Client, events: &mut Events) -> Result<(), String> {
        let now = self.now();
        self.room()?.start_game(now)?;
        self.play_room_bots();
        let now = self.now();
        let room = self.room()?;
        let info = notation::info(&room.variant);
        for (person, other) in room.others(client) {
            events.push((
                other,
                Event::Game {
                    info: Box::new(info.clone()),
                    game: room.snapshot(room.color_at(person), now)?,
                },
            ));
        }
        for (watcher, other) in room.watchers.here() {
            events.push((
                other,
                Event::Game {
                    info: Box::new(info.clone()),
                    game: room.watched(watcher, now)?,
                },
            ));
        }
        room.tell_room(Some(client), events);
        Ok(())
    }

    /// The creator starts the game with the guests that are here; the other guest seats become
    /// bots (roadmap 24).
    fn start_room(&mut self, events: &mut Events) -> Result<Response, String> {
        let room = self.room()?;
        if room.game.as_ref().is_some_and(|game| !game.is_over()) {
            return Err("the game is not over yet".to_string());
        }
        if room.guests.iter().all(Option::is_none) {
            return Err("there is nobody to play against".to_string());
        }
        if room.game.is_some() {
            room.creator_color = room.variant.next_player(room.creator_color);
        }
        // In a saved game everybody keeps their colour: a bot sits in for whoever does not come.
        if room.resumed.is_none() {
            room.guests.retain(Option::is_some);
            room.restart_series();
        }
        let started = self.open_match(Client::Local, events)?;
        let now = self.now();
        let room = self.room()?;
        if !started {
            return Ok(Response::Room { room: room.view(0) });
        }
        events.push((Client::Local, Event::Room { room: room.view(0) }));
        Ok(Response::Game {
            info: notation::info(&room.variant),
            game: room.snapshot(room.creator_color, now)?,
        })
    }

    fn reconnect(&mut self, client: Client, token: &str, events: &mut Events) -> Result<Response, String> {
        let Client::Peer(peer) = client else {
            return Err("only a guest can reconnect".to_string());
        };
        if let Some(watching) = self.watch_again(client, token, events) {
            return Ok(watching);
        }
        let now = self.now();
        let Session::Room(room) = &mut self.session else {
            return Err("no room is open".to_string());
        };
        let person = room
            .guests
            .iter()
            .position(|guest| guest.as_ref().is_some_and(|guest| guest.token == token))
            .ok_or_else(|| "this seat is not yours any more".to_string())?
            + 1;
        room.set_connection(person, Some(peer), now);
        if let Some(game) = &mut room.game
            && game.check_flag(now)
        {
            game.play_bots(self.now.as_ref());
            room.tell_others(client, now, events);
        } else {
            room.tell_clocks(Some(client), now, events);
        }
        room.tell_room(Some(client), events);
        Ok(Response::Joined {
            token: token.to_string(),
            room: Box::new(room.view(person)),
            info: notation::info(&room.variant),
            game: match room.game {
                Some(_) => Some(room.snapshot(room.color_at(person), now)?),
                None => None,
            },
        })
    }

    /// The second game of a match on this computer (roadmap 27): the same players with the colours
    /// swapped.
    fn next_game(&mut self, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        let (game, setup) = self.solo("the next game of a match")?;
        if !game.is_over() {
            return Err("the game is not over yet".to_string());
        }
        let series = setup
            .series
            .as_ref()
            .ok_or_else(|| "this game is not part of a match: send NewGame for another one".to_string())?
            .next(game.state.match_points(&game.variant))
            .ok_or_else(|| "the match is over: send NewGame for another one".to_string())?;
        let control = game.clock().map(|clock| clock.view(game.state.to_move, now).control);
        let mut setup = setup.clone();
        setup.swap_colors();
        setup.series = Some(series);
        let mut game = self.solo_game(&mut setup, control)?;
        game.play_bots(self.now.as_ref());
        if setup.people.len() > 1 {
            setup.seat_mover(&game);
        }
        let info = notation::info(&game.variant);
        let snapshot = game.snapshot(setup.human, self.now());
        self.replace_session(
            Session::Solo {
                game: Box::new(game),
                setup: Box::new(setup),
            },
            events,
        );
        Ok(Response::Game { info, game: snapshot })
    }

    fn rematch(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        if self.quest.is_fought() {
            return Err("a battle of a run is not played again: the run says what comes next".to_string());
        }
        if let Session::Solo { .. } = self.session {
            return self.next_game(events);
        }
        let room = self.room()?;
        let person = room.person_of(client)?;
        if room.guests.iter().any(Option::is_none) {
            return Err("there is nobody to play against".to_string());
        }
        if room.game.as_ref().is_some_and(|game| !game.is_over()) {
            return Err("the game is not over yet".to_string());
        }
        room.rematch[person] = true;
        if room.rematch.iter().all(|asked| *asked) {
            let same_match = room.advance_series();
            // Everybody one colour further; with two players the colours are swapped.
            room.creator_color = room.variant.next_player(room.creator_color);
            // The second game of a match keeps its bans and armies.
            let started = if same_match {
                self.start_game(client, events)?;
                true
            } else {
                self.open_match(client, events)?
            };
            let now = self.now();
            let room = self.room()?;
            if !started {
                return Ok(Response::Room {
                    room: room.view(person),
                });
            }
            events.push((
                client,
                Event::Room {
                    room: room.view(person),
                },
            ));
            return Ok(Response::Game {
                info: notation::info(&room.variant),
                game: room.snapshot(room.color_at(person), now)?,
            });
        }
        room.tell_room(Some(client), events);
        Ok(Response::Room {
            room: room.view(person),
        })
    }

    fn leave_room(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let Session::Room(room) = &mut self.session else {
            return match client {
                Client::Local => Ok(Response::Done),
                Client::Peer(_) => Err("no room is open".to_string()),
            };
        };
        if room.watchers.remove(client) {
            room.tell_room(None, events);
            return Ok(Response::Done);
        }
        let person = room.person_of(client)?;
        self.person_leaves(person, events)?;
        if client == Client::Local {
            self.replace_session(Session::Idle, events);
        }
        Ok(Response::Done)
    }

    /// The creator puts the guest who plays `color` out of the room (roadmap 24).
    fn remove_guest(&mut self, color: Color, events: &mut Events) -> Result<Response, String> {
        let room = self.room()?;
        let person = (1..=room.guests.len())
            .find(|&person| room.color_at(person) == color && room.guests[person - 1].is_some())
            .ok_or_else(|| format!("no guest plays {color}"))?;
        let peer = room.guests[person - 1].as_ref().and_then(|guest| guest.peer);
        self.person_leaves(person, events)?;
        if let Some(peer) = peer {
            events.push((
                Client::Peer(peer),
                Event::Closed {
                    reason: "you were put out of the room".to_string(),
                },
            ));
        }
        let room = self.room()?;
        Ok(Response::Room { room: room.view(0) })
    }

    /// `person` leaves the room: a game in progress counts as resigned by them, and a guest's seat
    /// is free again. Everybody else is told.
    fn person_leaves(&mut self, person: usize, events: &mut Events) -> Result<(), String> {
        let now = self.now();
        let Session::Room(room) = &mut self.session else {
            return Err("no room is open".to_string());
        };
        let color = room.color_at(person);
        if let Some(game) = &mut room.game
            && !game.is_over()
        {
            // With more than two players they may be out of it already.
            if game.variant.players().len() == 2 || game.state.in_game(&game.variant, color) {
                game.resign(color, now)?;
                game.play_bots(self.now.as_ref());
            }
            let leaving = match person.checked_sub(1) {
                None => Some(Client::Local),
                Some(seat) => room.guests[seat]
                    .as_ref()
                    .and_then(|guest| guest.peer)
                    .map(Client::Peer),
            };
            for (other, to) in room.everybody() {
                if Some(to) != leaving {
                    let game = room.snapshot(room.color_at(other), now)?;
                    events.push((to, Event::View { game }));
                }
            }
            room.tell_watchers(now, events);
        }
        if let Some(seat) = person.checked_sub(1) {
            room.set_connection(person, None, now);
            room.guests[seat] = None;
            room.rematch.fill(false);
            // The bans start over once the seats are taken again.
            if let Some(draft) = &mut room.draft
                && draft.drafting
            {
                draft.stop();
            }
            room.tell_room(None, events);
        }
        Ok(())
    }
}

impl Room {
    /// The colour of a person: the creator's, then the colours after it in turn order (with two
    /// players the guest has the other side). Where two teams play: the creator's partner, whoever
    /// sits across from the creator, and the partner of that one.
    fn color_at(&self, person: usize) -> Color {
        let creator = self.creator_color;
        if let (Some(partner), Some(rival)) = (self.variant.partner(creator), self.variant.rival(creator)) {
            return match person {
                0 => creator,
                1 => partner,
                2 => rival,
                _ => self.variant.partner(rival).unwrap_or(rival),
            };
        }
        (0..person).fold(self.creator_color, |color, _| self.variant.next_player(color))
    }

    /// 0 for the creator, `i + 1` for the guest seated on `guests[i]`.
    fn person_of(&self, client: Client) -> Result<usize, String> {
        self.seated(client).ok_or_else(|| {
            if self.watchers.of(client).is_some() {
                "you only watch this room".to_string()
            } else {
                "you are not in this room".to_string()
            }
        })
    }

    /// As [`Room::person_of`]; `None` for somebody who has no seat.
    fn seated(&self, client: Client) -> Option<usize> {
        match client {
            Client::Local => Some(0),
            Client::Peer(peer) => self
                .guests
                .iter()
                .position(|guest| guest.as_ref().is_some_and(|guest| guest.peer == Some(peer)))
                .map(|seat| seat + 1),
        }
    }

    fn color_of(&self, client: Client) -> Result<Color, String> {
        Ok(self.color_at(self.person_of(client)?))
    }

    /// Everybody in the room that can be reached, the creator first.
    fn everybody(&self) -> Vec<(usize, Client)> {
        let guests = self.guests.iter().enumerate().filter_map(|(seat, guest)| {
            let peer = guest.as_ref()?.peer?;
            Some((seat + 1, Client::Peer(peer)))
        });
        std::iter::once((0, Client::Local)).chain(guests).collect()
    }

    fn others(&self, client: Client) -> Vec<(usize, Client)> {
        let mut others = self.everybody();
        others.retain(|(_, other)| *other != client);
        others
    }

    /// Works out for the colours of the coming game what one of the two people gives the other: the
    /// pieces left out of the variant, and the times of the clock (roadmap 46).
    fn settle_odds(&mut self) -> Result<(), String> {
        let Some(odds) = &self.odds else {
            return Ok(());
        };
        let giver = self.color_at(usize::from(!odds.creator));
        let squares = left_out(odds, giver);
        self.variant = without(&self.whole, squares)?;
        self.source.prepared.handicap = squares.to_vec();
        if let Some(clock) = &mut self.clock {
            clock.odds = odds.initial_ms.map(|initial_ms| TimeOdds {
                color: giver,
                initial_ms,
            });
        }
        Ok(())
    }

    /// The game of the room starts, or the saved one goes on.
    fn start_game(&mut self, now: u64) -> Result<(), String> {
        if self.resumed.is_none() {
            self.settle_odds()?;
        }
        self.game_seeds = (0..self.variant.players().len())
            .map(|_| self.bot_seeds.next_u64())
            .collect();
        // Another deal for every game: the last one was shown when it was over (roadmap 44).
        if self.variant.facedown && self.resumed.is_none() {
            self.source.deal = Some(u32::try_from(self.bot_seeds.next_u64() >> 32).unwrap_or_default());
        }
        let mut game = self.new_game();
        if let Some(resumed) = &self.resumed {
            replay_save(&mut game, &resumed.save, now)?;
            restore_clock(&mut game, &resumed.save, now)?;
        }
        self.resumed = None;
        self.game = Some(Box::new(game));
        self.rematch = vec![false; self.guests.len() + 1];
        Ok(())
    }

    /// The guest seats somebody can take. In a room for a saved game those are the seats of its
    /// guests who are still in the game.
    fn free_seats(&self) -> Vec<usize> {
        (0..self.guests.len())
            .filter(|&seat| {
                let kept = self
                    .resumed
                    .as_ref()
                    .is_none_or(|resumed| resumed.names[seat].is_some());
                self.guests[seat].is_none() && kept
            })
            .collect()
    }

    /// The seat of somebody called `name` who comes in: their own in a saved game, else the first
    /// free one.
    fn seat_for(&self, name: &str) -> Option<usize> {
        let free = self.free_seats();
        let name = player_name(name).to_lowercase();
        let own = self.resumed.as_ref().and_then(|resumed| {
            free.iter().copied().find(|&seat| {
                resumed.names[seat]
                    .as_ref()
                    .is_some_and(|other| other.to_lowercase() == name)
            })
        });
        own.or_else(|| free.first().copied())
    }

    /// The room's game as one of this computer, and who played it: what its save says.
    fn setup(&self) -> Result<(Setup, saves::SavedRoom), String> {
        let game = self.game.as_ref().ok_or_else(not_started)?;
        let mut people = Vec::new();
        let mut guests = Vec::new();
        for &color in self.variant.players() {
            match game.seat(color) {
                Seat::Local => people.push(color),
                Seat::Remote { name, .. } => {
                    people.push(color);
                    guests.push(saves::SavedGuest {
                        color,
                        name: name.clone(),
                    });
                }
                Seat::Bot { .. } => {}
            }
        }
        let setup = Setup {
            variant: self.variant.id.clone(),
            mode: self.source.mode.clone(),
            board: self.source.board.clone(),
            human: self.creator_color,
            people,
            bot: self.bot.clone(),
            level: self.level,
            bots: Vec::new(),
            seed: self.source.seed,
            deal: self.source.deal,
            fen: None,
            prepared: self.source.prepared.clone(),
            series: self.series.clone(),
        };
        let room = saves::SavedRoom {
            creator: self.creator_name.clone(),
            guests,
            odds: self.odds.clone(),
        };
        Ok((setup, room))
    }

    /// After a game of a match: on to the next one, or to a new match when it was the last.
    /// Whether the match goes on.
    fn advance_series(&mut self) -> bool {
        let Some(series) = &self.series else {
            return false;
        };
        let scored = self
            .game
            .as_ref()
            .map(|game| game.state.match_points(&self.variant))
            .unwrap_or_default();
        let next = series.next(scored);
        let goes_on = next.is_some();
        self.series = Some(next.unwrap_or_else(Series::new));
        goes_on
    }

    /// The person who plays `color`, when a person does (not a bot).
    fn person_at(&self, color: Color) -> Option<usize> {
        (0..=self.guests.len())
            .find(|&person| self.color_at(person) == color && (person == 0 || self.guests[person - 1].is_some()))
    }

    /// The army the person who plays `color` brings; empty for none, and for a bot.
    fn army_at(&self, color: Color) -> Vec<ArmySlot> {
        match self.person_at(color) {
            Some(0) => self.creator_army.clone(),
            Some(person) => self.guests[person - 1]
                .as_ref()
                .map(|guest| guest.army.clone())
                .unwrap_or_default(),
            None => Vec::new(),
        }
    }

    /// Everybody confirmed an army for the coming match.
    fn all_armed(&self) -> bool {
        self.creator_armed && self.guests.iter().flatten().all(|guest| guest.armed)
    }

    /// Everybody who chooses an army confirms it again. Without armies of their own the guests
    /// have nothing to confirm.
    fn unarm(&mut self) {
        let own = self.draft.as_ref().is_some_and(|draft| draft.own_armies);
        self.creator_armed = false;
        for guest in self.guests.iter_mut().flatten() {
            guest.armed = !own;
        }
    }

    /// A new match of a room with armies or bans: its bans are chosen again, and everybody
    /// confirms an army.
    fn restart_draft(&mut self) {
        if let Some(draft) = &mut self.draft {
            draft.restart();
        }
        self.unarm();
        self.rematch.fill(false);
    }

    /// Other people play from now on: their match starts with its first game.
    fn restart_series(&mut self) {
        if self.series.is_some() {
            self.series = Some(Series::new());
        }
    }

    /// The room's current game set up afresh: the same seats, the bots from the same seeds.
    fn new_game(&self) -> Match {
        let mut seats = Vec::with_capacity(self.variant.players().len());
        for (index, &color) in self.variant.players().iter().enumerate() {
            let person = (0..=self.guests.len()).find(|&person| self.color_at(person) == color);
            let guest = person
                .and_then(|person| person.checked_sub(1))
                .and_then(|seat| self.guests[seat].as_ref());
            if person == Some(0) {
                seats.push(Seat::Local);
            } else if let Some(guest) = guest {
                seats.push(Seat::Remote {
                    name: guest.name.clone(),
                    connected: guest.peer.is_some(),
                });
            } else {
                let seed = self.game_seeds.get(index).copied().unwrap_or_default();
                // Checked when the room was opened.
                let brain = chess_brain::create_level(&self.bot, seed, self.level)
                    .unwrap_or_else(|| Box::new(AlphaBetaBrain::new(seed)));
                seats.push(Seat::Bot {
                    mind: Mind::Brain(brain),
                    id: self.bot.clone(),
                    level: chess_brain::has_levels(&self.bot).then_some(self.level),
                });
            }
        }
        let deal = self.source.deal.unwrap_or(self.source.seed);
        let start = self
            .start
            .clone()
            .unwrap_or_else(|| GameState::dealt(&self.variant, u64::from(deal)));
        Match::from_position(self.variant.clone(), start, seats, self.clock)
            .with_local_name(self.creator_name.clone())
            .with_series(self.series.clone())
    }

    /// The guest `person` is on the connection `peer` now, or on none.
    fn set_connection(&mut self, person: usize, peer: Option<u32>, now: u64) {
        let color = self.color_at(person);
        if let Some(guest) = person.checked_sub(1).and_then(|seat| self.guests[seat].as_mut()) {
            guest.peer = peer;
        }
        if let Some(game) = &mut self.game {
            game.set_connected(color, peer.is_some(), now);
        }
    }

    /// Tells everybody but `client` that a clock waits for a connection, or goes on, in a game that
    /// has clocks.
    fn tell_clocks(&self, client: Option<Client>, now: u64, events: &mut Events) {
        let Some(game) = self
            .game
            .as_ref()
            .filter(|game| !game.is_over() && game.clock().is_some())
        else {
            return;
        };
        for (person, other) in self.everybody() {
            if Some(other) != client {
                let game = game.snapshot(self.color_at(person), now);
                events.push((other, Event::View { game }));
            }
        }
        self.tell_watchers(now, events);
    }

    fn snapshot(&self, color: Color, now: u64) -> Result<protocol::Snapshot, String> {
        Ok(self.game.as_ref().ok_or_else(not_started)?.snapshot(color, now))
    }

    /// Sends everybody but `client` the game as it now stands, each their own view of it.
    fn tell_others(&self, client: Client, now: u64, events: &mut Events) {
        for (person, other) in self.others(client) {
            if let Ok(game) = self.snapshot(self.color_at(person), now) {
                events.push((other, Event::View { game }));
            }
        }
        self.tell_watchers(now, events);
    }

    /// Sends everybody but `client` the room as it now stands.
    fn tell_room(&self, client: Option<Client>, events: &mut Events) {
        for (person, to) in self.everybody() {
            if Some(to) != client {
                events.push((
                    to,
                    Event::Room {
                        room: self.view(person),
                    },
                ));
            }
        }
        for (watcher, to) in self.watchers.here() {
            if Some(to) != client {
                events.push((
                    to,
                    Event::Room {
                        room: self.view_of_watcher(watcher),
                    },
                ));
            }
        }
    }

    /// The room as the person `viewer` sees it.
    fn view(&self, viewer: usize) -> RoomView {
        self.described(self.color_at(viewer), Some(viewer), None)
    }

    /// The room for the person `viewer`, who plays `color`, or for the one who watches with the
    /// number `watcher`, from the side of `color`.
    fn described(&self, color: Color, viewer: Option<usize>, watcher: Option<u32>) -> RoomView {
        let drafting = self.draft.as_ref().is_some_and(|draft| draft.drafting);
        let creator = RoomPerson {
            color: self.creator_color,
            name: self.creator_name.clone(),
            you: viewer == Some(0),
            connected: true,
            rematch: self.rematch.first().copied().unwrap_or(false),
            ready: !drafting || self.creator_armed,
            shows: self.creator_shows,
        };
        let guests = self.guests.iter().enumerate().filter_map(|(seat, guest)| {
            let guest = guest.as_ref()?;
            let person = seat + 1;
            Some(RoomPerson {
                color: self.color_at(person),
                name: guest.name.clone(),
                you: viewer == Some(person),
                connected: guest.peer.is_some(),
                rematch: self.rematch.get(person).copied().unwrap_or(false),
                ready: !drafting || guest.armed,
                shows: guest.shows,
            })
        });
        // Nobody sees an army but their own before the game.
        let army = match viewer.map(|viewer| viewer.checked_sub(1)) {
            None => Vec::new(),
            Some(None) => self.creator_army.clone(),
            Some(Some(seat)) => self
                .guests
                .get(seat)
                .and_then(Option::as_ref)
                .map(|guest| guest.army.clone())
                .unwrap_or_default(),
        };
        RoomView {
            variant: self.variant.summary(),
            color,
            watching: viewer.is_none(),
            watchers: self.watchers_listed(watcher),
            clock: self.clock,
            people: std::iter::once(creator).chain(guests).collect(),
            free: u32::try_from(self.free_seats().len()).unwrap_or_default(),
            playing: self.game.is_some(),
            awaits: self
                .resumed
                .iter()
                .flat_map(|resumed| {
                    self.free_seats()
                        .into_iter()
                        .filter_map(|seat| resumed.names[seat].clone())
                })
                .collect(),
            series: self.series.is_some(),
            odds: self.odds.clone(),
            prepare: self
                .draft
                .as_ref()
                .map(|draft| draft.view(self.variant.players(), &army)),
        }
    }
}

/// The squares `odds` leaves empty when the giver plays `color`.
fn left_out(odds: &RoomOdds, color: Color) -> &[Square] {
    if color == Color::White {
        &odds.white
    } else {
        &odds.black
    }
}

/// `variant` with the pieces on `squares` left out.
fn without(variant: &Variant, squares: &[Square]) -> Result<Variant, String> {
    if squares.is_empty() {
        return Ok(variant.clone());
    }
    let variant = variant
        .clone()
        .with_handicap(squares)
        .map_err(|error| error.to_string())?;
    chess_core::check_start(&variant, &GameState::new(&variant), true).map_err(|error| error.to_string())?;
    Ok(variant)
}

/// Whether the people of a room may give each other `odds`: with either colour, as the colours change
/// hands (roadmap 46).
fn check_room_odds(odds: &RoomOdds, variant: &Variant, clock: Option<&TimeControl>) -> Result<(), String> {
    if variant.players().len() != 2 {
        return Err("only two people give each other pieces or time".to_string());
    }
    if odds.white.is_empty() != odds.black.is_empty() {
        return Err("the pieces given away are named for White and for Black: the colours change hands".to_string());
    }
    if odds.white.is_empty() && odds.initial_ms.is_none() {
        return Err("odds give pieces, time or both".to_string());
    }
    for color in [Color::White, Color::Black] {
        let squares = left_out(odds, color);
        let board = variant.initial_board();
        if let Some(square) = squares
            .iter()
            .find(|&&square| !board.contains(square) || board.get(square).is_none_or(|piece| piece.color != color))
        {
            return Err(format!("{color} has no piece on {square} to give away"));
        }
        without(variant, squares)?;
        if let Some(initial_ms) = odds.initial_ms {
            let Some(clock) = clock else {
                return Err("time is only given in a game with a clock".to_string());
            };
            clock::validate(&TimeControl {
                odds: Some(TimeOdds { color, initial_ms }),
                ..*clock
            })?;
        }
    }
    Ok(())
}

/// A variant and the pieces of `board`, all of them shown.
fn preview(variant: &Variant, board: &Board) -> Response {
    Response::Preview {
        info: notation::info(variant),
        cells: board
            .squares()
            .map(|square| match board.get(square) {
                None => ViewCell::Empty,
                // Where all pieces start covered the setup only says which there are (banqi).
                Some(piece) => ViewCell::Piece {
                    color: if variant.covered.is_some() { NOBODY } else { piece.color },
                    kind: variant.kind(variant.covered.unwrap_or(piece.kind)).id.clone(),
                    hidden: false,
                },
            })
            .collect(),
        tiles: board.tiles().to_vec(),
        carried: board
            .pieces()
            .filter(|(_, piece)| !piece.cargo.is_empty())
            .map(|(square, piece)| Carried {
                square,
                pieces: piece.cargo.iter().map(|kind| variant.kind(kind).id.clone()).collect(),
            })
            .collect(),
        facedown: if variant.covered.is_some() {
            board.pieces().map(|(square, _)| square).collect()
        } else if variant.facedown {
            let dealt = variant.players().iter().flat_map(|&color| variant.dealt_squares(color));
            dealt.map(|(square, _)| square).collect()
        } else {
            Vec::new()
        },
    }
}

/// Goes through the moves of `save` in a game that was just set up from it.
fn replay_save(game: &mut Match, save: &saves::SaveFile, now: u64) -> Result<(), String> {
    let arranged = format!("*{ARRANGE_ACTION}");
    if save.moves.first().is_some_and(|first| !first.ends_with(&arranged)) {
        game.skip_arranging();
    }
    for (number, text) in save.moves.iter().enumerate() {
        Entry::parse(text)
            .and_then(|entry| game.replay(&entry, now))
            .map_err(|error| format!("does not replay: move {} ({text}): {error}", number + 1))?;
    }
    Ok(())
}

/// Sets the clocks of a saved game to the times they showed, and starts them.
fn restore_clock(game: &mut Match, save: &saves::SaveFile, now: u64) -> Result<(), String> {
    if let Some(saved) = &save.clock {
        let left = saved.left(game.variant.players().len())?;
        game.set_clock(Clock::with_times(saved.control, &left, &saved.periods));
        game.resume_clock(now);
    }
    Ok(())
}

/// Goes through `log` in a game that was just set up.
fn replay_all(game: &mut Match, log: &[Entry], now: u64) -> Result<(), String> {
    for (number, entry) in log.iter().enumerate() {
        game.replay(entry, now)
            .map_err(|error| format!("the game does not replay: move {} ({entry}): {error}", number + 1))?;
    }
    Ok(())
}

/// What the UI is told of `save` in `file`; its variant has no name but its id.
fn described(file: &str, save: &saves::SaveFile) -> SaveInfo {
    SaveInfo {
        file: file.to_string(),
        name: save.name.clone(),
        variant: save.variant.clone(),
        variant_name: save.variant.clone(),
        variant_name_en: String::new(),
        human: save.human,
        guests: save.guest_names(),
        people: save.people(),
        bot: save.bot.clone(),
        level: save.level,
        ply: saves::plies(&save.moves),
        finished: save.outcome.is_some(),
        saved_at: u32::try_from(save.saved_at).unwrap_or(u32::MAX),
        origin: save.origin(),
    }
}

/// What `prepare` asks for in a game with the files of `catalog`.
fn settle_with(
    catalog: &Catalog,
    mode: Option<&str>,
    board: Option<&str>,
    seed: u32,
    prepare: Option<&Preparation>,
    legacy_starts: bool,
) -> Result<Choices, String> {
    match (prepare, mode, board) {
        (None, _, _) => Ok(Choices::default()),
        // Pieces may be left out of any variant (roadmap 45), and nothing else chosen there.
        (Some(prepare), None, None)
            if !prepare.handicap.is_empty()
                && *prepare
                    == (Preparation {
                        handicap: prepare.handicap.clone(),
                        ..Preparation::default()
                    }) =>
        {
            Ok(Choices {
                handicap: prepare.handicap.clone(),
                ..Choices::default()
            })
        }
        (Some(prepare), Some(mode), Some(board)) => prepare::settle(catalog, mode, board, seed, prepare, legacy_starts),
        _ => Err("bans, armies, positions and maps are for a game of a mode on a board".to_string()),
    }
}

fn no_game() -> String {
    "no game in progress; send NewGame first".to_string()
}

fn not_started() -> String {
    "the game has not started: waiting for an opponent".to_string()
}

/// A player name as shown to the other player: trimmed, without control characters, at most
/// [`MAX_PLAYER_NAME`] characters.
fn player_name(name: &str) -> String {
    one_line(name, MAX_PLAYER_NAME)
}

/// `text` without control characters, at most `most` characters of it.
fn one_line(text: &str, most: usize) -> String {
    text.trim().chars().filter(|c| !c.is_control()).take(most).collect()
}

/// Spreads the 32-bit seed chosen by the UI over 64 bits for the bot.
fn mix_seed(seed: u32) -> u64 {
    Rng::new(u64::from(seed)).next_u64()
}

/// Recovers the request id from a line that is valid JSON but not a valid request. 0 otherwise.
fn salvage_id(line: &str) -> u32 {
    salvage(line, "id").unwrap_or(0)
}

/// Recovers `peer` from a line that is not a valid request, so the error goes back to the guest
/// who sent it.
fn salvage_peer(line: &str) -> Option<u32> {
    salvage(line, "peer")
}

fn salvage(line: &str, field: &str) -> Option<u32> {
    serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|value| value.get(field).and_then(serde_json::Value::as_u64))
        .and_then(|id| u32::try_from(id).ok())
}
