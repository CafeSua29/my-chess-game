//! One game with a seat per player (two, or more in the games of roadmap 15). Each seat is a
//! person at this computer (one, or several since roadmap 24), a bot, or a person in another app
//! (online room). The match owns the full [`GameState`]; what leaves it is a [`Snapshot`] made for
//! one colour, built from [`view_for`].

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use chess_brain::position::PositionError;
use chess_brain::search::Limits;
use chess_brain::seer::Seer;
use chess_brain::{AlphaBetaBrain, Brain, Call, lookout, partner, without_items};
use chess_core::{
    ARRANGE_ACTION, COLORS, Color, GameState, Move, Obstacle, Outcome, PlayerView, Square, Variant, WinReason,
    revealed_view, view_for, watched_view,
};

use crate::analysis::{self, Analyst, Sandbox};
use crate::clock::Clock;
use crate::engines::Engines;
use crate::notation::{Step, describe};
use crate::protocol::{
    MoveRecord, OfferInfo, PartnerCall, PartnerCalls, PlayerInfo, Response, SandboxView, Snapshot, TimeControl,
    TurnAnalysis, TurnMark, Verdict, WrittenMove,
};
use crate::series::Series;

/// The steps of a turn in the Vietnamese way of xiangqi, when each of them has one.
fn traditional(steps: &[Step]) -> Option<String> {
    let steps: Option<Vec<&str>> = steps.iter().map(|step| step.traditional.as_deref()).collect();
    steps.filter(|steps| !steps.is_empty()).map(|steps| steps.join(" → "))
}

/// The error of a view the host made itself and could not read back: never expected.
fn unreadable(error: PositionError) -> String {
    format!("the view cannot be read: {error:?}")
}

/// Who plays one side.
pub enum Seat {
    /// A person at this computer.
    Local,
    Bot {
        mind: Mind,
        id: String,
        /// Shown only for bots that have levels.
        level: Option<u32>,
    },
    /// A guest of an online room.
    Remote { name: String, connected: bool },
}

/// What decides the moves of a bot.
pub enum Mind {
    /// An ordinary bot: it sees what its side sees.
    Brain(Box<dyn Brain>),
    /// The hidden level "Unfair": it sees the whole game. Only for a game against the person at
    /// this computer (see `chess_brain::seer`).
    Seer(Box<dyn Seer>),
}

/// One turn of the move list: the steps of one side until the other side's turn.
struct Turn {
    color: Color,
    steps: Vec<Step>,
    /// The side is still in the middle of this turn (a piece may move again).
    open: bool,
    /// How many entries the log had once this turn (so far) was played.
    log_end: usize,
}

/// A turn as the analysis weighs it: the log around it, and the scores for who played it.
struct Weighed {
    begin: usize,
    end: usize,
    color: Color,
    before: i32,
    after: i32,
    /// The move the analyst prefers at its start.
    best: Option<Move>,
    verdict: Verdict,
}

/// One thing that happened in a game. Going through the log from the start gives the game again;
/// saved games are written this way too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A move of the side to move.
    Move(Move),
    /// A player gave up. With more than two players the game goes on without them.
    Resign(Color),
    /// A player's time ran out, the same way.
    TimeOut(Color),
}

const RESIGN: &str = "resign:";
const TIMEOUT: &str = "timeout:";

impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Entry::Move(mv) => mv.fmt(f),
            Entry::Resign(color) => write!(f, "{RESIGN}{color}"),
            Entry::TimeOut(color) => write!(f, "{TIMEOUT}{color}"),
        }
    }
}

impl Entry {
    /// Reads what `Display` writes: a move ("e2e4"), "resign:White" or "timeout:Red".
    pub fn parse(text: &str) -> Result<Entry, String> {
        let color = |name: &str| {
            COLORS
                .iter()
                .copied()
                .find(|color| color.name() == name)
                .ok_or_else(|| format!("'{name}' is not a colour"))
        };
        if let Some(name) = text.strip_prefix(RESIGN) {
            return Ok(Entry::Resign(color(name)?));
        }
        if let Some(name) = text.strip_prefix(TIMEOUT) {
            return Ok(Entry::TimeOut(color(name)?));
        }
        Move::parse(text).map(Entry::Move).map_err(|error| error.to_string())
    }

    /// Carries the entry out on `state`.
    fn apply(&self, variant: &Variant, state: &mut GameState) -> Result<(), String> {
        match self {
            Entry::Move(mv) => state.apply(variant, mv).map(|_| ()),
            Entry::Resign(color) => state.resign(variant, *color),
            Entry::TimeOut(color) => state.time_out(variant, *color),
        }
        .map_err(|error| error.to_string())
    }

    /// The way a side set its pieces out before the game, if that is what it did (roadmap 26).
    fn lineup(&self) -> Option<&str> {
        match self {
            Entry::Move(mv) if mv.action.as_deref() == Some(ARRANGE_ACTION) => mv.promotion.as_deref(),
            _ => None,
        }
    }

    /// The player who left the game, if that is what happened.
    fn leaver(&self) -> Option<Color> {
        match self {
            Entry::Move(_) => None,
            Entry::Resign(color) | Entry::TimeOut(color) => Some(*color),
        }
    }
}

/// How long the bot behind `Hint` thinks.
pub const HINT_TIME: Duration = Duration::from_millis(1_000);

/// Most moves `Hint` names beside the best one.
pub const HINT_OTHERS: usize = 2;

/// Every this many log entries the replay of the game for `GetPosition` keeps a copy of the state.
const CHECKPOINT: usize = 32;

/// What became of a draw offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawOffer {
    /// Everybody still in the game agreed: the game is drawn.
    Agreed,
    /// The offer stands until the people who have not answered do.
    Standing,
    /// A bot turned it down at once: the offer is gone.
    Refused,
}

/// What became of a request to take a move back (roadmap 17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakebackAsk {
    /// `asker` had asked first and everybody else agreed: take back `asker`'s last turn.
    Agreed { asker: Color },
    /// The request stands until the others answer.
    Standing,
}

