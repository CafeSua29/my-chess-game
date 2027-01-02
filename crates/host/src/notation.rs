//! Algebraic notation for the move list. Written when a move is played, twice: as the mover knows
//! it, and as it really happened. The mover is shown the first; the opponent the second, only when
//! the move is public (no fog, no hidden piece) or the game is over.

use chess_core::{
    AMBUSH_ACTION, Color, DUCK_ACTION, FLIP_ACTION, GameState, LIFT_ACTION, Move, MoveEvent, Outcome, PASS_ACTION,
    PlayerView, STOP_ACTION, Square, Variant, VariantInfo, ViewCell, WinReason,
};

use crate::wxf;

/// How a pass is written, in game records as in the list of moves.
pub const PASS_TEXT: &str = "--";
/// What a square is written after when the duck goes there.
pub const DUCK_MARK: char = '&';

/// One move (one step of a turn) as the host wrote it down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// What the mover knows: a capture is only marked when the mover saw the piece it took.
    pub own: String,
    /// What happened: every capture, and the square the piece really reached.
    pub truth: String,
    /// The opponent may be told this move while the game runs (same rule as
    /// `PlayerView::opponent_last_move`).
    pub public: bool,
    /// Id of the piece that moved.
    pub piece: String,
    /// The move in the Vietnamese way of xiangqi ([`crate::wxf::in_vietnamese`]).
    pub traditional: Option<String>,
}

/// `variant` as the interface is told of it. Its files are counted where the whole list of moves is
/// written by them too ([`Step::traditional`]): nothing hidden, and no move WXF has no name for.
pub fn info(variant: &Variant) -> VariantInfo {
    VariantInfo {
        counted_files: !variant.has_secrets() && wxf::names_all(variant),
        ..variant.info()
    }
}

