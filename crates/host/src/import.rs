//! Roadmap 17: games brought in as text, a FEN position or a PGN game.
//!
//! The PGN moves are matched against the legal moves of each position, written the way the move
//! list writes them, so the moves of any variant the host can describe come back; the usual
//! spellings of other programs are accepted too (`0-0`, `e8Q`, a check sign or an annotation more
//! or less, a needless disambiguation, the squares only as in `g1f3` or `h2-e2`, and the ways
//! xiangqi is written, see [`crate::wxf`]). A move written "?" (hidden in the fog) cannot be imported.
//! The names other programs give their variants (`Chess960`, `King of the Hill`, `Chinese Chess`)
//! and their letters in a FEN (`n` for the horse of xiangqi) are understood too (roadmap 29).

use chess_core::{GameState, Move, STOP_ACTION, Square, Variant, view_for};
use chess_data::Catalog;

use crate::notation::{DUCK_MARK, describe, old_shot};
use crate::protocol::Preparation;
use crate::wxf;

/// The variant of a FEN, and of a PGN that names none.
pub const DEFAULT_VARIANT: &str = "standard";

/// The `Edition` header of the games written today: the roadmap that last changed what a seed
/// draws, how a game ends or how a board lies (38: the sea of Cờ Tư Lệnh is on White's right; 39: no
/// drawn army can take a king with its first move; 40: pieces with ways of their own are drawn for the
/// board of Cờ Tư Lệnh; 43: every piece is drawn for round boards, and Byzantine chess has its bare
/// king and lifts blocked pawns; 50: the mode with ambush is won by checkmate).
pub const EDITION: u32 = 50;

/// What a text says, before the variant is looked up.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportText {
    /// The `Variant` header: a variant id or name. `None` when absent.
    pub variant: Option<String>,
    /// The `Game` header that xiangqi programs write (`Chinese Chess`).
    pub game: Option<String>,
    /// The `VariantId` header written by Fog Chess.
    pub variant_id: Option<String>,
    /// `Mode`, `Board` and `Seed` headers: a game of a mode (roadmap 14 and 18).
    pub mode: Option<String>,
    pub board: Option<String>,
    pub seed: Option<u32>,
    /// The `Edition` header (roadmap 34): which way of drawing maps from the seed the game was
    /// written with ([`EDITION`]); 0 when absent, as in a game written before there was one.
    pub edition: u32,
    /// The `Prepare` header (roadmap 28): the armies, bans or position of that game, as `NewGame`
    /// was given them, in JSON.
    pub prepare: Option<Preparation>,
    /// The starting position: the `FEN` header, or the whole text when it is a FEN.
    pub fen: Option<String>,
    /// The `Lineups` header written by Fog Chess (roadmap 26): how the sides set their pieces out,
    /// Black first.
    pub lineups: Vec<String>,
    /// The moves, one step each.
    pub moves: Vec<String>,
}

/// Reads `text` as a FEN when its first word is a board of rows (`rnbqkbnr/pppppppp/…`), else as
/// a PGN game (headers optional).
pub fn read(text: &str) -> Result<ImportText, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("there is nothing to import: paste a FEN or a PGN game".to_string());
    }
    let first = text.split_whitespace().next().unwrap_or_default();
    if !text.starts_with('[') && first.contains('/') {
        return Ok(ImportText {
            fen: Some(text.lines().next().unwrap_or_default().trim().to_string()),
            ..ImportText::default()
        });
    }
    let mut import = ImportText::default();
    let mut movetext = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            let inner = &line[1..line.len() - 1];
            let (key, rest) = inner.split_once(char::is_whitespace).unwrap_or((inner, ""));
            let value = rest
                .trim()
                .trim_matches('"')
                .replace("\\\"", "\"")
                .replace("\\\\", "\\");
            match key {
                "Variant" => import.variant = Some(value),
                "Game" => import.game = Some(value),
                "VariantId" => import.variant_id = Some(value),
                "Mode" => import.mode = Some(value),
                "Board" => import.board = Some(value),
                "Seed" => import.seed = value.parse().ok(),
                "Edition" => import.edition = value.parse().unwrap_or(0),
                "Prepare" => {
                    let prepare = serde_json::from_str(&value)
                        .map_err(|error| format!("the Prepare header cannot be read: {error}"))?;
                    import.prepare = Some(prepare);
                }
                "FEN" => import.fen = Some(value),
                "Lineups" => import.lineups = value.split_whitespace().map(str::to_string).collect(),
                _ => {}
            }
            continue;
        }
        // A comment to the end of the line.
        let line = line.split(';').next().unwrap_or_default();
        movetext.push_str(line);
        movetext.push(' ');
    }
    import.moves = tokens(&movetext)?;
    Ok(import)
}

