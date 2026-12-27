//! Chess clocks kept by the authority. The host measures time itself; the clients only count down
//! from the last [`ClockView`] they were sent, for display.
//!
//! Rules: the clocks start after White's first turn (that turn costs nothing). From then on the
//! clock of the side to move runs; when a turn ends its time is taken off and the increment is
//! added. A side whose clock reaches zero loses on time ([`chess_core::WinReason::Timeout`]); with
//! more than two players (roadmap 24) it is out, and the clock of the next player starts.
//!
//! Three more ways since roadmap 45. With a *delay* the clock of a turn only starts to run after it
//! (what is not used is not kept). With *byoyomi* a side that has used up its time gets a number of
//! periods: a turn made within the period costs nothing, one that takes longer uses periods up, and
//! the side loses when the last one is gone. With *odds* one side starts with another time.
//!
//! A guest whose connection drops cannot move (roadmap 35): while it is that guest's turn the clock
//! stands still, for at most [`MAX_AWAY_MS`] in the whole game, so that nobody gains time to think
//! by pulling the plug. A game on one computer can be paused (roadmap 45).

use chess_core::{COLORS, Color};

use crate::protocol::{ClockView, TimeControl};

/// Shortest starting time and longest increment the host accepts.
pub const MIN_INITIAL_MS: u32 = 10_000;
pub const MAX_INITIAL_MS: u32 = 3 * 60 * 60 * 1000;
pub const MAX_INCREMENT_MS: u32 = 60_000;
/// Shortest and longest period of byoyomi, and the most periods.
pub const MIN_BYOYOMI_MS: u32 = 5_000;
pub const MAX_BYOYOMI_MS: u32 = 10 * 60 * 1000;
pub const MAX_PERIODS: u32 = 10;
/// How long the clock of a player waits for their connection to come back, in one game.
pub const MAX_AWAY_MS: u32 = 120_000;

pub fn validate(control: &TimeControl) -> Result<(), String> {
    let times = control.odds.map(|odds| odds.initial_ms);
    for initial in std::iter::once(control.initial_ms).chain(times) {
        // Byoyomi may be all there is.
        let bare = initial == 0 && control.byoyomi_ms > 0;
        if !bare && !(MIN_INITIAL_MS..=MAX_INITIAL_MS).contains(&initial) {
            return Err(format!(
                "the starting time must be between {} s and {} h",
                MIN_INITIAL_MS / 1000,
                MAX_INITIAL_MS / 3_600_000
            ));
        }
    }
    if control.increment_ms > MAX_INCREMENT_MS {
        return Err(format!("the increment must be at most {} s", MAX_INCREMENT_MS / 1000));
    }
    if control.delay_ms > MAX_INCREMENT_MS {
        return Err(format!("the delay must be at most {} s", MAX_INCREMENT_MS / 1000));
    }
    if (control.byoyomi_ms > 0) != (control.periods > 0) {
        return Err("byoyomi_ms and periods go together: both set or both left out".to_string());
    }
    if control.byoyomi_ms > 0
        && (!(MIN_BYOYOMI_MS..=MAX_BYOYOMI_MS).contains(&control.byoyomi_ms) || control.periods > MAX_PERIODS)
    {
        return Err(format!(
            "byoyomi takes 1 to {MAX_PERIODS} periods of {} s to {} min",
            MIN_BYOYOMI_MS / 1000,
            MAX_BYOYOMI_MS / 60_000
        ));
    }
    let ways = [control.increment_ms, control.delay_ms, control.byoyomi_ms];
    if ways.iter().filter(|&&way| way > 0).count() > 1 {
        return Err("a clock has an increment, a delay or byoyomi, not several of them".to_string());
    }
    Ok(())
}

