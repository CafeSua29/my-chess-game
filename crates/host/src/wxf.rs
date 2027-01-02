//! The ways xiangqi players write a move, which name the file a piece leaves and how it goes on
//! instead of its squares: WXF (`C2.5`), Vietnamese (`P2-5`) and Chinese (`炮二平五`). All three are
//! read, by way of WXF; the move list is also given in the Vietnamese way (roadmap 47).

use chess_core::{Color, GameState, Move, Square, Variant};

/// The WXF letter of the xiangqi and janggi pieces, by id.
const LETTERS: [(&str, char); 13] = [
    ("general", 'K'),
    ("palace_general", 'K'),
    ("advisor", 'A'),
    ("palace_guard", 'A'),
    ("elephant", 'E'),
    ("janggi_elephant", 'E'),
    ("horse", 'H'),
    ("chariot", 'R'),
    ("palace_chariot", 'R'),
    ("cannon", 'C'),
    ("palace_cannon", 'C'),
    ("soldier", 'P'),
    ("palace_soldier", 'P'),
];

/// The letters of the Vietnamese way with those of WXF: Tướng, Sĩ, Tượng, Mã, Xe, Pháo, Binh. The
/// first of each letter is the one written; an elephant may also be `V` (Voi), a soldier `C` (Chốt).
const VIETNAMESE: [(&str, char); 9] = [
    ("Tg", 'K'),
    ("S", 'A'),
    ("T", 'E'),
    ("V", 'E'),
    ("M", 'H'),
    ("X", 'R'),
    ("P", 'C'),
    ("B", 'P'),
    ("C", 'P'),
];

/// The names of the pieces in Chinese, simplified, traditional and for either side.
const CHINESE: [(&str, char); 7] = [
    ("帅帥将將", 'K'),
    ("仕士", 'A'),
    ("相象", 'E'),
    ("马馬傌", 'H'),
    ("车車俥", 'R'),
    ("炮砲包", 'C'),
    ("兵卒", 'P'),
];

/// The middle one of three soldiers on a file, which WXF itself only numbers.
const MIDDLE: char = '*';

/// A move written in WXF (`C2.5`, `H8+7`, `+R-1`, `R+.4`), in one spelling: `E` for the elephant
/// (also `B`), `H` for the horse (also `N`), `.` for a move along the rank (also `=`).
pub fn written(written: &str) -> Option<String> {
    let chars: Vec<char> = written.trim_end_matches(['!', '?', '#']).chars().collect();
    if chars.len() != 4 {
        return None;
    }
    let piece = |ch: char| match ch.to_ascii_uppercase() {
        'B' => Some('E'),
        'N' => Some('H'),
        letter if "KAEHRCP".contains(letter) => Some(letter),
        _ => None,
    };
    let last = chars[3].to_digit(10).filter(|digit| *digit > 0)?;
    // `35+1`: the third soldier, counted from its own side, of the three or more on file 5.
    if let (Some(number @ 1..=5), Some(file @ 1..=9)) = (chars[0].to_digit(10), chars[1].to_digit(10)) {
        let operator = match chars[2] {
            '=' | '.' => '.',
            '+' | '-' => chars[2],
            _ => return None,
        };
        return Some(format!("{number}{file}{operator}{last}"));
    }
    // `C2.5`, or a piece told apart from another one on its file: `+C.5` or `C+.5`.
    let (letter, which) = match (piece(chars[0]), piece(chars[1])) {
        (Some(letter), None) if chars[1].is_ascii_digit() || matches!(chars[1], '+' | '-') => (letter, chars[1]),
        (None, Some(letter)) if matches!(chars[0], '+' | '-') => (letter, chars[0]),
        _ => return None,
    };
    let operator = match chars[2] {
        '=' | '.' => '.',
        '+' | '-' => chars[2],
        _ => return None,
    };
    Some(format!("{letter}{which}{operator}{last}"))
}