/// Names other programs write in the `Variant` or `Game` header, as lowercase letters and digits,
/// with the variant each one means.
const OTHER_NAMES: [(&str, &str); 14] = [
    ("chess", "standard"),
    ("standard", "standard"),
    ("fromposition", "standard"),
    ("chess960", "standard"),
    ("fischerandom", "standard"),
    ("fischerrandom", "standard"),
    ("kingofthehill", "hill"),
    ("koth", "hill"),
    ("threecheck", "three-check"),
    ("3check", "three-check"),
    ("chinesechess", "xiangqi"),
    ("koreanchess", "janggi"),
    ("thaichess", "makruk"),
    ("japanesechess", "shogi"),
];

/// Whether the game is one of Chess960 (roadmap 32), and castles that way: a header says so, or the
/// castling field of its FEN names a rook by its file, or a king and rook that do not stand where
/// `variant` starts them.
pub fn is_chess960(variant: &Variant, imported: &ImportText) -> bool {
    let named = [&imported.variant, &imported.game].into_iter().flatten().any(|name| {
        let key = name_key(name);
        key.contains("960") || key.starts_with("fischer") || key == "fischerandom"
    });
    let Some(fen) = &imported.fen else {
        return false;
    };
    let Some(fischer) = variant.clone().with_fischer_castling() else {
        return false;
    };
    if named {
        return true;
    }
    let rights = fen.split_whitespace().nth(2).unwrap_or("-");
    if rights == "-" {
        return false;
    }
    if !rights.chars().all(|letter| "KQkq".contains(letter)) {
        return true;
    }
    // The pieces that may castle, against where the variant starts them.
    let initial = variant.initial_board();
    GameState::from_fen(&fischer, &plain_fen(&fischer, fen)).is_ok_and(|state| {
        state.board.pieces().any(|(square, piece)| {
            let kind = variant.kind(piece.kind);
            (kind.castling || kind.castle_partner)
                && !piece.moved
                && initial
                    .get(square)
                    .is_none_or(|home| home.kind != piece.kind || home.color != piece.color)
        })
    })
}

/// The catalog variant called `name` in a header: its id, one of its names, or what another program
/// calls it.
pub fn named_variant(catalog: &Catalog, name: &str) -> Result<String, String> {
    let lower = name.to_lowercase();
    catalog
        .variants()
        .iter()
        .find(|variant| {
            variant.id == lower || variant.name.to_lowercase() == lower || variant.name_en.to_lowercase() == lower
        })
        .map(|variant| variant.id.clone())
        // The names other programs write (roadmap 29).
        .or_else(|| other_name(name).map(str::to_string))
        .ok_or_else(|| format!("unknown variant '{name}'"))
}

/// The letters and digits of a variant name, in lower case.
fn name_key(name: &str) -> String {
    name.chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The variant another program means by `name`, when it is not one of ours. Chess960 is `standard`
/// with castling of its own ([`is_chess960`]).
pub fn other_name(name: &str) -> Option<&'static str> {
    let key = name_key(name);
    OTHER_NAMES.iter().find(|(other, _)| *other == key).map(|(_, id)| *id)
}