pub struct Match {
    pub variant: Variant,
    pub state: GameState,
    /// One seat per player, in turn order: White's, Black's, then Red's…
    seats: Vec<Seat>,
    /// The name of the local player in an online room; empty against a bot.
    local_name: String,
    clock: Option<Clock>,
    turns: Vec<Turn>,
    /// Everything that happened, in order: for saving, and for going over the game.
    log: Vec<Entry>,
    /// The player whose draw offer stands, and who agreed to it so far.
    draw_offer: Option<(Color, Vec<Color>)>,
    /// The player who asked to take a move back (online room, roadmap 17), and who agreed so far.
    takeback_offer: Option<(Color, Vec<Color>)>,
    /// For each colour: how many of its own turns it had played when it last asked to take back.
    asked_takeback_at: [Option<usize>; 6],
    /// The position the game started from: the variant's, or one given as FEN (roadmap 17).
    start: GameState,
    /// Played on this computer against bots: the analysis is open while the game runs when
    /// nothing in it is hidden (roadmap 17).
    local: bool,
    /// Positions judged for the analysis, by the length of the log: the score for the side
    /// to move, the move the search prefers, and the side to move.
    judged: BTreeMap<usize, (i32, Option<Move>, Color)>,
    /// Who judges them (roadmap 40).
    analyst: Analyst,
    /// With more than two players: the worth of the move at a place of the log to who played it.
    played: BTreeMap<usize, i32>,
    /// The analysis boards open, by player.
    sandboxes: Vec<(Color, Sandbox)>,
    /// For each colour: how many of its own turns it had played when it last offered a draw. It
    /// may offer again once it has played another turn.
    offered_at: [Option<usize>; 6],
    /// States of the game after 0, `CHECKPOINT`, 2 × `CHECKPOINT`… entries, kept as the game is
    /// replayed for `GetPosition`.
    checkpoints: Vec<GameState>,
    /// The match of two games this is a game of (roadmap 27).
    series: Option<Series>,
    /// Only bots play, and somebody watches them (roadmap 45): they play a turn when asked to.
    watched: bool,
    /// What the person of each colour asks its partner for (roadmap 48). It is no part of the game: a
    /// save does not keep it.
    calls: [Call; 6],
    /// What a bot last needed from its partner, with its colour and the length of the log then.
    needs: RefCell<Option<(Color, usize, Call)>>,
}

fn seat_index(color: Color) -> usize {
    color.index()
}

impl Match {
    /// A game that starts from `state`: the start of `variant`, an imported FEN (roadmap 17) or a
    /// position set up by hand (roadmap 28). `seats` has one seat per player of `variant`, in turn
    /// order.
    pub fn from_position(variant: Variant, state: GameState, seats: Vec<Seat>, clock: Option<TimeControl>) -> Match {
        debug_assert_eq!(seats.len(), variant.players().len(), "one seat per player");
        let players = variant.players().len();
        let mut game = Match {
            variant,
            start: state.clone(),
            state,
            seats,
            local_name: String::new(),
            clock: clock.map(|control| Clock::new(control, players)),
            turns: Vec::new(),
            log: Vec::new(),
            draw_offer: None,
            takeback_offer: None,
            asked_takeback_at: [None; 6],
            local: false,
            judged: BTreeMap::new(),
            analyst: Analyst::default(),
            played: BTreeMap::new(),
            sandboxes: Vec::new(),
            offered_at: [None; 6],
            checkpoints: Vec::new(),
            series: None,
            watched: false,
            calls: Default::default(),
            needs: RefCell::new(None),
        };
        game.tell_clock_who_is_away(0);
        game
    }

    /// Starts from the variant's own setup, with nothing to set out first: for games written down
    /// without it (saves from before roadmap 26, a PGN game of another program).
    pub fn skip_arranging(&mut self) {
        if self.state.is_arranging() && self.log.is_empty() {
            self.state = GameState::lined_up(&self.variant);
            self.start = self.state.clone();
            self.checkpoints.clear();
        }
    }

    /// Why the piece of `color` on `from` cannot go to `to`, or has no move at all (roadmap 28).
    /// Only on that player's turn: then the answer rests on the same board as their legal moves.
    pub fn obstacle(&self, color: Color, from: Square, to: Option<Square>) -> Option<Obstacle> {
        if self.state.to_move != color {
            return None;
        }
        self.state.obstacle(&self.variant, from, to)
    }

    /// Roadmap 64: the squares the enemy pieces `color` sees attack, or with `of` where the piece
    /// in sight there can go. From `color`'s view alone, so the fog gives nothing away.
    pub fn threats(&self, color: Color, of: Option<Square>) -> Result<Vec<Square>, String> {
        let view = self.view(color);
        match of {
            Some(from) => lookout::reach(&self.variant, &view, from),
            None => lookout::threats(&self.variant, &view),
        }
        .map_err(unreadable)
    }

    /// Roadmap 64: what `mv` would show, hide and put at risk, from `color`'s view alone.
    pub fn foresee(&self, color: Color, mv: &Move) -> Result<lookout::Foresight, String> {
        let view = self.view(color);
        if !view.legal_moves.contains(mv) {
            return Err(format!("{mv} is not a move {color:?} can play now"));
        }
        lookout::foresee(&self.variant, &view, mv).map_err(unreadable)
    }

    /// The position the game started from, which is no secret.
    pub fn preview_start(&self) -> Response {
        crate::preview(&self.variant, &self.start.board)
    }

    /// Whether the sides set their pieces out in this game before the first move.
    pub fn arranges(&self) -> bool {
        self.start.is_arranging()
    }

    /// How many entries of the log set the pieces out: the game itself starts after them.
    fn opening(&self) -> usize {
        self.log.iter().take_while(|entry| entry.lineup().is_some()).count()
    }

    /// A game against bots on this computer (see `analysis_open`).
    pub fn played_here(mut self) -> Match {
        self.local = true;
        self
    }

    /// Only bots play, and somebody at this computer watches them (roadmap 45).
    pub fn watched_here(mut self, watched: bool) -> Match {
        self.watched = watched;
        self
    }

    pub fn with_local_name(mut self, name: String) -> Match {
        self.local_name = name;
        self
    }

    /// A game of a match (roadmap 27).
    pub fn with_series(mut self, series: Option<Series>) -> Match {
        self.series = series;
        self
    }

    pub fn seat(&self, color: Color) -> &Seat {
        &self.seats[seat_index(color)]
    }

    pub fn seat_mut(&mut self, color: Color) -> &mut Seat {
        &mut self.seats[seat_index(color)]
    }

    pub fn log(&self) -> &[Entry] {
        &self.log
    }

    /// The people (here and in other apps) still in the game, in turn order.
    pub fn people(&self) -> Vec<Color> {
        self.state
            .active_players(&self.variant)
            .into_iter()
            .filter(|&color| !matches!(self.seat(color), Seat::Bot { .. }))
            .collect()
    }

    pub fn clock(&self) -> Option<&Clock> {
        self.clock.as_ref()
    }

    pub fn set_clock(&mut self, clock: Clock) {
        self.clock = Some(clock);
        self.tell_clock_who_is_away(0);
    }

    /// The connection of the guest who plays `color` dropped, or is back: the clock waits for them
    /// while it is their turn ([`crate::clock::MAX_AWAY_MS`]).
    pub fn set_connected(&mut self, color: Color, here: bool, now: u64) {
        if let Seat::Remote { connected, .. } = self.seat_mut(color) {
            *connected = here;
            self.tell_clock_who_is_away(now);
        }
    }

    fn tell_clock_who_is_away(&mut self, now: u64) {
        let to_move = self.state.to_move;
        if let Some(clock) = &mut self.clock {
            for (&color, seat) in self.variant.players().iter().zip(&self.seats) {
                let away = matches!(seat, Seat::Remote { connected: false, .. });
                clock.set_away(color, away, to_move, now);
            }
        }
    }

    pub fn is_over(&self) -> bool {
        self.state.outcome.is_some()
    }

