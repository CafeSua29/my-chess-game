//! What a position that keeps coming back means (roadmap 24, 26).
//!
//! A variant says how often a position may occur (`repetition`); the last time, the game is a draw.
//! With a `[perpetual]` table it is not when somebody forced it:
//!
//! - **Perpetual check**: a player whose every move since the position first counted gave check
//!   loses (shogi, xiangqi).
//! - **Perpetual chase** (`chase = true`, xiangqi): so does a player whose every move newly
//!   threatened to take one and the same enemy piece, with whatever pieces. A threat counts when
//!   taking the piece would win something: nothing can take back, or the piece is one of the
//!   `prized` kinds and its hunter is not (a chariot threatened by a horse). A piece that could only
//!   take back by giving up its royal piece protects nothing. Royal pieces and the kinds in `free`
//!   may chase as they please, an offer to trade equal pieces is no chase unless the other one is
//!   pinned, and neither is a threat to a `free` piece that has not reached the zone where its moves
//!   widen (a soldier that has not crossed the river). A move that gives check is a check, never a
//!   chase: checks and chases in turn draw. A piece under threat that stays where it is while another
//!   one shields it does not chase what it could take all along.
//!
//! This is chapter 4 of the rules of the Asian Xiangqi Federation; `tests/asian_rules.rs` plays its
//! diagrams. A player who checks for ever loses even against one who chases for ever; when both do
//! the same the game is drawn. With more than two players the guilty ones are out and the others
//! play on, unless all of them are guilty.
//!
//! Where something may be hidden (fog, ambush) a repeated position would tell a player what moved
//! out of its sight, so it never draws there. A player is judged by **what it sees itself**: when
//! its own sight after its move comes back for the `times`-th time and all its moves in between were
//! checks, or chased one piece, as far as it can see, it loses. Until the game ends, that the rule
//! did not strike tells a player nothing it does not know.

use std::ops::RangeInclusive;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::board::{Board, KindId, Piece};
use crate::game::{GameState, MoveEvent, PASS_ACTION, WinReason, mix, royal_attacked};
use crate::movegen::{self, Candidate};
use crate::types::{COLORS, Color, Square};
use crate::variant::Variant;
use crate::view;

/// The most times a variant may ask for a position to occur.
pub(crate) const MAX_REPETITION: u8 = 9;

/// How often a sight has to come back where something may be hidden, unless the variant says.
pub(crate) const DEFAULT_TIMES: u8 = 3;

/// The `[perpetual]` table of a variant file. Its presence makes perpetual check lose.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerpetualDef {
    /// Chasing the same piece for ever loses too.
    #[serde(default)]
    pub chase: bool,
    /// Kinds that may chase for ever (the soldier). Royal pieces always may.
    #[serde(default)]
    pub free: Vec<String>,
    /// Kinds a piece of another kind may not chase even when they are protected (the chariot).
    #[serde(default)]
    pub prized: Vec<String>,
    /// Only with fog or ambush, where positions are not counted (`repetition`): how often what the
    /// player sees has to come back.
    #[serde(default)]
    pub times: Option<u8>,
}

/// The perpetual rules resolved inside a variant; the lists are indexed by kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerpetualRules {
    pub chase: bool,
    pub free: Vec<bool>,
    pub prized: Vec<bool>,
    /// How often the position, or the sight, has to occur.
    pub times: u8,
    /// Something may be hidden: every player is judged by what it sees itself.
    pub by_sight: bool,
}

/// Public description of the perpetual rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PerpetualInfo {
    /// Chasing the same piece for ever loses as well as checking for ever.
    pub chase: bool,
    /// Ids of the kinds that may chase for ever.
    pub free: Vec<String>,
    /// How often the position has to occur; where `by_sight` is set, what the player sees.
    pub times: u8,
    /// Something may be hidden in this variant: a player is judged by what it sees itself, and a
    /// repetition nobody forces means nothing.
    pub by_sight: bool,
}