/// Letters other programs give the pieces of xiangqi and janggi in a FEN, with the pieces they may
/// stand for: used for the letters that are not symbols of the variant.
const FEN_LETTERS: [(char, [&str; 2]); 7] = [
    ('k', ["general", "palace_general"]),
    ('a', ["advisor", "palace_guard"]),
    ('b', ["elephant", "janggi_elephant"]),
    ('n', ["horse", "horse"]),
    ('r', ["chariot", "palace_chariot"]),
    ('c', ["cannon", "palace_cannon"]),
    ('p', ["soldier", "palace_soldier"]),
];

/// The file (from 0) of the first `symbol` in a FEN row.
fn file_in_row(row: &str, symbol: char) -> Option<u32> {
    let mut file = 0u32;
    let mut digits = String::new();
    for ch in row.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
            continue;
        }
        file += digits.parse::<u32>().unwrap_or(0);
        digits.clear();
        if ch == symbol {
            return Some(file);
        }
        if ch.is_alphabetic() {
            file += 1;
        }
    }
    None
}

/// `fen` in the letters of `variant`: a letter that no piece of the variant has becomes the symbol
/// of the piece other programs mean by it (`n` is the horse of xiangqi, `h` here), and the
/// castling field of Shredder-FEN (`HAha`, the files of the rooks) becomes `KQkq`. Anything else is
/// left for [`GameState::from_fen`] to judge.
pub fn plain_fen(variant: &Variant, fen: &str) -> String {
    let mut fields: Vec<String> = fen.split_whitespace().map(str::to_string).collect();
    let Some(board) = fields.first_mut() else {
        return fen.to_string();
    };
    let ours = |letter: char| {
        variant
            .kinds()
            .iter()
            .any(|kind| kind.symbol.eq_ignore_ascii_case(&letter))
    };
    *board = board
        .chars()
        .map(|letter| {
            if !letter.is_ascii_alphabetic() || ours(letter) {
                return letter.to_string();
            }
            let lower = letter.to_ascii_lowercase();
            let symbol = FEN_LETTERS
                .iter()
                .find(|(other, _)| *other == lower)
                .and_then(|(_, ids)| {
                    ids.iter()
                        .find_map(|id| variant.kinds().iter().find(|kind| kind.id == *id))
                })
                .map(|kind| kind.symbol);
            match symbol {
                Some(symbol) if letter.is_ascii_uppercase() => symbol.to_uppercase().collect(),
                Some(symbol) => symbol.to_lowercase().collect(),
                None => letter.to_string(),
            }
        })
        .collect();
    // Two tables have two fields in one, and rooks at home only.
    if variant.teams {
        return fields.join(" ");
    }
    let rows: Vec<String> = board
        .split('[')
        .next()
        .unwrap_or_default()
        .split('/')
        .map(str::to_string)
        .collect();
    // Castling as in Chess960 needs to know which rook it is.
    if !variant.fischer_castling
        && let Some(rights) = fields.get_mut(2)
        && rights.chars().any(|ch| ch != '-' && !"KQkq".contains(ch))
    {
        let castler = variant
            .kinds()
            .iter()
            .find(|kind| kind.castling)
            .map(|kind| kind.symbol);
        // The file of the castling piece on the first rank of each side.
        let white = castler.and_then(|symbol| file_in_row(rows.last()?, symbol.to_ascii_uppercase()));
        let black = castler.and_then(|symbol| file_in_row(rows.first()?, symbol.to_ascii_lowercase()));
        let mut plain = String::new();
        for ch in rights.chars() {
            let (king, white_side) = match ch {
                'K' | 'Q' | 'k' | 'q' => {
                    if !plain.contains(ch) {
                        plain.push(ch);
                    }
                    continue;
                }
                'A'..='P' => (white, true),
                'a'..='p' => (black, false),
                _ => continue,
            };
            let file = u32::from(ch.to_ascii_lowercase()) - u32::from('a');
            let side = match king {
                Some(king) if file > king => 'K',
                Some(_) => 'Q',
                None => continue,
            };
            let side = if white_side { side } else { side.to_ascii_lowercase() };
            if !plain.contains(side) {
                plain.push(side);
            }
        }
        *rights = if plain.is_empty() { "-".to_string() } else { plain };
    }
    fields.join(" ")
}

