//! Pieces that lie face down (`facedown`, roadmap 44): cờ úp, over any game of this program.
//!
//! The pieces of every side start shuffled among its own starting squares, face down; royal pieces
//! and pieces that never move stay up. A piece that lies face down moves like the piece the setup has
//! on its square, its *cover*. Its first own move turns it up, and from then on it is what it really
//! is. Nobody knows what lies under a piece, its owner no more than the others; whoever takes one that
//! lies face down sees what it was, and its owner is not told.
//!
//! On the board such a piece has its cover for a `kind`, so whatever asks how a piece moves or what it
//! does to its neighbours gets the answer every player could give. What it really is
//! ([`Piece::real`]) only counts when it is turned up or leaves the board, and in the rules that end
//! the game. The deal is never part of the [`Variant`]: bots and players are given that.

use serde::{Deserialize, Serialize};

use crate::board::{Board, Face, KindId, Piece};
use crate::game::{GameState, Setup};
use crate::movegen::{self, Promotion};
use crate::rng::Rng;
use crate::terrain::Push;
use crate::types::{Color, Square};
use crate::variant::{CompiledRule, Variant};
use crate::view::HandPiece;

/// The deal is drawn from a stream of its own: nothing else of a game depends on it.
const DEAL_STREAM: u64 = 0x0FAC_ED04_C0FE_0044;

/// Pieces that lie face down, or were taken like that, as one player knows them.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct FaceDown {
    /// The squares of the pieces in `cells` that lie face down: `cells` names the piece they move
    /// like, not what they are.
    pub squares: Vec<Square>,
    /// What those pieces really are (piece ids), in the same order. Empty until the game is over.
    pub real: Vec<String>,
    /// For each player still in the game, what may lie under their pieces as far as you know: the
    /// pieces they started with, less those that have been turned up and those you took. Under fog
    /// and ambush, less those you see now.
    pub pools: Vec<FaceDownPool>,
    /// What you took face down, for each player you took some from. Their owners do not know what
    /// they lost.
    pub taken: Vec<FaceDownPool>,
}

/// Some pieces of one player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct FaceDownPool {
    pub color: Color,
    pub pieces: Vec<HandPiece>,
}

/// A piece that left the board face down and was not shown to everybody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Buried {
    pub color: Color,
    pub kind: KindId,
    /// Who saw what it was: the player whose move took it.
    pub known_to: Option<Color>,
}

impl Variant {
    /// Whether the piece the setup has on a square is dealt face down with the others of its side.
    fn is_dealt(&self, piece: Piece) -> bool {
        let kind = self.kind(piece.kind);
        self.facedown && !kind.royal && !kind.immobile && piece.cargo.is_empty()
    }

    /// Two kinds that stand on the same ground may lie under each other: a ship lies under a ship's
    /// square, never under that of a tank.
    pub fn share_ground(&self, one: KindId, other: KindId) -> bool {
        self.kind(one).enter == self.kind(other).enter
    }

    /// The pieces of `color` that start face down, with their squares and covers: those of a kind that
    /// could lie under no other one stay up, for they would hide nothing.
    pub fn dealt_squares(&self, color: Color) -> Vec<(Square, KindId)> {
        let board = self.initial_board();
        let mine: Vec<(Square, KindId)> = board
            .pieces()
            .filter(|(_, piece)| piece.color == color && self.is_dealt(*piece))
            .map(|(square, piece)| (square, piece.kind))
            .collect();
        mine.iter()
            .copied()
            .filter(|&(_, kind)| {
                mine.iter()
                    .any(|&(_, other)| other != kind && self.share_ground(kind, other))
            })
            .collect()
    }