    /// Takes the side to move out on time when its clock has run out: with two players that ends the
    /// game, with more the others go on. True when it did.
    pub fn check_flag(&mut self, now: u64) -> bool {
        let to_move = self.state.to_move;
        let flagged = !self.is_over() && self.clock.as_ref().is_some_and(|clock| clock.flagged(to_move, now));
        if flagged && self.state.time_out(&self.variant, to_move).is_ok() {
            self.log.push(Entry::TimeOut(to_move));
            if let Some(clock) = &mut self.clock {
                clock.out(to_move, now);
            }
            self.after_leaving(to_move, now);
        }
        flagged
    }

    /// Clears up once `color` has left the game (resigned, out of time): what they offered is gone,
    /// an offer that only waited for them is settled, and a game nobody is left to play ends.
    fn after_leaving(&mut self, color: Color, now: u64) {
        if let Some(turn) = self.turns.last_mut()
            && turn.color == color
        {
            turn.open = false;
        }
        self.takeback_offer = None;
        if self.draw_offer.as_ref().is_some_and(|(offerer, _)| *offerer == color) {
            self.draw_offer = None;
        }
        if self.is_over() {
            self.stop_clock(now);
            return;
        }
        if self.draw_offer.is_some() {
            let _ = self.settle_draw(now);
        }
        self.end_without_people(now);
    }

    fn stop_clock(&mut self, now: u64) {
        let to_move = self.state.to_move;
        if let Some(clock) = &mut self.clock {
            clock.stop(to_move, now);
        }
    }

    /// Plays `mv` for `color`. The state is unchanged when the move is refused. A player whose
    /// time has run out loses instead of moving (`Ok`, the outcome says so).
    pub fn play(&mut self, color: Color, mv: &Move, now: u64) -> Result<(), String> {
        if self.check_flag(now) {
            return Ok(());
        }
        if self.is_over() {
            return Err("the game is already over".to_string());
        }
        if self.state.to_move != color {
            return Err("it is not your turn".to_string());
        }
        self.check_paused()?;
        self.apply(mv, now)
    }

    /// The person who plays `color` asks the partner for the kinds of `call` from now on, and for nothing
    /// else (roadmap 48).
    pub fn call_partner(&mut self, color: Color, call: Call) -> Result<(), String> {
        if !self.variant.teams {
            return Err("nobody plays with you in this game".to_string());
        }
        if self.is_over() {
            return Err("the game is already over".to_string());
        }
        let clean = |asked: Vec<String>| -> Result<Vec<String>, String> {
            for id in &asked {
                match self.variant.kind_by_id(id) {
                    None => return Err(format!("there is no piece '{id}' in this game")),
                    Some(kind) if self.variant.kind(kind).royal => {
                        return Err(format!("'{id}' never changes hands"));
                    }
                    Some(_) => {}
                }
            }
            // In one order, each once.
            let kinds = self.variant.kinds().iter().map(|kind| &kind.id);
            Ok(kinds.filter(|id| asked.contains(id)).cloned().collect())
        };
        let call = Call {
            wants: clean(call.wants)?,
            keep: clean(call.keep)?,
        };
        self.calls[color.index()] = call;
        Ok(())
    }

    /// What the players asked for in `other`, a game this one takes the place of.
    pub fn with_calls_of(mut self, other: &Match) -> Match {
        self.calls.clone_from(&other.calls);
        self
    }

    /// Who got a piece they asked for since `before` needs it no more.
    fn answer_calls(&mut self, before: &GameState) {
        for ((call, had), has) in self.calls.iter_mut().zip(&before.hands).zip(&self.state.hands) {
            let kinds = self.variant.kinds().iter().enumerate();
            for (kind, def) in kinds {
                let count = |hand: &[u8]| hand.get(kind).copied().unwrap_or(0);
                if count(has) > count(had) {
                    call.wants.retain(|id| *id != def.id);
                }
            }
        }
    }

    /// What the partner of `color` asks for: a person what they said, a bot what it needs for certain.
    fn asked_of(&self, color: Color) -> Call {
        let Some(partner) = self.variant.partner(color) else {
            return Call::default();
        };
        if !matches!(self.seat(partner), Seat::Bot { .. }) {
            return self.calls[partner.index()].clone();
        }
        let now = self.log.len();
        let mut known = self.needs.borrow_mut();
        if let Some((_, _, call)) = known.as_ref().filter(|(who, at, _)| (*who, *at) == (partner, now)) {
            return call.clone();
        }
        let call = partner::needs(&self.variant, &self.view(partner));
        *known = Some((partner, now, call.clone()));
        call
    }

    /// What `color` and its partner ask each other for, for their eyes only.
    fn calls_of(&self, color: Color) -> Option<PartnerCalls> {
        if !self.variant.teams || self.is_over() || matches!(self.seat(color), Seat::Bot { .. }) {
            return None;
        }
        let told = |call: Call| PartnerCall {
            wants: call.wants,
            keep: call.keep,
        };
        Some(PartnerCalls {
            own: told(self.calls[color.index()].clone()),
            partner: told(self.asked_of(color)),
        })
    }

    /// Applies a move of the side to move and writes it down.
    fn apply(&mut self, mv: &Move, now: u64) -> Result<(), String> {
        let mover = self.state.to_move;
        if self.state.is_arranging() {
            // Not a turn of the game: it is not in the move list and the clocks do not run.
            self.state.apply(&self.variant, mv).map_err(|error| error.to_string())?;
            self.log.push(Entry::Move(mv.clone()));
            if self.draw_offer.as_ref().is_some_and(|(offerer, _)| *offerer != mover) {
                self.draw_offer = None;
            }
            return Ok(());
        }
        let before = self.state.clone();
        let legal = before.legal_moves(&self.variant);
        let seen = view_for(&self.variant, &before, mover);
        let event = self.state.apply(&self.variant, mv).map_err(|error| error.to_string())?;
        self.log.push(Entry::Move(mv.clone()));
        self.answer_calls(&before);
        let step = describe(&self.variant, &before, &legal, &seen, &self.state, &event);
        let turn_over = self.state.to_move != mover || self.state.outcome.is_some();
        let log_end = self.log.len();
        match self.turns.last_mut() {
            Some(turn) if turn.open && turn.color == mover => {
                turn.steps.extend(step);
                turn.open = !turn_over;
                turn.log_end = log_end;
            }
            _ => self.turns.push(Turn {
                color: mover,
                steps: step.into_iter().collect(),
                open: !turn_over,
                log_end,
            }),
        }
        // A move of a player who was offered a draw and did not take it declines the offer.
        if turn_over
            && self
                .draw_offer
                .as_ref()
                .is_some_and(|(offerer, agreed)| *offerer != mover && !agreed.contains(&mover))
        {
            self.draw_offer = None;
        }
        // Any move answers a request to take back: the game went on.
        if turn_over {
            self.takeback_offer = None;
        }
        if let Some(clock) = &mut self.clock {
            if self.state.outcome.is_some() {
                clock.stop(mover, now);
            } else if turn_over && !clock.turn_done(mover, now) {
                // The move came in after the flag fell; the clock decides.
                if self.state.time_out(&self.variant, mover).is_ok() {
                    self.log.push(Entry::TimeOut(mover));
                    if let Some(clock) = &mut self.clock {
                        clock.resume(now);
                    }
                    self.after_leaving(mover, now);
                }
            }
        }
        Ok(())
    }