/// A position the game went through, as far as the repetition rule needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Passed {
    pub hash: u64,
    /// Who made the turn that led here; `None` for the position a game starts from.
    pub by: Option<Color>,
    /// The players that turn left in check, a bit each. Only worked out with `[perpetual]`.
    pub checks: u8,
}

/// The board after a turn of a game that hides something. It never leaves the authority: only what
/// `by` saw of it judges `by`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Turn {
    pub by: Option<Color>,
    /// A key of the pieces of `by`: sights can only be equal where these are.
    pub own: u64,
    /// The turn took nothing and changed no piece.
    pub quiet: bool,
    pub board: Arc<Board>,
}

/// What a repetition leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ruling {
    Draw,
    /// These players forced it.
    Lose(Vec<Color>, WinReason),
}

/// What a player did with every move of a run of moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fault {
    Chase,
    Check,
}

/// The ruling when the last position of `state` has occurred as often as the variant allows.
pub(crate) fn by_position(variant: &Variant, state: &GameState, positions: &[Passed]) -> Option<Ruling> {
    let last = positions.last()?;
    let limit = usize::from(variant.repetition);
    if limit == 0 {
        return None;
    }
    let first = positions
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, passed)| passed.hash == last.hash)
        .nth(limit - 1)
        .map(|(index, _)| index)?;
    let Some(rules) = &variant.perpetual else {
        return Some(Ruling::Draw);
    };
    let since = &positions[first + 1..];
    let players = state.active_players(variant);
    let ruling = |guilty: Vec<Color>, reason: WinReason| {
        if guilty.is_empty() || guilty.len() == players.len() {
            Ruling::Draw
        } else {
            Ruling::Lose(guilty, reason)
        }
    };
    let checking: Vec<Color> = players
        .iter()
        .copied()
        .filter(|&color| {
            let mut given = since
                .iter()
                .filter(|passed| passed.by == Some(color))
                .map(|passed| passed.checks);
            given
                .next()
                .is_some_and(|checks| given.fold(checks, |all, checks| all & checks) != 0)
        })
        .collect();
    if !checking.is_empty() {
        return Some(ruling(checking, WinReason::PerpetualCheck));
    }
    let chasing = if rules.chase {
        chasers(variant, rules, state, since).unwrap_or_default()
    } else {
        Vec::new()
    };
    Some(ruling(chasing, WinReason::PerpetualChase))
}

/// The players who newly threatened one and the same piece with each of their moves in `since`, the
/// last turns of `state`. `None` when those turns did more than move pieces about: such a run of
/// moves cannot be played back.
fn chasers(variant: &Variant, rules: &PerpetualRules, state: &GameState, since: &[Passed]) -> Option<Vec<Color>> {
    let events = &state.history[state.history.len().checked_sub(since.len())?..];
    if events
        .iter()
        .zip(since)
        .any(|(event, passed)| Some(event.color) != passed.by)
    {
        return None;
    }
    // Every piece is told apart by where it stands now.
    let mut board = state.board.clone();
    let mut names: Vec<Option<u16>> = (0u16..)
        .zip(board.squares())
        .map(|(name, square)| board.get(square).map(|_| name))
        .collect();
    let mut hunted: [Option<Vec<u16>>; COLORS.len()] = Default::default();
    for (event, passed) in events.iter().zip(since).rev() {
        let (after, named) = (board.clone(), names.clone());
        undo(event, &mut board, &mut names)?;
        let chased = if passed.checks == 0 {
            new_threats(variant, rules, [(&board, &names), (&after, &named)], event.color)
        } else {
            Vec::new()
        };
        keep_common(&mut hunted[event.color.index()], &chased);
    }
    Some(
        COLORS
            .iter()
            .copied()
            .filter(|color| hunted[color.index()].as_ref().is_some_and(|names| !names.is_empty()))
            .collect(),
    )
}

