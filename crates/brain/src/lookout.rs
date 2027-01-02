//! What a player can work out from their own view, for the UI to draw (roadmap 64): the squares the
//! enemy pieces in sight attack, where one of them can go, and what a move would show or put at
//! risk. Everything is computed from a [`PlayerView`] alone, on a board whose fog is taken to be
//! empty, so none of it can tell what the view does not.

use chess_core::{Board, Color, Move, PlayerView, Square, Variant, ViewCell, movegen, visible_squares};

use crate::position::{PositionError, view_board};

/// What a move would change, as far as the mover can tell before playing it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Foresight {
    /// Squares in the fog the mover would see, if nothing in the fog stands in the way.
    pub gains: Vec<Square>,
    /// Squares in sight that would go back into the fog.
    pub losses: Vec<Square>,
    /// The enemy pieces in sight that could then take a royal piece of the mover.
    pub exposed: Vec<Square>,
}

/// The players `view`'s player may lose pieces to, and who still play.
fn enemies<'a>(variant: &'a Variant, view: &'a PlayerView) -> impl Iterator<Item = Color> + 'a {
    let me = view.perspective;
    let plays_on = move |color: &Color| !variant.same_side(*color, me) && !view.out.contains(color);
    variant.players().iter().copied().filter(plays_on)
}

/// Every square where an enemy piece in sight could take: a piece of the view's player that stands
/// there, or on an empty square a royal piece that stepped onto it.
pub fn threats(variant: &Variant, view: &PlayerView) -> Result<Vec<Square>, PositionError> {
    let board = view_board(variant, view)?;
    let me = view.perspective;
    let is_target = |square: &Square| board.get(*square).is_none_or(|piece| piece.color == me);
    let is_attacked =
        |square: &Square| enemies(variant, view).any(|enemy| movegen::is_attacked(variant, &board, *square, enemy));
    Ok(board
        .squares()
        .filter(|square| !variant.is_hole(*square))
        .filter(is_target)
        .filter(is_attacked)
        .collect())
}

/// Where the piece in sight on `from` can go on the board the view shows. Empty for an empty square.
pub fn reach(variant: &Variant, view: &PlayerView, from: Square) -> Result<Vec<Square>, PositionError> {
    let board = view_board(variant, view)?;
    let mut squares = movegen::destinations_from(variant, &board, from);
    squares.sort_unstable_by_key(|square| board.index(*square));
    squares.dedup();
    Ok(squares)
}

/// What `mv` of the view's player would change. A move the board alone cannot play (an action in
/// place, a drop, an item, en passant) foresees nothing.
pub fn foresee(variant: &Variant, view: &PlayerView, mv: &Move) -> Result<Foresight, PositionError> {
    let before = view_board(variant, view)?;
    let mut after = before.clone();
    if movegen::play(variant, &mut after, mv).is_err() {
        return Ok(Foresight::default());
    }
    let me = view.perspective;
    let (seen, will_see) = (
        visible_squares(variant, &before, me),
        visible_squares(variant, &after, me),
    );
    // Only what the move itself changes, and only against what the view really shows.
    let fogged = |index: usize| view.cells[index] == ViewCell::Fog;
    let changes = |gained: bool| {
        after
            .squares()
            .filter(|square| {
                let index = after.index(*square);
                will_see[index] == gained && seen[index] != gained && fogged(index) == gained
            })
            .collect()
    };
    Ok(Foresight {
        gains: changes(true),
        losses: changes(false),
        exposed: attackers_of_royals(variant, view, &after),
    })
}

/// The enemy pieces on `board` with a move onto a royal piece of the view's player.
fn attackers_of_royals(variant: &Variant, view: &PlayerView, board: &Board) -> Vec<Square> {
    let me = view.perspective;
    let royals: Vec<Square> = board
        .pieces_of(me)
        .filter(|(_, piece)| variant.holds_royal(*piece))
        .map(|(square, _)| square)
        .collect();
    if royals.is_empty() {
        return Vec::new();
    }
    let takes_a_royal = |from: Square| {
        movegen::moves_from(variant, board, from)
            .iter()
            .any(|mv| royals.contains(&mv.to))
    };
    enemies(variant, view)
        .flat_map(|enemy| board.pieces_of(enemy))
        .map(|(square, _)| square)
        .filter(|square| takes_a_royal(*square))
        .collect()
}