    /// An error while the game is paused (roadmap 45).
    pub fn check_paused(&self) -> Result<(), String> {
        if self.clock.as_ref().is_some_and(Clock::is_paused) {
            return Err("the game is paused".to_string());
        }
        Ok(())
    }

    /// Stops the clock, or lets it go on (roadmap 45).
    pub fn set_paused(&mut self, paused: bool, now: u64) -> Result<(), String> {
        if self.check_flag(now) || self.is_over() {
            return Err("the game is already over".to_string());
        }
        let to_move = self.state.to_move;
        let clock = self
            .clock
            .as_mut()
            .ok_or_else(|| "there is no clock to stop in this game".to_string())?;
        clock.set_paused(paused, to_move, now);
        Ok(())
    }

    /// Lets the bots move while it is their turn, measuring their time with `now`. Bots that are
    /// watched wait for [`Match::play_bot_turn`].
    pub fn play_bots(&mut self, now: &dyn Fn() -> u64) {
        if !self.watched {
            self.bots_move(now, false);
        }
    }

    /// One turn of a bot (or its choice of how to set the pieces out).
    pub fn play_bot_turn(&mut self, now: &dyn Fn() -> u64) {
        self.bots_move(now, true);
    }

    /// See [`Match::play_bots`]. A brain that fails to produce a legal move plays its first legal move
    /// instead, so the game can never stall on a bot.
    fn bots_move(&mut self, now: &dyn Fn() -> u64, one_turn: bool) {
        let turn = |state: &GameState| (state.to_move, state.ply, state.is_arranging());
        let first = turn(&self.state);
        loop {
            self.end_without_people(now());
            if self.is_over() || (one_turn && turn(&self.state) != first) {
                return;
            }
            let color = self.state.to_move;
            let view = self.seen(&self.state, color);
            // A bot whose partner is a bot sees by itself what that one needs.
            let partner = self.variant.partner(color);
            let call = partner.map(|partner| self.calls[partner.index()].clone());
            let Seat::Bot { mind, .. } = &mut self.seats[seat_index(color)] else {
                return;
            };
            let choice = match mind {
                Mind::Brain(brain) => {
                    if let Some(call) = &call {
                        brain.hear(call);
                    }
                    // No bot knows what an item is good for, but the one that carries some (roadmap 57).
                    if brain.uses_items() {
                        brain.choose_move(&self.variant, &view)
                    } else {
                        brain.choose_move(&self.variant, &without_items(&view))
                    }
                }
                Mind::Seer(seer) => seer.choose_move(&self.variant, &self.state),
            };
            let time = now();
            if self.check_flag(time) {
                continue;
            }
            if choice.is_some_and(|mv| self.apply(&mv, time).is_ok()) {
                continue;
            }
            let fallback_played = view.legal_moves.first().is_some_and(|mv| self.apply(mv, time).is_ok());
            if !fallback_played {
                // Unreachable while movegen and apply agree; resigning keeps the host responsive.
                let _ = self.state.resign(&self.variant, color);
            }
        }
    }

    /// Replays `entry` as part of loading a saved game: bots are told it was their move.
    pub fn replay(&mut self, entry: &Entry, now: u64) -> Result<(), String> {
        let mv = match entry {
            Entry::Move(mv) => mv,
            Entry::Resign(color) | Entry::TimeOut(color) => {
                entry.apply(&self.variant, &mut self.state)?;
                self.log.push(entry.clone());
                self.after_leaving(*color, now);
                return Ok(());
            }
        };
        let color = self.state.to_move;
        if let Seat::Bot {
            mind: Mind::Brain(brain),
            ..
        } = &mut self.seats[seat_index(color)]
        {
            let view = view_for(&self.variant, &self.state, color);
            let view = with_earlier(view, self.series.as_ref());
            let view = if brain.uses_items() { view } else { without_items(&view) };
            brain.observe(&self.variant, &view, mv);
        }
        if self.is_over() {
            return Err("the saved game goes on after its end".to_string());
        }
        self.apply(mv, now)
    }

    pub fn resign(&mut self, color: Color, now: u64) -> Result<(), String> {
        if self.check_flag(now) && (self.is_over() || !self.state.in_game(&self.variant, color)) {
            return Ok(());
        }
        let on_turn = self.state.to_move == color;
        self.state
            .resign(&self.variant, color)
            .map_err(|error| error.to_string())?;
        self.log.push(Entry::Resign(color));
        if on_turn
            && !self.is_over()
            && let Some(clock) = &mut self.clock
        {
            clock.left_on_turn(color, now);
        }
        self.after_leaving(color, now);
        Ok(())
    }

    /// A game of more than two goes on while a person (here or in another app) is still in it;
    /// once only bots are left it is decided on material, instead of the bots playing it out.
    pub fn end_without_people(&mut self, now: u64) {
        if self.is_over() || self.watched || self.variant.players().len() <= 2 {
            return;
        }
        if self.people().is_empty() {
            let _ = self.state.adjudicate(&self.variant, WinReason::Adjudicated);
            self.stop_clock(now);
        }
    }

    /// How many turns `color` has played (the turn in progress counts).
    fn own_turns(&self, color: Color) -> usize {
        self.turns.iter().filter(|turn| turn.color == color).count()
    }

    /// The players still in the game who must agree to a draw `offerer` offers.
    fn draw_partners(&self, offerer: Color) -> Vec<Color> {
        self.state
            .active_players(&self.variant)
            .into_iter()
            .filter(|&color| color != offerer)
            .collect()
    }

    /// `color` offers a draw, or agrees to the one another player made. Every player still in the
    /// game must agree (roadmap 17: more than two too); bots answer at once from what they see,
    /// and one bot saying no ends the offer. One offer per own turn.
    pub fn offer_draw(&mut self, color: Color, now: u64) -> Result<DrawOffer, String> {
        if self.check_flag(now) || self.is_over() {
            return Err("the game is already over".to_string());
        }
        if !self.state.in_game(&self.variant, color) {
            return Err("you are no longer in the game".to_string());
        }
        if let Some((offerer, agreed)) = &mut self.draw_offer {
            if *offerer == color {
                return Err("your draw offer is still waiting for an answer".to_string());
            }
            if agreed.contains(&color) {
                return Err("you already agreed to this draw".to_string());
            }
            agreed.push(color);
            return self.settle_draw(now);
        }
        let turns = self.own_turns(color);
        if self.offered_at[color.index()] == Some(turns) {
            return Err("you already offered a draw: play a move before offering again".to_string());
        }
        self.offered_at[color.index()] = Some(turns);
        let mut agreed = Vec::new();
        for partner in self.draw_partners(color) {
            if matches!(self.seat(partner), Seat::Bot { .. }) {
                if !self.bot_accepts_draw(partner) {
                    return Ok(DrawOffer::Refused);
                }
                agreed.push(partner);
            }
        }
        self.draw_offer = Some((color, agreed));
        self.settle_draw(now)
    }