/// Leaves in `hunted` the pieces that one more move of the player chased too.
fn keep_common(hunted: &mut Option<Vec<u16>>, chased: &[u16]) {
    *hunted = Some(match hunted {
        None => chased.to_vec(),
        Some(hunted) => chased.iter().copied().filter(|name| hunted.contains(name)).collect(),
    });
}

/// Takes back a move that did nothing but bring a piece from one square to another.
fn undo(event: &MoveEvent, board: &mut Board, names: &mut [Option<u16>]) -> Option<()> {
    if event.mv.action.as_deref() == Some(PASS_ACTION) {
        return Some(());
    }
    let plain = event.revealed.is_none() && event.mv.action.is_none() && is_quiet(event) && event.pushed.is_empty();
    let (from, to) = (event.mv.from, event.landed);
    if !plain || from == to || board.get(from).is_some() {
        return None;
    }
    let piece = board.get(to)?;
    board.set(to, None);
    board.set(from, Some(piece));
    let name = names[board.index(to)].take();
    names[board.index(from)] = name;
    Some(())
}

/// Whether a move took nothing and changed no piece, as far as its mover knows.
pub(crate) fn is_quiet(event: &MoveEvent) -> bool {
    event.captured.is_none()
        && event.promoted_to.is_none()
        && event.transformed.is_none()
        && event.destroyed.is_empty()
        && event.turned.is_empty()
        && event.heroes.is_empty()
}

/// The ruling after the last turn of `trail` in a game that hides something. Its player loses when
/// its sight has come back as often as `[perpetual]` says and it forced that; with two players the
/// moves of the other one in the same stretch count too, each judged by what it saw itself.
pub(crate) fn by_sight(variant: &Variant, trail: &[Turn]) -> Option<Ruling> {
    let rules = variant.perpetual.as_ref().filter(|rules| rules.by_sight)?;
    let (last, turn) = trail.iter().enumerate().next_back()?;
    let me = turn.by?;
    let alike: Vec<usize> = (0..=last)
        .rev()
        .filter(|&index| trail[index].by == Some(me) && trail[index].own == turn.own)
        .collect();
    let times = usize::from(rules.times);
    if alike.len() < times {
        return None;
    }
    let seen = |index: usize| sight_key(variant, &view::seen_board(variant, &trail[index].board, me));
    let now = seen(last);
    let first = alike
        .into_iter()
        .filter(|&index| index == last || seen(index) == now)
        .nth(times - 1)?;
    let stretch = first + 1..=last;
    let mine = fault(variant, rules, trail, me, stretch.clone())?;
    let reason = |fault: Fault| match fault {
        Fault::Check => WinReason::PerpetualCheck,
        Fault::Chase => WinReason::PerpetualChase,
    };
    if variant.players().len() == 2
        && let Some(theirs) = fault(variant, rules, trail, me.opposite(), stretch)
    {
        if theirs == mine {
            return Some(Ruling::Draw);
        }
        if theirs > mine {
            return Some(Ruling::Lose(vec![me.opposite()], reason(theirs)));
        }
    }
    Some(Ruling::Lose(vec![me], reason(mine)))
}

/// What `color` did with every one of its turns in `stretch`, judged by what it saw.
fn fault(
    variant: &Variant,
    rules: &PerpetualRules,
    trail: &[Turn],
    color: Color,
    stretch: RangeInclusive<usize>,
) -> Option<Fault> {
    let mut names = Names::default();
    let mut checks: Option<u8> = None;
    let mut hunted: Option<Vec<u16>> = None;
    for index in stretch.filter(|&index| trail[index].by == Some(color)) {
        if !trail[index].quiet {
            return None;
        }
        let before = view::seen_board(variant, &trail[index.checked_sub(1)?].board, color);
        let known = names.look(&before);
        let after = view::seen_board(variant, &trail[index].board, color);
        let named = names.look(&after);
        let given = checks_by(variant, &after, color);
        checks = Some(checks.map_or(given, |all| all & given));
        let chased = if given == 0 {
            new_threats(variant, rules, [(&before, &known), (&after, &named)], color)
        } else {
            Vec::new()
        };
        keep_common(&mut hunted, &chased);
    }
    if checks.is_some_and(|checks| checks != 0) {
        Some(Fault::Check)
    } else if rules.chase && hunted.is_some_and(|hunted| !hunted.is_empty()) {
        Some(Fault::Chase)
    } else {
        None
    }
}