    /// Whether `rule` lets `piece` end a move on `square`, as far as zones go. A piece that lies face
    /// up is free of the zone its kind never leaves (the guard of a palace, the elephant behind the
    /// river), unless it is royal: it may well be turned up outside.
    pub(crate) fn zone_allows(&self, rule: &CompiledRule, piece: Piece, square: Square) -> bool {
        rule.to_zone.is_none_or(|zone| {
            self.in_zone(zone, piece.color, square) || (!piece.is_down() && self.is_let_out(piece.kind))
        })
    }

    /// Whether `kind`, once turned up, leaves the zone all its moves end in otherwise.
    pub fn is_let_out(&self, kind: KindId) -> bool {
        let kind = self.kind(kind);
        self.facedown && !kind.royal && kind.is_confined()
    }
}

/// Puts pieces drawn from `pool` under those of `color` that lie face down on `board`. The pool holds
/// at least as many pieces as lie there when all is told; what is missing is drawn from what the side
/// starts with. For the deal itself, and for a player who guesses.
pub fn deal_under(variant: &Variant, board: &mut Board, color: Color, pool: &[KindId], rng: &mut Rng) {
    let mut left = pool.to_vec();
    for index in (1..left.len()).rev() {
        left.swap(index, rng.index(index + 1));
    }
    let down: Vec<(Square, Piece)> = board
        .pieces()
        .filter(|(_, piece)| piece.color == color && piece.is_down())
        .collect();
    for (square, piece) in down {
        let drawn = left.iter().position(|&kind| variant.share_ground(piece.kind, kind));
        let real = match drawn {
            Some(index) => left.swap_remove(index),
            None => {
                let start: Vec<KindId> = variant
                    .dealt_squares(color)
                    .into_iter()
                    .map(|(_, kind)| kind)
                    .filter(|&kind| variant.share_ground(piece.kind, kind))
                    .collect();
                if start.is_empty() {
                    piece.kind
                } else {
                    start[rng.index(start.len())]
                }
            }
        };
        board.set(
            square,
            Some(Piece {
                face: Face::Down(real),
                ..piece
            }),
        );
    }
}

/// The starting board of `variant`, its pieces dealt from `seed` where they lie face down.
fn deal(variant: &Variant, seed: u64) -> Board {
    let mut board = variant.initial_board();
    if !variant.facedown {
        return board;
    }
    let mut rng = Rng::new(seed ^ DEAL_STREAM);
    if let Some(cover) = variant.covered {
        cover_all(&mut board, cover, &mut rng);
        return board;
    }
    for &color in variant.players() {
        let dealt = variant.dealt_squares(color);
        for &(square, kind) in &dealt {
            if let Some(piece) = board.get(square) {
                board.set(
                    square,
                    Some(Piece {
                        face: Face::Down(kind),
                        ..piece
                    }),
                );
            }
        }
        let pool: Vec<KindId> = dealt.iter().map(|&(_, kind)| kind).collect();
        deal_under(variant, &mut board, color, &pool, &mut rng);
    }
    board
}

/// Shuffles the pieces of both sides over all their squares, every one under `cover` (banqi).
fn cover_all(board: &mut Board, cover: KindId, rng: &mut Rng) {
    let squares: Vec<Square> = board.pieces().map(|(square, _)| square).collect();
    let mut pieces: Vec<Piece> = board.pieces().map(|(_, piece)| piece).collect();
    for index in (1..pieces.len()).rev() {
        pieces.swap(index, rng.index(index + 1));
    }
    for (square, piece) in squares.into_iter().zip(pieces) {
        board.set(
            square,
            Some(Piece {
                kind: cover,
                face: Face::Down(piece.kind),
                ..piece
            }),
        );
    }
}

/// Who a covered piece of banqi seems to belong to: a colour that does not play. Views never name the
/// real one before the piece is turned up.
pub const NOBODY: Color = Color::Yellow;

