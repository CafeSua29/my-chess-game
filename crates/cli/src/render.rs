//! Text rendering. White is always at the bottom; uppercase is White, lowercase every other
//! colour (Black, and the others of a game of more than two).

use chess_core::{
    Board, Color, DrawReason, HandPiece, Outcome, PlayerView, Square, Variant, VariantInfo, ViewCell, WinReason,
};

fn cased(symbol: char, color: Color) -> char {
    match color {
        Color::White => symbol,
        // Symbols are capital letters, some with accents: their small ones are one letter too.
        _ => symbol.to_lowercase().next().unwrap_or(symbol),
    }
}

/// Lays out `width` x `height` cells with file letters and rank numbers around them.
fn grid(width: u8, height: u8, cell: impl Fn(Square) -> char) -> String {
    let rank_width = if height >= 10 { 2 } else { 1 };
    let files: String = (0..width).map(|file| format!(" {}", char::from(b'a' + file))).collect();
    let mut out = format!("{:rank_width$}{files}\n", "");
    for rank in (0..height).rev() {
        let label = u16::from(rank) + 1;
        let row: String = (0..width)
            .map(|file| format!(" {}", cell(Square { file, rank })))
            .collect();
        out.push_str(&format!("{label:>rank_width$}{row} {label}\n"));
    }
    out.push_str(&format!("{:rank_width$}{files}\n", ""));
    out
}

/// What an empty square shows: the number of its portal (both ends carry the same digit), else
/// the symbol of its tile, else a dot.
fn ground(info: &VariantInfo, square: Square, tile: u8) -> char {
    if let Some(index) = info
        .portals
        .iter()
        .position(|portal| portal.a == square || portal.b == square)
    {
        return u32::try_from(index + 1)
            .ok()
            .and_then(|number| char::from_digit(number, 10))
            .unwrap_or('@');
    }
    info.tiles
        .get(usize::from(tile))
        .filter(|_| tile != 0)
        .and_then(|tile| tile.symbol.chars().next())
        .unwrap_or('.')
}

/// The full board. Only for positions that are public anyway (a starting position).
pub fn board(variant: &Variant, board: &Board) -> String {
    let info = variant.info();
    grid(board.width(), board.height(), |square| match board.get(square) {
        Some(piece) => cased(variant.kind(piece.kind).symbol, piece.color),
        None => ground(&info, square, board.tile(square)),
    })
}