/// Tells the pieces a player sees apart from one look to the next: a piece that stays is the same
/// one, and one that turns up is taken for a piece of its kind that has gone from where it was.
#[derive(Default)]
struct Names {
    known: Vec<(u16, Option<Square>, Color, KindId)>,
}

impl Names {
    /// The name of the piece on each square of `board`, which holds what the player sees now.
    fn look(&mut self, board: &Board) -> Vec<Option<u16>> {
        let mut names = vec![None; board.area()];
        let mut fresh: Vec<(Square, Piece)> = Vec::new();
        let is = |known: &(u16, Option<Square>, Color, KindId), piece: Piece| {
            (known.2, known.3) == (piece.color, piece.kind)
        };
        for known in &mut self.known {
            if known
                .1
                .is_some_and(|square| !board.get(square).is_some_and(|piece| is(known, piece)))
            {
                known.1 = None;
            }
        }
        for (square, piece) in board.pieces() {
            match self.known.iter().find(|known| known.1 == Some(square)) {
                Some(known) => names[board.index(square)] = Some(known.0),
                None => fresh.push((square, piece)),
            }
        }
        for (square, piece) in fresh {
            let gone = self
                .known
                .iter()
                .position(|known| known.1.is_none() && is(known, piece));
            let index = gone.unwrap_or_else(|| {
                let name = u16::try_from(self.known.len()).unwrap_or(u16::MAX);
                self.known.push((name, None, piece.color, piece.kind));
                self.known.len() - 1
            });
            self.known[index].1 = Some(square);
            names[board.index(square)] = Some(self.known[index].0);
        }
        names
    }
}

/// The players whose royal piece `color` attacks on `board`, a bit each.
pub(crate) fn checks_by(variant: &Variant, board: &Board, color: Color) -> u8 {
    board
        .pieces()
        .filter(|(square, piece)| {
            piece.color != color && variant.holds_royal(*piece) && movegen::is_attacked(variant, board, *square, color)
        })
        .fold(0, |checks, (_, piece)| checks | 1 << piece.color.index())
}

/// A key of the pieces of `color` on `board`.
pub(crate) fn own_key(board: &Board, color: Color) -> u64 {
    pieces_key(board, |piece| piece.color == color)
}

/// A key of what a player sees: the pieces on `board`, and the map.
fn sight_key(variant: &Variant, board: &Board) -> u64 {
    let mut key = pieces_key(board, |_| true);
    if variant.map_may_change() {
        for (index, &tile) in (0u64..).zip(board.tiles()) {
            key ^= mix((index << 8 | u64::from(tile)).wrapping_add(0x1F83_D9AB_FB41_BD6B));
        }
        key ^= mix(u64::from(board.portal_stop()).wrapping_add(0x9B05_688C_2B3E_6C1F));
    }
    key
}

fn pieces_key(board: &Board, counts: impl Fn(Piece) -> bool) -> u64 {
    let mut key = 0;
    for (square, piece) in board.pieces().filter(|(_, piece)| counts(*piece)) {
        let packed = (board.index(square) as u64) << 24
            | u64::from(piece.kind.0) << 8
            | (piece.color.index() as u64) << 1
            | u64::from(piece.hidden);
        key ^= mix(packed.wrapping_add(0xA24B_AED4_963E_E407));
        for (slot, rider) in (1u64..).zip(piece.cargo.iter()) {
            key ^= mix((slot << 48 | packed).wrapping_add(u64::from(rider.0) << 8 ^ 0x510E_527F_ADE6_82D1));
        }
    }
    key
}

