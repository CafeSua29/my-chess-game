//! Roadmap 47: reading game records with everything in them, the variations, comments and marks that
//! [`crate::import`] leaves out, for the opening book and the collection of games.

use chess_core::{GameState, Variant};
use chess_data::Catalog;

use crate::import;
use crate::protocol::{GameRecord, RecordNode, RecordTag, WrittenMove};
use crate::study;
use crate::wxf;

/// Most games of one request, and most moves of one game with its variations.
const MAX_GAMES: usize = 200;
const MAX_NODES: usize = 20_000;
/// Longest comment kept, in characters.
const MAX_COMMENT: usize = 2_000;

/// One thing in the text of the moves.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Move(String),
    /// Said in braces, or after `;` to the end of the line.
    Comment(String),
    /// `$1`, as its number.
    Glyph(u32),
    Open,
    Close,
}

/// The mark a numeric glyph stands for.
fn mark_of(glyph: u32) -> Option<&'static str> {
    match glyph {
        1 => Some("!"),
        2 => Some("?"),
        3 => Some("!!"),
        4 => Some("??"),
        5 => Some("!?"),
        6 => Some("?!"),
        _ => None,
    }
}

/// `text` cut into games: a header after moves begins the next one.
pub fn games(text: &str) -> Vec<(Vec<RecordTag>, String)> {
    let mut games: Vec<(Vec<RecordTag>, String)> = Vec::new();
    let mut open = false;
    let mut in_comment = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if !in_comment && trimmed.starts_with('[') && trimmed.ends_with(']') {
            if !open {
                games.push((Vec::new(), String::new()));
                open = true;
            }
            let inner = &trimmed[1..trimmed.len() - 1];
            let (name, rest) = inner.split_once(char::is_whitespace).unwrap_or((inner, ""));
            let value = rest
                .trim()
                .trim_matches('"')
                .replace("\\\"", "\"")
                .replace("\\\\", "\\");
            if let Some((tags, _)) = games.last_mut() {
                tags.push(RecordTag {
                    name: name.to_string(),
                    value,
                });
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        open = false;
        if games.is_empty() {
            games.push((Vec::new(), String::new()));
        }
        for ch in trimmed.chars() {
            match ch {
                '{' => in_comment = true,
                '}' => in_comment = false,
                ';' if !in_comment => break,
                _ => {}
            }
        }
        if let Some((_, moves)) = games.last_mut() {
            moves.push_str(trimmed);
            moves.push('\n');
        }
    }
    games
}

fn tokens(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut word = String::new();
    let mut chars = text.chars();
    let push = |word: &mut String, tokens: &mut Vec<Token>| {
        let taken = std::mem::take(word);
        if let Some(glyph) = taken.strip_prefix('$') {
            tokens.extend(glyph.parse().ok().map(Token::Glyph));
            return;
        }
        for step in import::plain_word(&taken) {
            tokens.push(Token::Move(step));
        }
    };
    while let Some(ch) = chars.next() {
        match ch {
            '{' | ';' => {
                push(&mut word, &mut tokens);
                let end = if ch == '{' { '}' } else { '\n' };
                let said: String = chars.by_ref().take_while(|&ch| ch != end).collect();
                let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
                if !said.is_empty() {
                    tokens.push(Token::Comment(said.chars().take(MAX_COMMENT).collect()));
                }
            }
            // No open game writes a move with parentheses in it.
            '(' | ')' => {
                push(&mut word, &mut tokens);
                tokens.push(if ch == '(' { Token::Open } else { Token::Close });
            }
            ch if ch.is_whitespace() => push(&mut word, &mut tokens),
            ch => word.push(ch),
        }
    }
    push(&mut word, &mut tokens);
    tokens
}

/// The variant of a game: what its headers say, else `default`.
fn variant_of(catalog: &Catalog, tags: &[RecordTag], default: &str) -> Result<Variant, String> {
    let tag = |name: &str| tags.iter().find(|tag| tag.name == name).map(|tag| tag.value.as_str());
    let id = match (tag("Mode"), tag("Board")) {
        // The plain game on the board of another chess is that chess.
        (Some("classic"), Some(board)) if tag("Prepare").is_none() => catalog
            .base_of(board)
            .map(str::to_string)
            .ok_or_else(|| format!("a game on the board '{board}' belongs to no variant of its own"))?,
        (Some(_), Some(_)) => return Err("this game was put together from parts: only the app can open it".to_string()),
        _ => match tag("VariantId").or(tag("Variant")).or(tag("Game")) {
            None => default.to_string(),
            Some(name) => import::named_variant(catalog, name)?,
        },
    };
    study::variant(catalog, &id)
}

/// Where the reader is: after the move `node` (none before the first).
#[derive(Clone)]
struct Place {
    node: Option<usize>,
    state: GameState,
}

struct Reader<'a> {
    variant: &'a Variant,
    record: GameRecord,
    /// The position after each move.
    states: Vec<GameState>,
    start: GameState,
}