/// One line that explains the map symbols of the variant, or nothing when it has no map.
pub fn map_legend(info: &VariantInfo) -> Option<String> {
    let mut parts: Vec<String> = info
        .tiles
        .iter()
        .skip(1)
        .map(|tile| format!("{} = {}", tile.symbol, tile.name))
        .collect();
    if !info.portals.is_empty() {
        parts.push("1-9 = portal (same digit, same portal)".to_string());
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// A player's view: `?` is fog, `.` is an empty plain square. The map shows through on empty
/// squares the player sees.
pub fn view(info: &VariantInfo, view: &PlayerView) -> String {
    grid(view.width, view.height, |square| {
        let index = usize::from(square.rank) * usize::from(view.width) + usize::from(square.file);
        match view.cells.get(index) {
            Some(ViewCell::Piece { color, kind, .. }) => {
                let symbol = info
                    .pieces
                    .iter()
                    .find(|piece| &piece.id == kind)
                    .and_then(|piece| piece.symbol.chars().next());
                cased(symbol.unwrap_or('*'), *color)
            }
            Some(ViewCell::Empty) => ground(info, square, view.tiles.get(index).copied().unwrap_or(0)),
            Some(ViewCell::Fog) | None => '?',
        }
    })
}

/// A hand as text: the letter of each piece, with its number when there is more than one.
pub fn hand(info: &VariantInfo, hand: &[HandPiece], color: Color) -> String {
    let pieces: Vec<String> = hand
        .iter()
        .map(|held| {
            let symbol = info
                .pieces
                .iter()
                .find(|piece| piece.id == held.kind)
                .and_then(|piece| piece.symbol.chars().next());
            let letter = cased(symbol.unwrap_or('*'), color);
            if held.count > 1 {
                format!("{letter}x{}", held.count)
            } else {
                letter.to_string()
            }
        })
        .collect();
    if pieces.is_empty() {
        "nothing".to_string()
    } else {
        pieces.join(" ")
    }
}

pub fn outcome(outcome: Outcome) -> String {
    match outcome {
        Outcome::Win {
            winner,
            reason: WinReason::RoyalCaptured,
        } => format!("{winner} wins by capturing the king"),
        Outcome::Win {
            winner,
            reason: WinReason::Checkmate,
        } => format!("{winner} wins by checkmate"),
        Outcome::Win {
            winner,
            reason: WinReason::Resignation,
        } => format!("{winner} wins by resignation"),
        Outcome::Win {
            winner,
            reason: WinReason::Adjudicated,
        } => format!("{winner} wins on material: no person was left in the game"),
        Outcome::Win {
            winner,
            reason: WinReason::Timeout,
        } => format!("{winner} wins on time"),
        Outcome::Win {
            winner,
            reason: WinReason::Goal,
        } => format!("{winner} wins by reaching the goal"),
        Outcome::Win {
            winner,
            reason: WinReason::Stalemate,
        } => format!("{winner} wins: the opponent has no move left"),
        Outcome::Win {
            winner,
            reason: WinReason::Extinction,
        } => format!("{winner} wins: the opponent lost every piece of a kind"),
        Outcome::Win {
            winner,
            reason: WinReason::GroupLost,
        } => format!("{winner} wins: the opponent lost all the pieces of a group it needs"),
        Outcome::Win {
            winner,
            reason: WinReason::Checks,
        } => format!("{winner} wins by checking the opponent often enough"),
        Outcome::Win {
            winner,
            reason: WinReason::AllCaptured,
        } => format!("{winner} wins: the opponent has no piece left"),
        Outcome::Win {
            winner,
            reason: WinReason::GaveAway,
        } => format!("{winner} wins by losing every piece, or having no move left"),
        Outcome::Win {
            winner,
            reason: WinReason::Points,
        } => format!("{winner} wins on points at the move limit"),
        Outcome::Win {
            winner,
            reason: WinReason::PerpetualCheck,
        } => format!("{winner} wins: the opponent kept giving check"),
        Outcome::Win {
            winner,
            reason: WinReason::PerpetualChase,
        } => format!("{winner} wins: the opponent kept chasing a piece"),
        Outcome::Win {
            winner,
            reason: WinReason::BareKing,
        } => format!("{winner} wins: the opponent has nothing left but the king"),
        Outcome::Draw {
            reason: DrawReason::BareKings,
        } => "draw: both sides have nothing left but their kings".to_string(),
        Outcome::Draw {
            reason: DrawReason::MoveLimit,
        } => "draw by move limit".to_string(),
        Outcome::Draw {
            reason: DrawReason::NoMoves,
        } => "draw, no moves left".to_string(),
        Outcome::Draw {
            reason: DrawReason::FiftyMoves,
        } => "draw by the fifty-move rule".to_string(),
        Outcome::Draw {
            reason: DrawReason::Repetition,
        } => "draw by repetition".to_string(),
        Outcome::Draw {
            reason: DrawReason::Bikjang,
        } => "draw: the royal pieces face each other".to_string(),
        Outcome::Draw {
            reason: DrawReason::Passes,
        } => "draw: both sides passed".to_string(),
        Outcome::Draw {
            reason: DrawReason::Agreement,
        } => "draw by agreement".to_string(),
        Outcome::Draw {
            reason: DrawReason::Counting,
        } => "draw: the stronger side ran out of counted moves".to_string(),
        Outcome::Draw {
            reason: DrawReason::BothGoals,
        } => "draw: both sides reached the goal in the same round".to_string(),
        Outcome::Draw {
            reason: DrawReason::Material,
        } => "draw: nobody has enough left to mate".to_string(),
    }
}