    /// Draws the game when everybody agreed to the standing offer.
    fn settle_draw(&mut self, now: u64) -> Result<DrawOffer, String> {
        let Some((offerer, agreed)) = &self.draw_offer else {
            return Ok(DrawOffer::Refused);
        };
        if self
            .draw_partners(*offerer)
            .iter()
            .all(|partner| agreed.contains(partner))
        {
            self.agree_draw(now)?;
            return Ok(DrawOffer::Agreed);
        }
        Ok(DrawOffer::Standing)
    }

    /// `color` declines the draw another player offered.
    pub fn decline_draw(&mut self, color: Color) -> Result<(), String> {
        match &self.draw_offer {
            Some((offerer, _)) if *offerer != color && !self.is_over() && self.state.in_game(&self.variant, color) => {
                self.draw_offer = None;
                Ok(())
            }
            _ => Err("there is no draw offer to decline".to_string()),
        }
    }

    /// `color` asks to take its last turn back (online room), or agrees to another player's
    /// request: every person still in the game must. One request per own turn; a move answers it
    /// with no.
    pub fn ask_takeback(&mut self, color: Color, now: u64) -> Result<TakebackAsk, String> {
        if let Some((asker, agreed)) = &mut self.takeback_offer {
            let asker = *asker;
            if asker == color {
                return Err("your request is still waiting for an answer".to_string());
            }
            if agreed.contains(&color) {
                return Err("you already agreed to this request".to_string());
            }
            agreed.push(color);
            let agreed = agreed.clone();
            self.takeback_point(asker)?;
            if self
                .people()
                .iter()
                .any(|person| *person != asker && !agreed.contains(person))
            {
                return Ok(TakebackAsk::Standing);
            }
            self.takeback_offer = None;
            return Ok(TakebackAsk::Agreed { asker });
        }
        self.check_flag(now);
        self.takeback_point(color)?;
        let turns = self.own_turns(color);
        if self.asked_takeback_at[color.index()] == Some(turns) {
            return Err("you already asked: play a move before asking again".to_string());
        }
        self.asked_takeback_at[color.index()] = Some(turns);
        self.takeback_offer = Some((color, Vec::new()));
        Ok(TakebackAsk::Standing)
    }

    /// `color` says no to another player's request to take back.
    pub fn decline_takeback(&mut self, color: Color) -> Result<(), String> {
        match &self.takeback_offer {
            Some((asker, _)) if *asker != color => {
                self.takeback_offer = None;
                Ok(())
            }
            _ => Err("there is no request to take back to answer".to_string()),
        }
    }

    /// The players agree to a draw.
    pub fn agree_draw(&mut self, now: u64) -> Result<(), String> {
        let to_move = self.state.to_move;
        self.state
            .agree_draw(&self.variant)
            .map_err(|error| error.to_string())?;
        self.draw_offer = None;
        if let Some(clock) = &mut self.clock {
            clock.stop(to_move, now);
        }
        Ok(())
    }

    /// True when the bot playing `bot` takes a draw offered to it. An ordinary brain decides from
    /// its own view ([`chess_brain::draw`]); the unfair level never does.
    pub fn bot_accepts_draw(&self, bot: Color) -> bool {
        match self.seat(bot) {
            Seat::Bot {
                mind: Mind::Brain(_), ..
            } => chess_brain::draw::accepts_draw(&self.variant, &self.view(bot)),
            // The unfair level gives nothing away.
            Seat::Bot {
                mind: Mind::Seer(_), ..
            }
            | Seat::Local
            | Seat::Remote { .. } => false,
        }
    }

    /// How many log entries stay when `color` takes back its last turn (and every turn after it).
    pub fn takeback_point(&self, color: Color) -> Result<usize, String> {
        self.takeback_of(&[color]).map(|(keep, _)| keep)
    }

    /// The last turn one of `people` played: how many log entries stay when it is taken back, and
    /// whose turn it was. Not when another player has left the game since: that is not undone.
    pub fn takeback_of(&self, people: &[Color]) -> Result<(usize, Color), String> {
        // Lost on time, or drawn when the time ran out against a bare king.
        let timed_out = matches!(
            self.state.outcome,
            Some(Outcome::Win {
                reason: WinReason::Timeout,
                ..
            })
        ) || (self.is_over() && matches!(self.log.last(), Some(Entry::TimeOut(_))));
        if timed_out {
            return Err("a game lost on time cannot be taken back".to_string());
        }
        let last = self
            .turns
            .iter()
            .rposition(|turn| people.contains(&turn.color))
            .ok_or_else(|| "there is no move of yours to take back".to_string())?;
        let color = self.turns[last].color;
        // What happened after the turn before, up to the turn itself, stays: another player may
        // have resigned in between.
        let mut keep = if last == 0 {
            self.opening()
        } else {
            self.turns[last - 1].log_end
        };
        while self.log.get(keep).is_some_and(|entry| entry.leaver().is_some()) {
            keep += 1;
        }
        if self.log[keep..]
            .iter()
            .filter_map(Entry::leaver)
            .any(|leaver| leaver != color)
        {
            return Err("another player has left the game since your last move".to_string());
        }
        Ok((keep, color))
    }

    /// The game after the first `count` entries of its log, replayed from the start (the core is
    /// deterministic, so this is the state the game went through).
    fn state_after(&mut self, count: usize) -> GameState {
        let count = count.min(self.log.len());
        if self.checkpoints.is_empty() {
            self.checkpoints.push(self.start.clone());
        }
        let index = (count / CHECKPOINT).min(self.checkpoints.len() - 1);
        let mut state = self.checkpoints[index].clone();
        let mut done = index * CHECKPOINT;
        while done < count {
            // These entries were accepted when they were made.
            let _ = self.log[done].apply(&self.variant, &mut state);
            done += 1;
            if done % CHECKPOINT == 0 && done / CHECKPOINT == self.checkpoints.len() {
                self.checkpoints.push(state.clone());
            }
        }
        state
    }

    /// The position after the first `turn` turns of the move list `color` is shown, as `color`
    /// saw it then; once the game is over, with nothing hidden. No moves to play.
    pub fn position(&mut self, color: Color, turn: u32) -> Result<PlayerView, String> {
        let listed = self.records(color).len();
        let state = self.state_at_turn(turn, listed)?;
        Ok(if self.is_over() {
            revealed_view(&self.variant, &state, color)
        } else {
            let mut view = view_for(&self.variant, &state, color);
            view.legal_moves.clear();
            view.continuation = None;
            view
        })
    }

