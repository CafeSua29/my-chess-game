//! Which variants are xiangqi, and FEN and moves the way Pikafish writes them.

use chess_core::{Color, Move, PlayerView, Square, Variant, ViewCell};

/// Our pieces and the letter Pikafish gives each.
const LETTERS: [(&str, char); 7] = [
    ("general", 'k'),
    ("advisor", 'a'),
    ("elephant", 'b'),
    ("horse", 'n'),
    ("chariot", 'r'),
    ("cannon", 'c'),
    ("soldier", 'p'),
];

const WIDTH: u8 = 9;
const HEIGHT: u8 = 10;

/// Whether Pikafish can play `variant`: the rules must be those of xiangqi, the pieces may start
/// anywhere (a handicap, a position). `Err` says why not, for the player.
pub fn plays(variant: &Variant) -> Result<(), String> {
    if chess_fsf::is_xiangqi(variant) {
        Ok(())
    } else {
        Err("Pikafish chỉ chơi cờ tướng không sương, đúng bảy loại quân và đúng luật.".to_string())
    }
}

/// A square as Pikafish names it: the ranks go from 0 to 9.
fn square(square: Square) -> String {
    format!("{}{}", char::from(b'a' + square.file), square.rank)
}

/// `mv` in UCI notation as the engine writes it. `Err` for what is not a move in xiangqi.
pub fn uci_move(mv: &Move) -> Result<String, String> {
    if mv.action.is_some() || mv.promotion.is_some() || mv.from.rank >= HEIGHT || mv.to.rank >= HEIGHT {
        return Err(format!("{mv} is no move of xiangqi"));
    }
    Ok(format!("{}{}", square(mv.from), square(mv.to)))
}

/// The legal move of `view` that the engine writes as `uci`.
pub fn find_move(view: &PlayerView, uci: &str) -> Option<Move> {
    view.legal_moves
        .iter()
        .find(|mv| uci_move(mv).is_ok_and(|text| text == uci))
        .cloned()
}

/// The pieces of a position by square, White's rank 0 first, `.` where there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placement([char; 90]);

impl Placement {
    /// What `view` shows. `Err` when it hides something or shows what is not of xiangqi.
    pub fn of(view: &PlayerView) -> Result<Placement, String> {
        if view.width != WIDTH || view.height != HEIGHT || view.cells.len() != 90 {
            return Err("this is no board of xiangqi".to_string());
        }
        let mut pieces = ['.'; 90];
        for (slot, cell) in pieces.iter_mut().zip(&view.cells) {
            *slot = match cell {
                ViewCell::Empty => '.',
                ViewCell::Fog => return Err("the view has fog".to_string()),
                ViewCell::Piece { hidden: true, .. } => return Err("the view has a piece in ambush".to_string()),
                ViewCell::Piece { color, kind, .. } => {
                    let (_, letter) = LETTERS
                        .iter()
                        .find(|(id, _)| id == kind)
                        .ok_or_else(|| format!("'{kind}' is no piece of xiangqi"))?;
                    if *color == Color::White {
                        letter.to_ascii_uppercase()
                    } else {
                        *letter
                    }
                }
            };
        }
        Ok(Placement(pieces))
    }

    /// The board once the piece on `mv.from` has gone to `mv.to`.
    pub fn after(&self, mv: &Move) -> Placement {
        let index = |square: Square| usize::from(square.rank) * usize::from(WIDTH) + usize::from(square.file);
        let mut next = self.clone();
        if let (Some(&piece), true) = (self.0.get(index(mv.from)), index(mv.to) < self.0.len()) {
            next.0[index(mv.from)] = '.';
            next.0[index(mv.to)] = piece;
        }
        next
    }

    /// Whether every piece stands where the rules can bring it, and there are no more of a kind than at
    /// the start. The engine stops running at any other position, which the board editor can set up.
    fn check(&self) -> Result<(), String> {
        for side in [Color::White, Color::Black] {
            let mut count = std::collections::HashMap::new();
            for (index, &piece) in self.0.iter().enumerate() {
                if piece == '.' || piece.is_ascii_uppercase() != (side == Color::White) {
                    continue;
                }
                // As its owner sees it, from the bottom.
                let (file, rank) = (index % 9, index / 9);
                let rank = if side == Color::White { rank } else { 9 - rank };
                let piece = piece.to_ascii_lowercase();
                *count.entry(piece).or_insert(0) += 1;
                let stands = match piece {
                    'k' => (3..=5).contains(&file) && rank <= 2,
                    'a' => matches!((file, rank), (3 | 5, 0 | 2) | (4, 1)),
                    'b' => matches!((file, rank), (2 | 6, 0 | 4) | (0 | 4 | 8, 2)),
                    'p' => rank >= 5 || rank >= 3 && file % 2 == 0,
                    _ => true,
                };
                if !stands {
                    return Err("a piece stands where it can never get".to_string());
                }
            }
            let most = |piece| match piece {
                'k' => 1,
                'p' => 5,
                _ => 2,
            };
            if count.get(&'k') != Some(&1) || count.iter().any(|(&piece, &number)| number > most(piece)) {
                return Err("these are not the pieces of a game of xiangqi".to_string());
            }
        }
        Ok(())
    }

    fn rows(&self) -> String {
        let rows: Vec<String> = self
            .0
            .chunks(usize::from(WIDTH))
            .rev()
            .map(|row| {
                let mut text = String::new();
                let mut empty = 0;
                for &piece in row {
                    if piece == '.' {
                        empty += 1;
                        continue;
                    }
                    if empty > 0 {
                        text.push_str(&empty.to_string());
                        empty = 0;
                    }
                    text.push(piece);
                }
                if empty > 0 {
                    text.push_str(&empty.to_string());
                }
                text
            })
            .collect();
        rows.join("/")
    }
}

/// The FEN of what `view` shows. Fails when the view hides part of the board, or shows a position the
/// engine cannot take.
pub fn view_fen(view: &PlayerView) -> Result<String, String> {
    let placement = Placement::of(view)?;
    placement.check()?;
    let side = if view.to_move == Color::White { "w" } else { "b" };
    Ok(format!(
        "{} {side} - - {} {}",
        placement.rows(),
        view.halfmove_clock.unwrap_or(0),
        view.ply / 2 + 1
    ))
}