/// Describes the move of `event`. `before` is the game before it, `legal` the moves the mover had
/// then (to tell two pieces of a kind apart) and `seen` the mover's view before it. `None` for the
/// action that stops a turn, which is not written down.
pub fn describe(
    variant: &Variant,
    before: &GameState,
    legal: &[Move],
    seen: &PlayerView,
    after: &GameState,
    event: &MoveEvent,
) -> Option<Step> {
    let mv = &event.mv;
    if mv.action.as_deref() == Some(STOP_ACTION) {
        return None;
    }
    let kind = variant.kind(event.piece);
    let piece = kind.id.clone();
    let public = !variant.fog && !event.secret;
    if mv.action.as_deref() == Some(PASS_ACTION) {
        let text = PASS_TEXT.to_string();
        return Some(Step {
            own: text.clone(),
            truth: text,
            public,
            piece,
            traditional: None,
        });
    }
    if mv.action.as_deref() == Some(AMBUSH_ACTION) {
        let text = format!("({}{})", letter(kind.letter), mv.from);
        return Some(Step {
            own: text.clone(),
            truth: text,
            public,
            piece,
            traditional: None,
        });
    }

    // A covered piece turned up (banqi, roadmap 46): "c3(H)", in small letters when it is Black's.
    if mv.action.as_deref() == Some(FLIP_ACTION) {
        let shown = event.turned_up.map_or(kind.letter, |real| variant.kind(real).letter);
        let theirs = after.board.get(mv.to).is_some_and(|piece| piece.color == Color::Black);
        let shown = if theirs { shown.to_ascii_lowercase() } else { shown };
        let text = format!("{}({shown}){}", mv.to, suffix(variant, after, event.color, event.color));
        return Some(Step {
            own: text.clone(),
            truth: text,
            public,
            piece: event.turned_up.map_or(piece, |real| variant.kind(real).id.clone()),
            traditional: None,
        });
    }

    // Two pawns of the other side taken off the board before the move (roadmap 43): "~i1j1".
    if mv.action.as_deref() == Some(LIFT_ACTION) {
        let squares: String = event.destroyed.iter().map(|(square, _)| square.to_string()).collect();
        let text = format!("~{squares}");
        return Some(Step {
            own: text.clone(),
            truth: text,
            public,
            piece,
            traditional: None,
        });
    }

    // Where the duck went, the last step of a turn of duck chess (roadmap 45): "&e5".
    if mv.action.as_deref() == Some(DUCK_ACTION) {
        let text = format!("{DUCK_MARK}{}", mv.to);
        return Some(Step {
            own: text.clone(),
            truth: text,
            public,
            piece,
            traditional: None,
        });
    }

    // An item used on a square (roadmap 51): "lightning@e4". One used on a square where a concealed
    // piece stood did nothing: the opponent only learns that their piece was found.
    if mv.is_use() {
        let text = format!("{}@{}", mv.promotion.as_deref().unwrap_or_default(), mv.to);
        return Some(Step {
            own: text.clone(),
            truth: text,
            public: public && event.revealed.is_none(),
            piece,
            traditional: None,
        });
    }

    // What the piece was that moved face down (roadmap 44): "Ra4(N)". Other programs read that as a
    // comment.
    let turned = event
        .turned_up
        .map_or_else(String::new, |real| format!("({})", letter(variant.kind(real).letter)));
    // The mover and the one to move next may see different checks: a piece in ambush gives no warning.
    let [mut own_end, mut true_end] =
        [event.color, after.to_move].map(|reader| turned.clone() + suffix(variant, after, event.color, reader));
    if variant.has_combined_arms() && (mv.is_fire() || variant.moves_as_a_unit(event.piece)) {
        let text = unit_body(variant, before, legal, after, event);
        return Some(Step {
            own: format!("{text}{own_end}"),
            truth: format!("{text}{true_end}"),
            public,
            piece,
            traditional: None,
        });
    }
    // A piece of another game with ways of its own (roadmap 40) is written as in its game.
    if new_hero(after, event) {
        own_end.insert(0, '^');
        true_end.insert(0, '^');
    }
    if mv.is_drop() {
        // A drop on a square where a concealed piece stood did not happen: the opponent only
        // learns that their piece was found.
        let text = format!("{}@{}", letter(kind.letter), mv.to);
        return Some(Step {
            own: format!("{text}{own_end}"),
            truth: format!("{text}{true_end}"),
            public: public && event.revealed.is_none(),
            piece,
            traditional: None,
        });
    }
    let seen_capture = event.captured_on.is_some_and(|square| {
        matches!(
            seen.cells.get(index(seen, square)),
            Some(ViewCell::Piece { color, .. }) if *color != event.color
        )
    });
    // Castling as in Chess960 names the square of the rook, which may be anything to the king.
    if let Some(castled) = fischer_castling(variant, before, after, event) {
        return Some(Step {
            own: format!("{castled}{own_end}"),
            truth: format!("{castled}{true_end}"),
            public,
            piece,
            traditional: None,
        });
    }
    let own = format!("{}{own_end}", body(variant, before, legal, event, mv.to, seen_capture));
    // Where the piece really went: the far end of a portal, or where a hidden piece stopped it.
    let truth = if event.landed == mv.to {
        format!(
            "{}{true_end}",
            body(variant, before, legal, event, mv.to, event.captured.is_some())
        )
    } else if event.landed != mv.from {
        format!(
            "{}{true_end}",
            body(variant, before, legal, event, event.landed, event.captured.is_some())
        )
    } else if shot(event) {
        format!("{}{true_end}", body(variant, before, legal, event, mv.to, true))
    } else {
        // Stopped before its first step: it did not move.
        in_place(variant, event)
    };
    Some(Step {
        own,
        truth,
        public,
        piece,
        // Which of two pieces moves may tell of one in ambush, and it has no way to say what was turned up:
        // only where nothing is ever hidden.
        traditional: (!variant.has_secrets() && event.landed == mv.to)
            .then(|| wxf::in_vietnamese(variant, before, mv))
            .flatten(),
    })
}

/// The piece took something from where it stands (the `rifle` rule, a bowman).
fn shot(event: &MoveEvent) -> bool {
    event.landed == event.mv.from && event.captured.is_some()
}

/// The text of a piece that did not leave its square.
fn in_place(variant: &Variant, event: &MoveEvent) -> String {
    format!("{}{}", letter(variant.kind(event.piece).letter), event.mv.from)
}

/// What a shot was written as in a game copied before roadmap 40: like a piece that was stopped.
pub fn old_shot(variant: &Variant, event: &MoveEvent) -> Option<String> {
    (shot(event) && !event.mv.is_fire()).then(|| in_place(variant, event))
}

/// `O-O` or `O-O-O` when `event` is a castling written as the king onto its partner and it happened
/// (a hidden piece in between stops it).
fn fischer_castling(
    variant: &Variant,
    before: &GameState,
    after: &GameState,
    event: &MoveEvent,
) -> Option<&'static str> {
    let mv = &event.mv;
    let partner = before.board.get(mv.to)?;
    let castles = variant.fischer_castling
        && mv.action.is_none()
        && variant.kind(event.piece).castling
        && partner.color == event.color
        && variant.kind(partner.kind).castle_partner
        && (after.board.get(mv.from) != before.board.get(mv.from) || after.board.get(mv.to) != Some(partner));
    castles.then_some(if mv.to.file > mv.from.file { "O-O" } else { "O-O-O" })
}

fn index(view: &PlayerView, square: Square) -> usize {
    usize::from(square.rank) * usize::from(view.width) + usize::from(square.file)
}

fn letter(symbol: char) -> String {
    symbol.to_string()
}

fn is_pawn(symbol: char) -> bool {
    symbol.eq_ignore_ascii_case(&'P')
}

