use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

/// Largest supported board edge.
pub const MAX_BOARD_SIZE: u8 = 16;

/// Most sectors of a round board (roadmap 41), its width: the letters `a`..`v` name them. An `x`
/// would read like a capture in a list of moves.
pub const MAX_SECTORS: u8 = 22;

/// The colour of a player. Two-player games use White and Black; games of three to six players
/// (roadmap 15) add the others. Which colours play, and in which order, is up to the variant
/// (`Variant::players`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Color {
    White,
    Black,
    Red,
    Blue,
    Green,
    Yellow,
}

/// Every colour, in the order of [`Color::index`].
pub const COLORS: [Color; 6] = [
    Color::White,
    Color::Black,
    Color::Red,
    Color::Blue,
    Color::Green,
    Color::Yellow,
];

impl Color {
    /// The other side of a two-player game: White and Black swap. Only for code about two
    /// players; the other colours have no single opponent (they get White).
    pub const fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            _ => Color::White,
        }
    }

    /// 0 for White, 1 for Black, then Red, Blue, Green, Yellow: for tables kept per colour.
    pub const fn index(self) -> usize {
        match self {
            Color::White => 0,
            Color::Black => 1,
            Color::Red => 2,
            Color::Blue => 3,
            Color::Green => 4,
            Color::Yellow => 5,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Color::White => "White",
            Color::Black => "Black",
            Color::Red => "Red",
            Color::Blue => "Blue",
            Color::Green => "Green",
            Color::Yellow => "Yellow",
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `pad` honours width and alignment in format strings.
        f.pad(self.name())
    }
}

/// A board square. `file` 0 is the a-file, `rank` 0 is White's back rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Square {
    pub file: u8,
    pub rank: u8,
}

impl Square {
    pub const fn new(file: u8, rank: u8) -> Square {
        Square { file, rank }
    }

    /// Parses algebraic notation: one letter `a`..`p` (`v` on a round board) followed by a rank
    /// `1`..`16`.
    pub fn parse(text: &str) -> Result<Square, CoreError> {
        let fail = || {
            CoreError::parse(
                "square",
                format!("'{text}' is not a square like e4 (files a-v, ranks 1-16)"),
            )
        };
        let bytes = text.as_bytes();
        let (&letter, digits) = bytes.split_first().ok_or_else(fail)?;
        if !(b'a'..b'a' + MAX_SECTORS).contains(&letter) {
            return Err(fail());
        }
        let well_formed = matches!(digits.len(), 1 | 2) && digits.iter().all(u8::is_ascii_digit) && digits[0] != b'0';
        if !well_formed {
            return Err(fail());
        }
        let rank = digits.iter().fold(0u8, |acc, digit| acc * 10 + (digit - b'0'));
        if rank > MAX_BOARD_SIZE {
            return Err(fail());
        }
        Ok(Square {
            file: letter - b'a',
            rank: rank - 1,
        })
    }

    /// The square `df` files and `dr` ranks away, or `None` when it falls off a `width` x `height` board.
    pub fn offset(self, df: i8, dr: i8, width: u8, height: u8) -> Option<Square> {
        let file = i16::from(self.file) + i16::from(df);
        let rank = i16::from(self.rank) + i16::from(dr);
        if file < 0 || rank < 0 || file >= i16::from(width) || rank >= i16::from(height) {
            return None;
        }
        Some(Square {
            file: u8::try_from(file).ok()?,
            rank: u8::try_from(rank).ok()?,
        })
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}",
            char::from(b'a'.saturating_add(self.file)),
            u16::from(self.rank) + 1
        )
    }
}

impl FromStr for Square {
    type Err = CoreError;

    fn from_str(text: &str) -> Result<Square, CoreError> {
        Square::parse(text)
    }
}

/// A move. `promotion` holds the id of the piece to promote to and is required exactly when the
/// moving piece reaches its last rank and has a promotion list. `action` turns the move into a
/// special action of the piece on `from` instead of a displacement (for example `"ambush"`, where
/// `to` equals `from`). The action `"drop"` puts the piece `promotion` names from the hand on
/// `from`, an empty square, which `to` repeats. The action `"fire"` captures on `to` without moving
/// (roadmap 23): the only action whose squares differ. `unit` names the piece that moves when
/// several share the square: the carrier without its load, or one of the pieces it carries; without
/// it the whole stack moves. Two pieces out of three that leave together (roadmap 25) are both
/// named, the one that carries the other first: `"air_force+tank"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Move {
    pub from: Square,
    pub to: Square,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub promotion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub action: Option<String>,
    /// Piece id, or two of them joined by `+`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub unit: Option<String>,
}

/// What joins the ids of two pieces in `Move.unit`.
pub(crate) const UNIT_SEPARATOR: &str = "+";

