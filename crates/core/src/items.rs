//! Items (roadmap 51): things a side carries into a game and uses up on a square instead of
//! moving. A variant lists what its items do (`[[items]]`); who carries which is given to the
//! [`GameState`] by the authority ([`GameState::equip`]) and is never part of the variant, because
//! bots and guests get the variant.
//!
//! Using an item is the action [`USE_ACTION`], written `e4e4=lightning*use`: it names its square
//! twice and the item, and takes the whole move, like a drop. As with every move, the squares it
//! may be used on are worked out on the board the side to move believes in and, under fog, only
//! among the squares it sees; `apply` then checks them against the truth. An item used on a square
//! where an enemy piece stands concealed does nothing but bring that piece to light: the move is
//! spent, the item is kept. A blast (roadmap 63) hits what stands within its reach, seen or not,
//! and brings nothing to light.

use serde::{Deserialize, Serialize};

use crate::ambush;
use crate::board::{Board, KindId, Piece};
use crate::error::CoreError;
use crate::game::{GameState, MoveEvent, Pending};
use crate::movegen;
use crate::tile::TileKind;
use crate::types::{Color, Move, Square, is_piece_id};
use crate::variant::{PieceKind, Variant};

/// The action that uses an item: `e4e4=lightning*use`.
pub const USE_ACTION: &str = "use";

/// The most items a variant may list.
pub const MAX_ITEMS: usize = 64;

/// The most items one side may carry.
pub const MAX_SATCHEL: usize = 16;

/// The fewest moves an item of haste gives: fewer would be the turn the item took.
pub const LEAST_HASTE: u8 = 2;

/// What an item does to the square it is used on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ItemEffect {
    /// A piece of this kind joins the side, on an empty square next to one of its royal pieces.
    Summon { piece: String },
    /// An enemy piece in sight dies: not a royal piece, a `bomb_proof` one, one on a sanctuary, or
    /// one worth more than `max_value`. It dies like a piece taken: it may blow up or come back.
    Strike { max_value: u32 },
    /// An empty plain square in sight becomes this tile.
    Tile { tile: String },
    /// A piece of the side that is not royal and worth `max_value` at most becomes this kind.
    Transform { piece: String, max_value: u32 },
    /// An enemy piece in sight changes sides: not a royal piece, one on a sanctuary, or one worth
    /// more than `max_value`.
    Charm { max_value: u32 },
    /// Roadmap 63. Used on a royal piece of the side, which then makes `moves` moves in a row (2
    /// or more) with any of its pieces. No royal piece in sight is taken in such a turn.
    Haste { moves: u8 },
    /// Every piece within `radius` squares of a square in sight dies, of either side: not a royal
    /// piece, a `bomb_proof` one, one on a sanctuary, or one worth more than `max_value`. An enemy
    /// piece in sight must be among them.
    Blast { radius: u8, max_value: u32 },
    /// An enemy piece in sight becomes this kind: not a royal piece, one on a sanctuary, or one
    /// worth more than `max_value`.
    Hex { piece: String, max_value: u32 },
    /// A piece of the side that is not royal changes places with its royal piece (the first one,
    /// where it has several).
    Swap,
}

/// An item as a variant file (`[[items]]`) or a composed game lists it, and as the interface
/// shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ItemDef {
    /// Lowercase letters, digits and `_`, like a piece id: it is written in the move.
    pub id: String,
    pub name: String,
    /// English name and description; empty when the Vietnamese text serves both languages.
    #[serde(default)]
    pub name_en: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub description_en: String,
    /// Name of the picture the interface shows; empty: none.
    #[serde(default)]
    pub icon: String,
    pub effect: ItemEffect,
}

/// [`ItemEffect`] with the kinds and tiles of a variant resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Effect {
    Summon(KindId),
    Strike(u32),
    Tile(u8),
    Transform(KindId, u32),
    Charm(u32),
    Haste(u8),
    Blast(u8, u32),
    Hex(KindId, u32),
    Swap,
}