fn index(color: Color) -> usize {
    color.index()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clock {
    control: TimeControl,
    /// Time left of each player (by `Color::index`) in milliseconds, as of `since` for the running
    /// side: of its main time, or of the period it is in.
    left: Vec<i64>,
    /// The periods of byoyomi each player has left after that.
    periods: Vec<u32>,
    /// How much of the delay of this turn is left, as of `since`.
    grace: i64,
    /// When the running clock was last started (host milliseconds); `None` while stopped.
    since: Option<u64>,
    /// The game is paused; whether the clock ran before that.
    paused: Option<bool>,
    /// The players whose connection is down.
    away: Vec<bool>,
    /// How much longer the clock of each player may wait for their connection.
    patience: Vec<i64>,
}

/// What a player has left: of the time that runs, and the periods after it.
type Left = (i64, u32);

impl Clock {
    pub fn new(control: TimeControl, players: usize) -> Clock {
        let starts: Vec<Left> = COLORS[..players.min(COLORS.len())]
            .iter()
            .map(|&color| match control.initial_for(color) {
                0 => (i64::from(control.byoyomi_ms), control.periods.saturating_sub(1)),
                initial => (i64::from(initial), control.periods),
            })
            .collect();
        Clock {
            control,
            left: starts.iter().map(|&(left, _)| left).collect(),
            periods: starts.iter().map(|&(_, periods)| periods).collect(),
            grace: i64::from(control.delay_ms),
            since: None,
            paused: None,
            away: vec![false; players],
            patience: vec![i64::from(MAX_AWAY_MS); players],
        }
    }

    /// A clock with the given times (and periods) left, one per player in turn order, stopped. Used
    /// when a saved game is loaded. Without `periods` every player still has all of them.
    pub fn with_times(control: TimeControl, left_ms: &[u32], periods: &[u32]) -> Clock {
        let mut clock = Clock::new(control, left_ms.len());
        clock.left = left_ms.iter().copied().map(i64::from).collect();
        if periods.len() == left_ms.len() {
            clock.periods = periods.iter().map(|&left| left.min(control.periods)).collect();
        }
        clock
    }

    pub fn control(&self) -> TimeControl {
        self.control
    }

    /// Whether `color` has used up its main time and plays on its periods.
    fn in_overtime(&self, color: Color) -> bool {
        self.periods[index(color)] < self.control.periods
    }

    /// What `color` has left at `now`, when `running` is the side whose clock runs.
    fn left(&self, color: Color, running: Color, now: u64) -> Left {
        let at = index(color);
        let (Some(&left), Some(&periods)) = (self.left.get(at), self.periods.get(at)) else {
            return (0, 0);
        };
        match self.since {
            Some(since) if color == running => {
                let used = elapsed(since, now) - self.waited(color, now);
                self.after(left, periods, (used - self.grace).max(0))
            }
            _ => (left, periods),
        }
    }

    /// What is left of `left` and `periods` once `used` more milliseconds have gone.
    fn after(&self, left: i64, periods: u32, used: i64) -> Left {
        let left = left - used;
        let period = i64::from(self.control.byoyomi_ms);
        if left > 0 || periods == 0 || period == 0 {
            return (left, periods);
        }
        // `over` milliseconds into the periods: whole ones are gone.
        let over = -left;
        let gone = u32::try_from(over / period).unwrap_or(u32::MAX);
        if gone >= periods {
            return (i64::from(periods) * period - over, 0);
        }
        (period - over % period, periods - gone - 1)
    }

    /// How much of the time since the running clock was started it stood still, waiting for the
    /// connection of `running`.
    fn waited(&self, running: Color, now: u64) -> i64 {
        match self.since {
            Some(since) if self.away[index(running)] => elapsed(since, now).min(self.patience[index(running)]),
            _ => 0,
        }
    }

    /// Takes the time `running` used since its clock was started off, and counts on from `now`.
    fn settle(&mut self, running: Color, now: u64) {
        if let Some(since) = self.since {
            let waited = self.waited(running, now);
            let used = elapsed(since, now) - waited;
            let (left, periods) = self.left(running, running, now);
            self.left[index(running)] = left;
            self.periods[index(running)] = periods;
            self.grace = (self.grace - used).max(0);
            self.patience[index(running)] -= waited;
            self.since = Some(now);
        }
    }

    /// Starts to count the turn of the next side.
    fn start(&mut self, now: u64) {
        self.since = Some(now);
        self.grace = i64::from(self.control.delay_ms);
    }

    /// The connection of `color` dropped, or came back. `running` is the side to move.
    pub fn set_away(&mut self, color: Color, away: bool, running: Color, now: u64) {
        self.settle(running, now);
        self.away[index(color)] = away;
    }

    /// Stops the clock of `running` where it is, or lets it go on. Nothing happens when it is paused,
    /// or not paused, already.
    pub fn set_paused(&mut self, paused: bool, running: Color, now: u64) {
        if paused && self.paused.is_none() {
            self.settle(running, now);
            self.paused = Some(self.since.is_some());
            self.since = None;
        } else if !paused && let Some(ran) = self.paused.take() {
            // The delay of the turn goes on where it was.
            self.since = ran.then_some(now);
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused.is_some()
    }

    /// True when the running clock of `to_move` has reached zero.
    pub fn flagged(&self, to_move: Color, now: u64) -> bool {
        self.since.is_some() && self.left(to_move, to_move, now).0 <= 0
    }

    /// `color` ran out of time in a game that goes on without it: the next player's clock starts.
    pub fn out(&mut self, color: Color, now: u64) {
        self.left[index(color)] = 0;
        self.periods[index(color)] = 0;
        if self.since.is_some() {
            self.start(now);
        }
    }

    /// The player to move, `color`, left a game that goes on without it (it resigned): its clock
    /// stops where it is and the next player's starts.
    pub fn left_on_turn(&mut self, color: Color, now: u64) {
        self.settle(color, now);
        self.left[index(color)] = self.left[index(color)].max(0);
        if self.since.is_some() {
            self.start(now);
        }
    }

    /// `color` ended its turn at `now`: its time is taken off, the increment added, and the
    /// next side's clock starts. Returns false when `color` had already run out of time.
    pub fn turn_done(&mut self, color: Color, now: u64) -> bool {
        if self.since.is_some() {
            self.settle(color, now);
            let overtime = self.in_overtime(color);
            let left = &mut self.left[index(color)];
            if *left <= 0 {
                *left = 0;
                self.since = None;
                return false;
            }
            if overtime {
                *left = i64::from(self.control.byoyomi_ms);
            } else {
                *left += i64::from(self.control.increment_ms);
            }
        }
        // White's first turn starts the clocks.
        self.start(now);
        true
    }

    /// Starts the clock of the side to move at `now` (a loaded game that is under way).
    pub fn resume(&mut self, now: u64) {
        self.start(now);
    }

    /// Stops the clocks for good (the game is over); the running side's time is taken off.
    pub fn stop(&mut self, running: Color, now: u64) {
        self.settle(running, now);
        self.left[index(running)] = self.left[index(running)].max(0);
        self.since = None;
        self.paused = None;
    }

    pub fn is_running(&self) -> bool {
        self.since.is_some()
    }

    pub fn view(&self, to_move: Color, now: u64) -> ClockView {
        let left: Vec<Left> = COLORS[..self.left.len().min(COLORS.len())]
            .iter()
            .map(|&color| self.left(color, to_move, now))
            .collect();
        let grace = self
            .since
            .map(|since| self.grace - (elapsed(since, now) - self.waited(to_move, now)));
        ClockView {
            control: self.control,
            left_ms: left
                .iter()
                .map(|&(left, _)| u32::try_from(left.max(0)).unwrap_or(u32::MAX))
                .collect(),
            running: self.since.map(|_| to_move),
            waits_ms: self.waits(to_move, now),
            periods: if self.control.periods > 0 {
                left.iter().map(|&(_, periods)| periods).collect()
            } else {
                Vec::new()
            },
            delay_ms: grace.and_then(|left| u32::try_from(left).ok()).filter(|&left| left > 0),
            paused: self.paused.is_some(),
        }
    }

    /// How much longer the running clock stands still if the connection of `running` stays down;
    /// `None` when it runs.
    fn waits(&self, running: Color, now: u64) -> Option<u32> {
        self.since?;
        if !self.away[index(running)] {
            return None;
        }
        let left = self.patience[index(running)] - self.waited(running, now);
        u32::try_from(left).ok().filter(|left| *left > 0)
    }
}

fn elapsed(since: u64, now: u64) -> i64 {
    i64::try_from(now.saturating_sub(since)).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::TimeOdds;

    const FIVE_PLUS_TWO: TimeControl = TimeControl::plain(300_000, 2_000);

    #[test]
    fn the_first_turn_is_free_then_time_runs_and_increments_are_added() {
        let mut clock = Clock::new(FIVE_PLUS_TWO, 2);
        assert!(!clock.is_running());
        // White thinks 10 s on the first move: free, no increment.
        assert!(clock.turn_done(Color::White, 10_000));
        assert_eq!(clock.view(Color::Black, 10_000).left_ms, [300_000, 300_000]);
        assert_eq!(clock.view(Color::Black, 13_000).left_ms[1], 297_000);
        assert_eq!(clock.view(Color::Black, 13_000).running, Some(Color::Black));
        assert!(clock.turn_done(Color::Black, 13_000));
        assert_eq!(clock.view(Color::White, 13_000).left_ms[1], 299_000);
        assert_eq!(clock.view(Color::White, 20_000).left_ms[0], 293_000);
    }

    #[test]
    fn a_clock_at_zero_flags() {
        let mut clock = Clock::new(TimeControl::plain(10_000, 0), 2);
        clock.turn_done(Color::White, 0);
        assert!(!clock.flagged(Color::Black, 9_999));
        assert!(clock.flagged(Color::Black, 10_000));
        assert!(!clock.turn_done(Color::Black, 10_500));
        assert_eq!(clock.view(Color::Black, 11_000).left_ms[1], 0);
        assert!(!clock.is_running());
    }

    #[test]
    fn a_clock_waits_for_a_dropped_connection_but_not_for_ever() {
        let mut clock = Clock::new(FIVE_PLUS_TWO, 2);
        clock.turn_done(Color::White, 0);
        // Black thinks for 10 s, then its connection drops for 30 s.
        clock.set_away(Color::Black, true, Color::Black, 10_000);
        let view = clock.view(Color::Black, 25_000);
        assert_eq!((view.left_ms[1], view.waits_ms), (290_000, Some(105_000)));
        assert_eq!(view.running, Some(Color::Black));
        clock.set_away(Color::Black, false, Color::Black, 40_000);
        assert_eq!(clock.view(Color::Black, 41_000).left_ms[1], 289_000);
        assert_eq!(clock.view(Color::Black, 41_000).waits_ms, None);
        // The second time only what is left of the two minutes counts: 90 s.
        clock.set_away(Color::Black, true, Color::Black, 41_000);
        assert_eq!(clock.view(Color::Black, 131_000).left_ms[1], 289_000);
        let late = clock.view(Color::Black, 141_000);
        assert_eq!((late.left_ms[1], late.waits_ms), (279_000, None));
        assert!(!clock.flagged(Color::Black, 419_999));
        assert!(clock.flagged(Color::Black, 420_000));
    }

    #[test]
    fn a_dropped_connection_stops_nobody_elses_clock() {
        let mut clock = Clock::new(FIVE_PLUS_TWO, 2);
        clock.turn_done(Color::White, 0);
        clock.set_away(Color::White, true, Color::Black, 5_000);
        let view = clock.view(Color::Black, 20_000);
        assert_eq!((view.left_ms[1], view.waits_ms), (280_000, None));
        // White's own clock stands still from the start of its turn.
        assert!(clock.turn_done(Color::Black, 20_000));
        let view = clock.view(Color::White, 50_000);
        assert_eq!((view.left_ms[0], view.waits_ms), (300_000, Some(90_000)));
    }

    #[test]
    fn stopping_keeps_the_time_used() {
        let mut clock = Clock::new(FIVE_PLUS_TWO, 2);
        clock.turn_done(Color::White, 0);
        clock.stop(Color::Black, 4_000);
        assert_eq!(clock.view(Color::Black, 50_000).left_ms[1], 296_000);
        assert_eq!(clock.view(Color::Black, 50_000).running, None);
    }

    #[test]
    fn with_four_players_a_flag_hands_the_clock_on() {
        let mut clock = Clock::new(FIVE_PLUS_TWO, 4);
        clock.turn_done(Color::White, 0);
        assert!(clock.turn_done(Color::Black, 10_000));
        assert_eq!(
            clock.view(Color::Red, 10_000).left_ms,
            [300_000, 292_000, 300_000, 300_000]
        );
        // Red sleeps until its flag falls: Blue's clock starts from there.
        assert!(clock.flagged(Color::Red, 310_000));
        clock.out(Color::Red, 315_000);
        assert!(!clock.flagged(Color::Blue, 316_000));
        assert_eq!(clock.view(Color::Blue, 316_000).left_ms, [300_000, 292_000, 0, 299_000]);
        // Blue resigns on its turn: White goes on.
        clock.left_on_turn(Color::Blue, 320_000);
        assert_eq!(
            clock.view(Color::White, 321_000).left_ms,
            [299_000, 292_000, 0, 295_000]
        );
        let restored = Clock::with_times(FIVE_PLUS_TWO, &clock.view(Color::White, 321_000).left_ms, &[]);
        assert!(!restored.is_running());
        assert_eq!(restored.view(Color::White, 0).left_ms, [299_000, 292_000, 0, 295_000]);
    }

    #[test]
    fn controls_are_validated() {
        assert!(validate(&FIVE_PLUS_TWO).is_ok());
        let short = TimeControl::plain(5_000, 0);
        assert!(validate(&short).is_err());
        let long_increment = TimeControl::plain(60_000, 61_000);
        assert!(validate(&long_increment).is_err());
        let byoyomi = TimeControl {
            byoyomi_ms: 30_000,
            periods: 3,
            ..TimeControl::plain(0, 0)
        };
        assert!(validate(&byoyomi).is_ok());
        for wrong in [
            TimeControl { periods: 0, ..byoyomi },
            TimeControl { periods: 11, ..byoyomi },
            TimeControl {
                byoyomi_ms: 1_000,
                ..byoyomi
            },
            TimeControl {
                increment_ms: 1_000,
                ..byoyomi
            },
            TimeControl {
                delay_ms: 61_000,
                ..TimeControl::plain(60_000, 0)
            },
            TimeControl {
                odds: Some(TimeOdds {
                    color: Color::White,
                    initial_ms: 1_000,
                }),
                ..FIVE_PLUS_TWO
            },
        ] {
            assert!(validate(&wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_delay_costs_nothing_and_is_not_kept() {
        let control = TimeControl {
            delay_ms: 5_000,
            ..TimeControl::plain(60_000, 0)
        };
        let mut clock = Clock::new(control, 2);
        clock.turn_done(Color::White, 0);
        let early = clock.view(Color::Black, 3_000);
        assert_eq!((early.left_ms[1], early.delay_ms), (60_000, Some(2_000)));
        let late = clock.view(Color::Black, 12_000);
        assert_eq!((late.left_ms[1], late.delay_ms), (53_000, None));
        assert!(clock.turn_done(Color::Black, 12_000));
        // A quick turn gives nothing back, and the next one has the whole delay again.
        assert!(clock.turn_done(Color::White, 13_000));
        assert_eq!(clock.view(Color::Black, 17_000).left_ms, [60_000, 53_000]);
    }

    #[test]
    fn byoyomi_gives_periods_after_the_main_time() {
        let control = TimeControl {
            byoyomi_ms: 30_000,
            periods: 3,
            ..TimeControl::plain(60_000, 0)
        };
        let mut clock = Clock::new(control, 2);
        clock.turn_done(Color::White, 0);
        assert_eq!(clock.view(Color::Black, 0).periods, [3, 3]);
        // 70 s: the minute is gone, 10 s of the first period too, which a turn in time gives back.
        let view = clock.view(Color::Black, 70_000);
        assert_eq!((view.left_ms[1], view.periods[1]), (20_000, 2));
        assert!(clock.turn_done(Color::Black, 70_000));
        let view = clock.view(Color::White, 70_000);
        assert_eq!((view.left_ms[1], view.periods[1]), (30_000, 2));
        clock.turn_done(Color::White, 71_000);
        // 65 s: two periods used up, 25 s left in the last one.
        let view = clock.view(Color::Black, 136_000);
        assert_eq!((view.left_ms[1], view.periods[1]), (25_000, 0));
        assert!(clock.turn_done(Color::Black, 136_000));
        clock.turn_done(Color::White, 137_000);
        assert!(!clock.flagged(Color::Black, 166_999));
        assert!(clock.flagged(Color::Black, 167_000));
        // Long past the end is past the end.
        assert!(clock.flagged(Color::Black, 1_000_000));
    }

    #[test]
    fn one_side_may_start_with_other_time() {
        let control = TimeControl {
            odds: Some(TimeOdds {
                color: Color::Black,
                initial_ms: 60_000,
            }),
            ..FIVE_PLUS_TWO
        };
        let clock = Clock::new(control, 2);
        assert_eq!(clock.view(Color::White, 0).left_ms, [300_000, 60_000]);
    }

    #[test]
    fn a_paused_clock_stands_still() {
        let mut clock = Clock::new(FIVE_PLUS_TWO, 2);
        clock.turn_done(Color::White, 0);
        clock.set_paused(true, Color::Black, 10_000);
        clock.set_paused(true, Color::Black, 20_000);
        let view = clock.view(Color::Black, 500_000);
        assert_eq!((view.left_ms[1], view.running, view.paused), (290_000, None, true));
        assert!(!clock.flagged(Color::Black, 5_000_000));
        clock.set_paused(false, Color::Black, 1_000_000);
        let view = clock.view(Color::Black, 1_001_000);
        assert_eq!(
            (view.left_ms[1], view.running, view.paused),
            (289_000, Some(Color::Black), false)
        );
        // Before White's first turn nothing runs, paused or not.
        let mut fresh = Clock::new(FIVE_PLUS_TWO, 2);
        fresh.set_paused(true, Color::White, 0);
        fresh.set_paused(false, Color::White, 5_000);
        assert!(!fresh.is_running());
    }
}
