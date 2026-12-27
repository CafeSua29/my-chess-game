//! Which variants are chess, and FEN and moves the way Stockfish reads and writes them.

use chess_core::{Color, Move, PlayerView, Square, Variant, ViewCell};

/// Our pieces and the letter chess gives each.
const LETTERS: [(&str, char); 6] = [
    ("king", 'k'),
    ("queen", 'q'),
    ("rook", 'r'),
    ("bishop", 'b'),
    ("knight", 'n'),
    ("pawn", 'p'),
];

const SIZE: u8 = 8;

/// Whether Stockfish can play `variant`: the rules must be those of chess or of Chess960, the pieces
/// may start anywhere (a handicap, a position). `Err` says why not, for the player.
pub fn plays(variant: &Variant) -> Result<(), String> {
    if chess_fsf::is_chess(variant) {
        Ok(())
    } else {
        Err("Stockfish chỉ chơi cờ vua thường (và Chess960) không sương, đúng sáu loại quân và đúng luật.".to_string())
    }
}

fn letter_of(kind: &str) -> Option<char> {
    LETTERS.iter().find(|(id, _)| *id == kind).map(|(_, letter)| *letter)
}

/// `mv` in UCI notation as the engine writes it: castling is the king's move of two squares, or in
/// Chess960 the king taking its own rook, which is also how the core names it. `Err` for what is
/// not a move in chess.
pub fn uci_move(mv: &Move) -> Result<String, String> {
    if mv.action.is_some() || mv.unit.is_some() {
        return Err(format!("{mv} is no move of chess"));
    }
    let mut text = format!("{}{}", mv.from, mv.to);
    if let Some(target) = &mv.promotion {
        match letter_of(target) {
            Some(letter) if !matches!(letter, 'k' | 'p') => text.push(letter),
            _ => return Err(format!("{mv} promotes to what chess does not")),
        }
    }
    Ok(text)
}

/// The legal move of `view` that the engine writes as `uci`.
pub fn find_move(view: &PlayerView, uci: &str) -> Option<Move> {
    view.legal_moves
        .iter()
        .find(|mv| uci_move(mv).is_ok_and(|text| text == uci))
        .cloned()
}

fn index(square: Square) -> usize {
    usize::from(square.rank) * usize::from(SIZE) + usize::from(square.file)
}

/// The pieces of a position by square, White's first rank first, `.` where there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placement([char; 64]);

impl Placement {
    /// What `view` shows. `Err` when it hides something or shows what is not of chess.
    pub fn of(view: &PlayerView) -> Result<Placement, String> {
        if view.width != SIZE || view.height != SIZE || view.cells.len() != 64 {
            return Err("this is no board of chess".to_string());
        }
        let mut pieces = ['.'; 64];
        for (slot, cell) in pieces.iter_mut().zip(&view.cells) {
            *slot = match cell {
                ViewCell::Empty => '.',
                ViewCell::Fog => return Err("the view has fog".to_string()),
                ViewCell::Piece { hidden: true, .. } => return Err("the view has a piece in ambush".to_string()),
                ViewCell::Piece { color, kind, .. } => {
                    let letter = letter_of(kind).ok_or_else(|| format!("'{kind}' is no piece of chess"))?;
                    match color {
                        Color::White => letter.to_ascii_uppercase(),
                        Color::Black => letter,
                        other => return Err(format!("{other} does not play chess")),
                    }
                }
            };
        }
        Ok(Placement(pieces))
    }

    fn at(&self, square: Square) -> char {
        self.0.get(index(square)).copied().unwrap_or('.')
    }