impl Reader<'_> {
    fn before(&self, node: Option<usize>) -> Place {
        let parent = node
            .and_then(|node| self.record.nodes[node].parent)
            .map(|parent| parent as usize);
        Place {
            node: parent,
            state: parent.map_or(&self.start, |parent| &self.states[parent]).clone(),
        }
    }

    /// Adds the move written `written` after `place`, or finds it there already.
    fn play(&mut self, place: &mut Place, written: &str) -> Result<(), String> {
        let number = place.state.ply + 1;
        let mv = import::find(
            self.variant,
            &place.state,
            written,
            usize::try_from(number).unwrap_or(1) - 1,
        )?
        .ok_or_else(|| format!("move {number} ('{written}') is not legal in that position"))?;
        let parent = place.node.map(|node| u32::try_from(node).unwrap_or(u32::MAX));
        let twin = (self.record.nodes.iter()).position(|node| node.parent == parent && node.mv.mv == mv);
        if let Some(twin) = twin {
            *place = Place {
                node: Some(twin),
                state: self.states[twin].clone(),
            };
            return Ok(());
        }
        let text: WrittenMove = study::step_on(self.variant, &mut place.state, &mv)?;
        self.record.nodes.push(RecordNode {
            parent,
            mv: text,
            comment: None,
            mark: import::mark(written).map(str::to_string),
        });
        self.states.push(place.state.clone());
        place.node = Some(self.states.len() - 1);
        Ok(())
    }

    fn say(&mut self, place: &Place, said: &str) {
        let comment = match place.node {
            Some(node) => &mut self.record.nodes[node].comment,
            None => &mut self.record.comment,
        };
        match comment {
            Some(before) => {
                before.push(' ');
                before.push_str(said);
            }
            None => *comment = Some(said.to_string()),
        }
    }

    fn read(&mut self, tokens: &[Token]) -> Result<(), String> {
        let mut place = Place {
            node: None,
            state: self.start.clone(),
        };
        let mut outer: Vec<Place> = Vec::new();
        // A variation that went wrong is left out, with everything in it.
        let mut broken: Option<usize> = None;
        for token in tokens {
            match token {
                Token::Open => {
                    outer.push(place.clone());
                    if broken.is_none() {
                        place = self.before(place.node);
                    }
                }
                Token::Close => {
                    let Some(back) = outer.pop() else { continue };
                    if broken.is_some_and(|depth| outer.len() < depth) {
                        broken = None;
                    }
                    place = back;
                }
                _ if broken.is_some() => {}
                Token::Move(written) => {
                    if self.record.nodes.len() >= MAX_NODES {
                        return Err(format!("a record has at most {MAX_NODES} moves"));
                    }
                    if let Err(error) = self.play(&mut place, written) {
                        if outer.is_empty() {
                            return Err(error);
                        }
                        self.record.problem.get_or_insert(error);
                        broken = Some(outer.len());
                    }
                }
                Token::Comment(said) => self.say(&place, said),
                Token::Glyph(glyph) => {
                    if let (Some(node), Some(mark)) = (place.node, mark_of(*glyph)) {
                        self.record.nodes[node].mark = Some(mark.to_string());
                    }
                }
            }
        }
        Ok(())
    }
}