    /// Roadmap 64: the position after `turn` turns as `eyes` saw it then, for `asker` (nobody: a
    /// watcher). Only once the game is over, when nothing is hidden any more. What `eyes` carried
    /// stays theirs to know.
    pub fn position_through(&mut self, eyes: Color, asker: Option<Color>, turn: u32) -> Result<PlayerView, String> {
        if !self.is_over() {
            return Err("what another player saw opens once the game is over".to_string());
        }
        if !self.variant.plays(eyes) {
            return Err(format!("nobody plays {eyes:?} in this game"));
        }
        let state = self.state_at_turn(turn, self.turns.len())?;
        let mut view = view_for(&self.variant, &state, eyes);
        view.legal_moves.clear();
        view.continuation = None;
        if asker != Some(eyes) {
            view.items.clear();
        }
        Ok(view)
    }

    /// The game after `turn` of the `listed` turns somebody is shown.
    fn state_at_turn(&mut self, turn: u32, listed: usize) -> Result<GameState, String> {
        let turn = usize::try_from(turn).unwrap_or(usize::MAX);
        if turn > listed {
            return Err(format!("there is no turn {turn}: the game has {listed}"));
        }
        // Only the last turn may be left out of the list, so the turns shown are the first ones.
        let count = if turn == 0 {
            self.opening()
        } else {
            self.turns[turn - 1].log_end
        };
        Ok(self.state_after(count))
    }

    /// The move a bot would play in `color`'s place, from `color`'s view only, then up to
    /// [`HINT_OTHERS`] that do nearly as well (roadmap 39), each with how likely the bot thinks
    /// `color` then wins, in percent (roadmap 35), when it has an opinion. Under fog the bot
    /// first goes over the game as `color` saw it, to know where the enemy pieces were last seen.
    pub fn hint(&mut self, color: Color, seed: u64) -> Result<Vec<(Move, Option<u32>)>, String> {
        if self.is_over() {
            return Err("the game is already over".to_string());
        }
        if self.state.to_move != color {
            return Err("it is not your turn".to_string());
        }
        let mut brain = AlphaBetaBrain::with_limits(seed, Limits::time(HINT_TIME));
        let mut state = self.start.clone();
        for entry in &self.log {
            if let Entry::Move(mv) = entry
                && state.to_move == color
                && !mv.is_use()
            {
                brain.observe(&self.variant, &without_items(&self.seen(&state, color)), mv);
            }
            if entry.apply(&self.variant, &mut state).is_err() {
                break;
            }
        }
        if let Some(partner) = self.variant.partner(color) {
            brain.hear(&self.calls[partner.index()]);
        }
        let view = without_items(&self.view(color));
        // Against several opponents the bot's score is no chance to win, and nothing to compare by.
        // A player of a team has one, at their own table.
        let two = self.variant.players().len() == 2 || self.variant.teams;
        let mut ranked = brain.ranked(&self.variant, &view, if two { HINT_OTHERS } else { 0 });
        if !two {
            for (_, chance) in &mut ranked {
                *chance = None;
            }
        }
        if ranked.is_empty() {
            let first = view.legal_moves.first().cloned();
            ranked.push((first.ok_or_else(|| "you have no move to play".to_string())?, None));
        }
        Ok(ranked)
    }

    /// Whether the analysis (`AnalyzeGame`, the analysis board) may run: it sees everything, so
    /// only once the game is over, or in a game against bots on this computer where nothing is
    /// ever hidden.
    pub fn analysis_open(&self) -> bool {
        self.is_over() || (self.local && !self.variant.has_secrets() && !self.state.is_arranging())
    }

    fn check_analysis(&self) -> Result<(), String> {
        if !self.analysis_open() {
            return Err("the analysis opens once the game is over".to_string());
        }
        Ok(())
    }

    /// The finished turns of the move list (a turn still being played is left out).
    fn finished_turns(&self) -> usize {
        self.turns.iter().take_while(|turn| !turn.open).count()
    }

    /// How long the log was before and after turn `turn` (1 for the first).
    fn turn_bounds(&self, turn: usize) -> (usize, usize) {
        let begin = if turn <= 1 {
            self.opening()
        } else {
            self.turns[turn - 2].log_end
        };
        (begin, self.turns[turn - 1].log_end)
    }

    /// The judged position after `count` log entries, worked out once.
    fn judged_at(&mut self, count: usize) -> (i32, Option<Move>, Color) {
        if let Some(judged) = self.judged.get(&count) {
            return judged.clone();
        }
        let state = self.state_after(count);
        let (score, best) = self.analyst.judge(&self.variant, &state).unwrap_or_else(|_| {
            self.judged.clear();
            analysis::judge(&self.variant, &state)
        });
        let judged = (score, best, state.to_move);
        self.judged.insert(count, judged.clone());
        judged
    }

    /// With more than two players: what the last move of the turn that ended after `end` log entries
    /// is worth to who played it, worked out once.
    fn worth_played(&mut self, end: usize) -> i32 {
        let Some(at) = (0..end.min(self.log.len()))
            .rev()
            .find(|&at| matches!(self.log[at], Entry::Move(_)))
        else {
            return 0;
        };
        if let Some(worth) = self.played.get(&at) {
            return *worth;
        }
        let state = self.state_after(at);
        let Entry::Move(mv) = self.log[at].clone() else {
            return 0;
        };
        let worth = analysis::judge_played(&self.variant, &state, &mv);
        self.played.insert(at, worth);
        worth
    }

    /// Turn `turn` (1 for the first) as the analysis weighs it.
    fn weighed(&mut self, turn: usize) -> Weighed {
        let (mut begin, end) = self.turn_bounds(turn);
        let color = self.turns[turn - 1].color;
        // With more than two players somebody may have left just before the turn.
        while begin + 1 < end && !matches!(self.log[begin], Entry::Move(_)) {
            begin += 1;
        }
        let (score, best, to_move) = self.judged_at(begin);
        let before = analysis::score_for(score, to_move, color);
        let after = if self.variant.players().len() > 2 {
            self.worth_played(end)
        } else {
            let (after_score, _, after_to_move) = self.judged_at(end);
            analysis::score_for(after_score, after_to_move, color)
        };
        let best_played = match (&best, &self.log[begin]) {
            (Some(best), Entry::Move(played)) => best == played,
            _ => false,
        };
        Weighed {
            begin,
            end,
            color,
            before,
            after,
            best,
            verdict: analysis::verdict(before, after, best_played),
        }
    }

    /// Roadmap 65: what stands out about turn `turn`, played at `state`: in a game of two, where the
    /// turn was one move.
    fn mark(&mut self, turn: usize, weighed: &Weighed, state: &GameState) -> Option<TurnMark> {
        if self.variant.players().len() != 2 || weighed.end != weighed.begin + 1 {
            return None;
        }
        let Entry::Move(played) = &self.log[weighed.begin] else {
            return None;
        };
        if weighed.verdict == Verdict::Best {
            let obvious =
                weighed.begin > 0 && matches!(&self.log[weighed.begin - 1], Entry::Move(last) if last.to == played.to);
            let scores = (weighed.before, weighed.after);
            return analysis::mark_of_best(&mut self.analyst, (&self.variant, state), played, scores, obvious);
        }
        if turn < 2 {
            return None;
        }
        let earlier = self.weighed(turn - 1);
        let offered = earlier.color != weighed.color && matches!(earlier.verdict, Verdict::Mistake | Verdict::Blunder);
        (offered && analysis::lets_go(-earlier.before, weighed.before, weighed.after)).then_some(TurnMark::Miss)
    }