impl GameState {
    /// The squares of the covered pieces, which a turn may turn up (banqi).
    pub(crate) fn covered_squares<'a>(&'a self, variant: &Variant) -> impl Iterator<Item = Square> + 'a {
        let covered = variant.covered.is_some();
        self.board
            .pieces()
            .filter(move |(_, piece)| covered && piece.is_down())
            .map(|(square, _)| square)
    }

    /// Turns up the covered piece on `square` for the side to move, and returns what it is. The first
    /// one of the game shows which side each player has: if it is not the mover's, all pieces change
    /// owner. While they are all covered that is the same game as before to everybody.
    pub(crate) fn uncover(&mut self, square: Square) -> Option<KindId> {
        let first = self.board.get(square).filter(|piece| piece.is_down())?;
        if first.color != self.to_move && self.board.pieces().all(|(_, piece)| piece.is_down()) {
            let pieces: Vec<(Square, Piece)> = self.board.pieces().collect();
            for (at, piece) in pieces {
                let color = piece.color.opposite();
                self.board.set(at, Some(Piece { color, ..piece }));
            }
        }
        let shown = self.board.get(square)?.turned_up();
        self.board.set(square, Some(shown));
        Some(shown.kind)
    }

    /// The starting position of `variant` with the pieces that lie face down dealt from `seed`; the
    /// same as [`GameState::new`] where none do. Under `[[lineups]]` both sides first choose how their
    /// pieces stand, Black before White.
    pub fn dealt(variant: &Variant, seed: u64) -> GameState {
        let mut state = GameState::dealt_out(variant, seed);
        state.begin_arranging(variant);
        state
    }

    /// [`GameState::dealt`] with nothing left to choose, White to move.
    pub(crate) fn dealt_out(variant: &Variant, seed: u64) -> GameState {
        GameState::start(variant, Setup::new(deal(variant, seed), Color::White))
    }

    /// Turns up the piece on `square`. A piece that comes up where its kind has to promote does so at
    /// once, into the most valuable kind it may become: it could never move from there. Returns what
    /// it was, and what it promoted to.
    pub(crate) fn turn_up(&mut self, variant: &Variant, square: Square) -> Option<(KindId, Option<KindId>)> {
        let piece = self.board.get(square).filter(|piece| piece.is_down())?;
        let mut shown = piece.turned_up();
        let real = shown.kind;
        let promoted = (movegen::promotion(variant, shown, square, square, false) == Promotion::Mandatory)
            .then(|| {
                let choices = variant.kind(real).promotes_to.iter().copied();
                choices.max_by_key(|&kind| (variant.kind(kind).value, std::cmp::Reverse(kind.0)))
            })
            .flatten();
        if let Some(kind) = promoted {
            if variant.remembers_promotions() {
                shown.origin = Some(real);
            }
            shown.kind = kind;
        }
        self.board.set(square, Some(shown));
        Some((real, promoted))
    }

    /// Remembers `piece`, which left the board: when it lay face down, only `known_to` saw what it was.
    pub(crate) fn bury(&mut self, piece: Piece, known_to: Option<Color>) {
        if piece.is_down() || piece.fell_face_down() {
            self.buried.push(Buried {
                color: piece.color,
                kind: piece.real(),
                known_to,
            });
        }
    }

    /// The pieces `pushes` left no square for.
    pub(crate) fn bury_pushed(&mut self, pushes: &[Push]) {
        for push in pushes.iter().filter(|push| push.to.is_none()) {
            self.bury(push.piece, None);
        }
    }

    /// `piece`, taken face down, came back for everybody to see.
    pub(crate) fn unbury(&mut self, piece: Piece) {
        if piece.fell_face_down()
            && let Some(index) = self
                .buried
                .iter()
                .rposition(|buried| (buried.color, buried.kind) == (piece.color, piece.kind))
        {
            self.buried.remove(index);
        }
    }

    /// Whether some piece still lies face down.
    pub fn hides_kinds(&self) -> bool {
        self.board.pieces().any(|(_, piece)| piece.is_down())
    }
}