/// A move written in Chinese (`炮二平五`, `前马退六`, `卒3进1`), in the spelling of [`written`].
pub fn chinese(written: &str) -> Option<String> {
    let chars: Vec<char> = written.trim_end_matches(['!', '?', '#', '+']).chars().collect();
    let &[first, second, operator, last] = chars.as_slice() else {
        return None;
    };
    let piece = |ch: char| {
        CHINESE
            .iter()
            .find(|(names, _)| names.contains(ch))
            .map(|(_, letter)| *letter)
    };
    let digit = |ch: char| -> Option<u32> {
        let from = |zero: char| {
            u32::from(ch)
                .checked_sub(u32::from(zero))
                .filter(|digit| (1..=9).contains(digit))
        };
        let numeral = "一二三四五六七八九".chars().position(|numeral| numeral == ch);
        from('0')
            .or_else(|| from('０'))
            .or_else(|| numeral.and_then(|index| u32::try_from(index + 1).ok()))
    };
    let operator = match operator {
        '进' | '進' => '+',
        '退' => '-',
        '平' => '.',
        _ => return None,
    };
    let last = digit(last)?;
    let (letter, which) = match (piece(first), first) {
        (Some(letter), _) => (letter, char::from_digit(digit(second)?, 10)?),
        (None, '前') => (piece(second)?, '+'),
        (None, '中') => (piece(second)?, MIDDLE),
        (None, '后' | '後') => (piece(second)?, '-'),
        _ => return None,
    };
    Some(format!("{letter}{which}{operator}{last}"))
}

/// A move written in the Vietnamese way (`P2-5`, `M8.7`, `Xt/1`, `Tg5.1`), in the spelling of
/// [`written`]. Read on its own it may be a move of WXF too: see [`translated`].
fn vietnamese(written: &str) -> Option<String> {
    let text = written.trim_end_matches(['!', '?', '#', '+']);
    let (letter, rest) = VIETNAMESE
        .iter()
        .find_map(|(name, letter)| text.strip_prefix(name).map(|rest| (*letter, rest)))?;
    let chars: Vec<char> = rest.chars().collect();
    let &[which, operator, last] = chars.as_slice() else {
        return None;
    };
    let which = match which {
        '1'..='9' => which,
        't' => '+',
        'g' => MIDDLE,
        's' => '-',
        _ => return None,
    };
    let operator = match operator {
        '.' => '+',
        '/' => '-',
        '-' => '.',
        _ => return None,
    };
    let last = last.to_digit(10).filter(|digit| *digit > 0)?;
    Some(format!("{letter}{which}{operator}{last}"))
}

/// The moves of a game in WXF when they are written in the Vietnamese way. A single move may be both
/// (`P2-5`, a cannon here and a soldier there), so the whole game decides: every move reads so, and
/// one of them has a letter that WXF does not know.
pub fn translated(moves: &[String]) -> Option<Vec<String>> {
    let read: Vec<String> = moves.iter().map(|mv| vietnamese(mv)).collect::<Option<_>>()?;
    let telling = |mv: &String| mv.starts_with(['X', 'M', 'S', 'T', 'V']) || mv.contains('/');
    moves.iter().any(telling).then_some(read)
}

/// How a piece is told from the others of its kind on its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    /// The only one there, or it does not matter: its file.
    File,
    Front,
    Middle,
    Rear,
    /// One of four or more soldiers, or of soldiers on two such files.
    Other,
}

/// The board whose files WXF counts: 9 of them, and 10 ranks.
fn has_the_board(variant: &Variant) -> bool {
    variant.width == 9 && variant.height == 10
}

fn letter_of(id: &str) -> Option<char> {
    LETTERS.iter().find(|(wxf, _)| *wxf == id).map(|&(_, letter)| letter)
}

/// Whether no move of `variant` is without a name here: its board, and a letter for every piece.
pub fn names_all(variant: &Variant) -> bool {
    has_the_board(variant) && variant.kinds().iter().all(|kind| letter_of(&kind.id).is_some())
}

/// What a move is called: the piece, the file it leaves, where it stands among its like, the way it
/// goes and the last figure.
struct Named {
    letter: char,
    file: u32,
    which: Which,
    /// How many of its like on the file are nearer to its own side, and how many there are.
    behind: usize,
    twins: usize,
    operator: char,
    last: u32,
}

