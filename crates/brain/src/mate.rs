//! Forced wins in a few moves (roadmap 28): the solver behind the puzzles. It works from the rules
//! alone, so it knows the mates of every variant of two players where a turn is one move, whatever
//! ends the game there: checkmate, a stalemate that loses, a race. A turn that ends with the duck
//! (roadmap 46) is one move too, in two steps: every place of the duck is looked at.
//!
//! Where two teams play at two tables (bughouse, roadmap 48) the solver plays both partners of a team
//! and counts the moves of both, down to the one that takes a king.

use std::collections::HashMap;
use std::time::Instant;

use chess_core::{Color, GameState, Move, Outcome, Variant, movegen};

use crate::position::position_key;

/// The solver gave up: it visited as many positions as it may, or its time was up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfNodes;

type Found<T> = Result<T, OutOfNodes>;

/// How many moves a puzzle of `variant` leaves out at its end. Where two teams play nobody is mated: a
/// king falls. But one that falls to the next move but one of the team, whatever anybody does, is lost
/// already, and to play those moves is no riddle: that is the mate a puzzle asks for (roadmap 48).
pub fn left_out(variant: &Variant) -> u32 {
    if variant.teams { 2 } else { 0 }
}

/// Looks for wins the other side cannot avoid. It remembers what it worked out, so asking about the
/// positions along one line costs little more than asking about the first.
pub struct MateSolver<'a> {
    variant: &'a Variant,
    nodes: u64,
    limit: u64,
    deadline: Option<Instant>,
    /// Only look at attacks that give check, which is most of what wins and quickly searched.
    checks_only: bool,
    /// Whether the side to move wins within that many moves, by position.
    known: HashMap<(u64, u32), bool>,
    /// The last reply that held against an attack, by the moves left and the step of the turn: it
    /// often holds again.
    held: Vec<Option<Move>>,
}

impl<'a> MateSolver<'a> {
    /// A solver that looks at `limit` positions at most, over all the questions it is asked.
    pub fn new(variant: &'a Variant, limit: u64) -> MateSolver<'a> {
        MateSolver {
            variant,
            nodes: 0,
            limit,
            deadline: None,
            checks_only: false,
            known: HashMap::new(),
            held: Vec::new(),
        }
    }

    /// Leaves out the attacks that neither win at once nor give check (nor take something, where the
    /// partner gets it): a win found this way is a win, but there may be others, and shorter ones. It looks into no turn of two steps.
    pub fn checks_only(mut self) -> MateSolver<'a> {
        self.checks_only = true;
        self
    }

