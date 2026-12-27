//! Whether a bot takes a draw it is offered (roadmap 16). The bot decides from its own
//! [`PlayerView`], like every move it makes: the answer never depends on what the fog hides from
//! it. Under fog the enemy pieces it cannot see are left out, so the bot believes itself better off
//! than it may be and takes fewer draws.

use chess_core::{HandPiece, NOBODY, PlayerView, Variant, ViewCell, WinCondition};

use crate::facedown;
use crate::position::square_at;

/// The bot takes a draw when the material it sees puts it this far behind (centipawns).
pub const ACCEPT_WHEN_BEHIND: i64 = 150;
/// Or when the material is this close after a long game without fog.
pub const EVEN_MARGIN: i64 = 50;
/// How long a game without fog must have lasted (plies) for an even position to be a draw.
pub const LONG_GAME: u32 = 80;

/// The material of the bot and of the enemy pieces it sees, royal pieces left out, with the pieces
/// in hand (the opponent's only when the view tells them). `None` when a cell names a piece the
/// variant does not have.
fn material(variant: &Variant, view: &PlayerView) -> Option<(i64, i64)> {
    let mut mine = 0i64;
    let mut theirs = 0i64;
    for (index, cell) in view.cells.iter().enumerate() {
        let ViewCell::Piece { color, kind, .. } = cell else {
            continue;
        };
        let kind = variant.kind(variant.kind_by_id(kind)?);
        // Whose a covered piece is, only the count of what is left tells (banqi).
        if kind.royal || *color == NOBODY && variant.covered.is_some() {
            continue;
        }
        let value = if facedown::lies(view, square_at(view.width, index)) {
            i64::from(facedown::average(variant, view, *color))
        } else {
            i64::from(kind.value)
        };
        if *color == view.perspective {
            mine += value;
        } else {
            theirs += value;
        }
    }
    if variant.covered.is_some() {
        let left = |color| -> i64 {
            facedown::pool(variant, view, color)
                .into_iter()
                .map(|kind| i64::from(variant.kind(kind).value))
                .sum()
        };
        mine += left(view.perspective);
        theirs += left(view.perspective.opposite());
    }
    // What the pieces carry (roadmap 23).
    for carried in &view.carried {
        let index = usize::from(carried.square.rank) * usize::from(view.width) + usize::from(carried.square.file);
        let Some(ViewCell::Piece { color, .. }) = view.cells.get(index) else {
            continue;
        };
        for kind in &carried.pieces {
            let kind = variant.kind(variant.kind_by_id(kind)?);
            let value = if kind.royal { 0 } else { i64::from(kind.value) };
            if *color == view.perspective {
                mine += value;
            } else {
                theirs += value;
            }
        }
    }
    let held = |hand: &[HandPiece]| -> Option<i64> {
        hand.iter()
            .map(|piece| {
                let kind = variant.kind(variant.kind_by_id(&piece.kind)?);
                Some(i64::from(kind.value) * i64::from(piece.count))
            })
            .sum()
    };
    mine += held(&view.hand)?;
    theirs += held(view.opponent_hand.as_deref().unwrap_or_default())?;
    Some((mine, theirs))
}

/// True when the bot that sees `view` accepts a draw: it has nothing left but its royal pieces,
/// it is clearly behind on the material it sees, or (without fog) a long game is even. Never in
/// a game of more than two players, where draws by agreement do not exist.
pub fn accepts_draw(variant: &Variant, view: &PlayerView) -> bool {
    if variant.players().len() > 2 || view.outcome.is_some() {
        return false;
    }
    if variant.win == WinCondition::LoseAll {
        // Losing chess (roadmap 29): fewer pieces is better, whatever they are worth.
        let count = |mine: bool| {
            view.cells
                .iter()
                .filter(|cell| matches!(cell, ViewCell::Piece { color, .. } if (*color == view.perspective) == mine))
                .count() as i64
        };
        let lead = 100 * (count(false) - count(true));
        return lead <= -ACCEPT_WHEN_BEHIND || (view.ply >= LONG_GAME && lead.abs() <= EVEN_MARGIN);
    }
    let Some((mine, theirs)) = material(variant, view) else {
        return false;
    };
    let lead = mine - theirs;
    mine == 0 || lead <= -ACCEPT_WHEN_BEHIND || (!variant.fog && view.ply >= LONG_GAME && lead.abs() <= EVEN_MARGIN)
}