/// The moves of a PGN movetext: comments, variations, annotations, move numbers and the result
/// left out; the steps of a turn of several moves (`Nf3→Nxe5`) apart.
fn tokens(movetext: &str) -> Result<Vec<String>, String> {
    let mut plain = String::with_capacity(movetext.len());
    let (mut braces, mut parens) = (false, 0usize);
    for ch in movetext.chars() {
        match ch {
            '{' => braces = true,
            '}' => braces = false,
            '(' if !braces => parens += 1,
            ')' if !braces && parens > 0 => parens -= 1,
            _ if braces || parens > 0 => {}
            _ => plain.push(ch),
        }
    }
    let mut moves = Vec::new();
    for word in plain.split_whitespace().filter(|word| !word.starts_with('$')) {
        for step in plain_word(word) {
            if step == "?" {
                return Err(format!(
                    "move {} is hidden ('?'): a move nobody saw cannot be imported",
                    moves.len() + 1
                ));
            }
            moves.push(step);
        }
    }
    Ok(moves)
}

/// The moves in one word of a PGN: none in a result or a move number, several where a turn is written
/// as its steps (`Nf3→Nxe5`).
pub fn plain_word(word: &str) -> Vec<String> {
    if matches!(word, "1-0" | "0-1" | "1/2-1/2" | "½-½" | "*") {
        return Vec::new();
    }
    // A move number: "12.", "12...", "12.e4" (but not the digits of "0-0").
    let digits = word.len() - word.trim_start_matches(|ch: char| ch.is_ascii_digit()).len();
    // `35.4` is a numbered soldier of WXF going sideways, not move 35.
    let soldier = digits == 2 && word.len() == 4 && word.ends_with(|ch: char| ch.is_ascii_digit());
    let word = if digits > 0 && !soldier && word[digits..].starts_with('.') {
        word[digits..].trim_start_matches('.')
    } else {
        word
    };
    if word == ".." {
        return Vec::new();
    }
    // "1." on its own, and the dots of "1 ... e5".
    word.split('→')
        .filter(|step| !step.trim_matches('.').is_empty())
        .map(str::to_string)
        .collect()
}

/// The annotation a move is written with: `!`, `?`, `!!`, `??`, `!?` or `?!`.
pub fn mark(written: &str) -> Option<&str> {
    let bare = written.trim_end_matches(['!', '?']);
    let mark = &written[bare.len()..];
    (!bare.is_empty() && matches!(mark.len(), 1 | 2)).then_some(mark)
}

/// A move as written, reduced to what matters for comparing: no check or mate sign, no
/// annotation, no mark of a lost aircraft or a new hero, no piece turned up, no `x`, no `=`; castling
/// with letters.
fn normalized(text: &str) -> String {
    let text = text.replace("0-0-0", "O-O-O").replace("0-0", "O-O");
    let text = match (text.find('('), text.find(')')) {
        (Some(open), Some(close)) if 0 < open && open < close => format!("{}{}", &text[..open], &text[close + 1..]),
        _ => text,
    };
    let text: String = text
        .chars()
        .filter(|ch| !matches!(ch, '+' | '#' | '!' | '?' | 'x' | ':' | '=' | ' ' | '†' | '^'))
        .collect();
    // Some programs leave the letter out when a pawn is dropped.
    if text.starts_with('@') {
        format!("P{text}")
    } else {
        text
    }
}

