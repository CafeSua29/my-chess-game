use crate::types::{Color, MAX_BOARD_SIZE, MAX_SECTORS, Square};

/// Index of a piece kind inside its [`crate::Variant`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KindId(pub u16);

/// Most pieces a carrier may have on board.
pub const MAX_CARGO: usize = 2;

/// The pieces a carrier has on board (roadmap 23): only their kinds, in kind order. A carried piece
/// has no cargo of its own: a tank an aircraft brings to a ship is simply on the ship.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cargo([u16; MAX_CARGO]);

impl Cargo {
    const NONE: u16 = u16::MAX;
    pub const EMPTY: Cargo = Cargo([Cargo::NONE; MAX_CARGO]);

    /// The cargo made of `kinds`, in any order; `None` when they are more than [`MAX_CARGO`].
    pub fn new(kinds: &[KindId]) -> Option<Cargo> {
        if kinds.len() > MAX_CARGO {
            return None;
        }
        let mut cargo = Cargo::EMPTY;
        for (slot, kind) in cargo.0.iter_mut().zip(kinds) {
            *slot = kind.0;
        }
        // The free slots hold the largest number: they end up last.
        cargo.0.sort_unstable();
        Some(cargo)
    }

    pub fn iter(self) -> impl Iterator<Item = KindId> {
        self.0.into_iter().filter(|&kind| kind != Cargo::NONE).map(KindId)
    }

    pub fn is_empty(self) -> bool {
        self == Cargo::EMPTY
    }

    pub fn len(self) -> usize {
        self.iter().count()
    }

    pub fn contains(self, kind: KindId) -> bool {
        self.iter().any(|other| other == kind)
    }

    /// This cargo once one piece of `kind` has left it.
    pub fn without(self, kind: KindId) -> Cargo {
        let mut cargo = self;
        if let Some(slot) = cargo.0.iter_mut().find(|slot| **slot == kind.0) {
            *slot = Cargo::NONE;
        }
        cargo.0.sort_unstable();
        cargo
    }
}

impl std::fmt::Debug for Cargo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter().map(|kind| kind.0)).finish()
    }
}

/// Which side of a piece is up (`facedown`, roadmap 44).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Face {
    /// It is what its `kind` says.
    #[default]
    Up,
    /// It lies face down: its `kind` is its cover, the piece it moves like, and this is what it
    /// really is. Only the authority knows; on the board of a bot it is a guess.
    Down(KindId),
    /// It left the board face down: its `kind` is what it really was, and this the cover it had. Only
    /// in what the authority records.
    Fallen(KindId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub color: Color,
    pub kind: KindId,
    /// Set once the piece has moved; `only_unmoved` rules stop applying.
    pub moved: bool,
    /// In ambush: concealed from the opponent unless one of their pieces detects it.
    pub hidden: bool,
    /// Where captured pieces can be dropped again (`[drops]`, roadmap 22): the kind a promoted
    /// piece was before it promoted, which is what it goes to a hand as.
    pub origin: Option<KindId>,
    /// The pieces it carries (`carries`, roadmap 23), which move and die with it.
    pub cargo: Cargo,
    /// Whether it lies face down (`facedown`, roadmap 44).
    pub face: Face,
}

impl Piece {
    pub const fn new(color: Color, kind: KindId) -> Piece {
        Piece {
            color,
            kind,
            moved: false,
            hidden: false,
            origin: None,
            cargo: Cargo::EMPTY,
            face: Face::Up,
        }
    }

    /// The kind of this piece, then those of the pieces it carries. For one that lies face down: its
    /// cover, which is what everybody sees.
    pub fn members(self) -> impl Iterator<Item = KindId> {
        std::iter::once(self.kind).chain(self.cargo.iter())
    }

    /// [`Piece::members`] with what this piece really is in place of its cover.
    pub fn real_members(self) -> impl Iterator<Item = KindId> {
        std::iter::once(self.real()).chain(self.cargo.iter())
    }

    /// Whether it lies face down.
    pub fn is_down(self) -> bool {
        matches!(self.face, Face::Down(_))
    }

    /// Whether it left the board face down.
    pub fn fell_face_down(self) -> bool {
        matches!(self.face, Face::Fallen(_))
    }

    /// What it really is.
    pub fn real(self) -> KindId {
        match self.face {
            Face::Down(real) => real,
            Face::Up | Face::Fallen(_) => self.kind,
        }
    }

    /// This piece once it has been turned up.
    pub fn turned_up(self) -> Piece {
        Piece {
            kind: self.real(),
            face: Face::Up,
            ..self
        }
    }