    /// Judges `count` turns from turn `from` (1 for the first), and tells how many turns there are.
    pub fn analyze(&mut self, from: u32, count: u32) -> Result<(Vec<TurnAnalysis>, u32), String> {
        self.check_analysis()?;
        let total = self.finished_turns();
        let first = usize::try_from(from.max(1)).unwrap_or(usize::MAX);
        let last = first
            .saturating_add(usize::try_from(count).unwrap_or(usize::MAX))
            .min(total + 1);
        let opening = self.opening();
        let start = self.state_after(opening);
        let at_start = analysis::material(&self.variant, &start);
        let players = self.variant.players().len();
        let mut turns = Vec::new();
        for turn in first..last {
            let weighed = self.weighed(turn);
            let state = self.state_after(weighed.begin);
            let best_played = weighed.verdict == Verdict::Best;
            let best_text = weighed
                .best
                .as_ref()
                .filter(|_| !best_played)
                .and_then(|mv| analysis::written(&self.variant, &state, mv));
            let round = u32::try_from((turn - 1) / players + 1).unwrap_or(u32::MAX);
            turns.push(TurnAnalysis {
                turn: u32::try_from(turn).unwrap_or(u32::MAX),
                color: weighed.color,
                before: weighed.before,
                after: weighed.after,
                verdict: weighed.verdict,
                best: best_text.as_ref().map(|written| written.notation.clone()),
                best_traditional: best_text.and_then(|written| written.traditional),
                mark: self.mark(turn, &weighed, &state),
                phase: analysis::phase(round, analysis::material(&self.variant, &state), at_start),
                best_move: if best_played { None } else { weighed.best },
            });
        }
        Ok((turns, u32::try_from(total).unwrap_or(u32::MAX)))
    }

    /// The position after `turn` turns, or the current one, in FEN (roadmap 28).
    pub fn fen(&mut self, turn: Option<u32>) -> Result<String, String> {
        if !self.analysis_open() {
            return Err("the position is told once the game is over".to_string());
        }
        let state = match turn {
            None => self.state.clone(),
            Some(turn) => {
                let turn = usize::try_from(turn).unwrap_or(usize::MAX);
                if turn > self.finished_turns() {
                    return Err(format!(
                        "there is no turn {turn}: the game has {}",
                        self.finished_turns()
                    ));
                }
                let count = if turn == 0 {
                    self.opening()
                } else {
                    self.turn_bounds(turn).1
                };
                self.state_after(count)
            }
        };
        state
            .to_fen(&self.variant)
            .ok_or_else(|| "FEN has no words for this kind of game".to_string())
    }

    /// Opens the analysis board of `color` on the position after `turn` turns (0 = the start).
    pub fn open_sandbox(&mut self, color: Color, turn: u32) -> Result<SandboxView, String> {
        self.check_analysis()?;
        let total = self.finished_turns();
        let turn_index = usize::try_from(turn).unwrap_or(usize::MAX);
        if turn_index > total {
            return Err(format!("there is no turn {turn}: the game has {total}"));
        }
        let count = if turn_index == 0 {
            self.opening()
        } else {
            self.turn_bounds(turn_index).1
        };
        let sandbox = Sandbox::new(turn, self.state_after(count));
        let view = sandbox.view(&self.variant);
        self.sandboxes.retain(|(owner, _)| *owner != color);
        self.sandboxes.push((color, sandbox));
        Ok(view)
    }

    /// Whether it is known who judges the positions of this game, or nobody may yet.
    pub fn has_analyst(&self) -> bool {
        self.analyst.is_settled() || !self.analysis_open()
    }

    /// Settles it: one of `engines` where it plays the variant (roadmap 40, 47).
    pub fn settle_analyst(&mut self, engines: &Engines) {
        self.analyst.settle(&self.variant, engines);
    }

