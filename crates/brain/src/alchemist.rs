//! A bot that carries items (roadmap 57). No brain knows what an item is good for, and none has to:
//! [`Alchemist`] wraps one, uses an item where a rule of thumb says it pays, and leaves every other
//! turn to the brain inside, which is shown the game without items.

use chess_core::{Color, ItemEffect, Move, PieceKind, PlayerView, Square, Variant, ViewCell, movegen};

use crate::Brain;
use crate::position::square_at;
use crate::sight::visible_board;

/// The least a piece is worth, in hundredths of a pawn, for an item to be spent on it: a knight.
const WORTH_AN_ITEM: u32 = 300;
/// What calling a piece counts for among the uses: it is done at once, but a good strike first.
const SUMMON_GAIN: u32 = WORTH_AN_ITEM;

/// `view` as a brain that knows nothing of items is shown it: without them. A side with nothing left
/// to do but use one keeps those moves.
pub fn without_items(view: &PlayerView) -> PlayerView {
    let mut view = view.clone();
    if view.items.is_empty() {
        return view;
    }
    if view.legal_moves.iter().any(|mv| !mv.is_use()) {
        view.legal_moves.retain(|mv| !mv.is_use());
    }
    view.items.clear();
    view
}

pub struct Alchemist {
    inner: Box<dyn Brain>,
}

impl Alchemist {
    pub fn new(inner: Box<dyn Brain>) -> Alchemist {
        Alchemist { inner }
    }
}

/// The piece `view` shows on `square`: whose it is, and its kind.
fn piece_at<'a>(variant: &'a Variant, view: &PlayerView, square: Square) -> Option<(Color, &'a PieceKind)> {
    let index = usize::from(square.rank) * usize::from(view.width) + usize::from(square.file);
    let ViewCell::Piece { color, kind, .. } = view.cells.get(index)? else {
        return None;
    };
    Some((*color, variant.kind(variant.kind_by_id(kind)?)))
}

/// What a blast around `center` kills of the enemy, less what it kills of the side's own, among the
/// pieces `view` shows: those within `radius` that are worth `most` at most, but for royal pieces
/// and those no blast harms.
fn blast_gain(variant: &Variant, view: &PlayerView, center: Square, (radius, most): (u8, u32)) -> u32 {
    let (mut won, mut lost) = (0u32, 0u32);
    for square in (0..view.cells.len()).map(|index| square_at(view.width, index)) {
        if variant.apart(center, square) > radius {
            continue;
        }
        match piece_at(variant, view, square) {
            Some((_, kind)) if kind.royal || kind.bomb_proof || kind.value > most => {}
            Some((color, kind)) if color == view.perspective => lost = lost.saturating_add(kind.value),
            Some((_, kind)) => won = won.saturating_add(kind.value),
            None => {}
        }
    }
    won.saturating_sub(lost)
}

/// What using an item as `mv` says gains, in hundredths of a pawn; `None`: not worth the turn.
fn gain(variant: &Variant, view: &PlayerView, mv: &Move) -> Option<u32> {
    let item = mv.promotion.as_deref()?;
    let effect = &variant.items().iter().find(|def| def.id == item)?.effect;
    let value_of = |id: &str| variant.kind_by_id(id).map_or(0, |kind| variant.kind(kind).value);
    let gain = match effect {
        ItemEffect::Summon { .. } => SUMMON_GAIN,
        ItemEffect::Strike { .. } => piece_at(variant, view, mv.to)?.1.value,
        // The piece is lost to them and won for us.
        ItemEffect::Charm { .. } => piece_at(variant, view, mv.to)?.1.value.saturating_mul(2),
        ItemEffect::Transform { piece, .. } => value_of(piece).saturating_sub(piece_at(variant, view, mv.to)?.1.value),
        ItemEffect::Hex { piece, .. } => piece_at(variant, view, mv.to)?.1.value.saturating_sub(value_of(piece)),
        ItemEffect::Blast { radius, max_value } => blast_gain(variant, view, mv.to, (*radius, *max_value)),
        // Where a tile helps, which moves to make in a row and which pieces to change places is more
        // than a rule of thumb knows.
        ItemEffect::Tile { .. } | ItemEffect::Haste { .. } | ItemEffect::Swap => return None,
    };
    (gain >= WORTH_AN_ITEM).then_some(gain)
}

/// A turn that cannot be spent on an item: a royal piece of the side is attacked by what it sees, or
/// it can take a royal piece.
fn is_urgent(variant: &Variant, view: &PlayerView) -> bool {
    let me = view.perspective;
    let takes_royal = view.legal_moves.iter().any(|mv| {
        !mv.is_in_place() && piece_at(variant, view, mv.to).is_some_and(|(color, kind)| kind.royal && color != me)
    });
    if takes_royal {
        return true;
    }
    let board = visible_board(variant, view);
    let enemies: Vec<Color> = variant.players().iter().copied().filter(|color| *color != me).collect();
    (0..view.cells.len())
        .map(|index| square_at(view.width, index))
        .filter(|square| piece_at(variant, view, *square).is_some_and(|(color, kind)| kind.royal && color == me))
        .any(|square| {
            enemies
                .iter()
                .any(|enemy| movegen::is_attacked(variant, &board, square, *enemy))
        })
}

/// The use of an item that gains most, where one is worth the turn.
fn best_use(variant: &Variant, view: &PlayerView) -> Option<Move> {
    if is_urgent(variant, view) {
        return None;
    }
    view.legal_moves
        .iter()
        .filter(|mv| mv.is_use())
        .filter_map(|mv| Some((gain(variant, view, mv)?, mv)))
        // The first of the best: the order of the legal moves is the same on every computer.
        .fold(None, |best: Option<(u32, &Move)>, (gain, mv)| match best {
            Some((most, _)) if most >= gain => best,
            _ => Some((gain, mv)),
        })
        .map(|(_, mv)| mv.clone())
}

impl Brain for Alchemist {
    fn id(&self) -> &'static str {
        self.inner.id()
    }

    fn choose_move(&mut self, variant: &Variant, view: &PlayerView) -> Option<Move> {
        best_use(variant, view).or_else(|| self.inner.choose_move(variant, &without_items(view)))
    }

    fn observe(&mut self, variant: &Variant, view: &PlayerView, played: &Move) {
        if !played.is_use() {
            self.inner.observe(variant, &without_items(view), played);
        }
    }

    fn hear(&mut self, call: &crate::Call) {
        self.inner.hear(call);
    }

    fn uses_items(&self) -> bool {
        true
    }
}