    /// This piece as it leaves the board: it dies as what it really is.
    pub(crate) fn fallen(self) -> Piece {
        match self.face {
            Face::Down(real) => Piece {
                kind: real,
                face: Face::Fallen(self.kind),
                ..self
            },
            Face::Up | Face::Fallen(_) => self,
        }
    }
}

/// What the copying pieces of one side may move like. The game keeps it up to date after every
/// turn, from what that side saw; move generation only reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Borrowed {
    /// For pieces with `copies = "last_enemy_mover"`.
    pub last_enemy: LastEnemy,
    /// For pieces with `copies = "enemy_kinds"`: the enemy kinds in sight, in kind order.
    pub enemy_kinds: Vec<KindId>,
}

/// The enemy move a `last_enemy_mover` piece copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LastEnemy {
    /// The enemy has not moved yet: the piece cannot move.
    #[default]
    NotYet,
    /// Its last move was out of sight (or an action): the piece uses its own rules.
    Unseen,
    /// It moved a piece of this kind where it was seen.
    Kind(KindId),
}

/// Mailbox board: the pieces and the map tile under each square. Cell index is
/// `rank * width + file`, so index 0 is a1. A tile is an index into the tile kinds of the variant;
/// 0 is the plain square. The board also carries what each side's copying pieces may borrow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    width: u8,
    height: u8,
    cells: Vec<Option<Piece>>,
    tiles: Vec<u8>,
    /// Which of the variant's portal layouts is in force (`[portal_cycle]`); 0 when they stay.
    portal_stop: u8,
    borrowed: [Borrowed; 6],
    /// Where the pieces of each side stand, by [`Color::index`]: what `cells` says, for those who look
    /// for the pieces of one side. [`Board::set`] keeps the two together.
    sides: [Squares; 6],
}

/// The squares of the largest board.
pub(crate) const MAX_AREA: usize = MAX_SECTORS as usize * MAX_BOARD_SIZE as usize;

/// A set of squares, by board index: one bit for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Squares([u64; MAX_AREA.div_ceil(64)]);

impl Squares {
    /// Puts `index` in or takes it out.
    fn put(&mut self, index: usize, inside: bool) {
        let bit = 1u64 << (index % 64);
        if inside {
            self.0[index / 64] |= bit;
        } else {
            self.0[index / 64] &= !bit;
        }
    }

    /// Puts `index` in. Whether it was not there yet.
    pub(crate) fn insert(&mut self, index: usize) -> bool {
        let (word, bit) = (index / 64, 1u64 << (index % 64));
        let new = self.0[word] & bit == 0;
        self.0[word] |= bit;
        new
    }
}

/// The pieces on a set of squares, in index order (see [`Board::standing`]). Written out because the
/// whole engine goes round in it.
struct Standing<'a> {
    cells: &'a [Option<Piece>],
    width: usize,
    squares: Squares,
    /// The word of `squares` at hand and what is left of it.
    word: usize,
    bits: u64,
    /// The rank of the last square, and its first square: cheaper to follow than to divide by.
    rank: u8,
    first: usize,
}

impl<'a> Iterator for Standing<'a> {
    type Item = (Square, &'a Piece);

    fn next(&mut self) -> Option<(Square, &'a Piece)> {
        loop {
            while self.bits == 0 {
                self.word += 1;
                if 64 * self.word >= self.cells.len() {
                    return None;
                }
                self.bits = self.squares.0[self.word];
            }
            let index = 64 * self.word + self.bits.trailing_zeros() as usize;
            self.bits &= self.bits - 1;
            while index >= self.first + self.width {
                self.first += self.width;
                self.rank += 1;
            }
            // Always a piece there: the sets of a board say what its cells say.
            if let Some(piece) = &self.cells[index] {
                let square = Square {
                    // Less than the width, which is a `u8`.
                    file: (index - self.first) as u8,
                    rank: self.rank,
                };
                return Some((square, piece));
            }
        }
    }
}

impl Board {
    /// An empty board. Both edges must be within `1..=16`; a round board has up to [`MAX_SECTORS`]
    /// sectors for its width.
    pub fn empty(width: u8, height: u8) -> Board {
        assert!(
            (1..=MAX_SECTORS).contains(&width) && (1..=MAX_BOARD_SIZE).contains(&height),
            "board size {width}x{height} is outside {MAX_SECTORS}x{MAX_BOARD_SIZE}"
        );
        Board {
            width,
            height,
            cells: vec![None; usize::from(width) * usize::from(height)],
            tiles: vec![0; usize::from(width) * usize::from(height)],
            portal_stop: 0,
            borrowed: std::array::from_fn(|_| Borrowed::default()),
            sides: [Squares::default(); 6],
        }
    }