/// Why `target` on `square` is beyond an item that reaches pieces worth `most` at most; `None`
/// when it is not.
fn out_of_reach(variant: &Variant, board: &Board, square: Square, target: Piece, most: u32) -> Option<&'static str> {
    if variant.holds_royal(target) {
        return Some("a royal piece is beyond the reach of items");
    }
    if variant.kind(target.kind).value > most {
        return Some("that piece is too strong for this item");
    }
    if variant.shelters(board, square, target) {
        return Some("a piece on a sanctuary is safe from items");
    }
    None
}

/// Whether a blast that kills pieces worth `most` at most kills `piece` on `square`.
fn dies_in_blast(variant: &Variant, board: &Board, square: Square, piece: Piece, most: u32) -> bool {
    !variant.kind(piece.kind).bomb_proof && out_of_reach(variant, board, square, piece, most).is_none()
}

/// The first royal piece of `color` on `board`, with its square.
fn royal_of(variant: &Variant, board: &Board, color: Color) -> Option<(Square, Piece)> {
    board
        .pieces()
        .find(|(_, piece)| piece.color == color && variant.holds_royal(*piece))
}

/// What [`compile`] has to know about the variant under construction.
pub(crate) struct Ground<'a> {
    pub kinds: &'a [PieceKind],
    pub tile_kinds: &'a [TileKind],
    /// Why this variant cannot have items at all, if it cannot.
    pub barred: Option<&'static str>,
}

/// Resolves the items of a variant against its pieces and tiles; the effects come in the order of
/// `defs`. `Err` says what is wrong with them.
pub(crate) fn compile(defs: &[ItemDef], ground: &Ground) -> Result<Vec<Effect>, String> {
    if defs.is_empty() {
        return Ok(Vec::new());
    }
    if let Some(why) = ground.barred {
        return Err(format!("items do not go with {why}"));
    }
    if defs.len() > MAX_ITEMS {
        return Err(format!("{} items: there are {MAX_ITEMS} at most", defs.len()));
    }
    let kind_of = |item: &ItemDef, piece: &str| -> Result<KindId, String> {
        let index = ground.kinds.iter().position(|kind| kind.id == piece).ok_or_else(|| {
            format!(
                "item '{}' names the piece '{piece}', which this variant does not have",
                item.id
            )
        })?;
        if ground.kinds[index].royal {
            return Err(format!("item '{}' names the royal piece '{piece}'", item.id));
        }
        u16::try_from(index)
            .map(KindId)
            .map_err(|_| "too many kinds of pieces".to_string())
    };
    let mut effects = Vec::with_capacity(defs.len());
    for (at, item) in defs.iter().enumerate() {
        if !is_piece_id(&item.id) {
            return Err(format!(
                "item '{}': the id must be non-empty and use only a-z, 0-9 and _",
                item.id
            ));
        }
        if defs[..at].iter().any(|other| other.id == item.id) {
            return Err(format!("item '{}' is listed twice", item.id));
        }
        effects.push(match &item.effect {
            ItemEffect::Summon { piece } => Effect::Summon(kind_of(item, piece)?),
            ItemEffect::Strike { max_value } => Effect::Strike(*max_value),
            ItemEffect::Charm { max_value } => Effect::Charm(*max_value),
            ItemEffect::Transform { piece, max_value } => Effect::Transform(kind_of(item, piece)?, *max_value),
            ItemEffect::Haste { moves } if *moves < LEAST_HASTE => {
                return Err(format!(
                    "item '{}' gives {moves} move(s): a turn has one anyway, `moves` is {LEAST_HASTE} or more",
                    item.id
                ));
            }
            ItemEffect::Haste { moves } => Effect::Haste(*moves),
            ItemEffect::Blast { radius, max_value } => Effect::Blast(*radius, *max_value),
            ItemEffect::Hex { piece, max_value } => Effect::Hex(kind_of(item, piece)?, *max_value),
            ItemEffect::Swap => Effect::Swap,
            ItemEffect::Tile { tile } => {
                let index = ground
                    .tile_kinds
                    .iter()
                    .position(|kind| kind.id == *tile)
                    .filter(|&index| index > 0)
                    .ok_or_else(|| {
                        format!(
                            "item '{}' names the tile '{tile}', which is not among the tiles of this variant",
                            item.id
                        )
                    })?;
                let kind = &ground.tile_kinds[index];
                if kind.switch || kind.flips_to.is_some() || kind.under.is_some() {
                    return Err(format!(
                        "item '{}' lays the tile '{tile}': levers, gates and tiles that lie over another are not laid by items",
                        item.id
                    ));
                }
                Effect::Tile(u8::try_from(index).map_err(|_| "too many tiles".to_string())?)
            }
        });
    }
    Ok(effects)
}