/// `None` for a variant not on a board of 9 files and 10 ranks, a piece without a letter, or what is
/// no move on the board.
fn named(variant: &Variant, state: &GameState, mv: &Move) -> Option<Named> {
    if !has_the_board(variant) || mv.action.is_some() || mv.from == mv.to {
        return None;
    }
    let piece = state.board.get(mv.from)?;
    let letter = letter_of(&variant.kind(piece.kind).id)?;
    let red = piece.color == Color::White;
    // Files from each player's right hand, ranks forward from each player's side.
    let file = |square: Square| {
        if red {
            9 - u32::from(square.file)
        } else {
            u32::from(square.file) + 1
        }
    };
    let ahead = |square: Square| {
        if red {
            i32::from(square.rank)
        } else {
            -i32::from(square.rank)
        }
    };
    let rise = ahead(mv.to) - ahead(mv.from);
    let operator = match rise {
        0 => '.',
        rise if rise > 0 => '+',
        _ => '-',
    };
    let straight = matches!(letter, 'K' | 'R' | 'C' | 'P');
    let last = if straight && rise != 0 {
        rise.unsigned_abs()
    } else {
        file(mv.to)
    };
    let alike = |file: u8| -> Vec<Square> {
        (0..variant.height)
            .map(|rank| Square::new(file, rank))
            .filter(|&square| {
                state
                    .board
                    .get(square)
                    .is_some_and(|other| other.color == piece.color && other.kind == piece.kind)
            })
            .collect()
    };
    let twins: Vec<Square> = alike(mv.from.file)
        .into_iter()
        .filter(|&square| square != mv.from)
        .collect();
    let behind = twins.iter().filter(|&&twin| ahead(twin) < ahead(mv.from)).count();
    // Two advisors or elephants on a file never go the same way.
    let which = if twins.is_empty() || matches!(letter, 'A' | 'E') {
        Which::File
    } else if (0..variant.width).any(|other| other != mv.from.file && alike(other).len() > 1) && letter == 'P' {
        Which::Other
    } else if behind == twins.len() {
        Which::Front
    } else if behind == 0 {
        Which::Rear
    } else if twins.len() == 2 {
        Which::Middle
    } else {
        Which::Other
    };
    Some(Named {
        letter,
        file: file(mv.from),
        which,
        behind,
        twins: twins.len(),
        operator,
        last,
    })
}

/// The ways WXF writes `mv` in `state` (in the spelling of [`written`]); none for a variant not on a
/// board of 9 files and 10 ranks, or a piece WXF has no letter for.
pub fn names(variant: &Variant, state: &GameState, mv: &Move) -> Vec<String> {
    let Some(Named {
        letter,
        file,
        behind,
        twins,
        operator,
        last,
        ..
    }) = named(variant, state, mv)
    else {
        return Vec::new();
    };
    let mut names = vec![format!("{letter}{file}{operator}{last}")];
    // Another piece of the same kind on the file: the front one is `+`, the rear one `-`. Three
    // soldiers or more are numbered from the nearest one to their own side, and the file follows.
    if twins > 0 && behind == twins {
        names.push(format!("{letter}+{operator}{last}"));
    }
    if twins > 0 && behind == 0 {
        names.push(format!("{letter}-{operator}{last}"));
    }
    if twins == 2 && behind == 1 {
        names.push(format!("{letter}{MIDDLE}{operator}{last}"));
    }
    if letter == 'P' && twins >= 2 {
        names.push(format!("{}{file}{operator}{last}", behind + 1));
    }
    names
}

