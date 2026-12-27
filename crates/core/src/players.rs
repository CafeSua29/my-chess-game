//! Who plays a variant, in which order, and how each player's own coordinates sit on the board
//! (roadmap 15).
//!
//! Piece rules, setups and zones are written once, for White, in White's coordinates. A
//! [`Frame`] carries them over to another player: a square of White's coordinates goes to
//! `m · square + t` on the board, a move vector to `m · vector`. In a two-player game on a
//! rectangular board Black is White mirrored top to bottom, as it always was. On a square board
//! four players sit on the four sides, each turned a quarter of a turn from the one before; three
//! players take the first three of those seats (roadmap 24). On a hexagonal board the players sit
//! on the corners of the hexagon, turned by `360° / N`; five take the first five of six seats. On the
//! three-kingdoms board (roadmap 19) each player owns a third of the grid, upright, and the frames
//! only move White's third onto the others; the turn half round happens where a move crosses the
//! river (see [`kingdom_step`]). On a round board (roadmap 41) each player owns a slice of the
//! sectors, and the frames only turn White's slice onto the others.

use serde::{Deserialize, Serialize};

use crate::types::{Color, Square};

/// The shape of the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Geometry {
    /// Squares: `file` and `rank` are the columns and rows.
    #[default]
    Square,
    /// Flat-topped hexagons in axial coordinates: `file` is the column (vertical), `rank` the
    /// position along it. The six neighbours of a cell are `(±1, 0)`, `(0, ±1)`, `(1, -1)` and
    /// `(-1, 1)`. The board is the hexagon of radius `(width - 1) / 2` around the middle cell;
    /// the cells of the grid outside it are holes.
    Hex,
    /// Three kingdoms (Cờ Tam Quốc, roadmap 19): three halves of a xiangqi board, `height / 3`
    /// ranks each, stacked in the grid. Player `i` owns ranks `i·h..(i + 1)·h`, upright: its back
    /// rank first, the river bank last. Inside a half a step is a plain grid step; forward over
    /// the river it goes on into a neighbour's half, turned half round (see [`kingdom_step`]).
    Kingdoms,
    /// A round board (roadmap 41): `file` is the sector, to the right as seen from the rim, the last one
    /// next to the first;
    /// `rank` is the ring, 0 at the rim. Forward from the innermost ring a move goes over the middle
    /// into the sector across and on outwards (see [`round_step`]).
    Round,
}

impl Geometry {
    /// Whether moves go over seams, where the grid does not say what lies next to what: they are
    /// followed step by step.
    pub fn has_seams(self) -> bool {
        matches!(self, Geometry::Kingdoms | Geometry::Round)
    }

    /// How the step `(df, dr)` goes on once a move has crossed a seam that turns it.
    pub(crate) fn turn(self, df: i8, dr: i8) -> (i8, i8) {
        match self {
            // Over the middle of a round board it keeps going round the same way, and outwards.
            Geometry::Round => (df, dr.saturating_neg()),
            _ => (df.saturating_neg(), dr.saturating_neg()),
        }
    }
}

/// Maps a player's own coordinates onto the board: `board = m · own + t`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Frame {
    /// Row-major: `x' = m[0][0]·x + m[0][1]·y`, `y' = m[1][0]·x + m[1][1]·y`. Always an integer
    /// matrix with determinant ±1, so its inverse is one too.
    pub m: [[i8; 2]; 2],
    pub t: [i16; 2],
}

impl Frame {
    pub const IDENTITY: Frame = Frame {
        m: [[1, 0], [0, 1]],
        t: [0, 0],
    };

    /// White mirrored top to bottom on a board `height` ranks high: Black of a two-player game.
    pub const fn mirror(height: u8) -> Frame {
        Frame {
            m: [[1, 0], [0, -1]],
            t: [0, height as i16 - 1],
        }
    }

    /// The vector `(df, dr)` of White's coordinates in this player's direction. `None` only
    /// when a component leaves the `i8` range, which no rule of a 16x16 board comes near.
    pub fn orient(self, df: i8, dr: i8) -> (i8, i8) {
        let [[a, b], [c, d]] = self.m;
        let x = i16::from(a) * i16::from(df) + i16::from(b) * i16::from(dr);
        let y = i16::from(c) * i16::from(df) + i16::from(d) * i16::from(dr);
        (clamp_i8(x), clamp_i8(y))
    }