impl Variant {
    /// The items of this variant, as its file lists them.
    pub fn items(&self) -> &[ItemDef] {
        &self.item_defs
    }

    /// Some side may carry items into a game of this variant.
    pub fn has_items(&self) -> bool {
        !self.item_defs.is_empty()
    }

    /// The index of the item `id` in [`Variant::items`].
    fn item_by_id(&self, id: &str) -> Option<u8> {
        self.item_defs
            .iter()
            .position(|item| item.id == id)
            .and_then(|index| u8::try_from(index).ok())
    }
}

impl GameState {
    /// Puts the items `ids` in the satchel of `color`, with what is there already. Only the
    /// authority does this, before the game or during it.
    pub fn equip<S: AsRef<str>>(&mut self, variant: &Variant, color: Color, ids: &[S]) -> Result<(), CoreError> {
        let Some(satchel) = self.satchels.get(color.index()) else {
            return Err(CoreError::NotAllowed(format!(
                "{color:?} carries no items in this game"
            )));
        };
        if satchel.len() + ids.len() > MAX_SATCHEL {
            return Err(CoreError::NotAllowed(format!(
                "a side carries {MAX_SATCHEL} items at most"
            )));
        }
        let mut added = Vec::with_capacity(ids.len());
        for id in ids {
            let id = id.as_ref();
            let index = variant
                .item_by_id(id)
                .ok_or_else(|| CoreError::NotAllowed(format!("variant '{}' has no item '{id}'", variant.id)))?;
            added.push(index);
        }
        self.satchels[color.index()].extend(added);
        Ok(())
    }

    /// Takes every item from `color`.
    pub fn unequip(&mut self, color: Color) {
        if let Some(satchel) = self.satchels.get_mut(color.index()) {
            satchel.clear();
        }
    }

    /// The ids of the items `color` carries, in the order it got them.
    pub fn satchel(&self, variant: &Variant, color: Color) -> Vec<String> {
        self.satchels
            .get(color.index())
            .into_iter()
            .flatten()
            .filter_map(|&index| variant.item_defs.get(usize::from(index)))
            .map(|item| item.id.clone())
            .collect()
    }

    /// Adds the uses of the items of the side to move to `moves`. `believed` is the board that
    /// side believes in.
    pub(crate) fn item_uses(&self, variant: &Variant, believed: &Board, moves: &mut Vec<Move>) {
        let Some(satchel) = self
            .satchels
            .get(self.to_move.index())
            .filter(|satchel| !satchel.is_empty())
        else {
            return;
        };
        let visible = variant
            .fog
            .then(|| crate::view::visible_with(variant, believed, self.en_passant, self.to_move));
        for (at, &index) in satchel.iter().enumerate() {
            // Two of the same item are one choice.
            if satchel[..at].contains(&index) {
                continue;
            }
            let (Some(item), Some(&effect)) = (
                variant.item_defs.get(usize::from(index)),
                variant.item_effects.get(usize::from(index)),
            ) else {
                continue;
            };
            for square in believed.squares() {
                if self
                    .item_barred(variant, believed, visible.as_deref(), effect, square)
                    .is_none()
                {
                    moves.push(Move::item(square, &item.id));
                }
            }
        }
    }