/// `mv` in `state` in the Vietnamese way: `P2-5`, `M8.7`, `Xt/1` for the front chariot of two. `None`
/// where there is none, or it takes more than that to say which soldier it is.
pub fn in_vietnamese(variant: &Variant, state: &GameState, mv: &Move) -> Option<String> {
    let named = named(variant, state, mv)?;
    let (name, _) = VIETNAMESE.iter().find(|(_, letter)| *letter == named.letter)?;
    let which = match named.which {
        Which::File => named.file.to_string(),
        Which::Front => "t".to_string(),
        Which::Middle => "g".to_string(),
        Which::Rear => "s".to_string(),
        Which::Other => return None,
    };
    let operator = match named.operator {
        '+' => '.',
        '-' => '/',
        _ => '-',
    };
    Some(format!("{name}{which}{operator}{}", named.last))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chess_data::Catalog;

    #[test]
    fn wxf_is_read_in_one_spelling() {
        assert_eq!(written("C2.5").as_deref(), Some("C2.5"));
        assert_eq!(written("N8+7").as_deref(), Some("H8+7"));
        assert_eq!(written("B3=5").as_deref(), Some("E3.5"));
        assert_eq!(written("+R-1"), written("R+-1"));
        assert_eq!(written("35=4").as_deref(), Some("35.4"));
        for chess in ["Nf3", "e2e4", "a1=Q", "Kd2+", "R1a3", "Rh8+", "O-O"] {
            assert_eq!(written(chess), None, "{chess}");
        }
    }

    #[test]
    fn chinese_is_read_whatever_the_characters() {
        for (text, wxf) in [
            ("炮二平五", "C2.5"),
            ("砲２平５", "C2.5"),
            ("馬8進7", "H8+7"),
            ("前车退六", "R+-6"),
            ("後炮平4", "C-.4"),
            ("中兵进一", "P*+1"),
            ("将5平4", "K5.4"),
            ("相三进五!", "E3+5"),
        ] {
            assert_eq!(chinese(text).as_deref(), Some(wxf), "{text}");
        }
        for other in ["炮二平", "Nf3", "二炮平五", "炮二斜五", "炮零平五"] {
            assert_eq!(chinese(other), None, "{other}");
        }
    }

    #[test]
    fn a_game_is_vietnamese_when_all_of_it_reads_so() {
        let game = |text: &str| translated(&text.split(' ').map(str::to_string).collect::<Vec<_>>());
        assert_eq!(
            game("P2-5 M8.7 M2.3 X9-8 Tg5.1 Xt/1 Bs-4").unwrap(),
            ["C2.5", "H8+7", "H2+3", "R9.8", "K5+1", "R+-1", "P-.4"]
        );
        // Nothing here that WXF does not know as well.
        assert_eq!(game("P3.4 C2-5"), None);
        assert_eq!(game("C2.5 H8+7"), None);
        assert_eq!(game("M2.3 Nf3"), None);
    }

    #[test]
    fn moves_are_named_from_each_players_side() {
        let catalog = Catalog::load_default(None).unwrap();
        let xiangqi = catalog.variant("xiangqi").unwrap();
        let mut state = GameState::new(xiangqi);
        for (squares, name) in [
            ("h3e3", "P2-5"),
            ("h10g8", "M8.7"),
            ("h1g3", "M2.3"),
            ("i10h10", "X9-8"),
            ("i1h1", "X1-2"),
            ("d10e9", "S4.5"),
            ("e1e2", "Tg5.1"),
            ("c10a8", "T3.1"),
            ("e2e1", "Tg5/1"),
            ("c7c6", "B3.1"),
        ] {
            let mv: Move = squares.parse().unwrap();
            assert_eq!(in_vietnamese(xiangqi, &state, &mv).as_deref(), Some(name));
            let wxf = vietnamese(name).unwrap();
            assert!(names(xiangqi, &state, &mv).contains(&wxf), "{name} is {wxf}");
            state.apply(xiangqi, &mv).unwrap();
        }
        // Two chariots on a file, and three soldiers on another.
        let state = GameState::from_fen(xiangqi, "4g4/9/2S6/2S6/9/2S6/R8/9/R8/3G5 w - - 0 1").unwrap();
        for (squares, name) in [
            ("a4a5", "Xt.1"),
            ("a2b2", "Xs-8"),
            ("c8d8", "Bt-6"),
            ("c7d7", "Bg-6"),
            ("c5c6", "Bs.1"),
        ] {
            let mv: Move = squares.parse().unwrap();
            assert_eq!(in_vietnamese(xiangqi, &state, &mv).as_deref(), Some(name));
            assert!(
                names(xiangqi, &state, &mv).contains(&vietnamese(name).unwrap()),
                "{name}"
            );
        }
        // Another game, or another board, has no such names.
        let chess = catalog.variant("standard").unwrap();
        let first = "e2e4".parse().unwrap();
        assert_eq!(in_vietnamese(chess, &GameState::new(chess), &first), None);
    }
}