/// "Nbxd7", "exd5", "O-O", "e8=Q", without the check sign.
fn body(variant: &Variant, before: &GameState, legal: &[Move], event: &MoveEvent, to: Square, capture: bool) -> String {
    let from = event.mv.from;
    let kind = variant.kind(event.piece);
    // On a round board the last sector is next to the first.
    if kind.castling && from.rank == to.rank && variant.nearness(from, to) >= 2 && !capture {
        return if to.file > from.file { "O-O" } else { "O-O-O" }.to_string();
    }
    let mut text = String::new();
    if is_pawn(kind.letter) {
        // With the bonuses of an army (roadmap 52) two pawns may go to one square, from one file too.
        let which = match variant.synergy() {
            Some(_) => disambiguation(variant, before, legal, event, to),
            None => String::new(),
        };
        let file = file_char(from.file).to_string();
        if !capture {
            text.push_str(&which);
        } else if which.is_empty() || which == file {
            text.push_str(&file);
            text.push('x');
        } else {
            text.push_str(&from.to_string());
            text.push('x');
        }
    } else {
        text.push_str(&letter(kind.letter));
        text.push_str(&disambiguation(variant, before, legal, event, to));
        if capture {
            text.push('x');
        }
    }
    text.push_str(&to.to_string());
    if let Some(promoted) = event.promoted_to {
        text.push('=');
        text.push_str(&letter(variant.kind(promoted).letter));
    }
    text
}

/// A move with combined arms (roadmap 23): the letters of the pieces that move (`NT` is a ship with
/// its tank), then `x` for a capture, `_` for one made from where they stand, or `&` when they join
/// other pieces, and the square. `†` marks an aircraft that was shot down, `^` a new hero. The mover
/// knows all of it: it sees what it takes, and learns what happened to its aircraft. Heroes of the
/// other side are left out: they may be in the fog.
fn unit_body(variant: &Variant, before: &GameState, legal: &[Move], after: &GameState, event: &MoveEvent) -> String {
    let mut text: String = std::iter::once(event.piece)
        .chain(event.cargo.iter())
        .map(|kind| letter(variant.kind(kind).letter))
        .collect();
    text.push_str(&disambiguation(variant, before, legal, event, event.mv.to));
    if event.boarded {
        text.push('&');
    } else if event.captured.is_some() {
        text.push(if event.mv.is_fire() { '_' } else { 'x' });
    }
    text.push_str(&event.mv.to.to_string());
    if event.shot_down.is_some() {
        text.push('†');
    }
    if new_hero(after, event) {
        text.push('^');
    }
    text
}

/// The move made a hero of a piece of the mover.
fn new_hero(after: &GameState, event: &MoveEvent) -> bool {
    event
        .heroes
        .iter()
        .any(|(square, _)| after.board.get(*square).is_some_and(|piece| piece.color == event.color))
}

fn file_char(file: u8) -> char {
    char::from(b'a' + file)
}

/// The file, the rank or both of the starting square, when another piece written with the same letter
/// could have gone to the same square.
fn disambiguation(variant: &Variant, before: &GameState, legal: &[Move], event: &MoveEvent, to: Square) -> String {
    let from = event.mv.from;
    // Two kinds may be written with one letter: a piece and what an army made of it.
    let written = variant.kind(event.piece).letter;
    // The piece a move displaces: the one it names (first) when it leaves a stack.
    let mover = |mv: &Move| match mv.unit_ids().next() {
        Some(unit) => variant.kind_by_id(unit),
        None => before.board.get(mv.from).map(|piece| piece.kind),
    };
    let rivals: Vec<Square> = legal
        .iter()
        .filter(|other| !other.is_in_place() && other.to == to && other.from != from)
        .filter(|other| mover(other).is_some_and(|kind| variant.kind(kind).letter == written))
        .map(|other| other.from)
        .collect();
    if rivals.is_empty() {
        String::new()
    } else if rivals.iter().all(|square| square.file != from.file) {
        file_char(from.file).to_string()
    } else if rivals.iter().all(|square| square.rank != from.rank) {
        (u32::from(from.rank) + 1).to_string()
    } else {
        from.to_string()
    }
}

/// "#" for a move that wins the game, "+" for a check (only `checkmate` variants have checks) as far
/// as `reader` can see one.
fn suffix(variant: &Variant, after: &GameState, mover: Color, reader: Color) -> &'static str {
    match after.outcome {
        Some(Outcome::Win {
            winner,
            reason: WinReason::Checkmate | WinReason::RoyalCaptured | WinReason::GroupLost | WinReason::BareKing,
        }) if winner == mover => "#",
        Some(_) => "",
        None if after.to_move != mover && after.check_seen_by(variant, reader) => "+",
        None => "",
    }
}