    /// Why the side to move may not use an item that does `effect` on `square`, as far as it knows;
    /// `None` when it may. `visible` is what it sees under fog.
    fn item_barred(
        &self,
        variant: &Variant,
        believed: &Board,
        visible: Option<&[bool]>,
        effect: Effect,
        square: Square,
    ) -> Option<&'static str> {
        let color = self.to_move;
        if !believed.contains(square) || variant.is_hole(square) {
            return Some("there is no such square");
        }
        if visible.is_some_and(|visible| !visible[believed.index(square)]) {
            return Some("you cannot see that square: items are used in sight");
        }
        let standing = believed.get(square);
        let does_something = |square: Square| {
            let tile = variant.tile_kind(believed.tile(square));
            variant.is_portal_end(square)
                || variant.portal_exit(believed.portal_stop(), square).is_some()
                || tile.is_deadly()
                || tile.switch
                || tile.transforms_to.is_some()
                || tile.trodden_to.is_some()
        };
        match effect {
            Effect::Summon(kind) => {
                if standing.is_some() {
                    return Some("that square is taken: a piece is called to an empty square");
                }
                let by_royal = variant.neighbours(square).any(|next| {
                    believed
                        .get(next)
                        .is_some_and(|piece| piece.color == color && variant.holds_royal(piece))
                });
                if !by_royal {
                    return Some("a piece is called to a square next to your royal piece");
                }
                if !movegen::tile_allows(&variant.kind(kind).enter, believed, square) {
                    return Some("that piece cannot stand on that square");
                }
                if does_something(square) {
                    return Some("pieces are not called onto portals and onto squares that do something");
                }
            }
            Effect::Tile(_) => {
                if standing.is_some() {
                    return Some("that square is taken: a tile is laid on an empty square");
                }
                if believed.tile(square) != 0
                    || variant.is_portal_end(square)
                    || variant.portal_exit(believed.portal_stop(), square).is_some()
                {
                    return Some("a tile is laid on a plain square");
                }
            }
            Effect::Strike(most) | Effect::Charm(most) => {
                let Some(target) = standing.filter(|piece| piece.color != color) else {
                    return Some("there is no enemy piece on that square");
                };
                if let Some(why) = out_of_reach(variant, believed, square, target, most) {
                    return Some(why);
                }
                if matches!(effect, Effect::Strike(_)) && variant.kind(target.kind).bomb_proof {
                    return Some("that piece withstands it");
                }
            }
            Effect::Hex(kind, most) => {
                let Some(target) = standing.filter(|piece| piece.color != color) else {
                    return Some("there is no enemy piece on that square");
                };
                if let Some(why) = out_of_reach(variant, believed, square, target, most) {
                    return Some(why);
                }
                if target.kind == kind {
                    return Some("that piece is one already");
                }
                if !movegen::tile_allows(&variant.kind(kind).enter, believed, square) {
                    return Some("the new piece could not stand on that square");
                }
            }
            Effect::Blast(radius, most) => {
                // Only what the side sees counts: the list of its moves says nothing of the fog.
                let hurts = believed.pieces().any(|(at, piece)| {
                    piece.color != color
                        && variant.reach_apart(at, square) <= radius
                        && visible.is_none_or(|visible| visible[believed.index(at)])
                        && dies_in_blast(variant, believed, at, piece, most)
                });
                if !hurts {
                    return Some("no enemy piece in sight that it would kill is within its reach");
                }
            }
            Effect::Haste(_) => {
                if !standing.is_some_and(|piece| piece.color == color && variant.holds_royal(piece)) {
                    return Some("it is used on your royal piece");
                }
            }
            Effect::Swap => {
                let Some(piece) = standing.filter(|piece| piece.color == color && !variant.holds_royal(*piece)) else {
                    return Some("it is used on a piece of yours that is not royal");
                };
                let Some((home, royal)) = royal_of(variant, believed, color) else {
                    return Some("you have no royal piece to change places with");
                };
                if !movegen::tile_allows(&variant.kind(piece.kind).enter, believed, home)
                    || !movegen::tile_allows(&variant.kind(royal.kind).enter, believed, square)
                {
                    return Some("one of the two could not stand where the other does");
                }
                if does_something(square) || does_something(home) {
                    return Some("places are not changed on portals and on squares that do something");
                }
            }
            Effect::Transform(kind, most) => {
                let Some(target) = standing.filter(|piece| piece.color == color) else {
                    return Some("there is no piece of yours on that square");
                };
                if variant.holds_royal(target) {
                    return Some("a royal piece stays what it is");
                }
                if target.kind == kind {
                    return Some("that piece is one already");
                }
                if variant.kind(target.kind).value > most {
                    return Some("that piece is too strong for this item");
                }
                if !movegen::tile_allows(&variant.kind(kind).enter, believed, square) {
                    return Some("the new piece could not stand on that square");
                }
            }
        }
        None
    }

    /// Uses an item: `mv` names the square twice and the item, like `e4e4=lightning*use`.
    pub(crate) fn apply_use(&mut self, variant: &Variant, mv: &Move) -> Result<MoveEvent, CoreError> {
        let illegal = |why: &str| CoreError::IllegalMove(format!("{mv}: {why}"));
        if variant.item_defs.is_empty() {
            return Err(illegal("this variant has no items"));
        }
        if let Some(pending) = self.pending
            && !pending.any_piece
        {
            return Err(illegal(&format!(
                "the turn is not over: only the piece on {} may go on",
                pending.square
            )));
        }
        let Some(name) = mv
            .promotion
            .as_deref()
            .filter(|_| mv.from == mv.to && mv.unit.is_none())
        else {
            return Err(illegal(
                "an item names its square twice and itself, like e4e4=lightning*use",
            ));
        };
        let square = mv.to;
        let color = self.to_move;
        let held = variant.item_by_id(name).filter(|index| {
            self.satchels
                .get(color.index())
                .is_some_and(|satchel| satchel.contains(index))
        });
        let Some(index) = held else {
            return Err(illegal(&format!("you carry no {name}")));
        };
        let effect = variant.item_effects[usize::from(index)];
        {
            let believed = ambush::believed_board(variant, &self.board, color);
            let unseen = self.unseen(variant, &believed);
            if self.capture_forced(variant, &believed, unseen.as_ref()) {
                return Err(illegal(
                    "capturing is forced in this variant, and a capture is available",
                ));
            }
            let visible = variant
                .fog
                .then(|| crate::view::visible_with(variant, &believed, self.en_passant, color));
            if let Some(why) = self.item_barred(variant, &believed, visible.as_deref(), effect, square) {
                return Err(illegal(why));
            }
        }
        let rival = color.opposite();
        let standing = self.board.get(square);
        let mut event = MoveEvent::new(mv.clone(), color, KindId(0));
        // Whether the item did what it does; if not it stays in the satchel.
        let mut used = true;
        match (effect, standing) {
            // The square only seemed empty: the piece concealed there comes to light.
            (Effect::Summon(_) | Effect::Tile(_), Some(_)) => {
                self.set_hidden(square, false);
                event.revealed = Some(square);
                used = false;
            }
            (Effect::Summon(kind), None) => {
                let mut piece = Piece::new(color, kind);
                piece.moved = true;
                self.board.set(square, Some(piece));
                event.piece = kind;
                event.secret = ambush::is_concealed(variant, &self.board, square, piece, rival);
            }
            (Effect::Tile(tile), None) => self.board.set_tile(square, tile),
            (Effect::Strike(_), Some(target)) => {
                self.board.set(square, None);
                let target = target.fallen();
                event.piece = target.kind;
                event.captured = Some(target);
                event.captured_on = Some(square);
                // Nothing stands on the square now, so nothing dies with the piece as its captor.
                event.destroyed = self.settle(variant, &[(square, target)], square, &[], false);
            }
            (Effect::Charm(_), Some(target)) => {
                // Changing sides turns a piece up.
                let mut piece = target.turned_up();
                piece.color = color;
                piece.moved = true;
                piece.hidden = false;
                self.board.set(square, Some(piece));
                event.piece = target.kind;
                event.turned = vec![(square, target)];
            }
            (Effect::Transform(kind, _), Some(mut piece)) => {
                event.piece = piece.kind;
                piece.kind = kind;
                self.board.set(square, Some(piece));
                event.transformed = Some(kind);
                event.secret = ambush::is_concealed(variant, &self.board, square, piece, rival);
            }
            (Effect::Hex(kind, _), Some(mut piece)) => {
                event.piece = piece.kind;
                // Whoever counts the armies still finds the piece it was.
                piece.origin = Some(piece.origin.unwrap_or(piece.kind));
                piece.kind = kind;
                self.board.set(square, Some(piece));
                event.transformed = Some(kind);
            }
            (Effect::Blast(radius, most), _) => {
                let victims: Vec<(Square, Piece)> = self
                    .board
                    .pieces()
                    .filter(|(at, piece)| {
                        variant.reach_apart(*at, square) <= radius
                            && dies_in_blast(variant, &self.board, *at, *piece, most)
                    })
                    .map(|(at, piece)| (at, piece.fallen()))
                    .collect();
                for (at, _) in &victims {
                    self.board.set(*at, None);
                }
                // The square of a victim is empty now, so nothing dies with it as its captor.
                let more = victims
                    .first()
                    .map_or(Vec::new(), |(at, _)| self.settle(variant, &victims, *at, &[], false));
                event.destroyed = victims;
                event.destroyed.extend(more);
            }
            (Effect::Haste(_), Some(piece)) => {
                event.piece = piece.kind;
                event.secret = ambush::is_concealed(variant, &self.board, square, piece, rival);
            }
            (Effect::Swap, Some(piece)) => {
                let Some((home, royal)) = royal_of(variant, &self.board, color) else {
                    return Err(illegal("you have no royal piece to change places with"));
                };
                let (piece, royal) = (Piece { moved: true, ..piece }, Piece { moved: true, ..royal });
                self.board.set(square, Some(royal));
                self.board.set(home, Some(piece));
                event.piece = piece.kind;
                event.secret = ambush::is_concealed(variant, &self.board, square, royal, rival)
                    || ambush::is_concealed(variant, &self.board, home, piece, rival);
            }
            // A piece in sight on the board the mover believes in stands on the true one as well.
            (
                Effect::Strike(_)
                | Effect::Charm(_)
                | Effect::Transform(..)
                | Effect::Hex(..)
                | Effect::Haste(_)
                | Effect::Swap,
                None,
            ) => {
                return Err(illegal("there is no piece on that square"));
            }
        }
        if used
            && let Some(satchel) = self.satchels.get_mut(color.index())
            && let Some(at) = satchel.iter().position(|&held| held == index)
        {
            satchel.remove(at);
        }
        self.en_passant = None;
        self.halfmove_clock = 0;
        // The moves it gives come on top of those the turn still had.
        let next = if let Effect::Haste(moves) = effect {
            let rest = self
                .next_turn_move(variant, square)
                .map_or(0, |pending| pending.moves_left);
            Some(Pending {
                square,
                moves_left: rest.saturating_add(moves),
                any_piece: true,
                spares_royals: true,
                ..Pending::default()
            })
        } else {
            None
        };
        Ok(self.end_step(variant, event, next))
    }
}