    /// The board square of the own square `(file, rank)`, if it is inside `width` x `height`.
    pub fn place(self, file: i16, rank: i16, width: u8, height: u8) -> Option<Square> {
        let [[a, b], [c, d]] = self.m;
        let x = i16::from(a) * file + i16::from(b) * rank + self.t[0];
        let y = i16::from(c) * file + i16::from(d) * rank + self.t[1];
        on_board(x, y, width, height)
    }

    /// The board square of White's square `square` for this player.
    pub fn carry(self, square: Square, width: u8, height: u8) -> Option<Square> {
        self.place(i16::from(square.file), i16::from(square.rank), width, height)
    }

    /// [`Frame::carry`] for a square anywhere on the board, not only in the player's own part: on
    /// the three-kingdoms board the halves of the others go round with the own one, on a round board
    /// all the sectors do.
    pub fn carry_round(self, square: Square, geometry: Geometry, width: u8, height: u8) -> Option<Square> {
        match geometry {
            Geometry::Kingdoms => {
                let rank = (i16::from(square.rank) + self.t[1]).rem_euclid(i16::from(height.max(1)));
                on_board(i16::from(square.file), rank, width, height)
            }
            Geometry::Round => {
                let file = (i16::from(square.file) + self.t[0]).rem_euclid(i16::from(width.max(1)));
                on_board(file, i16::from(square.rank), width, height)
            }
            Geometry::Square | Geometry::Hex => self.carry(square, width, height),
        }
    }

    /// The square [`Frame::carry_round`] carries to `square`.
    pub fn round_home(self, square: Square, geometry: Geometry, width: u8, height: u8) -> Option<Square> {
        let (mut file, mut rank) = self.own(square);
        match geometry {
            Geometry::Kingdoms => rank = rank.rem_euclid(i16::from(height.max(1))),
            Geometry::Round => file = file.rem_euclid(i16::from(width.max(1))),
            Geometry::Square | Geometry::Hex => {}
        }
        on_board(file, rank, width, height)
    }

    /// The own coordinates of a board square: the inverse of [`Frame::place`].
    pub fn own(self, square: Square) -> (i16, i16) {
        let [[a, b], [c, d]] = self.m;
        let (a, b, c, d) = (i16::from(a), i16::from(b), i16::from(c), i16::from(d));
        let det = a * d - b * c;
        let x = i16::from(square.file) - self.t[0];
        let y = i16::from(square.rank) - self.t[1];
        // det is ±1: dividing is multiplying.
        ((d * x - b * y) * det, (-c * x + a * y) * det)
    }

    /// `self` after `other`: first `other`, then `self`.
    const fn compose(self, other: Frame) -> Frame {
        let [[a, b], [c, d]] = self.m;
        let [[e, f], [g, h]] = other.m;
        Frame {
            m: [[a * e + b * g, a * f + b * h], [c * e + d * g, c * f + d * h]],
            t: [
                a as i16 * other.t[0] + b as i16 * other.t[1] + self.t[0],
                c as i16 * other.t[0] + d as i16 * other.t[1] + self.t[1],
            ],
        }
    }
}

fn clamp_i8(value: i16) -> i8 {
    i8::try_from(value).unwrap_or(if value < 0 { i8::MIN } else { i8::MAX })
}

fn on_board(x: i16, y: i16, width: u8, height: u8) -> Option<Square> {
    if x < 0 || y < 0 || x >= i16::from(width) || y >= i16::from(height) {
        return None;
    }
    Some(Square::new(u8::try_from(x).ok()?, u8::try_from(y).ok()?))
}

/// A quarter turn clockwise around the middle of an `n` x `n` board: the bottom side goes to the
/// left side. Own `(f, r)` lands on `(r, n - 1 - f)`.
const fn quarter_turn(n: u8) -> Frame {
    Frame {
        m: [[0, 1], [-1, 0]],
        t: [0, n as i16 - 1],
    }
}

/// A sixth of a turn clockwise around the middle cell `(c, c)` of a hexagonal board, in axial
/// coordinates: `(q, r)` relative to the middle goes to `(q + r, -q)`.
const fn sixth_turn(c: u8) -> Frame {
    let c = c as i16;
    // board = m · (own - centre) + centre, with m = [[1, 1], [-1, 0]].
    Frame {
        m: [[1, 1], [-1, 0]],
        t: [c - (c + c), c - (-c)],
    }
}