/// The names of the enemy pieces that the move of `hunter` between two boards, each with the names
/// of its pieces, threatens and that it did not threaten before.
fn new_threats(
    variant: &Variant,
    rules: &PerpetualRules,
    [(before, known), (after, named)]: [(&Board, &[Option<u16>]); 2],
    hunter: Color,
) -> Vec<u16> {
    let mut new = threats(variant, rules, after, hunter, named);
    if new.is_empty() {
        return Vec::new();
    }
    let old = threats(variant, rules, before, hunter, known);
    new.retain(|threat| {
        !old.iter().any(|known| known.name == threat.name) && !stood_by(variant, rules, before, threat)
    });
    let mut names: Vec<u16> = new.into_iter().map(|threat| threat.name).collect();
    names.dedup();
    names
}

/// Whether the hunter of `threat` could take its victim before the move as well, and was itself
/// threatened there: then the move saved the hunter, and it chases nothing by staying.
fn stood_by(variant: &Variant, rules: &PerpetualRules, before: &Board, threat: &Threat) -> bool {
    let takes = |from: Square, on: Square| {
        captures(variant, before, from)
            .into_iter()
            .find(|capture| capture.taken_on() == on)
    };
    let Some(hunter) = before.get(threat.from) else {
        return false;
    };
    takes(threat.from, threat.on).is_some()
        && before.pieces().any(|(from, piece)| {
            piece.color != hunter.color
                && takes(from, threat.from)
                    .is_some_and(|capture| wins_something(variant, rules, before, &capture, hunter))
        })
}

/// A piece that could take another one and win something by it.
struct Threat {
    from: Square,
    on: Square,
    /// The name of the piece on `on`.
    name: u16,
}

/// What `hunter` threatens on `board`, as the chase rule sees it, sorted by the names of the victims.
fn threats(
    variant: &Variant,
    rules: &PerpetualRules,
    board: &Board,
    hunter: Color,
    names: &[Option<u16>],
) -> Vec<Threat> {
    let free = |kind: KindId| variant.kind(kind).royal || rules.free[usize::from(kind.0)];
    let mut out: Vec<Threat> = Vec::new();
    for (from, piece) in board.pieces() {
        if piece.color != hunter || free(piece.kind) {
            continue;
        }
        for capture in captures(variant, board, from) {
            let on = capture.taken_on();
            let Some(victim) = board.get(on) else { continue };
            let Some(name) = names[board.index(on)] else { continue };
            if !variant.kind(victim.kind).royal
                && !(rules.free[usize::from(victim.kind.0)] && !has_grown(variant, victim, on))
                && wins_something(variant, rules, board, &capture, victim)
            {
                out.push(Threat { from, on, name });
            }
        }
    }
    out.sort_by_key(|threat| threat.name);
    out
}

/// The captures of the piece on `from` that do not leave its royal piece attacked.
fn captures(variant: &Variant, board: &Board, from: Square) -> Vec<Candidate> {
    let mut found = movegen::candidates_from(variant, board, None, None, from);
    found.retain(|candidate| candidate.takes(board) && !leaves_royal(variant, board, candidate));
    found
}

fn leaves_royal(variant: &Variant, board: &Board, candidate: &Candidate) -> bool {
    let mut next = board.clone();
    movegen::execute(variant, &mut next, candidate, None);
    let mover = candidate.piece.color;
    if variant.players().len() == 2 {
        return royal_attacked(variant, &next, mover);
    }
    let danger = 1 << mover.index();
    variant
        .players()
        .iter()
        .any(|&color| color != mover && checks_by(variant, &next, color) & danger != 0)
}