/// The piece letter, target square and promotion of a written move, without the squares that tell
/// two pieces apart: `Nge2` and `Ne2` give the same.
fn essence(text: &str) -> String {
    let text = normalized(text);
    // Neither has a drop, a pair of pawns lifted off the board or the duck anything to leave out: they are
    // no moves of a piece on the board.
    if text.contains('@') || text.starts_with(['~', DUCK_MARK]) {
        return text;
    }
    let chars: Vec<char> = text.chars().collect();
    // The target is the last file letter followed by a rank number.
    let mut target = None;
    for index in 0..chars.len() {
        if chars[index].is_ascii_lowercase() && chars.get(index + 1).is_some_and(char::is_ascii_digit) {
            let end = (index + 1..chars.len())
                .find(|&at| !chars[at].is_ascii_digit())
                .unwrap_or(chars.len());
            target = Some((index, end));
        }
    }
    let Some((start, end)) = target else {
        return text;
    };
    let piece: String = chars.first().filter(|ch| ch.is_ascii_uppercase()).into_iter().collect();
    let square: String = chars[start..end].iter().collect();
    let promotion: String = chars[end..].iter().collect();
    format!("{piece}{square}{promotion}")
}

/// The position `fen` of a game of `variant`. A FEN does not say what lies under a piece that is face
/// down, so a game with such pieces only starts from its own deal (roadmap 44); in banqi it may be one
/// where every piece has been turned up (roadmap 48).
pub fn set_up(variant: &Variant, fen: &str) -> Result<GameState, String> {
    if variant.facedown && variant.covered.is_none() {
        return Err(NOT_A_DEAL.to_string());
    }
    GameState::from_fen(variant, fen).map_err(|error| error.to_string())
}

/// Why a game whose pieces lie face down starts from no other position.
pub const NOT_A_DEAL: &str = "a game whose pieces lie face down starts from its own deal, not from a position";

/// The start of a game without a FEN, with the pieces set out as `lineups` says, and the actions that
/// did so. Without any the pieces stand as the variant draws them; those face down are dealt from
/// `seed`.
pub fn set_out(variant: &Variant, lineups: &[String], seed: u32) -> Result<(GameState, Vec<Move>), String> {
    if variant.facedown {
        return Ok((GameState::dealt(variant, u64::from(seed)), Vec::new()));
    }
    if lineups.is_empty() {
        return Ok((GameState::lined_up(variant), Vec::new()));
    }
    let mut state = GameState::new(variant);
    let mut actions = Vec::with_capacity(lineups.len());
    for name in lineups {
        let action = state
            .legal_moves(variant)
            .into_iter()
            .find(|mv| state.is_arranging() && mv.promotion.as_ref() == Some(name))
            .ok_or_else(|| format!("'{name}' is not a way to set the pieces out in '{}'", variant.id))?;
        state.apply(variant, &action).map_err(|error| error.to_string())?;
        actions.push(action);
    }
    if state.is_arranging() {
        return Err("the Lineups header names one side only".to_string());
    }
    Ok((state, actions))
}

/// The moves written as `moves` played from `start`, or which one is not legal.
pub fn play(variant: &Variant, start: &GameState, moves: &[String]) -> Result<Vec<Move>, String> {
    let mut state = start.clone();
    let mut played = Vec::with_capacity(moves.len());
    let translated = wxf::translated(moves);
    let moves = translated.as_deref().unwrap_or(moves);
    for (index, written) in moves.iter().enumerate() {
        loop {
            if state.outcome.is_some() {
                return Err(format!("the game is over before move {} ('{written}')", index + 1));
            }
            match find(variant, &state, written, index)? {
                Some(chosen) => {
                    state
                        .apply(variant, &chosen)
                        .map_err(|error| format!("move {} ('{written}'): {error}", index + 1))?;
                    played.push(chosen);
                    break;
                }
                // The player ended a turn of several moves early: that is not written down.
                None => {
                    let stop = state
                        .legal_moves(variant)
                        .into_iter()
                        .find(|mv| mv.action.as_deref() == Some(STOP_ACTION))
                        .ok_or_else(|| format!("move {} ('{written}') is not legal in that position", index + 1))?;
                    state.apply(variant, &stop).map_err(|error| error.to_string())?;
                    played.push(stop);
                }
            }
        }
    }
    Ok(played)
}