    /// The board once `mv` has been played on it, with all a move of chess does: the rook of a
    /// castling, the pawn taken in passing, the piece a pawn becomes.
    pub fn after(&self, mv: &Move) -> Placement {
        let mut next = self.clone();
        let (from, to) = (mv.from, mv.to);
        if from.file >= SIZE || from.rank >= SIZE || to.file >= SIZE || to.rank >= SIZE {
            return next;
        }
        let piece = self.at(from);
        let white = piece.is_ascii_uppercase();
        let own_rook = if white { 'R' } else { 'r' };
        let king = piece.eq_ignore_ascii_case(&'k');
        if king && self.at(to) == own_rook {
            // Chess960: the king names its rook, and both land where castling always puts them.
            let (king_file, rook_file) = if to.file > from.file { (6, 5) } else { (2, 3) };
            next.0[index(from)] = '.';
            next.0[index(to)] = '.';
            next.0[index(Square::new(king_file, from.rank))] = piece;
            next.0[index(Square::new(rook_file, from.rank))] = own_rook;
            return next;
        }
        next.0[index(from)] = '.';
        if king && from.rank == to.rank && from.file.abs_diff(to.file) == 2 {
            let (rook_from, rook_to) = if to.file > from.file {
                (7, to.file - 1)
            } else {
                (0, to.file + 1)
            };
            next.0[index(Square::new(rook_from, from.rank))] = '.';
            next.0[index(Square::new(rook_to, from.rank))] = own_rook;
        }
        if piece.eq_ignore_ascii_case(&'p') && from.file != to.file && self.at(to) == '.' {
            next.0[index(Square::new(to.file, from.rank))] = '.';
        }
        let promoted = mv.promotion.as_deref().and_then(letter_of);
        next.0[index(to)] = match promoted {
            Some(letter) if white => letter.to_ascii_uppercase(),
            Some(letter) => letter,
            None => piece,
        };
        next
    }

    /// Whether the engine can take the position: one king a side, and no pawn on a rank it cannot
    /// stand on. It may stop running at any other, which the board editor can set up.
    fn check(&self) -> Result<(), String> {
        for king in ['K', 'k'] {
            if self.0.iter().filter(|&&piece| piece == king).count() != 1 {
                return Err("each side needs exactly one king".to_string());
            }
        }
        let edge = |rank: usize| {
            self.0[rank * 8..rank * 8 + 8]
                .iter()
                .any(|piece| piece.eq_ignore_ascii_case(&'p'))
        };
        if edge(0) || edge(7) {
            return Err("a pawn stands on the first or the last rank".to_string());
        }
        Ok(())
    }

    /// The square of `piece`, when there is exactly one.
    fn only(&self, piece: char) -> Option<Square> {
        let at = self.0.iter().position(|&other| other == piece)?;
        Some(Square::new((at % 8) as u8, (at / 8) as u8))
    }