fn read_one(catalog: &Catalog, tags: Vec<RecordTag>, text: &str, default: &str) -> GameRecord {
    let mut record = GameRecord {
        variant: default.to_string(),
        fen: tags.iter().find(|tag| tag.name == "FEN").map(|tag| tag.value.clone()),
        tags,
        comment: None,
        nodes: Vec::new(),
        problem: None,
    };
    let opened = variant_of(catalog, &record.tags, default)
        .and_then(|variant| study::start(&variant, record.fen.as_deref()).map(|start| (variant, start)));
    let (variant, start) = match opened {
        Ok(opened) => opened,
        Err(problem) => {
            record.problem = Some(problem);
            return record;
        }
    };
    record.variant.clone_from(&variant.id);
    // The standard start written out is no start of its own.
    if start == GameState::lined_up(&variant) {
        record.fen = None;
    }
    let mut tokens = tokens(text);
    let moves: Vec<String> = tokens
        .iter()
        .filter_map(|token| match token {
            Token::Move(written) => Some(written.clone()),
            _ => None,
        })
        .collect();
    if let Some(translated) = wxf::translated(&moves) {
        let mut translated = translated.into_iter();
        for token in &mut tokens {
            if let Token::Move(written) = token
                && let Some(text) = translated.next()
            {
                let mark = import::mark(written).unwrap_or_default();
                *written = format!("{text}{mark}");
            }
        }
    }
    let mut reader = Reader {
        variant: &variant,
        record,
        states: Vec::new(),
        start,
    };
    let read = reader.read(&tokens);
    let mut record = reader.record;
    if let Err(problem) = read {
        record.problem = Some(problem);
    }
    record
}