/// Whether a `free` piece stands where one of its rules starts to work (a soldier past the river).
/// One whose rules work everywhere has always grown.
fn has_grown(variant: &Variant, piece: Piece, square: Square) -> bool {
    let mut zones = variant
        .kind(piece.kind)
        .rules
        .iter()
        .filter_map(|rule| rule.from_zone)
        .peekable();
    zones.peek().is_none() || zones.any(|zone| variant.in_zone(zone, piece.color, square))
}

/// Whether `capture` would win something: nothing takes back, or the victim is `prized` and the
/// hunter is not. Two pieces of a kind that attack each other only offer a trade.
fn wins_something(
    variant: &Variant,
    rules: &PerpetualRules,
    board: &Board,
    capture: &Candidate,
    victim: Piece,
) -> bool {
    let hunter = capture.piece;
    if victim.kind == hunter.kind
        && captures(variant, board, capture.taken_on())
            .iter()
            .any(|back| back.taken_on() == capture.from)
    {
        return false;
    }
    let prized = |piece: Piece| rules.prized[usize::from(piece.kind.0)];
    if prized(victim) && !prized(hunter) {
        return true;
    }
    let mut next = board.clone();
    movegen::execute(variant, &mut next, capture, None);
    let landed = movegen::final_square(variant, capture, true);
    let protected = next.pieces().any(|(from, piece)| {
        piece.color == victim.color
            && captures(variant, &next, from)
                .iter()
                .any(|back| back.taken_on() == landed)
    });
    !protected
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piece::PieceDef;
    use crate::variant::VariantDef;

    macro_rules! data_file {
        ($path:literal) => {
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/", $path))
        };
    }

    fn xiangqi(setup: [&str; 10]) -> Variant {
        let mut def = VariantDef::from_toml(data_file!("variants/xiangqi.toml")).unwrap();
        def.setup = setup.map(str::to_string).to_vec();
        let pieces = [
            data_file!("pieces/general.toml"),
            data_file!("pieces/advisor.toml"),
            data_file!("pieces/elephant.toml"),
            data_file!("pieces/horse.toml"),
            data_file!("pieces/chariot.toml"),
            data_file!("pieces/cannon.toml"),
            data_file!("pieces/soldier.toml"),
        ]
        .map(|text| PieceDef::from_toml(text).unwrap());
        Variant::build(&def, &pieces, &[]).unwrap()
    }

    /// The squares of the pieces White threatens in the starting position.
    fn threatened(setup: [&str; 10]) -> Vec<String> {
        let variant = xiangqi(setup);
        let board = variant.initial_board();
        let squares: Vec<Square> = board.squares().collect();
        let names: Vec<Option<u16>> = (0u16..)
            .zip(&squares)
            .map(|(name, square)| board.get(*square).map(|_| name))
            .collect();
        let rules = variant.perpetual.as_ref().unwrap();
        let mut found: Vec<String> = threats(&variant, rules, &board, Color::White, &names)
            .iter()
            .map(|threat| threat.on.to_string())
            .collect();
        found.sort();
        found.dedup();
        found
    }

    #[test]
    fn a_threat_would_win_something() {
        // The chariot on a5 looks at the horse on a7 and the soldier on c5, which has crossed the
        // river; the chariot on i4 at the soldier on i7, which has not.
        assert_eq!(
            threatened(["3g5", "9", "9", "h7s", "9", "R1s6", "8R", "9", "9", "5G3"]),
            ["a7", "c5"]
        );
        // Protected by the chariot behind it, the horse is no prey.
        assert_eq!(
            threatened(["r2g5", "9", "9", "h8", "9", "R8", "9", "9", "9", "5G3"]),
            Vec::<String>::new()
        );
        // A pinned protector does not protect: the horse on d8, which looks at b7, shields its
        // general.
        assert_eq!(
            threatened(["3g5", "9", "3h5", "1c7", "9", "1R7", "9", "9", "9", "3RG4"]),
            ["b7", "d8"]
        );
    }
}