/// Whether `mv` may be what is written, looking only at its squares (a shot used to be written with the
/// one it was fired from): working out how every move is written takes most of the time of reading a
/// game. Only plain moves on plain boards are ruled
/// out; anything out of the ordinary is looked at.
fn may_be(variant: &Variant, mv: &Move, wanted: &str) -> bool {
    let plain = |text: &str| text.chars().all(|ch| ch.is_ascii_alphanumeric()) && text.len() >= 2;
    if variant.has_map() || variant.has_secrets() || variant.fischer_castling || mv.action.is_some() || !plain(wanted) {
        return true;
    }
    wanted.contains(&mv.to.to_string()) || wanted.contains(&mv.from.to_string())
}

/// The legal move written `written` at `state`; `None` when none is.
pub fn find(variant: &Variant, state: &GameState, written: &str, index: usize) -> Result<Option<Move>, String> {
    let legal = state.legal_moves(variant);
    // Nothing else is written as two squares and no more, and a file of thousands of games is: those
    // need no legal move put into words to compare with (roadmap 49).
    if written
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && let Some(Ok(found)) = by_squares(variant, &legal, written)
    {
        return Ok(Some(found));
    }
    let seen = view_for(variant, state, state.to_move);
    let mut described: Vec<(Move, String)> = Vec::with_capacity(legal.len());
    let mut shots: Vec<(Move, String)> = Vec::new();
    let wanted = normalized(written);
    // A move of xiangqi written by its file has no square in it.
    let by_file = wxf::written(written).or_else(|| wxf::chinese(written));
    for mv in legal
        .iter()
        .filter(|mv| by_file.is_none() && may_be(variant, mv, &wanted))
    {
        let mut after = state.clone();
        if let Ok(event) = after.apply(variant, mv)
            && let Some(step) = describe(variant, state, &legal, &seen, &after, &event)
        {
            described.push((mv.clone(), step.truth));
            shots.extend(old_shot(variant, &event).map(|text| (mv.clone(), text)));
        }
    }
    let exact: Vec<&Move> = described
        .iter()
        .filter(|(_, text)| normalized(text) == wanted)
        .map(|(mv, _)| mv)
        .collect();
    if let [mv, ..] = exact.as_slice() {
        return Ok(Some((*mv).clone()));
    }
    let several = || format!("move {} ('{written}') could be more than one move", index + 1);
    // Before roadmap 40 a shot named the square of the piece that fired, not the one it took on.
    shots.retain(|(_, text)| normalized(text) == wanted);
    match shots.as_slice() {
        [] => {}
        [(mv, _)] => return Ok(Some(mv.clone())),
        _ => return Err(several()),
    }
    // Before the loose comparison, which would read `g1f3` as the pawn move `f3`.
    if let Some(found) = by_squares(variant, &legal, written) {
        return found.map(Some).map_err(|()| several());
    }
    if let Some(wanted) = by_file {
        let found: Vec<&Move> = legal
            .iter()
            .filter(|mv| wxf::names(variant, state, mv).contains(&wanted))
            .collect();
        return match found.as_slice() {
            [mv] => Ok(Some((*mv).clone())),
            [] => Ok(None),
            _ => Err(several()),
        };
    }
    let wanted = essence(written);
    let loose: Vec<&Move> = described
        .iter()
        .filter(|(_, text)| essence(text) == wanted)
        .map(|(mv, _)| mv)
        .collect();
    match loose.as_slice() {
        [mv] => Ok(Some((*mv).clone())),
        [] => Ok(None),
        _ => Err(format!(
            "move {} ('{written}') could be more than one move: write its starting square",
            index + 1
        )),
    }
}