/// Every game in `text`.
pub fn read(catalog: &Catalog, text: &str, default: &str) -> Result<Vec<GameRecord>, String> {
    study::variant(catalog, default)?;
    let games = games(text);
    if games.is_empty() {
        return Err("there is no game in this text".to_string());
    }
    if games.len() > MAX_GAMES {
        return Err(format!("at most {MAX_GAMES} games are read at a time"));
    }
    Ok(games
        .into_iter()
        .map(|(tags, moves)| read_one(catalog, tags, &moves, default))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        Catalog::load_default(None).unwrap()
    }

    /// Every line of the tree from the start, as notations.
    fn paths(record: &GameRecord) -> Vec<String> {
        let mut texts: Vec<String> = Vec::new();
        for node in &record.nodes {
            let before = node.parent.map(|parent| format!("{} ", texts[parent as usize]));
            texts.push(format!("{}{}", before.unwrap_or_default(), node.mv.notation));
        }
        let is_parent = |index: usize| record.nodes.iter().any(|node| node.parent == u32::try_from(index).ok());
        texts
            .iter()
            .enumerate()
            .filter(|(index, _)| !is_parent(*index))
            .map(|(_, text)| text.clone())
            .collect()
    }

    #[test]
    fn variations_comments_and_marks_are_kept() {
        let text = "[White \"Anna\"]\n[Result \"1-0\"]\n\n{The start} 1. e4! {best by test} e5 (1... c5 $6 2. Nf3 d6 \
                    (2... Nc6 3. d4) 3. d4) (1... e5 2. f4) 2. Nf3 ; the usual one\nNc6 $1 1-0\n\n\
                    [White \"Bea\"]\n\n1. d4 d5 2. Ke7 *\n";
        let records = read(&catalog(), text, "standard").unwrap();
        assert_eq!(records.len(), 2);
        let first = &records[0];
        assert_eq!(first.problem, None);
        assert_eq!(first.comment.as_deref(), Some("The start"));
        assert_eq!(
            paths(first),
            ["e4 c5 Nf3 Nc6 d4", "e4 c5 Nf3 d6 d4", "e4 e5 f4", "e4 e5 Nf3 Nc6"]
        );
        let node = |text: &str| first.nodes.iter().find(|node| node.mv.notation == text).unwrap();
        assert_eq!(node("e4").mark.as_deref(), Some("!"));
        assert_eq!(node("e4").comment.as_deref(), Some("best by test"));
        assert_eq!(node("c5").mark.as_deref(), Some("?!"));
        assert_eq!(first.nodes.last().unwrap().mark.as_deref(), Some("!"));
        assert_eq!(first.tags[0].value, "Anna");
        // The first child is the main line.
        assert_eq!(first.nodes[1].mv.notation, "e5");
        // The second game is told up to its wrong move.
        let second = &records[1];
        assert_eq!(second.nodes.len(), 2);
        assert!(
            second.problem.as_ref().unwrap().contains("move 3"),
            "{:?}",
            second.problem
        );
    }

    /// Three times the same position ends a game here, not the record of one.
    #[test]
    fn a_record_goes_on_after_a_repetition() {
        for (variant, there, back, after) in [
            ("standard", "g1f3 g8f6", "f3g1 f6g8", "e2e4"),
            ("xiangqi", "h1g3 h10g8", "g3h1 g8h10", "h3e3"),
        ] {
            let text = format!("{0} {1} {0} {1} {0} {1} {after} *", there, back);
            let records = read(&catalog(), &text, variant).unwrap();
            assert_eq!(records[0].problem, None, "{variant}");
            assert_eq!(records[0].nodes.len(), 13, "{variant}");
        }
    }

    #[test]
    fn xiangqi_is_read_however_it_is_written() {
        let catalog = catalog();
        let mut told = Vec::new();
        for moves in [
            "1. h3e3 h10g8 2. h1g3 i10h10 3. i1h1",
            "1. C2.5 H8+7 2. H2+3 R9.8 3. R1.2",
            "1. P2-5 M8.7 2. M2.3 X9-8 3. X1-2",
            "1. 炮二平五 马8进7 2. 马二进三 车9平8 3. 车一平二",
        ] {
            let text = format!(
                "[Game \"Chinese Chess\"]\n[FEN \"rnbakabnr/9/1c5c1/p1p1p1p1p/9/9/P1P1P1P1P/1C5C1/9/RNBAKABNR w - - 0 1\"]\n\n{moves} *"
            );
            let records = read(&catalog, &text, "standard").unwrap();
            assert_eq!(records[0].problem, None, "{moves}");
            assert_eq!((records[0].variant.as_str(), &records[0].fen), ("xiangqi", &None));
            told.push(records[0].nodes.clone());
        }
        assert_eq!(told[0].len(), 5);
        assert_eq!(told[0][0].mv.traditional.as_deref(), Some("P2-5"));
        assert!(told.iter().all(|nodes| *nodes == told[0]));
    }

    #[test]
    fn what_is_no_open_game_says_why() {
        let catalog = catalog();
        let problem = |text: &str| {
            read(&catalog, text, "standard").unwrap()[0]
                .problem
                .clone()
                .unwrap_or_default()
        };
        assert!(
            problem("[Variant \"Fog of War\"]\n\n1. e4 *").contains("hides"),
            "{}",
            problem("[Variant \"Fog of War\"]\n\n1. e4 *")
        );
        assert!(problem("[Variant \"No such game\"]\n\n1. e4 *").contains("unknown variant"));
        assert!(problem("[Mode \"atomic\"]\n[Board \"square-8\"]\n\n1. e4 *").contains("parts"));
        assert!(problem("[FEN \"4k3/8/8/8/8/8/8/4RK2 w - - 0 1\"]\n\n1. Re2 *").contains("could take"));
        assert!(read(&catalog, "", "standard").is_err());
        assert!(read(&catalog, "1. e4 *", "fog").is_err());
        // A game of the menu on the board of xiangqi is xiangqi; a wrong variation is left out.
        let own = "[Mode \"classic\"]\n[Board \"xiangqi\"]\n[Seed \"7\"]\n\n1. Che3 (1. zz9 Hg8) Hhg8 *";
        let records = read(&catalog, own, "standard").unwrap();
        assert_eq!(records[0].variant, "xiangqi");
        assert_eq!(paths(&records[0]).len(), 1);
        assert!(records[0].problem.as_ref().unwrap().contains("zz9"));
    }
}