/// The frame of each player of a variant, in turn order. `Err` names what does not fit.
pub fn frames(players: &[Color], geometry: Geometry, width: u8, height: u8) -> Result<Vec<Frame>, String> {
    let n = players.len();
    match geometry {
        Geometry::Square => match n {
            2 => Ok(vec![Frame::IDENTITY, Frame::mirror(height)]),
            3 | 4 => {
                if width != height {
                    return Err(format!("{n} players need a square board, not {width}x{height}"));
                }
                let turn = quarter_turn(width);
                let mut out = vec![Frame::IDENTITY];
                for _ in 1..n {
                    let last = out[out.len() - 1];
                    out.push(turn.compose(last));
                }
                Ok(out)
            }
            _ => Err(format!("a board of squares seats 2, 3 or 4 players, not {n}")),
        },
        Geometry::Kingdoms => {
            if n != 3 {
                return Err(format!("the three-kingdoms board seats 3 players, not {n}"));
            }
            if width % 2 == 0 || width < 3 || height % 3 != 0 || height / 3 < 2 {
                return Err(format!(
                    "the three-kingdoms board needs an odd width and three halves of at least 2 ranks, not {width}x{height}"
                ));
            }
            let half = i16::from(height / 3);
            Ok((0..3)
                .map(|player| Frame {
                    m: Frame::IDENTITY.m,
                    t: [0, player * half],
                })
                .collect())
        }
        Geometry::Round => {
            if !(2..=4).contains(&n) {
                return Err(format!("a round board seats 2, 3 or 4 players, not {n}"));
            }
            let slice = i16::from(width) / n as i16;
            if width % 2 != 0 || i16::from(width) != slice * n as i16 || slice < 3 || height < 2 {
                return Err(format!(
                    "a round board needs an even number of sectors, as many for each of {n} players (3 or more), and 2 rings or more, not {width}x{height}"
                ));
            }
            Ok((0..n as i16)
                .map(|player| Frame {
                    m: Frame::IDENTITY.m,
                    t: [player * slice, 0],
                })
                .collect())
        }
        Geometry::Hex => {
            if width != height || width % 2 == 0 {
                return Err(format!(
                    "a hexagonal board needs an odd, square grid (2 x radius + 1), not {width}x{height}"
                ));
            }
            let step = match n {
                2 => 3,
                3 => 2,
                5 | 6 => 1,
                _ => return Err(format!("a hexagonal board seats 2, 3, 5 or 6 players, not {n}")),
            };
            let sixth = sixth_turn(width / 2);
            let mut turn = Frame::IDENTITY;
            for _ in 0..step {
                turn = sixth.compose(turn);
            }
            let mut out = vec![Frame::IDENTITY];
            for _ in 1..n {
                let last = out[out.len() - 1];
                out.push(turn.compose(last));
            }
            Ok(out)
        }
    }
}

/// How many files of holes lie between the boards of two tables (bughouse, roadmap 46): a knight on the
/// edge of one does not reach the other.
pub const TABLE_GAP: u8 = 2;

/// The four seats at two tables side by side on a grid `width` x `height` ([`TABLE_GAP`]). In turn
/// order: White at the bottom of the first table, Black at the top of the second, Red at the bottom of
/// the second and Blue at the top of the first; so the turns go from side to side, and the partners,
/// White and Red against Black and Blue, sit side by side.
pub fn table_frames(width: u8, height: u8) -> Result<Vec<Frame>, String> {
    if width % 2 != 0 || width < TABLE_GAP + 2 {
        return Err(format!(
            "two tables need two boards of the same width with {TABLE_GAP} files between them, not a width of {width}"
        ));
    }
    let across = i16::from(table_shift(width));
    let (near, far) = (Frame::IDENTITY, Frame::mirror(height));
    let second = |frame: Frame| Frame {
        t: [frame.t[0] + across, frame.t[1]],
        ..frame
    };
    Ok(vec![near, second(far), second(near), far])
}

/// How many files the second table lies to the right of the first one.
pub(crate) fn table_shift(width: u8) -> u8 {
    (width + TABLE_GAP) / 2
}