    /// The bot whose judgements the analysis gives.
    pub fn analyst(&self) -> &'static str {
        self.analyst.id()
    }

    /// The best move on the analysis board of `color`, with its notation and the score of the position
    /// for the side to move.
    pub fn best_in_sandbox(&mut self, color: Color) -> Result<(Option<Move>, Option<WrittenMove>, i32), String> {
        self.sandbox(color)?;
        let (_, sandbox) = self
            .sandboxes
            .iter()
            .find(|(owner, _)| *owner == color)
            .ok_or("the analysis board is not open")?;
        Ok(sandbox.best(&self.variant, &mut self.analyst))
    }

    /// The analysis board `color` opened, with the variant it is played in.
    pub fn sandbox(&mut self, color: Color) -> Result<(&Variant, &mut Sandbox), String> {
        self.check_analysis()?;
        let variant = &self.variant;
        self.sandboxes
            .iter_mut()
            .find(|(owner, _)| *owner == color)
            .map(|(_, sandbox)| (variant, sandbox))
            .ok_or_else(|| "the analysis board is not open: send AnalysisStart first".to_string())
    }

    pub fn close_sandbox(&mut self, color: Color) {
        self.sandboxes.retain(|(owner, _)| *owner != color);
    }

    /// Starts the clock of the side to move, for a loaded game already under way.
    pub fn resume_clock(&mut self, now: u64) {
        let started = self.log.len() > self.opening();
        if let Some(clock) = &mut self.clock
            && started
            && self.state.outcome.is_none()
        {
            clock.resume(now);
        }
    }

    pub fn view(&self, color: Color) -> PlayerView {
        self.seen(&self.state, color)
    }

    /// The view `color` has of `state`, with the points of the earlier games of a match.
    fn seen(&self, state: &GameState, color: Color) -> PlayerView {
        with_earlier(view_for(&self.variant, state, color), self.series.as_ref())
    }

    /// The move list as `color` may know it: its own moves as it played them, the opponent's
    /// only when they are public or the game is over. A turn the opponent has not finished is
    /// left out (it would tell that the opponent already moved a piece).
    pub fn records(&self, color: Color) -> Vec<MoveRecord> {
        let over = self.is_over();
        self.turns
            .iter()
            .filter(|turn| turn.color == color || !turn.open || over)
            .map(|turn| {
                let shown = turn.color == color || over || turn.steps.iter().all(|step| step.public);
                let text = |own: bool| {
                    turn.steps
                        .iter()
                        .map(|step| if own { step.own.as_str() } else { step.truth.as_str() })
                        .collect::<Vec<_>>()
                        .join(" → ")
                };
                MoveRecord {
                    color: turn.color,
                    notation: shown.then(|| text(turn.color == color)),
                    piece: if shown {
                        turn.steps.first().map(|step| step.piece.clone())
                    } else {
                        None
                    },
                    traditional: shown.then(|| traditional(&turn.steps)).flatten(),
                }
            })
            .collect()
    }

    fn player(&self, side: Color, receiver: Color) -> PlayerInfo {
        let you = side == receiver;
        match self.seat(side) {
            Seat::Local => PlayerInfo {
                color: side,
                name: self.local_name.clone(),
                bot: None,
                level: None,
                you,
                connected: true,
            },
            Seat::Bot { id, level, .. } => PlayerInfo {
                color: side,
                name: id.clone(),
                bot: Some(id.clone()),
                level: *level,
                // Bots among themselves are watched from one of their sides (roadmap 45).
                you: false,
                connected: true,
            },
            Seat::Remote { name, connected } => PlayerInfo {
                color: side,
                name: name.clone(),
                bot: None,
                level: None,
                you,
                connected: *connected,
            },
        }
    }

    /// Everything a spectator is shown about the game at `now`, from the side of `color` (roadmap
    /// 39): see [`watched_view`] for what that is where something is hidden. `shown`: `color` lets
    /// spectators see what they see.
    pub fn watched(&self, color: Color, shown: bool, now: u64) -> Snapshot {
        let view = with_earlier(
            watched_view(&self.variant, &self.state, color, shown),
            self.series.as_ref(),
        );
        let players = self.variant.players().iter();
        Snapshot {
            series: self
                .series
                .as_ref()
                .map(|series| series.view(&self.variant, &self.state, &view)),
            view,
            moves: self.watched_records(color, shown),
            clock: self.clock.as_ref().map(|clock| clock.view(self.state.to_move, now)),
            players: players
                .map(|&side| PlayerInfo {
                    you: false,
                    ..self.player(side, color)
                })
                .collect(),
            draw_offer: None,
            takeback_offer: None,
            analysis: false,
            calls: None,
            lineups: self.log.iter().map_while(Entry::lineup).map(str::to_string).collect(),
        }
    }

    /// The move list of a spectator: that of `color` when it is shown, else only who moved. A player
    /// may not know that a move of their own took something in ambush, so not even the moves both
    /// saw are written out.
    fn watched_records(&self, color: Color, shown: bool) -> Vec<MoveRecord> {
        if shown || self.is_over() || !self.variant.hides() {
            return self.records(color);
        }
        let finished = self.turns.iter().filter(|turn| !turn.open);
        finished
            .map(|turn| MoveRecord {
                color: turn.color,
                notation: None,
                piece: None,
                traditional: None,
            })
            .collect()
    }

    /// As [`Match::position`], for a spectator.
    pub fn watched_position(&mut self, color: Color, shown: bool, turn: u32) -> Result<PlayerView, String> {
        let listed = self.watched_records(color, shown).len();
        let state = self.state_at_turn(turn, listed)?;
        Ok(if self.is_over() {
            revealed_view(&self.variant, &state, color)
        } else {
            watched_view(&self.variant, &state, color, shown)
        })
    }

    /// Everything `color` is shown about the game at `now`.
    pub fn snapshot(&self, color: Color, now: u64) -> Snapshot {
        let mut view = self.view(color);
        // Whoever watches bots from the side of `color` has nothing to play there.
        if matches!(self.seat(color), Seat::Bot { .. }) {
            view.legal_moves.clear();
            view.continuation = None;
        }
        Snapshot {
            series: self
                .series
                .as_ref()
                .map(|series| series.view(&self.variant, &self.state, &view)),
            view,
            moves: self.records(color),
            clock: self.clock.as_ref().map(|clock| clock.view(self.state.to_move, now)),
            players: self
                .variant
                .players()
                .iter()
                .map(|&side| self.player(side, color))
                .collect(),
            draw_offer: self.draw_offer.as_ref().filter(|_| !self.is_over()).map(offer_info),
            takeback_offer: self.takeback_offer.as_ref().filter(|_| !self.is_over()).map(offer_info),
            analysis: self.analysis_open(),
            calls: self.calls_of(color),
            lineups: self.log.iter().map_while(Entry::lineup).map(str::to_string).collect(),
        }
    }
}

fn offer_info((by, agreed): &(Color, Vec<Color>)) -> OfferInfo {
    OfferInfo {
        by: *by,
        agreed: agreed.clone(),
    }
}

/// `view` with what the earlier games of `series` brought, when it is the last game of a match.
fn with_earlier(mut view: PlayerView, series: Option<&Series>) -> PlayerView {
    if let Some(series) = series {
        view.earlier_points = series.earlier_points();
    }
    view
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use chess_data::Catalog;

    use super::*;

    fn four_people() -> Match {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
        let catalog = Catalog::load(&dir).expect("the shipped data directory is valid");
        let variant = catalog
            .compose("classic", "cross-12", 1)
            .expect("classic chess fits the cross board");
        let mut seats = vec![Seat::Local];
        for name in ["B", "C", "D"] {
            seats.push(Seat::Remote {
                name: name.to_string(),
                connected: true,
            });
        }
        let start = GameState::new(&variant);
        Match::from_position(variant, start, seats, None)
    }

    #[test]
    fn a_draw_among_four_needs_everybody_still_in_the_game() {
        let mut game = four_people();
        let players = game.variant.players().to_vec();
        let [a, b, c, d] = players[..] else {
            panic!("the cross board has four players: {players:?}")
        };

        // B offers; A, to move, plays instead of answering: that is a no.
        assert_eq!(game.offer_draw(b, 0), Ok(DrawOffer::Standing));
        assert!(game.offer_draw(b, 0).unwrap_err().contains("still waiting"));
        assert!(game.decline_draw(b).is_err(), "nobody declines their own offer");
        let first = game.state.legal_moves(&game.variant)[0].clone();
        game.play(a, &first, 0).expect("a legal move");
        assert!(game.snapshot(a, 0).draw_offer.is_none());

        // C offers; one "no" ends it, and C waits for its next turn to offer again.
        assert_eq!(game.offer_draw(c, 0), Ok(DrawOffer::Standing));
        assert_eq!(game.offer_draw(a, 0), Ok(DrawOffer::Standing));
        assert!(game.offer_draw(a, 0).unwrap_err().contains("already agreed"));
        game.decline_draw(d).expect("D may say no");
        assert!(game.snapshot(c, 0).draw_offer.is_none());
        assert!(game.offer_draw(c, 0).unwrap_err().contains("already offered"));

        // D offers; those who agreed may play on, and the last yes draws the game.
        assert_eq!(game.offer_draw(d, 0), Ok(DrawOffer::Standing));
        assert_eq!(game.offer_draw(b, 0), Ok(DrawOffer::Standing));
        let second = game.state.legal_moves(&game.variant)[0].clone();
        assert_eq!(game.state.to_move, b);
        game.play(b, &second, 0).expect("a legal move");
        let shown = game.snapshot(c, 0).draw_offer.expect("B agreed: the offer stands");
        assert_eq!((shown.by, shown.agreed), (d, vec![b]));
        assert_eq!(game.offer_draw(c, 0), Ok(DrawOffer::Standing));
        assert_eq!(game.offer_draw(a, 0), Ok(DrawOffer::Agreed));
        assert!(game.is_over());
        assert!(game.snapshot(a, 0).draw_offer.is_none());
    }
}