    /// Gives up at `deadline` too.
    pub fn until(mut self, deadline: Instant) -> MateSolver<'a> {
        self.deadline = Some(deadline);
        self
    }

    /// How many positions it has looked at.
    pub fn nodes(&self) -> u64 {
        self.nodes
    }

    fn after(&mut self, state: &GameState, mv: &Move) -> Found<Option<GameState>> {
        self.nodes += 1;
        let late = || self.deadline.is_some_and(|deadline| Instant::now() >= deadline);
        if self.nodes > self.limit || (self.nodes % 64 == 0 && late()) {
            return Err(OutOfNodes);
        }
        let mut next = state.clone();
        Ok(next.apply(self.variant, mv).is_ok().then_some(next))
    }

    /// Every step of the side to move, with the position it leads to: wins first, then checks.
    fn attacks(&mut self, state: &GameState) -> Found<Vec<(Move, GameState)>> {
        let mover = state.to_move;
        let mut out: Vec<(u8, Move, GameState)> = Vec::new();
        for mv in state.legal_moves(self.variant) {
            let Some(next) = self.after(state, &mv)? else { continue };
            // A turn of several moves is not looked into, but for the duck that ends one.
            if next.outcome.is_none() && next.to_move == mover && (self.checks_only || !next.moves_duck()) {
                continue;
            }
            // A piece for the partner is worth a look too, where one plays.
            let hands_over = self.variant.teams && next.history.last().is_some_and(|event| event.captured.is_some());
            let rank = if self.won(&next, mover) {
                0
            } else if next.outcome.is_none() && next.to_move != mover && self.threatens(&next, mover) {
                1
            } else if hands_over {
                2
            } else if self.checks_only {
                continue;
            } else {
                3
            };
            out.push((rank, mv, next));
        }
        out.sort_by_key(|(rank, _, _)| *rank);
        Ok(out.into_iter().map(|(_, mv, next)| (mv, next)).collect())
    }

    /// Whether the side to move wins within `moves` moves of its own, whatever the other side does.
    pub fn wins(&mut self, state: &GameState, moves: u32) -> Found<bool> {
        if moves == 0 || state.outcome.is_some() {
            return Ok(false);
        }
        let key = (position_key(self.variant, state), moves);
        if let Some(&known) = self.known.get(&key) {
            return Ok(known);
        }
        if self.variant.teams {
            let now = self.takes_royal(state);
            if now || moves <= 2 {
                let found = now || (moves == 2 && self.waits_for_partner(state)?);
                self.known.insert(key, found);
                return Ok(found);
            }
        }
        let mover = state.to_move;
        let mut found = false;
        for (_, next) in self.attacks(state)? {
            if self.pays(&next, mover, moves)? {
                found = true;
                break;
            }
            // The wins come first: with one move left, the rest cannot do it.
            if moves == 1 {
                break;
            }
        }
        self.known.insert(key, found);
        Ok(found)
    }

    /// Whether `mover` wins from the position a step of theirs led to, `moves` moves counted with the
    /// one that the step belongs to.
    fn pays(&mut self, next: &GameState, mover: Color, moves: u32) -> Found<bool> {
        if next.outcome.is_some() {
            return Ok(self.won(next, mover));
        }
        if next.to_move == mover {
            return self.wins(next, moves);
        }
        // The opponent in between could not move at all.
        if self.variant.same_side(next.to_move, mover) {
            return self.wins(next, moves - 1);
        }
        Ok(moves > 1 && self.lost(next, moves - 1)?)
    }

    /// Whether the side to move loses, whatever it plays, within `moves` more moves of the other
    /// side.
    pub fn lost(&mut self, state: &GameState, moves: u32) -> Found<bool> {
        if state.outcome.is_some() {
            return Ok(self.beaten(state, state.to_move));
        }
        if self.variant.teams && moves == 1 {
            return self.falls_next(state);
        }
        let slot = usize::try_from(moves).unwrap_or(usize::MAX / 2) * 2 + usize::from(state.moves_duck());
        if self.held.len() <= slot {
            self.held.resize(slot + 1, None);
        }
        let mover = state.to_move;
        let mut replies = state.legal_moves(self.variant);
        if let Some(held) = &self.held[slot]
            && let Some(index) = replies.iter().position(|mv| mv == held)
        {
            replies.swap(0, index);
        }
        for mv in replies {
            let Some(next) = self.after(state, &mv)? else { continue };
            let still = if next.outcome.is_some() {
                self.beaten(&next, mover)
            } else if !self.variant.same_side(next.to_move, mover) {
                self.wins(&next, moves)?
            } else {
                // The duck of the same turn, or a partner whose opponent cannot move; a turn of several
                // moves is not looked into.
                (next.moves_duck() || next.to_move != mover) && self.lost(&next, moves)?
            };
            if !still {
                self.held[slot] = Some(mv);
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether a puzzle is over with a move of `mover` that led to `state`: the game is won, or as good as
    /// won ([`left_out`]).
    pub fn decided(&mut self, state: &GameState, mover: Color) -> Found<bool> {
        if state.outcome.is_some() {
            return Ok(self.won(state, mover));
        }
        let left = left_out(self.variant);
        Ok(left > 0 && !self.variant.same_side(state.to_move, mover) && self.lost(state, left)?)
    }

    /// The fewest moves the side to move wins in, up to `most`.
    pub fn distance(&mut self, state: &GameState, most: u32) -> Found<Option<u32>> {
        for moves in 1..=most {
            if self.wins(state, moves)? {
                return Ok(Some(moves));
            }
        }
        Ok(None)
    }

    /// A first move that wins within `moves` moves.
    pub fn first(&mut self, state: &GameState, moves: u32) -> Found<Option<Move>> {
        if !self.wins(state, moves)? {
            return Ok(None);
        }
        Ok(self.solutions(state, moves)?.into_iter().next())
    }

    /// Every first move that wins within `moves` moves.
    pub fn solutions(&mut self, state: &GameState, moves: u32) -> Found<Vec<Move>> {
        let mover = state.to_move;
        let mut out = Vec::new();
        for (mv, next) in self.attacks(state)? {
            if self.pays(&next, mover, moves)? {
                out.push(mv);
            }
        }
        Ok(out)
    }

    /// How many moves the side that wins still needs after a step of `loser`, up to `moves`; one more
    /// when that is not enough.
    fn needed(&mut self, next: &GameState, loser: Color, moves: u32) -> Found<u32> {
        if next.outcome.is_some() || !self.variant.same_side(next.to_move, loser) {
            return Ok(self.distance(next, moves)?.unwrap_or(moves + 1));
        }
        for needed in 1..=moves {
            if self.lost(next, needed)? {
                return Ok(needed);
            }
        }
        Ok(moves + 1)
    }

    /// The reply of the side that loses within `moves` moves: the one that holds out longest, a
    /// capture among those that hold out as long.
    pub fn best_defence(&mut self, state: &GameState, moves: u32) -> Found<Option<Move>> {
        let mut best: Option<((u32, bool), Move)> = None;
        for mv in state.legal_moves(self.variant) {
            let Some(next) = self.after(state, &mv)? else { continue };
            let holds = self.needed(&next, state.to_move, moves)?;
            let takes = next.history.last().is_some_and(|event| event.captured.is_some());
            if best.as_ref().is_none_or(|(score, _)| (holds, takes) > *score) {
                best = Some(((holds, takes), mv));
            }
        }
        Ok(best.map(|(_, mv)| mv))
    }

    /// The whole line from a position won in `moves` moves, step by step: the first winning move of
    /// every turn and the best defence in between.
    pub fn line(&mut self, state: &GameState, moves: u32) -> Found<Vec<Move>> {
        let mover = state.to_move;
        let mut line = Vec::new();
        let mut state = state.clone();
        let mut left = moves;
        while left > 0 && state.outcome.is_none() {
            let attacks = self.variant.same_side(state.to_move, mover);
            let step = if attacks {
                self.solutions(&state, left)?.into_iter().next()
            } else {
                self.best_defence(&state, left)?
            };
            let Some(step) = step else { break };
            let Some(next) = self.after(&state, &step)? else { break };
            line.push(step);
            if attacks && next.to_move != state.to_move {
                left -= 1;
            }
            state = next;
        }
        Ok(line)
    }

    /// Whether `state` is over and `color` won it, or its partner did.
    fn won(&self, state: &GameState, color: Color) -> bool {
        matches!(&state.outcome, Some(Outcome::Win { winner, .. }) if self.variant.same_side(*winner, color))
    }

    /// Whether `state` is over and the opponents of `color` won it.
    fn beaten(&self, state: &GameState, color: Color) -> bool {
        matches!(&state.outcome, Some(Outcome::Win { winner, .. }) if !self.variant.same_side(*winner, color))
    }

    /// Whether the move `mover` just made attacks the enemy royal piece. Nobody has to answer that where
    /// the king is taken, not mated, but whoever does not loses it.
    fn threatens(&self, next: &GameState, mover: Color) -> bool {
        if self.variant.teams {
            return attacks_rival(self.variant, next, mover);
        }
        next.in_check(self.variant)
    }

    /// Where two teams play: whether the side to move takes the king of its opponent now.
    fn takes_royal(&mut self, state: &GameState) -> bool {
        self.nodes += 1;
        attacks_rival(self.variant, state, state.to_move)
    }

    /// Where two teams play: whether the side to move wins with its partner's next move, for all it does
    /// itself. Its partner sits at the other table, and what it takes now comes too late to help there.
    fn waits_for_partner(&mut self, state: &GameState) -> Found<bool> {
        let mover = state.to_move;
        let rival = self.variant.rival(mover);
        let alone = !self.plays_at_both(state);
        // Its own opponent moves next: then the partner has to stand ready to take the king already, and
        // all that is left to do is to keep the own one.
        if !alone
            && rival == Some(self.variant.next_player(mover))
            && !self
                .variant
                .partner(mover)
                .is_some_and(|partner| attacks_rival(self.variant, state, partner))
        {
            return Ok(false);
        }
        for mv in state.legal_moves(self.variant) {
            let Some(next) = self.after(state, &mv)? else { continue };
            if next.outcome.is_some() {
                continue;
            }
            if rival == Some(next.to_move) {
                if self.lost(&next, 1)? {
                    return Ok(true);
                }
                continue;
            }
            // The partner's opponent moves next: any move will do.
            return self.pays(&next, mover, 2);
        }
        Ok(false)
    }

    /// Whether both tables of `state` have players, or one was left out.
    fn plays_at_both(&self, state: &GameState) -> bool {
        state.active_players(self.variant).len() > 2
    }

    /// Where two teams play: whether the side to move loses its own king or its partner's to the very
    /// next move, whatever it does.
    fn falls_next(&mut self, state: &GameState) -> Found<bool> {
        let next = self.variant.next_player(state.to_move);
        if self.variant.rival(state.to_move) == Some(next) || !self.plays_at_both(state) {
            return self.shut_in(state);
        }
        // It is the partner's king, at the other table: only a win of its own comes before that.
        Ok(attacks_rival(self.variant, state, next) && !self.takes_royal(state))
    }

    /// Where two teams play: whether the side to move loses its king to the next move at its table,
    /// whatever it does.
    fn shut_in(&mut self, state: &GameState) -> Found<bool> {
        let mut table = state.at_its_table(self.variant);
        for (index, hand) in table.hands.iter_mut().enumerate() {
            if index != state.to_move.index() {
                hand.clear();
            }
        }
        let key = (position_key(self.variant, &table), 0);
        if let Some(&known) = self.known.get(&key) {
            return Ok(known);
        }
        self.nodes += 1;
        let found = table.royal_falls(self.variant);
        self.known.insert(key, found);
        Ok(found)
    }
}

/// Where two teams play: whether `color` attacks the king of its opponent.
pub fn attacks_rival(variant: &Variant, state: &GameState, color: Color) -> bool {
    let Some(rival) = variant.rival(color) else {
        return false;
    };
    state
        .board
        .pieces()
        .filter(|(_, piece)| piece.color == rival && variant.holds_royal(*piece))
        .any(|(square, _)| movegen::is_attacked(variant, &state.board, square, color))
}