    /// Which of the variant's portal layouts is in force: [`crate::Variant::portal_stop`] of the ply
    /// the game is at.
    pub fn portal_stop(&self) -> u8 {
        self.portal_stop
    }

    pub fn set_portal_stop(&mut self, stop: u8) {
        self.portal_stop = stop;
    }

    /// What the copying pieces of `color` may move like.
    pub fn borrowed(&self, color: Color) -> &Borrowed {
        &self.borrowed[color.index()]
    }

    pub fn set_borrowed(&mut self, color: Color, borrowed: Borrowed) {
        self.borrowed[color.index()] = borrowed;
    }

    /// The tile under `square`; plain when the square is off the board.
    pub fn tile(&self, square: Square) -> u8 {
        if self.contains(square) {
            self.tiles[self.index(square)]
        } else {
            0
        }
    }

    /// Changes the tile under `square`. The square must be on the board.
    pub fn set_tile(&mut self, square: Square, tile: u8) {
        assert!(
            self.contains(square),
            "square {square} is outside the {}x{} board",
            self.width,
            self.height
        );
        let index = self.index(square);
        self.tiles[index] = tile;
    }

    /// The tile of every square, indexed like the cells.
    pub fn tiles(&self) -> &[u8] {
        &self.tiles
    }

    /// Replaces the whole tile grid. The length must match the board.
    pub fn set_tiles(&mut self, tiles: Vec<u8>) {
        assert_eq!(tiles.len(), self.cells.len(), "tile grid does not match the board");
        self.tiles = tiles;
    }

    pub const fn width(&self) -> u8 {
        self.width
    }

    pub const fn height(&self) -> u8 {
        self.height
    }

    /// Number of squares.
    pub fn area(&self) -> usize {
        self.cells.len()
    }

    pub const fn contains(&self, square: Square) -> bool {
        square.file < self.width && square.rank < self.height
    }

    pub fn index(&self, square: Square) -> usize {
        usize::from(square.rank) * usize::from(self.width) + usize::from(square.file)
    }

    /// The piece on `square`, or `None` when the square is empty or off the board.
    pub fn get(&self, square: Square) -> Option<Piece> {
        if self.contains(square) {
            self.cells[self.index(square)]
        } else {
            None
        }
    }

    /// [`Board::get`] without copying the piece.
    pub(crate) fn at(&self, square: Square) -> Option<&Piece> {
        if self.contains(square) {
            self.cells[self.index(square)].as_ref()
        } else {
            None
        }
    }

    /// Places or removes a piece. The square must be on the board.
    pub fn set(&mut self, square: Square, piece: Option<Piece>) {
        assert!(
            self.contains(square),
            "square {square} is outside the {}x{} board",
            self.width,
            self.height
        );
        let index = self.index(square);
        if let Some(before) = &self.cells[index] {
            self.sides[before.color.index()].put(index, false);
        }
        if let Some(piece) = &piece {
            self.sides[piece.color.index()].put(index, true);
        }
        self.cells[index] = piece;
    }

    /// Every square in index order (a1, b1, ... then the next rank).
    pub fn squares(&self) -> impl Iterator<Item = Square> + '_ {
        let (width, height) = (self.width, self.height);
        (0..height).flat_map(move |rank| (0..width).map(move |file| Square { file, rank }))
    }

    /// Every occupied square with its piece, in index order.
    pub fn pieces(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        self.standing().map(|(square, piece)| (square, *piece))
    }

    /// [`Board::pieces`] without copying them.
    pub(crate) fn standing(&self) -> impl Iterator<Item = (Square, &Piece)> + '_ {
        let mut all = Squares::default();
        for side in &self.sides {
            for (all, side) in all.0.iter_mut().zip(&side.0) {
                *all |= side;
            }
        }
        self.standing_on(all)
    }

    /// The pieces of `color` with their squares, in index order.
    pub fn pieces_of(&self, color: Color) -> impl Iterator<Item = (Square, Piece)> + '_ {
        self.standing_of(color).map(|(square, piece)| (square, *piece))
    }

    /// [`Board::pieces_of`] without copying them.
    pub(crate) fn standing_of(&self, color: Color) -> impl Iterator<Item = (Square, &Piece)> + '_ {
        self.standing_on(self.sides[color.index()])
    }

    fn standing_on(&self, squares: Squares) -> Standing<'_> {
        Standing {
            cells: &self.cells,
            width: usize::from(self.width),
            squares,
            word: 0,
            bits: squares.0[0],
            rank: 0,
            first: 0,
        }
    }
}