/// The steps of a king on a board of squares.
pub(crate) const KING_STEPS: [(i8, i8); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

/// The steps to the six cells that share an edge with a cell of a hexagonal board: the lines of the
/// hexagonal rook.
pub(crate) const HEX_STEPS: [(i8, i8); 6] = [(0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1)];

/// The steps to the six cells across the corners of a cell of a hexagonal board: the lines of the
/// hexagonal bishop.
pub(crate) const HEX_DIAGONALS: [(i8, i8); 6] = [(1, 1), (-1, -1), (2, -1), (-2, 1), (1, -2), (-1, 2)];

/// How many seats the board has that `n` players sit at: more than `n` when some stay empty (three
/// players on a cross, five on a hexagon). A map that is to look the same from every seat is turned
/// to all of them.
pub fn seats(n: u8, geometry: Geometry) -> u8 {
    match (geometry, n) {
        (Geometry::Square, 3) => 4,
        (Geometry::Hex, 5) => 6,
        _ => n,
    }
}

/// The half of a three-kingdoms board `square` lies in (0, 1 or 2: its owner's place in turn
/// order), and its rank inside that half (0 is the back rank).
pub fn kingdom_half(square: Square, height: u8) -> (u8, u8) {
    let half = (height / 3).max(1);
    (square.rank / half, square.rank % half)
}

/// Where one step `(df, dr)` (each -1, 0 or 1) from `square` leads on a three-kingdoms board of
/// `width` x `height` (see [`Geometry::Kingdoms`]), with whether it crossed the river.
///
/// Inside a half a step is a plain grid step. Forward from the river bank (`dr = 1` on a half's
/// last rank) it crosses into a neighbour's half, which is turned half round: it lands on that
/// half's river bank, on the mirrored file, and the rest of the move runs the other way (negate
/// its steps). Files left of the middle lead to the left neighbour, the ones right of it to the
/// right one, and the middle file to both: up to two squares (the "ngã ba"). A diagonal step goes
/// to the side where it crosses the middle line. The players sit counter-clockwise in turn order,
/// so a half's right neighbour is the next half.
pub fn kingdom_step(square: Square, df: i8, dr: i8, width: u8, height: u8) -> [Option<(Square, bool)>; 2] {
    let half = height / 3;
    let (owner, rank) = kingdom_half(square, height);
    let file = i16::from(square.file) + i16::from(df);
    let Ok(file) = u8::try_from(file) else {
        return [None, None];
    };
    if file >= width || owner >= 3 {
        return [None, None];
    }
    let rank = i16::from(rank) + i16::from(dr);
    if rank < 0 {
        return [None, None];
    }
    let rank = rank as u8;
    if rank < half {
        return [Some((Square::new(file, owner * half + rank), false)), None];
    }
    // Over the river: onto the neighbour's bank, mirrored.
    let into = |neighbour: u8| Some((Square::new(width - 1 - file, neighbour * half + half - 1), true));
    let (left, right) = ((owner + 2) % 3, (owner + 1) % 3);
    let middle = 2 * u16::from(width / 2);
    let crossing = u16::from(square.file) + u16::from(file);
    if crossing < middle {
        [into(left), None]
    } else if crossing > middle {
        [into(right), None]
    } else {
        [into(left), into(right)]
    }
}

/// Where one step `(df, dr)` (each -1, 0 or 1) from `square` leads on a round board of `width`
/// sectors and `height` rings (see [`Geometry::Round`]), with whether it crossed the middle; `None`
/// over the rim.
///
/// The sectors go round. Inwards from the innermost ring the step crosses the middle: onto the
/// innermost ring of the sector across, or for a diagonal step of the one next to it, further round
/// the same way; the rest of the move then runs outwards. Every step can be taken back.
pub fn round_step(square: Square, df: i8, dr: i8, width: u8, height: u8) -> Option<(Square, bool)> {
    let around = i16::from(width);
    let rank = i16::from(square.rank) + i16::from(dr);
    let over = rank >= i16::from(height);
    let across = if over { around / 2 } else { 0 };
    let file = (i16::from(square.file) + i16::from(df) + across).rem_euclid(around.max(1));
    let rank = if over { i16::from(height) - 1 } else { rank };
    on_board(file, rank, width, height).map(|square| (square, over))
}

/// King steps between two squares of a round board: round the sectors, or over the middle.
fn round_apart(a: Square, b: Square, width: u8, height: u8) -> u8 {
    let files = a.file.abs_diff(b.file);
    let files = files.min(width.saturating_sub(files));
    let around = files.max(a.rank.abs_diff(b.rank));
    // Up to the innermost ring, one step across, which every slanting step helps to turn, and out.
    let up_and_out = (2 * height).saturating_sub(1).saturating_sub(a.rank + b.rank);
    let over = up_and_out.max((width / 2).saturating_sub(files));
    around.min(over)
}

/// How close two squares are on the grid of a board, in king steps: what counts as next to each
/// other where a map is laid and where armies are set out. A round board closes on itself; the
/// cells of the other boards are taken as they lie on their grid.
pub fn grid_apart(geometry: Geometry, a: Square, b: Square, width: u8, height: u8) -> u8 {
    if geometry == Geometry::Round {
        round_apart(a, b, width, height)
    } else {
        a.file.abs_diff(b.file).max(a.rank.abs_diff(b.rank))
    }
}

/// How many sectors of a round board of `width` belong to each of `players`: the first player has the
/// first ones, and so on.
pub fn slice(width: u8, players: usize) -> u8 {
    width / u8::try_from(players.max(1)).unwrap_or(1)
}

/// The single steps a move of `(df, dr)` is made of on a board with seams: straight along the
/// longer axis first, then diagonally (the way a xiangqi horse goes, see
/// `crate::movegen::lame_path`).
pub fn unit_steps(df: i8, dr: i8) -> Vec<(i8, i8)> {
    let (ax, ay) = (df.unsigned_abs(), dr.unsigned_abs());
    let (sx, sy) = (df.signum(), dr.signum());
    let diagonal = ax.min(ay);
    let straight = ax.max(ay) - diagonal;
    let along = if ax > ay { (sx, 0) } else { (0, sy) };
    std::iter::repeat_n(along, usize::from(straight))
        .chain(std::iter::repeat_n((sx, sy), usize::from(diagonal)))
        .collect()
}

/// Whether the cell `square` of a `size` x `size` grid lies on the hexagonal board of radius
/// `size / 2`.
pub fn on_hexagon(square: Square, size: u8) -> bool {
    let c = i16::from(size / 2);
    let q = i16::from(square.file) - c;
    let r = i16::from(square.rank) - c;
    q.abs() <= c && r.abs() <= c && (q + r).abs() <= c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_player_frames_are_the_old_ones() {
        let frames = frames(&[Color::White, Color::Black], Geometry::Square, 8, 8).unwrap();
        assert_eq!(frames[0].orient(0, 1), (0, 1));
        assert_eq!(frames[1].orient(0, 1), (0, -1));
        assert_eq!(frames[1].orient(1, 2), (1, -2));
        assert_eq!(frames[1].carry(Square::new(4, 0), 8, 8), Some(Square::new(4, 7)));
        assert_eq!(frames[1].own(Square::new(4, 7)), (4, 0));
    }

    #[test]
    fn four_players_sit_on_the_four_sides() {
        let players = [Color::White, Color::Red, Color::Black, Color::Blue];
        let frames = frames(&players, Geometry::Square, 14, 14).unwrap();
        // Forward points up, right, down, left: from the bottom, left, top and right sides.
        let forward: Vec<(i8, i8)> = frames.iter().map(|frame| frame.orient(0, 1)).collect();
        assert_eq!(forward, [(0, 1), (1, 0), (0, -1), (-1, 0)]);
        // White's e1 (own a1 is the left of its back rank).
        let a1: Vec<Option<Square>> = frames.iter().map(|frame| frame.place(0, 0, 14, 14)).collect();
        assert_eq!(
            a1,
            [
                Some(Square::new(0, 0)),
                Some(Square::new(0, 13)),
                Some(Square::new(13, 13)),
                Some(Square::new(13, 0))
            ]
        );
        for frame in &frames {
            for square in [Square::new(3, 0), Square::new(6, 1), Square::new(13, 13)] {
                let board = frame.carry(square, 14, 14).unwrap();
                assert_eq!(frame.own(board), (i16::from(square.file), i16::from(square.rank)));
            }
        }
        // Three players take the first three of the four seats.
        assert_eq!(
            super::frames(&players[..3], Geometry::Square, 14, 14).unwrap(),
            frames[..3]
        );
        assert!(super::frames(&players[..1], Geometry::Square, 14, 14).is_err());
        assert!(super::frames(&players, Geometry::Square, 14, 12).is_err());
    }

    #[test]
    fn hexagonal_players_sit_on_the_corners() {
        // Radius 5: the bottom corner is f1 = (5, 0), the top one (5, 10).
        let size = 11;
        let bottom = Square::new(5, 0);
        assert!(on_hexagon(bottom, size) && on_hexagon(Square::new(5, 10), size));
        assert!(!on_hexagon(Square::new(0, 0), size) && !on_hexagon(Square::new(10, 10), size));
        assert_eq!(
            (0..size)
                .flat_map(|f| (0..size).map(move |r| Square::new(f, r)))
                .filter(|&s| on_hexagon(s, size))
                .count(),
            91
        );
        let six = [
            Color::White,
            Color::Red,
            Color::Blue,
            Color::Black,
            Color::Green,
            Color::Yellow,
        ];
        let frames = frames(&six, Geometry::Hex, size, size).unwrap();
        let corners: Vec<Square> = frames
            .iter()
            .map(|frame| frame.carry(bottom, size, size).unwrap())
            .collect();
        // The six corners of the hexagon, once each; the fourth player faces White.
        assert_eq!(corners[3], Square::new(5, 10));
        let mut sorted = corners.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 6);
        for (frame, corner) in frames.iter().zip(&corners) {
            assert!(on_hexagon(*corner, size));
            // Forward from the corner goes towards the middle.
            let (df, dr) = frame.orient(0, 1);
            let next = corner.offset(df, dr, size, size).unwrap();
            assert!(on_hexagon(next, size));
            assert_eq!(frame.own(*corner), (5, 0));
        }
        let three = frames_of(&[Color::White, Color::Red, Color::Black], size);
        assert_eq!(three[1].carry(bottom, size, size), Some(corners[2]));
        let two = frames_of(&[Color::White, Color::Black], size);
        assert_eq!(two[1].carry(bottom, size, size), Some(Square::new(5, 10)));
        // Five players take the first five of the six corners.
        assert_eq!(
            super::frames(&six[..5], Geometry::Hex, size, size).unwrap(),
            frames[..5]
        );
        assert!(super::frames(&six[..4], Geometry::Hex, size, size).is_err());
    }

    #[test]
    fn a_round_board_closes_and_its_middle_can_be_crossed() {
        // 18 sectors, 4 rings.
        let step = |file: u8, rank: u8, df: i8, dr: i8| round_step(Square::new(file, rank), df, dr, 18, 4);
        // Round the ring, over the last sector to the first and back.
        assert_eq!(step(17, 0, 1, 0), Some((Square::new(0, 0), false)));
        assert_eq!(step(0, 2, -1, 1), Some((Square::new(17, 3), false)));
        // Over the rim there is nothing.
        assert_eq!(step(5, 0, 0, -1), None);
        // Over the middle: straight to the sector across, slanting to the one beside it.
        assert_eq!(step(4, 3, 0, 1), Some((Square::new(13, 3), true)));
        assert_eq!(step(4, 3, 1, 1), Some((Square::new(14, 3), true)));
        assert_eq!(step(4, 3, -1, 1), Some((Square::new(12, 3), true)));
        // Every step can be taken back: over the middle the way back is inwards again.
        for file in 0..18 {
            for rank in 0..4 {
                for (df, dr) in KING_STEPS {
                    let Some((to, over)) = step(file, rank, df, dr) else {
                        assert_eq!((rank, dr), (0, -1));
                        continue;
                    };
                    let (bx, by) = if over { Geometry::Round.turn(df, dr) } else { (df, dr) };
                    assert_eq!(step(to.file, to.rank, -bx, -by), Some((Square::new(file, rank), over)));
                }
            }
        }
        // How far apart two squares are: the fewest steps.
        for (width, height) in [(18u8, 4u8), (8, 3), (20, 6)] {
            for start in [Square::new(0, 0), Square::new(3, 1), Square::new(7, height - 1)] {
                let mut far = vec![u8::MAX; usize::from(width) * usize::from(height)];
                let at = |square: Square| usize::from(square.rank) * usize::from(width) + usize::from(square.file);
                far[at(start)] = 0;
                let mut queue = std::collections::VecDeque::from([start]);
                while let Some(square) = queue.pop_front() {
                    for (df, dr) in KING_STEPS {
                        if let Some((next, _)) = round_step(square, df, dr, width, height)
                            && far[at(next)] == u8::MAX
                        {
                            far[at(next)] = far[at(square)] + 1;
                            queue.push_back(next);
                        }
                    }
                }
                for rank in 0..height {
                    for file in 0..width {
                        let square = Square::new(file, rank);
                        let near = grid_apart(Geometry::Round, start, square, width, height);
                        assert_eq!(near, far[at(square)], "{start} to {square} on {width}x{height}");
                    }
                }
            }
        }
        // Each player has the same slice, one after the other.
        let frames = frames(&[Color::White, Color::Black, Color::Red], Geometry::Round, 18, 6).unwrap();
        assert_eq!(frames[2].t, [12, 0]);
        let carried = frames[2].carry_round(Square::new(7, 1), Geometry::Round, 18, 6);
        assert_eq!(carried, Some(Square::new(1, 1)));
        assert_eq!(
            frames[2].round_home(Square::new(1, 1), Geometry::Round, 18, 6),
            Some(Square::new(7, 1))
        );
        for (players, width) in [(2usize, 17), (3, 16), (4, 18), (1, 18)] {
            let colors = &[Color::White, Color::Black, Color::Red, Color::Blue][..players];
            assert!(
                super::frames(colors, Geometry::Round, width, 4).is_err(),
                "{players} on {width}"
            );
        }
    }

    #[test]
    fn the_three_kingdoms_meet_at_the_river() {
        let step = |file: u8, rank: u8, df: i8, dr: i8| kingdom_step(Square::new(file, rank), df, dr, 9, 15);
        // Inside a half: a plain step; off the back rank: nothing.
        assert_eq!(step(2, 1, 0, 1), [Some((Square::new(2, 2), false)), None]);
        assert_eq!(step(2, 0, 0, -1), [None, None]);
        assert_eq!(
            step(2, 5, 0, -1),
            [None, None],
            "Black's back rank does not lead to White's bank"
        );
        // White's c5 crosses to the left neighbour (Red, ranks 11-15), on the mirrored file g.
        assert_eq!(step(2, 4, 0, 1), [Some((Square::new(6, 14), true)), None]);
        // g5 goes right, to Black (ranks 6-10); Black's g10 comes back to White's c5.
        assert_eq!(step(6, 4, 0, 1), [Some((Square::new(2, 9), true)), None]);
        assert_eq!(step(2, 9, 0, 1), [Some((Square::new(6, 4), true)), None]);
        // The middle file forks into both neighbours.
        assert_eq!(
            step(4, 4, 0, 1),
            [Some((Square::new(4, 14), true)), Some((Square::new(4, 9), true))]
        );
        // Diagonals go to the side where they cross the middle line.
        assert_eq!(step(3, 4, 1, 1), [Some((Square::new(4, 14), true)), None]);
        assert_eq!(step(4, 4, 1, 1), [Some((Square::new(3, 9), true)), None]);
        // Every crossing can be walked back: the reverse step from the landing square, turned
        // half round, comes home.
        for rank in [4u8, 9, 14] {
            for file in 0..9u8 {
                for df in [-1i8, 0, 1] {
                    for (to, crossed) in step(file, rank, df, 1).into_iter().flatten() {
                        assert!(crossed);
                        let back = step(to.file, to.rank, df, 1);
                        assert!(
                            back.contains(&Some((Square::new(file, rank), true))),
                            "{file},{rank} +({df},1) -> {to}: back {back:?}"
                        );
                    }
                }
            }
        }
        let frames = frames(&[Color::White, Color::Black, Color::Red], Geometry::Kingdoms, 9, 15).unwrap();
        let back: Vec<Option<Square>> = frames.iter().map(|frame| frame.place(4, 0, 9, 15)).collect();
        assert_eq!(
            back,
            [
                Some(Square::new(4, 0)),
                Some(Square::new(4, 5)),
                Some(Square::new(4, 10))
            ]
        );
        assert!(super::frames(&[Color::White, Color::Black], Geometry::Kingdoms, 9, 15).is_err());
        assert_eq!(unit_steps(1, 2), [(0, 1), (1, 1)]);
        assert_eq!(unit_steps(-1, 3), [(0, 1), (0, 1), (-1, 1)]);
        assert_eq!(unit_steps(2, 2), [(1, 1), (1, 1)]);
        assert_eq!(unit_steps(-1, 0), [(-1, 0)]);
    }

    fn frames_of(players: &[Color], size: u8) -> Vec<Frame> {
        frames(players, Geometry::Hex, size, size).unwrap()
    }
}