/// What `viewer` (`None`: somebody who only watches) knows of the pieces face down on `board`, the
/// board of `state` as they believe it to be, of which they see the squares in `seen`. `open`: nothing
/// is ever out of their sight, so they saw every piece that was turned up. `None` in a game without
/// such pieces.
pub(crate) fn face_down(
    variant: &Variant,
    state: &GameState,
    board: &Board,
    seen: &[bool],
    viewer: Option<Color>,
    open: bool,
    reveal: bool,
) -> Option<FaceDown> {
    if !variant.facedown {
        return None;
    }
    let shown: Vec<(Square, Piece)> = board
        .pieces()
        .filter(|(square, piece)| piece.is_down() && seen[board.index(*square)])
        .collect();
    let mine = |buried: &&Buried| viewer.is_some() && buried.known_to == viewer;
    let pools = variant
        .players()
        .iter()
        .filter(|&&color| state.in_game(variant, color))
        .map(|&color| {
            let mut counts = vec![0u32; variant.kinds().len()];
            if open || reveal || viewer == Some(color) {
                // Whoever saw every piece turned up knows the rest of the pieces, all together.
                let down = state.board.pieces().filter(|(_, piece)| piece.is_down());
                for (_, piece) in down.filter(|(_, piece)| piece.color == color) {
                    counts[usize::from(piece.real().0)] += 1;
                }
                for buried in &state.buried {
                    if buried.color == color && !mine(&buried) {
                        counts[usize::from(buried.kind.0)] += 1;
                    }
                }
            } else {
                // What the side started with, less what the viewer took from it and what they see
                // turned up. Where pieces change sides those in sight may never have been its own.
                for (_, kind) in variant.dealt_squares(color) {
                    counts[usize::from(kind.0)] += 1;
                }
                let theirs = variant.drops.is_none() && !variant.andernach && !variant.benedict && !variant.annex;
                let up = board
                    .pieces()
                    .filter(|(square, piece)| piece.color == color && !piece.is_down() && seen[board.index(*square)])
                    .map(|(_, piece)| piece);
                let taken = state
                    .history
                    .iter()
                    .filter(|event| Some(event.color) == viewer)
                    .flat_map(|event| {
                        let aside = event.destroyed.iter().map(|(_, piece)| *piece);
                        event.captured.into_iter().chain(aside)
                    })
                    .filter(|piece| piece.color == color);
                for piece in up.chain(taken).filter(|piece| theirs || piece.fell_face_down()) {
                    let count = &mut counts[usize::from(piece.origin.unwrap_or(piece.kind).0)];
                    *count = count.saturating_sub(1);
                }
            }
            pool(variant, color, &counts)
        })
        .collect();
    let taken = variant
        .players()
        .iter()
        .filter_map(|&color| {
            let mut counts = vec![0u32; variant.kinds().len()];
            for buried in state.buried.iter().filter(mine).filter(|buried| buried.color == color) {
                counts[usize::from(buried.kind.0)] += 1;
            }
            Some(pool(variant, color, &counts)).filter(|pool| !pool.pieces.is_empty())
        })
        .collect();
    Some(FaceDown {
        squares: shown.iter().map(|(square, _)| *square).collect(),
        real: if reveal {
            let id = |piece: Piece| variant.kind(piece.real()).id.clone();
            shown.iter().map(|(_, piece)| id(*piece)).collect()
        } else {
            Vec::new()
        },
        pools,
        taken,
    })
}

/// `counts` by kind as a list for the interface, in the order of the variant's pieces.
fn pool(variant: &Variant, color: Color, counts: &[u32]) -> FaceDownPool {
    FaceDownPool {
        color,
        pieces: counts
            .iter()
            .zip(variant.kinds())
            .filter(|(count, _)| **count > 0)
            .map(|(&count, kind)| HandPiece {
                kind: kind.id.clone(),
                count: u8::try_from(count).unwrap_or(u8::MAX),
            })
            .collect(),
    }
}