impl Move {
    pub const fn new(from: Square, to: Square) -> Move {
        Move {
            from,
            to,
            promotion: None,
            action: None,
            unit: None,
        }
    }

    /// The action `action` of the piece on `square`, written `d1d1*ambush`.
    pub fn action(square: Square, action: &str) -> Move {
        Move {
            from: square,
            to: square,
            promotion: None,
            action: Some(action.to_string()),
            unit: None,
        }
    }

    /// The drop of a piece of kind `piece` from the hand on `square` (roadmap 22), written
    /// `e4e4=knight*drop`.
    pub fn drop(square: Square, piece: &str) -> Move {
        Move {
            from: square,
            to: square,
            promotion: Some(piece.to_string()),
            action: Some(crate::game::DROP_ACTION.to_string()),
            unit: None,
        }
    }

    /// The use of the item `item` on `square` (roadmap 51), written `e4e4=lightning*use`.
    pub fn item(square: Square, item: &str) -> Move {
        Move {
            from: square,
            to: square,
            promotion: Some(item.to_string()),
            action: Some(crate::items::USE_ACTION.to_string()),
            unit: None,
        }
    }

    /// True for the use of an item ([`Move::item`]): `promotion` names the item, not a piece.
    pub fn is_use(&self) -> bool {
        self.action.as_deref() == Some(crate::items::USE_ACTION)
    }

    /// True for a drop of a piece from the hand ([`Move::drop`]).
    pub fn is_drop(&self) -> bool {
        self.action.as_deref() == Some(crate::game::DROP_ACTION)
    }

    /// True for a capture made without moving (roadmap 23), written `b4e4*fire`.
    pub fn is_fire(&self) -> bool {
        self.action.as_deref() == Some(crate::game::FIRE_ACTION)
    }

    /// True for an action of the piece on `from` that neither moves it nor captures: an ambush, a
    /// stop, a drop, the use of an item. `to` equals `from` then.
    pub fn is_in_place(&self) -> bool {
        self.action.is_some() && !self.is_fire()
    }

    /// The ids of the pieces `unit` names, the one that carries the other first; none when the
    /// whole square moves.
    pub fn unit_ids(&self) -> impl Iterator<Item = &str> {
        self.unit.iter().flat_map(|unit| unit.split(UNIT_SEPARATOR))
    }

    /// Parses `e2e4`, `a10a12`, `e7e8=queen`, `d1d1*ambush`, `b4e4@air_force*fire` or
    /// `c4c6@air_force+tank`.
    pub fn parse(text: &str) -> Result<Move, CoreError> {
        let fail = |why: &str| CoreError::parse("move", format!("'{text}' {why}"));
        let (body, action) = match text.split_once('*') {
            Some((body, id)) => {
                if !is_piece_id(id) {
                    return Err(fail("has an empty or malformed action (expected d1d1*ambush)"));
                }
                (body, Some(id.to_string()))
            }
            None => (text, None),
        };
        let (squares, promotion) = match body.split_once('=') {
            Some((squares, id)) => {
                if !is_piece_id(id) {
                    return Err(fail("has an empty or malformed promotion piece (expected e7e8=queen)"));
                }
                (squares, Some(id.to_string()))
            }
            None => (body, None),
        };
        let (squares, unit) = match squares.split_once('@') {
            Some((squares, unit)) => {
                if !unit.split(UNIT_SEPARATOR).all(is_piece_id) {
                    return Err(fail(
                        "has an empty or malformed unit (expected b4c4@infantry or b4c4@air_force+tank)",
                    ));
                }
                (squares, Some(unit.to_string()))
            }
            None => (squares, None),
        };
        // The second square starts at the first letter after the leading one.
        let split = squares
            .char_indices()
            .skip(1)
            .find(|(_, c)| c.is_ascii_lowercase())
            .map(|(index, _)| index)
            .ok_or_else(|| fail("is not a move like e2e4"))?;
        let (from, to) = squares.split_at(split);
        let from = Square::parse(from).map_err(|_| fail("has an invalid origin square"))?;
        let to = Square::parse(to).map_err(|_| fail("has an invalid destination square"))?;
        Ok(Move {
            from,
            to,
            promotion,
            action,
            unit,
        })
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.from, self.to)?;
        if let Some(unit) = &self.unit {
            write!(f, "@{unit}")?;
        }
        if let Some(promotion) = &self.promotion {
            write!(f, "={promotion}")?;
        }
        if let Some(action) = &self.action {
            write!(f, "*{action}")?;
        }
        Ok(())
    }
}

impl FromStr for Move {
    type Err = CoreError;

    fn from_str(text: &str) -> Result<Move, CoreError> {
        Move::parse(text)
    }
}

/// Piece ids are lowercase ASCII letters, digits and underscores.
pub(crate) fn is_piece_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
