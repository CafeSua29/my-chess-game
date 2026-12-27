//! Static evaluation, in centipawns, from the point of view of the side to move. It only uses what
//! the piece files say (`value`, `royal`, `promotes_to`) and the geometry of the board, never the
//! id of a piece.

use chess_core::{
    Board, Color, GameState, Geometry, KindId, MoveKind, MoveMode, Square, Variant, WinCondition, movegen,
};

use crate::position::army_value;

/// Centipawns per move of difference in mobility. Not counted where pieces carry others and shoot
/// (Cờ Tư Lệnh): there it takes most of the time of a position, and a bot that looks further instead
/// wins more games (roadmap 27, measured in `docs/rules/bots.md`).
const MOBILITY: i32 = 3;
/// What the difference in mobility is taken to be worth at most, where a search does not count the
/// moves of a position that is decided without them: 50 moves more than the opponent.
const MOBILITY_MOST: i32 = 150;
/// Most a piece gains for standing in the centre.
const CENTRE: i32 = 12;
/// Per rank a promoting piece has advanced.
const ADVANCE: i32 = 6;
/// Material lead from which the side ahead drives the enemy royal piece to the edge.
const WINNING_LEAD: i32 = 250;

/// Under `checks_to_win` (roadmap 21): what having given `n` checks is worth, `n²` times this. The
/// last checks matter most: they are closer to the win.
const CHECK_GIVEN: i32 = 120;

/// With a goal (`[goal]`): what a piece that wins by getting there gains on its way, divided by its
/// distance in king steps. One step away from the goal it is worth this much.
const GOAL_NEAR: i32 = 150;
/// A royal piece only sets out for its goal as the enemy army melts: it gains nothing against this
/// much material (about a full army short of a queen), everything against none. Measured in
/// `docs/rules/bots.md`: without this it walked into the open and lost more games than it won.
const GOAL_ARMY: i32 = 3000;
/// How many times [`GOAL_NEAR`] counts for a royal piece where nobody may give check (racing kings):
/// the race is the whole game.
const RACE: i32 = 4;

/// What a side loses, on top of the value of the pieces, when it has one piece left of a group it must
/// not lose altogether (`[[losses]]`, Cờ Tư Lệnh: ships, aircraft, the army), and when it has two.
/// Without it the bot spent its first ship or aircraft like any piece, and lost the game with the
/// second.
const SCARCE: [i32; 2] = [300, 150];

/// What a side loses for each enemy piece close enough to its royal piece to attack it with one move
/// more, where pieces carry others and shoot (Cờ Tư Lệnh, roadmap 30): without fog the search sees
/// a few moves, and this tells it which way the danger lies beyond them.
const EXPOSED: i32 = 40;

/// How far a piece of `kind` strikes, in king steps: its longest capturing move. A slide without a
/// `max` goes across the board (`size`).
fn reach(variant: &Variant, kind: KindId, size: u8) -> u8 {
    variant
        .kind(kind)
        .rules
        .iter()
        .filter(|rule| rule.mode != MoveMode::Move)
        .map(|rule| {
            let step = rule
                .vectors
                .iter()
                .map(|&(file, rank)| file.unsigned_abs().max(rank.unsigned_abs()))
                .max()
                .unwrap_or(0);
            match rule.kind {
                MoveKind::Slide => step.saturating_mul(if rule.max == 0 { size } else { rule.max }),
                _ => step,
            }
        })
        .max()
        .unwrap_or(0)
}