/// A move written as its squares, `g1f3`, `h2-e2` or `e7e8q`: the legal move between them, `Err`
/// when several are; `None` when `written` is not written that way or no legal move fits.
fn by_squares(variant: &Variant, legal: &[Move], written: &str) -> Option<Result<Move, ()>> {
    let text: String = written
        .chars()
        .filter(|ch| !matches!(ch, '-' | 'x' | ':' | '=' | '+' | '#' | '!' | '?'))
        .collect();
    // A square is a file letter and one or two digits.
    let square_at = |at: usize| -> Option<(Square, usize)> {
        let bytes = text.as_bytes();
        if !bytes.get(at)?.is_ascii_lowercase() {
            return None;
        }
        let digits = bytes[at + 1..]
            .iter()
            .take(2)
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0 {
            return None;
        }
        let end = at + 1 + digits;
        Square::parse(&text[at..end]).ok().map(|square| (square, end))
    };
    let (from, middle) = square_at(0)?;
    let (to, end) = square_at(middle)?;
    let promotion = &text[end..];
    if promotion.chars().count() > 1 {
        return None;
    }
    let found: Vec<&Move> = legal
        .iter()
        .filter(|mv| mv.from == from && mv.to == to && !mv.is_drop())
        .filter(|mv| match (&mv.promotion, promotion) {
            (_, "") => true,
            (Some(kind), letter) => variant.kind_by_id(kind).is_some_and(|kind| {
                letter
                    .chars()
                    .next()
                    .is_some_and(|letter| variant.kind(kind).letter.eq_ignore_ascii_case(&letter))
            }),
            (None, _) => false,
        })
        .collect();
    let plain = |mv: &&&Move| mv.promotion.is_none() && mv.action.is_none();
    match found.as_slice() {
        [] => None,
        [mv] => Some(Ok((*mv).clone())),
        // Without a letter, a piece that may promote or not makes two moves: the plain one is meant.
        several => match several.iter().filter(plain).count() {
            1 => several.iter().find(plain).map(|mv| Ok((*mv).clone())),
            _ => Some(Err(())),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pgn_is_read_without_its_comments_and_numbers() {
        let text = "[Event \"Test\"]\n[Variant \"Cờ vua\"]\n[FEN \"8/8/8/8/8/8/8/K6k w - - 0 1\"]\n\n\
                    1. e4 {best by test} e5 (1... c5 2. Nf3) 2. Nf3! $1 Nc6?! 3. O-O-O+ ; a comment\n\
                    4.Bb5 a6 5. Nf3→Nxe5 1-0";
        let import = read(text).unwrap();
        assert_eq!(import.variant.as_deref(), Some("Cờ vua"));
        assert_eq!(import.fen.as_deref(), Some("8/8/8/8/8/8/8/K6k w - - 0 1"));
        assert_eq!(
            import.moves,
            ["e4", "e5", "Nf3!", "Nc6?!", "O-O-O+", "Bb5", "a6", "Nf3", "Nxe5"]
        );
        let fen = read("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
        assert!(fen.fen.is_some() && fen.moves.is_empty());
        assert!(read("1. e4 ? 2. d4").unwrap_err().contains("hidden"));
        assert!(read("   ").is_err());
    }

    #[test]
    fn other_programs_name_variants_and_write_moves_their_way() {
        assert_eq!(other_name("Chess960"), Some("standard"));
        assert_eq!(other_name("King of the Hill"), Some("hill"));
        assert_eq!(other_name("Chinese Chess"), Some("xiangqi"));
        assert_eq!(other_name("Bughouse"), None);
        assert_eq!(
            tokens("1. 35.4 K4+1 12.45+1 13.e4").unwrap(),
            ["35.4", "K4+1", "45+1", "e4"]
        );
    }

    #[test]
    fn spellings_of_one_move_compare_equal() {
        assert_eq!(normalized("exd5+"), normalized("ed5"));
        assert_eq!(normalized("0-0"), "O-O");
        assert_eq!(normalized("e8=Q#"), normalized("e8Q"));
        assert_eq!(essence("Nge2"), essence("Ne2"));
        assert_eq!(essence("Raxd1+"), "Rd1");
        assert_eq!(essence("exd8=Q"), "d8Q");
        assert_eq!(normalized("@e4+"), normalized("P@e4"));
        assert_eq!(essence("Fexe8†"), essence("Fxe8"));
        assert_ne!(normalized("Fxe8"), normalized("F_e8"), "a shot is another move");
        assert_eq!(essence("N@e4"), "N@e4", "a drop is not the knight move Ne4");
    }
}