    fn rows(&self) -> String {
        let rows: Vec<String> = self
            .0
            .chunks(usize::from(SIZE))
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

    /// The castling field. The core lets an unmoved king castle with any unmoved rook of its rank
    /// that is far enough; chess only knows the king on its square with the rook in a corner, and
    /// Chess960 only a first rank with at most one rook on each side of the king. `Err` for any other
    /// right the position has: the engine would not know of it.
    fn castling(&self, unmoved: &[Square], fischer: bool) -> Result<String, String> {
        let mut field = String::new();
        for (king, rook, home) in [('K', 'R', 0), ('k', 'r', 7)] {
            let Some(from) = self.only(king).filter(|square| unmoved.contains(square)) else {
                continue;
            };
            let partners: Vec<u8> = (0..SIZE)
                .filter(|&file| {
                    let square = Square::new(file, from.rank);
                    self.at(square) == rook && unmoved.contains(&square) && (fischer || file.abs_diff(from.file) >= 3)
                })
                .collect();
            if partners.is_empty() {
                continue;
            }
            let strange = || Err("a king may castle in a way chess does not know".to_string());
            if from.rank != home {
                return strange();
            }
            if fischer {
                let right = partners.iter().filter(|&&file| file > from.file).count();
                if right > 1 || partners.len() - right > 1 {
                    return strange();
                }
                // The outer rook first, as the engine writes it itself.
                for &file in partners.iter().rev() {
                    let symbol = char::from(b'a' + file);
                    field.push(if king == 'K' {
                        symbol.to_ascii_uppercase()
                    } else {
                        symbol
                    });
                }
                continue;
            }
            if from.file != 4 || partners.iter().any(|&file| file != 0 && file != 7) {
                return strange();
            }
            for &file in partners.iter().rev() {
                let symbol = if file == 7 { 'k' } else { 'q' };
                field.push(if king == 'K' {
                    symbol.to_ascii_uppercase()
                } else {
                    symbol
                });
            }
        }
        Ok(if field.is_empty() { "-".to_string() } else { field })
    }

    /// A pawn steps twice from its second rank and from nowhere else, in chess; in the core it does
    /// while it has not moved. `Err` where the two differ.
    fn pawns(&self, unmoved: &[Square]) -> Result<(), String> {
        for (at, &piece) in self.0.iter().enumerate() {
            let square = Square::new((at % 8) as u8, (at / 8) as u8);
            let second = match piece {
                'P' => 1,
                'p' => 6,
                _ => continue,
            };
            if (square.rank == second) != unmoved.contains(&square) {
                return Err(format!(
                    "the pawn on {square} steps twice where chess does not, or the other way"
                ));
            }
        }
        Ok(())
    }
}

/// The FEN of what `view` shows, in Chess960 with the files of the rooks that may castle. Fails
/// when the view hides part of the board, or shows a position the engine cannot take.
pub fn view_fen(variant: &Variant, view: &PlayerView) -> Result<String, String> {
    let placement = Placement::of(view)?;
    placement.check()?;
    placement.pawns(&view.unmoved)?;
    let castling = placement.castling(&view.unmoved, variant.fischer_castling)?;
    let side = if view.to_move == Color::White { "w" } else { "b" };
    let en_passant = view
        .en_passant
        .map_or("-".to_string(), |passed| passed.target.to_string());
    Ok(format!(
        "{} {side} {castling} {en_passant} {} {}",
        placement.rows(),
        view.halfmove_clock.unwrap_or(0),
        view.ply / 2 + 1
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placement(rows: [&str; 8]) -> Placement {
        let mut pieces = ['.'; 64];
        for (rank, row) in rows.iter().rev().enumerate() {
            for (file, piece) in row.chars().enumerate() {
                pieces[rank * 8 + file] = piece;
            }
        }
        Placement(pieces)
    }

    fn squares(text: &str) -> Vec<Square> {
        text.split_whitespace()
            .map(|square| square.parse().expect("a square"))
            .collect()
    }

    const ROOKS: [&str; 8] = [
        "r...k..r", "........", "........", "........", "........", "........", "........", "R...K..R",
    ];

    #[test]
    fn castling_is_written_for_what_has_not_moved() {
        let board = placement(ROOKS);
        let castling = |unmoved: &str| board.castling(&squares(unmoved), false);
        assert_eq!(castling("e1 a1 h1 e8 a8 h8").as_deref(), Ok("KQkq"));
        assert_eq!(castling("e1 h1 e8 a8").as_deref(), Ok("Kq"));
        assert_eq!(castling("a1 h1 a8 h8").as_deref(), Ok("-"));
        assert_eq!(castling("").as_deref(), Ok("-"));
        // In Chess960 the rooks go by their files.
        assert_eq!(board.castling(&squares("e1 a1 h1 e8 h8"), true).as_deref(), Ok("HAh"));
    }

    #[test]
    fn a_castling_chess_does_not_know_is_refused() {
        let elsewhere = placement([
            "....k...", "........", "........", "........", "........", "........", "........", "R.....K.",
        ]);
        assert!(elsewhere.castling(&squares("g1 a1"), false).is_err());
        assert_eq!(elsewhere.castling(&squares("a1 e8"), false).as_deref(), Ok("-"));
        let inner = placement([
            "....k...", "........", "........", "........", "........", "........", "........", ".R..K...",
        ]);
        assert!(inner.castling(&squares("e1 b1"), false).is_err());
        let two = placement([
            "....k...", "........", "........", "........", "........", "........", "........", "RR..K...",
        ]);
        assert!(two.castling(&squares("e1 a1 b1"), true).is_err());
    }

    #[test]
    fn a_move_does_all_a_move_of_chess_does() {
        let mv = |text: &str| text.parse::<Move>().expect("a move");
        let board = placement(ROOKS);
        assert_eq!(board.after(&mv("e1g1")).rows(), "r3k2r/8/8/8/8/8/8/R4RK1");
        assert_eq!(board.after(&mv("e8c8")).rows(), "2kr3r/8/8/8/8/8/8/R3K2R");
        // Chess960: the king names its rook.
        assert_eq!(board.after(&mv("e1a1")).rows(), "r3k2r/8/8/8/8/8/8/2KR3R");
        let pawns = placement([
            "....k...", "P.......", "........", "...pP...", "........", "........", "........", "....K...",
        ]);
        assert_eq!(pawns.after(&mv("e5d6")).rows(), "4k3/P7/3P4/8/8/8/8/4K3");
        assert_eq!(pawns.after(&mv("a7a8=knight")).rows(), "N3k3/8/8/3pP3/8/8/8/4K3");
    }

    /// Random games of chess and of Chess960: the board after every move is the one the core shows.
    #[test]
    fn the_board_after_a_move_is_that_of_the_core() {
        use chess_core::{GameState, Rng, view_for};
        let catalog = chess_data::Catalog::load_default(None).expect("the data loads");
        let mut variants = vec![catalog.variant("standard").expect("standard").clone()];
        variants.extend((1..=3).map(|seed| {
            catalog
                .compose("classic+shuffle", "square-8", seed)
                .expect("it composes")
        }));
        let mut rng = Rng::new(0xAF7E);
        let (mut castlings, mut passings, mut promotions) = (0, 0, 0);
        for variant in &variants {
            for _ in 0..60 {
                let mut state = GameState::new(variant);
                while state.outcome.is_none() {
                    let view = view_for(variant, &state, state.to_move);
                    let before = Placement::of(&view).expect("a board of chess");
                    let mv = view.legal_moves[rng.index(view.legal_moves.len())].clone();
                    let mover = before.at(mv.from);
                    let taken = before.at(mv.to);
                    state.apply(variant, &mv).expect("a legal move applies");
                    let after = Placement::of(&view_for(variant, &state, state.to_move)).expect("a board of chess");
                    assert_eq!(before.after(&mv), after, "{mv} in {}", before.rows());
                    let own = taken != '.' && taken.is_ascii_uppercase() == mover.is_ascii_uppercase();
                    castlings += usize::from(
                        mover.eq_ignore_ascii_case(&'k') && (own || mv.from.file.abs_diff(mv.to.file) == 2),
                    );
                    passings +=
                        usize::from(mover.eq_ignore_ascii_case(&'p') && mv.from.file != mv.to.file && taken == '.');
                    promotions += usize::from(mv.promotion.is_some());
                }
            }
        }
        assert!(
            castlings > 10 && passings > 0 && promotions > 10,
            "{castlings} {passings} {promotions}"
        );
    }

    #[test]
    fn positions_the_engine_cannot_take_are_refused() {
        let no_king = placement([
            "........", "........", "........", "........", "........", "........", "........", "....K...",
        ]);
        assert!(no_king.check().is_err());
        let pawn = placement([
            "....k..P", "........", "........", "........", "........", "........", "........", "....K...",
        ]);
        assert!(pawn.check().is_err());
        assert!(placement(ROOKS).check().is_ok());
        let pawns = placement([
            "....k...", "p.......", "........", "........", "....P...", "........", "P.......", "....K...",
        ]);
        assert!(pawns.pawns(&squares("a2 a7")).is_ok());
        assert!(pawns.pawns(&squares("a2 a7 e4")).is_err());
        assert!(pawns.pawns(&squares("a7")).is_err());
    }
}