/// See [`EXPOSED`]: the enemy pieces of `board` within striking distance of the royal piece of
/// `color` on `royal`, plus one step.
fn exposure(variant: &Variant, board: &Board, color: Color, royal: Square) -> i32 {
    let size = board.width().max(board.height());
    let count = board
        .pieces()
        .filter(|(square, piece)| {
            if piece.color == color {
                return false;
            }
            let distance = variant.nearness(*square, royal);
            piece
                .members()
                .any(|member| distance <= reach(variant, member, size).saturating_add(1))
        })
        .count();
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// See [`SCARCE`]: what `color` loses for the groups that have become small.
fn scarcity(variant: &Variant, board: &Board, color: Color) -> i32 {
    variant
        .losses()
        .iter()
        .map(|group| {
            let left = board
                .pieces()
                .filter(|(_, piece)| piece.color == color)
                .flat_map(|(_, piece)| piece.real_members())
                .filter(|kind| group[usize::from(kind.0)])
                .take(SCARCE.len() + 1)
                .count();
            left.checked_sub(1)
                .and_then(|index| SCARCE.get(index))
                .copied()
                .unwrap_or(0)
        })
        .sum()
}

/// What the piece of `kind` and `color` on `square` gains for being close to its goal.
fn goal_bonus(variant: &Variant, color: Color, kind: KindId, square: Square) -> i32 {
    variant
        .goal_distance(color, kind, square)
        .map_or(0, |distance| GOAL_NEAR / i32::from(distance.max(1)))
}

/// What a side gains for its royal pieces being close to the goal (`bonus`, from [`goal_bonus`])
/// against `enemy` centipawns of material.
fn royal_goal(variant: &Variant, bonus: i32, enemy: i32) -> i32 {
    // In a race nobody attacks the royal pieces: they run from the first move on.
    if variant.no_checks {
        return bonus * RACE;
    }
    bonus * (GOAL_ARMY - enemy).max(0) / GOAL_ARMY
}

/// Whom `color` plays against: with two teams, whoever sits across the same table.
fn enemy_of(variant: &Variant, color: Color) -> Color {
    variant.rival(color).unwrap_or(color.opposite())
}

/// Value of the pieces `color` holds, under `[drops]`: as much as on the board. Those of a partner
/// count as well: what one of a team takes, the other may drop.
pub(crate) fn hand_value(variant: &Variant, state: &GameState, color: Color) -> i32 {
    std::iter::once(color)
        .chain(variant.partner(color))
        .filter_map(|holder| state.hands.get(holder.index()))
        .flat_map(|hand| hand.iter().zip(variant.kinds()))
        .map(|(&count, kind)| i32::from(count) * i32::try_from(kind.value).unwrap_or(0))
        .sum()
}

pub fn evaluate(variant: &Variant, state: &GameState) -> i32 {
    evaluate_within(variant, state, None)
}

/// [`evaluate`] for a search that only needs to know on which side of the window `alpha..beta` the
/// score lies: counting the moves of both sides is most of the work, and it is left out when the rest
/// is already further outside the window than the moves could bring it back ([`MOBILITY_MOST`]).
pub(crate) fn evaluate_within(variant: &Variant, state: &GameState, window: Option<(i32, i32)>) -> i32 {
    let mut extras = 0;
    if variant.drops.is_some() {
        extras +=
            hand_value(variant, state, state.to_move) - hand_value(variant, state, enemy_of(variant, state.to_move));
    }
    if variant.checks_to_win > 0 {
        let given = |color: Color| {
            let count = i32::from(state.checks[color.index()]);
            CHECK_GIVEN * count * count
        };
        extras += given(state.to_move) - given(enemy_of(variant, state.to_move));
    }
    let window = window.map(|(alpha, beta)| (alpha.saturating_sub(extras), beta.saturating_sub(extras)));
    board_score(variant, &state.board, state.to_move, window) + extras
}

/// [`evaluate`] for a search by `root` in a game of more than two (paranoid: everybody else plays
/// against `root`). From the point of view of the side to move: `root`'s material and placement
/// minus everybody else's when `root` is to move, the opposite otherwise. With two players, or two at
/// the table of `root`, it is [`evaluate`].
pub fn evaluate_for(variant: &Variant, state: &GameState, root: Color) -> i32 {
    if variant.players().len() <= 2 || variant.teams {
        return evaluate(variant, state);
    }
    let board = &state.board;
    let height = i32::from(board.height());
    let mut score = 0i32;
    for (square, piece) in board.pieces() {
        let kind = variant.kind(piece.kind);
        if kind.royal {
            continue;
        }
        let mut value =
            i32::try_from(army_value(variant, piece)).unwrap_or(i32::MAX / 64) + centre_bonus(variant, square);
        if !kind.promotes_to.is_empty() {
            let advanced = i32::from(variant.own(piece.color, square).1).clamp(0, height - 1);
            value += ADVANCE * advanced * advanced / (height - 1).max(1);
        }
        score += if piece.color == root { value } else { -value };
    }
    if state.to_move == root { score } else { -score }
}

/// How far the army of `color` is ahead of the average army of the others still on the board, in
/// centipawns: what "being ahead" means with more than two players, where [`evaluate_for`] (one
/// against all the rest together) starts deep below zero.
pub fn standing(variant: &Variant, board: &Board, color: Color) -> i32 {
    let mut armies: [Option<i32>; 6] = [None; 6];
    for (_, piece) in board.pieces() {
        let value = i32::try_from(army_value(variant, piece)).unwrap_or(i32::MAX / 256);
        *armies[piece.color.index()].get_or_insert(0) += value;
    }
    let own = armies[color.index()].unwrap_or(0);
    let others: Vec<i32> = (0..armies.len())
        .filter(|&index| index != color.index())
        .filter_map(|index| armies[index])
        .collect();
    let count = i32::try_from(others.len()).unwrap_or(1).max(1);
    own - others.iter().sum::<i32>() / count
}

/// [`evaluate`] on a bare board, for `to_move`. Works on boards missing a royal piece (the part of
/// the board a player sees in the fog): the royal pieces only matter when both are there.
pub fn evaluate_board(variant: &Variant, board: &Board, to_move: Color) -> i32 {
    board_score(variant, board, to_move, None)
}

/// [`evaluate_board`]; with a `window`, see [`evaluate_within`].
fn board_score(variant: &Variant, board: &Board, to_move: Color, window: Option<(i32, i32)>) -> i32 {
    if variant.win == WinCondition::LoseAll {
        return giveaway(variant, board, to_move);
    }
    let (width, height) = (i32::from(board.width()), i32::from(board.height()));
    let mut material = [0i32; 6];
    let mut placement = [0i32; 6];
    let mut royal: [Option<Square>; 6] = [None; 6];
    let mut royal_near = [0i32; 6];
    for (square, piece) in board.pieces() {
        let side = piece.color.index();
        let kind = variant.kind(piece.kind);
        let near = goal_bonus(variant, piece.color, piece.kind, square);
        if kind.royal {
            royal[side] = Some(square);
            royal_near[side] += near;
            continue;
        }
        if variant.holds_royal(piece) {
            royal[side] = Some(square);
        }
        placement[side] += near;
        material[side] += i32::try_from(army_value(variant, piece)).unwrap_or(i32::MAX / 4);
        placement[side] += centre_bonus(variant, square);
        if !kind.promotes_to.is_empty() {
            let advanced = i32::from(variant.own(piece.color, square).1);
            // Quadratic: the last ranks matter most.
            placement[side] += ADVANCE * advanced * advanced / (height - 1).max(1);
        }
    }
    let us = to_move.index();
    let them = enemy_of(variant, to_move).index();
    let mut score = material[us] - material[them] + placement[us] - placement[them];
    score += royal_goal(variant, royal_near[us], material[them]) - royal_goal(variant, royal_near[them], material[us]);

    score += scarcity(variant, board, enemy_of(variant, to_move)) - scarcity(variant, board, to_move);
    if variant.has_combined_arms()
        && let (Some(ours), Some(theirs)) = (royal[us], royal[them])
    {
        score += EXPOSED
            * (exposure(variant, board, enemy_of(variant, to_move), theirs) - exposure(variant, board, to_move, ours));
    }

    // A clear lead is turned into a win by cornering the enemy royal piece and walking up to it.
    let lead = material[us] - material[them];
    if lead.abs() >= WINNING_LEAD
        && let (Some(ours), Some(theirs)) = (royal[us], royal[them])
    {
        let (winner_royal, loser_royal, sign) = if lead > 0 {
            (ours, theirs, 1)
        } else {
            (theirs, ours, -1)
        };
        let cornered = CENTRE - centre_bonus(variant, loser_royal);
        let distance = if variant.geometry() == Geometry::Round {
            i32::from(variant.apart(winner_royal, loser_royal))
        } else {
            i32::from(winner_royal.file.abs_diff(loser_royal.file))
                + i32::from(winner_royal.rank.abs_diff(loser_royal.rank))
        };
        score += sign * (4 * cornered + 2 * (width + height - distance));
    }

    if !variant.has_combined_arms() {
        if window.is_some_and(|(alpha, beta)| score - MOBILITY_MOST >= beta || score + MOBILITY_MOST <= alpha) {
            return score;
        }
        let mobility = |color: Color| i32::try_from(movegen::mobility(variant, board, color)).unwrap_or(0);
        score += MOBILITY * (mobility(to_move) - mobility(enemy_of(variant, to_move)));
    }
    score
}

/// What one piece fewer than the opponent is worth in losing chess.
const GIVEN_AWAY: i32 = 100;

/// Losing chess (`lose_all`, roadmap 29): the side with fewer pieces is ahead, whatever they are
/// worth, and so is the side with fewer moves, which has fewer ways to escape the captures it will
/// be forced into but also fewer to make the opponent take.
fn giveaway(variant: &Variant, board: &Board, to_move: Color) -> i32 {
    let count = |color: Color| {
        i32::try_from(board.pieces().filter(|(_, piece)| piece.color == color).count()).unwrap_or(i32::MAX / 4)
    };
    let mobility = |color: Color| i32::try_from(movegen::mobility(variant, board, color)).unwrap_or(0);
    let them = to_move.opposite();
    GIVEN_AWAY * (count(them) - count(to_move)) + MOBILITY * (mobility(them) - mobility(to_move))
}

/// What a royal piece under attack is worth to the attacker, in [`evaluate_fog`]: a capture that
/// wins the game next move, unless the other side sees it coming.
pub const ROYAL_THREAT: i32 = 3000;

/// For the guesses of a board in the fog, from the side to move: material (pieces in hand too), the
/// way to the goal, the groups that have become small ([`SCARCE`]), plus [`ROYAL_THREAT`] when it
/// attacks an enemy royal piece, minus as much when
/// its own royal piece is attacked (under benedict an attack that stands is no threat). No
/// placement and no mobility: quiet moves score the same, so the army spreads out and explores
/// the fog instead of settling on the same squares.
pub fn evaluate_fog(variant: &Variant, state: &GameState) -> i32 {
    let board = &state.board;
    let us = state.to_move;
    let mut score = scarcity(variant, board, us.opposite()) - scarcity(variant, board, us);
    let mut material = [0i32; 2];
    let mut royal_near = [0i32; 2];
    if variant.drops.is_some() {
        score += hand_value(variant, state, us) - hand_value(variant, state, us.opposite());
    }
    for (square, piece) in board.pieces() {
        let kind = variant.kind(piece.kind);
        let (sign, side) = if piece.color == us { (1, 0) } else { (-1, 1) };
        let near = goal_bonus(variant, piece.color, piece.kind, square);
        if variant.holds_royal(piece)
            && !variant.benedict
            && movegen::is_attacked(variant, board, square, piece.color.opposite())
        {
            score -= sign * ROYAL_THREAT;
        }
        if kind.royal {
            royal_near[side] += near;
        } else {
            let value = i32::try_from(army_value(variant, piece)).unwrap_or(i32::MAX / 4);
            score += sign * (value + near);
            material[side] += value;
        }
    }
    score + royal_goal(variant, royal_near[0], material[1]) - royal_goal(variant, royal_near[1], material[0])
}

/// `CENTRE` on the middle squares, falling to 0 on the edge: the rim, on a round board.
fn centre_bonus(variant: &Variant, square: Square) -> i32 {
    let (file, width) = variant.on_its_table(square);
    let (width, height) = (i32::from(width), i32::from(variant.height));
    if variant.geometry() == Geometry::Round {
        return CENTRE * i32::from(square.rank) / (height - 1).max(1);
    }
    // Doubled coordinates keep the centre of an even board exact.
    let dx = (2 * i32::from(file) - (width - 1)).abs();
    let dy = (2 * i32::from(square.rank) - (height - 1)).abs();
    let worst = (width - 1).max(height - 1).max(1);
    CENTRE * (worst - dx.max(dy)).max(0) / worst
}
