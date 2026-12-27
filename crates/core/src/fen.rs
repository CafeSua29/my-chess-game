//! Positions in Forsyth-Edwards Notation, read with the piece symbols of a variant.

use crate::board::{Board, KindId, Piece};
use crate::error::CoreError;
use crate::game::{GameState, Hands, Setup, hands_of};
use crate::movegen::EnPassant;
use crate::types::{Color, Square};
use crate::variant::{Variant, kind_id_from_index, parse_setup_row, upper};

impl GameState {
    /// Builds a game from a FEN string such as
    /// `r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1`.
    ///
    /// Only the board is required; the other fields default to `w - - 0 1`. Letters are the
    /// symbols of the variant's pieces. A piece counts as unmoved when it stands where the
    /// variant's starting position has the same piece; castling rights that are missing from the
    /// third field mark the partner pieces on that side as moved (`K`/`k` is the side towards the
    /// last file, `Q`/`q` the side towards the a-file). With `fischer_castling` the third field
    /// alone tells which pieces may castle, wherever they stand: `KQkq` mean the outermost partner
    /// on that side of the king, and a letter `A` to `P` the partner on that file.
    ///
    /// Under `[drops]` the board may be followed by the pieces in hand in brackets, as in
    /// `…/RNBQKBNR[Pn]`, and a `~` after a letter marks a piece that promoted. A piece of a kind
    /// no side starts with counts as promoted without the mark.
    ///
    /// Under `duck` a `*` on the board is the duck (roadmap 46); without one it waits off the board,
    /// as at the start of a game.
    ///
    /// Every piece lies face up, under `facedown` as well: FEN has no word for one that does not.
    ///
    /// Where two teams play at two tables (roadmap 48) see [`GameState::from_two_tables`].
    pub fn from_fen(variant: &Variant, fen: &str) -> Result<GameState, CoreError> {
        if variant.teams {
            return GameState::from_two_tables(variant, fen);
        }
        let fail = |message: String| CoreError::parse("fen", message);
        if variant.players().len() != 2 || variant.geometry() != crate::players::Geometry::Square {
            return Err(fail(format!(
                "FEN describes two players on a board of squares; '{}' has {} players on a {:?} board",
                variant.id,
                variant.players().len(),
                variant.geometry()
            )));
        }
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.is_empty() || fields.len() > 6 {
            return Err(fail(format!("expected 1 to 6 fields, found {}", fields.len())));
        }

        let (placement, held) = match fields[0].split_once('[') {
            Some((placement, held)) => (
                placement,
                held.strip_suffix(']')
                    .ok_or_else(|| fail("the pieces in hand end with ']'".to_string()))?,
            ),
            None => (fields[0], ""),
        };
        let rows: Vec<&str> = placement.split('/').collect();
        if rows.len() != usize::from(variant.height) {
            return Err(fail(format!(
                "the board has {} rows, expected {}",
                rows.len(),
                variant.height
            )));
        }
        let initial = variant.initial_board();
        let mut board = Board::empty(variant.width, variant.height);
        let mut ducks: Vec<Square> = Vec::new();
        for (row_index, row) in rows.iter().enumerate() {
            let (cells, duck) = parse_row_with_duck(variant, &row.replace('~', ""))
                .map_err(|message| fail(format!("row {} (\"{row}\") {message}", row_index + 1)))?;
            // For each piece of the row, whether a `~` follows its letter.
            let mut marks = row
                .char_indices()
                .filter(|(_, letter)| letter.is_alphabetic())
                .map(|(at, letter)| row[at + letter.len_utf8()..].starts_with('~'));
            if row.contains('~') && !variant.remembers_promotions() {
                return Err(fail(format!(
                    "row {} (\"{row}\") marks a promoted piece, which only counts in variants with drops or [promotions]",
                    row_index + 1
                )));
            }
            if let Some(cover) = variant.covered
                && cells.iter().flatten().any(|piece| piece.kind == cover)
            {
                return Err(fail(format!(
                    "row {} (\"{row}\") has a covered piece ('{}'), and nothing says what it is",
                    row_index + 1,
                    variant.kind(cover).symbol
                )));
            }
            // Row count equals height, so the subtraction cannot underflow.
            let rank = variant.height - 1 - u8::try_from(row_index).unwrap_or(u8::MAX);
            ducks.extend(duck.map(|file| Square { file, rank }));
            for (file, cell) in (0u8..).zip(cells) {
                let square = Square { file, rank };
                let cell = cell.map(|mut piece| {
                    if variant.remembers_promotions() {
                        piece.origin = if marks.next().unwrap_or(false) {
                            variant.promotes_from(piece.kind)
                        } else {
                            variant.implied_origin(piece.kind)
                        };
                    }
                    let at_home = initial
                        .get(square)
                        .is_some_and(|home| home.color == piece.color && home.kind == piece.kind);
                    piece.moved = !at_home;
                    piece
                });
                board.set(square, cell);
            }
        }
        for color in [Color::White, Color::Black] {
            let has_royal = board
                .pieces()
                .any(|(_, piece)| piece.color == color && variant.holds_vital(piece));
            if !has_royal {
                return Err(fail(format!("{color} has no royal piece")));
            }
        }

        let mut hands = [vec![0u8; variant.kinds().len()], vec![0u8; variant.kinds().len()]];
        for letter in held.chars() {
            let index = variant
                .kinds()
                .iter()
                .position(|kind| kind.symbol == upper(letter) && !kind.royal)
                .filter(|_| variant.drops.is_some())
                .ok_or_else(|| fail(format!("'{letter}' cannot be in hand in this variant")))?;
            let side = usize::from(upper(letter) != letter);
            hands[side][index] = hands[side][index].saturating_add(1);
        }

        let to_move = match fields.get(1).copied().unwrap_or("w") {
            "w" => Color::White,
            "b" => Color::Black,
            other => return Err(fail(format!("side to move '{other}' must be w or b"))),
        };

        let rights = fields.get(2).copied().unwrap_or("-");
        if variant.fischer_castling {
            grant_castling(variant, &mut board, rights).map_err(&fail)?;
        } else if rights != "-" && !rights.chars().all(|c| "KQkq".contains(c)) {
            return Err(fail(format!(
                "castling field '{rights}' must be - or letters from KQkq"
            )));
        }
        for (letter, color, direction) in [
            ('K', Color::White, 1i8),
            ('Q', Color::White, -1),
            ('k', Color::Black, 1),
            ('q', Color::Black, -1),
        ] {
            if !variant.fischer_castling && !rights.contains(letter) {
                revoke_castling(variant, &mut board, color, direction);
            }
        }

        let en_passant = match fields.get(3).copied().unwrap_or("-") {
            "-" => None,
            text => {
                let target = Square::parse(text).map_err(|error| fail(error.to_string()))?;
                // The pawn that just advanced belongs to the side that is not to move.
                let (df, dr) = variant.orient(to_move.opposite(), 0, 1);
                let victim = target
                    .offset(df, dr, variant.width, variant.height)
                    .filter(|_| board.contains(target))
                    .ok_or_else(|| fail(format!("en passant square {text} is not on the board")))?;
                Some(EnPassant { target, victim })
            }
        };

        let number = |index: usize, default: u32, name: &str| match fields.get(index) {
            Some(text) => text
                .parse::<u32>()
                .map_err(|_| fail(format!("{name} '{text}' is not a number"))),
            None => Ok(default),
        };
        let halfmove_clock = number(4, 0, "halfmove clock")?;
        let fullmove = number(5, 1, "fullmove number")?.max(1);
        let ply = (fullmove - 1)
            .saturating_mul(2)
            .saturating_add(u32::from(to_move == Color::Black));

        // The map at that ply; the position must make sense on it.
        board.set_tiles(variant.tiles_at(ply));
        if let (Some(tile), Some(&square)) = (variant.duck, ducks.first()) {
            if ducks.len() > 1 {
                return Err(fail("there is only one duck".to_string()));
            }
            if board.tile(square) != 0 || variant.is_portal_end(square) {
                return Err(fail(format!("the duck cannot stand on {square}")));
            }
            board.set_tile(square, tile);
        }
        for (square, piece) in board.pieces() {
            let kind = variant.kind(piece.kind);
            let tile = variant.tile_kind(board.tile(square));
            if !tile.lets_in(&kind.tags) {
                return Err(fail(format!(
                    "the {} {} on {square} stands on a '{}' tile it cannot enter",
                    piece.color, kind.id, tile.id
                )));
            }
        }

        Ok(GameState::start(
            variant,
            Setup {
                en_passant,
                halfmove_clock,
                ply,
                hands: hands_of(hands),
                ..Setup::new(board, to_move)
            },
        ))
    }
}

/// The letters of the four players of two teams in the second field of a FEN, in turn order. Blue is
/// `u`: `b` is Black.
const SEATS: [char; 4] = ['w', 'b', 'r', 'u'];

impl GameState {
    /// Where two teams play at two tables (bughouse, roadmap 48), the position of both in the fields of
    /// [`GameState::from_fen`]. What each table has of its own stands on either side of a `|`, the table
    /// of White first: the board with the pieces in hand, the castling rights, the en passant square.
    /// Capital letters are White's and Red's, small ones Blue's and Black's. The side to move is `w`,
    /// `b`, `r` or `u` (Blue), and squares are named as on the whole board. At the start:
    ///
    /// `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR[]|rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR[]
    /// w KQkq|KQkq -|- 0 1`
    fn from_two_tables(variant: &Variant, fen: &str) -> Result<GameState, CoreError> {
        let fail = |message: String| CoreError::parse("fen", message);
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.is_empty() || fields.len() > 6 {
            return Err(fail(format!("expected 1 to 6 fields, found {}", fields.len())));
        }
        // The two halves of a field; what is not given is the same for both.
        let halves = |index: usize, name: &str| -> Result<[&str; 2], CoreError> {
            match fields.get(index) {
                None => Ok(["-", "-"]),
                Some(&"-") => Ok(["-", "-"]),
                Some(field) => match field.split_once('|') {
                    Some((first, second)) if !second.contains('|') => Ok([first, second]),
                    _ => Err(fail(format!(
                        "{name} '{field}' needs a part for each table: two, with a '|' between"
                    ))),
                },
            }
        };
        let initial = variant.initial_board();
        let mut board = Board::empty(variant.width, variant.height);
        let mut hands: Hands = std::array::from_fn(|index| {
            if index < variant.players().len() {
                vec![0; variant.kinds().len()]
            } else {
                Vec::new()
            }
        });
        let (_, width) = variant.on_its_table(Square { file: 0, rank: 0 });
        for (table, text) in (0u8..).zip(halves(0, "the board")?) {
            let (near, far) = variant.at_the_table(table);
            let (placement, held) = match text.split_once('[') {
                Some((placement, held)) => (
                    placement,
                    held.strip_suffix(']')
                        .ok_or_else(|| fail("the pieces in hand end with ']'".to_string()))?,
                ),
                None => (text, ""),
            };
            let rows: Vec<&str> = placement.split('/').collect();
            if rows.len() != usize::from(variant.height) {
                return Err(fail(format!(
                    "table {} has {} rows, expected {}",
                    table + 1,
                    rows.len(),
                    variant.height
                )));
            }
            for (rank, row) in (0..variant.height).rev().zip(rows) {
                let cells = parse_setup_row(&row.replace('~', ""), width, variant.kinds())
                    .map_err(|message| fail(format!("table {}, row \"{row}\": {message}", table + 1)))?;
                let mut marks = row
                    .char_indices()
                    .filter(|(_, letter)| letter.is_alphabetic())
                    .map(|(at, letter)| row[at + letter.len_utf8()..].starts_with('~'));
                for (file, cell) in (0u8..).zip(cells) {
                    let Some(piece) = cell else { continue };
                    let square = variant.square_at_table(table, file, rank);
                    let color = if piece.color == Color::White { near } else { far };
                    let origin = if marks.next().unwrap_or(false) {
                        variant.promotes_from(piece.kind)
                    } else {
                        variant.implied_origin(piece.kind)
                    };
                    let at_home = initial
                        .get(square)
                        .is_some_and(|home| home.color == color && home.kind == piece.kind);
                    board.set(
                        square,
                        Some(Piece {
                            color,
                            moved: !at_home,
                            origin: origin.filter(|_| variant.remembers_promotions()),
                            ..piece
                        }),
                    );
                }
            }
            for letter in held.chars() {
                let index = variant
                    .kinds()
                    .iter()
                    .position(|kind| kind.symbol == upper(letter) && !kind.royal)
                    .filter(|_| variant.drops.is_some())
                    .ok_or_else(|| fail(format!("'{letter}' cannot be in hand in this variant")))?;
                let holder = if upper(letter) == letter { near } else { far };
                let count = &mut hands[holder.index()][index];
                *count = count.saturating_add(1);
            }
        }
        for &color in variant.players() {
            if !board
                .pieces()
                .any(|(_, piece)| piece.color == color && variant.holds_vital(piece))
            {
                return Err(fail(format!("{color} has no royal piece")));
            }
        }

        let side = fields.get(1).copied().unwrap_or("w");
        let to_move = SEATS
            .iter()
            .position(|seat| side.chars().eq([*seat]))
            .and_then(|index| variant.players().get(index).copied())
            .ok_or_else(|| fail(format!("side to move '{side}' must be w, b, r or u")))?;

        for (table, rights) in (0u8..).zip(halves(2, "castling field")?) {
            if rights != "-" && !rights.chars().all(|c| "KQkq".contains(c)) {
                return Err(fail(format!(
                    "castling field '{rights}' must be - or letters from KQkq"
                )));
            }
            let (near, far) = variant.at_the_table(table);
            for (letter, color, direction) in [('K', near, 1i8), ('Q', near, -1), ('k', far, 1), ('q', far, -1)] {
                if !rights.contains(letter) {
                    revoke_castling(variant, &mut board, color, direction);
                }
            }
        }

        let mut passed = [None; 2];
        for (table, text) in (0u8..).zip(halves(3, "en passant field")?) {
            if text == "-" {
                continue;
            }
            let target = Square::parse(text).map_err(|error| fail(error.to_string()))?;
            // The pawn that just advanced stands one step further on the way of the side it belongs to.
            let (near, far) = variant.at_the_table(table);
            let victim = [near, far]
                .into_iter()
                .find_map(|color| {
                    let (df, dr) = variant.orient(color, 0, 1);
                    target
                        .offset(df, dr, variant.width, variant.height)
                        .filter(|&victim| board.get(victim).is_some_and(|piece| piece.color == color))
                })
                .filter(|_| variant.table_at(target) == table && board.get(target).is_none())
                .ok_or_else(|| fail(format!("no pawn has just passed {text} at table {}", table + 1)))?;
            passed[usize::from(table)] = Some(EnPassant { target, victim });
        }
        if variant.table(to_move) == 1 {
            passed.swap(0, 1);
        }

        let number = |index: usize, default: u32, name: &str| match fields.get(index) {
            Some(text) => text
                .parse::<u32>()
                .map_err(|_| fail(format!("{name} '{text}' is not a number"))),
            None => Ok(default),
        };
        let halfmove_clock = number(4, 0, "halfmove clock")?;
        let players = u32::try_from(variant.players().len()).unwrap_or(1);
        let ply = (number(5, 1, "round number")?.max(1) - 1)
            .saturating_mul(players)
            .saturating_add(u32::try_from(to_move.index()).unwrap_or(0));
        board.set_tiles(variant.tiles_at(ply));
        let mut state = GameState::start(
            variant,
            Setup {
                en_passant: passed[0],
                halfmove_clock,
                ply,
                hands,
                ..Setup::new(board, to_move)
            },
        );
        state.far_en_passant = passed[1];
        Ok(state)
    }

    /// The position of both tables in the notation of [`GameState::from_two_tables`].
    fn to_two_tables(&self, variant: &Variant) -> Option<String> {
        let (_, width) = variant.on_its_table(Square { file: 0, rank: 0 });
        let mut boards = Vec::new();
        let mut castling = Vec::new();
        for table in 0..2u8 {
            let (near, far) = variant.at_the_table(table);
            let letter = |color: Color, kind: KindId| {
                let symbol = variant.kind(kind).symbol;
                if color == near {
                    symbol
                } else {
                    symbol.to_lowercase().next().unwrap_or(symbol)
                }
            };
            let mut text = String::new();
            for rank in (0..variant.height).rev() {
                let mut empty = 0u32;
                for file in 0..width {
                    let Some(piece) = self.board.get(variant.square_at_table(table, file, rank)) else {
                        empty += 1;
                        continue;
                    };
                    if empty > 0 {
                        text.push_str(&std::mem::take(&mut empty).to_string());
                    }
                    text.push(letter(piece.color, piece.kind));
                    if variant.remembers_promotions()
                        && piece.origin.is_some()
                        && variant.implied_origin(piece.kind) != piece.origin
                    {
                        text.push('~');
                    }
                }
                if empty > 0 {
                    text.push_str(&empty.to_string());
                }
                if rank > 0 {
                    text.push('/');
                }
            }
            if variant.drops.is_some() {
                text.push('[');
                for color in [near, far] {
                    for (index, &count) in self.hands[color.index()].iter().enumerate() {
                        let kind = kind_id_from_index(index)?;
                        text.extend((0..count).map(|_| letter(color, kind)));
                    }
                }
                text.push(']');
            }
            boards.push(text);
            let mut rights: String = [('K', near, 1i8), ('Q', near, -1), ('k', far, 1), ('q', far, -1)]
                .into_iter()
                .filter(|&(_, color, direction)| self.castles_towards(variant, color, direction))
                .map(|(symbol, _, _)| symbol)
                .collect();
            if rights.is_empty() {
                rights.push('-');
            }
            castling.push(rights);
        }
        let mut passed = [self.en_passant, self.far_en_passant];
        if variant.table(self.to_move) == 1 {
            passed.swap(0, 1);
        }
        let passed = passed.map(|passed| passed.map_or_else(|| "-".to_string(), |passed| passed.target.to_string()));
        let players = u32::try_from(variant.players().len()).unwrap_or(1);
        Some(format!(
            "{} {} {} {} {} {}",
            boards.join("|"),
            SEATS.get(self.to_move.index())?,
            castling.join("|"),
            passed.join("|"),
            self.halfmove_clock,
            self.ply / players + 1
        ))
    }
}

/// The pieces of a row of the board, and the file of the duck (`*`) where the variant has one.
fn parse_row_with_duck(variant: &Variant, row: &str) -> Result<(Vec<Option<Piece>>, Option<u8>), String> {
    let parse = |text: &str, width: u8| parse_setup_row(text, width, variant.kinds());
    let Some((before, after)) = row.split_once('*').filter(|_| variant.duck.is_some()) else {
        return Ok((parse(row, variant.width)?, None));
    };
    let file = u8::try_from(squares_in(before)).unwrap_or(u8::MAX);
    let Some(rest) = variant.width.checked_sub(file).and_then(|left| left.checked_sub(1)) else {
        return Err(format!("covers more than {} files", variant.width));
    };
    let mut cells = parse(before, file)?;
    cells.push(None);
    cells.extend(parse(after, rest)?);
    Ok((cells, Some(file)))
}

/// How many squares a part of a row covers: numbers, letters, and letters in brackets that share one.
fn squares_in(text: &str) -> u32 {
    let (mut squares, mut number, mut shared) = (0u32, 0u32, false);
    for letter in text.chars() {
        if let Some(digit) = letter.to_digit(10) {
            number = number.saturating_mul(10).saturating_add(digit);
            continue;
        }
        squares = squares.saturating_add(std::mem::take(&mut number));
        match letter {
            '(' => shared = true,
            ')' => shared = false,
            _ if shared => continue,
            _ => {}
        }
        // The bracket that opens stands for the square, the one that closes for nothing.
        squares = squares.saturating_add(u32::from(letter != ')'));
    }
    squares.saturating_add(number)
}

impl GameState {
    /// The position in the notation [`GameState::from_fen`] reads; `None` where FEN has no words for
    /// the game: other shapes of board, more than two players, a turn in progress, a piece in ambush
    /// or face down.
    ///
    /// What FEN never tells is lost: the positions before this one, and a piece other than a king or
    /// its castling partner that left its square and came back.
    pub fn to_fen(&self, variant: &Variant) -> Option<String> {
        if variant.teams {
            return self.to_two_tables(variant);
        }
        if variant.players().len() != 2
            || variant.geometry() != crate::players::Geometry::Square
            || self.pending.is_some()
            || self.is_arranging()
            || self.board.pieces().any(|(_, piece)| piece.hidden || piece.is_down())
        {
            return None;
        }
        let letter = |color: Color, kind: KindId| {
            let symbol = variant.kind(kind).symbol;
            match color {
                Color::White => symbol,
                _ => symbol.to_lowercase().next().unwrap_or(symbol),
            }
        };
        let mut placement = String::new();
        for rank in (0..variant.height).rev() {
            let mut empty = 0u32;
            for file in 0..variant.width {
                let square = Square { file, rank };
                let piece = self.board.get(square);
                let duck = variant.duck == Some(self.board.tile(square));
                if piece.is_none() && !duck {
                    empty += 1;
                    continue;
                }
                if empty > 0 {
                    placement.push_str(&empty.to_string());
                    empty = 0;
                }
                let Some(piece) = piece else {
                    placement.push('*');
                    continue;
                };
                let mut members = piece.members();
                if piece.cargo.is_empty() {
                    placement.extend(members.next().map(|kind| letter(piece.color, kind)));
                } else {
                    placement.push('(');
                    placement.extend(members.map(|kind| letter(piece.color, kind)));
                    placement.push(')');
                }
                if variant.remembers_promotions()
                    && piece.origin.is_some()
                    && variant.implied_origin(piece.kind) != piece.origin
                {
                    placement.push('~');
                }
            }
            if empty > 0 {
                placement.push_str(&empty.to_string());
            }
            if rank > 0 {
                placement.push('/');
            }
        }
        if variant.drops.is_some() {
            placement.push('[');
            for (color, hand) in [Color::White, Color::Black].into_iter().zip(&self.hands) {
                for (index, &count) in hand.iter().enumerate() {
                    let Some(kind) = kind_id_from_index(index) else {
                        continue;
                    };
                    placement.extend((0..count).map(|_| letter(color, kind)));
                }
            }
            placement.push(']');
        }
        let mut rights = if variant.fischer_castling {
            self.fischer_rights(variant)
        } else {
            String::new()
        };
        for (symbol, color, direction) in [
            ('K', Color::White, 1i8),
            ('Q', Color::White, -1),
            ('k', Color::Black, 1),
            ('q', Color::Black, -1),
        ] {
            if !variant.fischer_castling && self.castles_towards(variant, color, direction) {
                rights.push(symbol);
            }
        }
        if rights.is_empty() {
            rights.push('-');
        }
        let side = if self.to_move == Color::Black { 'b' } else { 'w' };
        let en_passant = self
            .en_passant
            .as_ref()
            .map_or_else(|| "-".to_string(), |passed| passed.target.to_string());
        Some(format!(
            "{placement} {side} {rights} {en_passant} {} {}",
            self.halfmove_clock,
            self.ply / 2 + 1
        ))
    }

    /// The castling field with `fischer_castling`: `K` or `Q` for the outermost partner on that
    /// side, the letter of its file for an inner one (X-FEN).
    fn fischer_rights(&self, variant: &Variant) -> String {
        let mut rights = String::new();
        for color in [Color::White, Color::Black] {
            let Some((king, _)) = self
                .board
                .pieces()
                .find(|(_, piece)| piece.color == color && !piece.moved && variant.kind(piece.kind).castling)
            else {
                continue;
            };
            let partners = partners_on_rank(variant, &self.board, color, king);
            for &(square, unmoved) in partners.iter().rev() {
                if !unmoved {
                    continue;
                }
                let outermost = if square.file > king.file {
                    partners.last().is_some_and(|(last, _)| *last == square)
                } else {
                    partners.first().is_some_and(|(first, _)| *first == square)
                };
                let letter = match (outermost, square.file > king.file) {
                    (true, true) => 'K',
                    (true, false) => 'Q',
                    (false, _) => char::from(b'A' + square.file),
                };
                rights.push(if color == Color::White {
                    letter
                } else {
                    letter.to_ascii_lowercase()
                });
            }
        }
        rights
    }

    /// Whether a king of `color` and a partner on its `direction` side have both not moved yet.
    fn castles_towards(&self, variant: &Variant, color: Color, direction: i8) -> bool {
        self.board
            .pieces()
            .filter(|(_, piece)| piece.color == color && !piece.moved && variant.kind(piece.kind).castling)
            .any(|(king, _)| {
                let mut current = king;
                while let Some(next) = current.offset(direction, 0, variant.width, variant.height) {
                    current = next;
                    if self.board.get(current).is_some_and(|piece| {
                        piece.color == color && !piece.moved && variant.kind(piece.kind).castle_partner
                    }) {
                        return true;
                    }
                }
                false
            })
    }
}

/// The castling partners of `color` on the rank of `king`, from the a-file on, each with whether it
/// has not moved.
fn partners_on_rank(variant: &Variant, board: &Board, color: Color, king: Square) -> Vec<(Square, bool)> {
    let mut found: Vec<(Square, bool)> = board
        .pieces()
        .filter(|(square, piece)| {
            square.rank == king.rank && piece.color == color && variant.kind(piece.kind).castle_partner
        })
        .map(|(square, piece)| (square, !piece.moved))
        .collect();
    found.sort_by_key(|(square, _)| square.file);
    found
}

/// Sets which pieces may castle to exactly what the castling field `rights` says
/// (`fischer_castling`). A right without a king and a partner for it is an error.
fn grant_castling(variant: &Variant, board: &mut Board, rights: &str) -> Result<(), String> {
    let castlers: Vec<(Square, crate::board::Piece)> = board
        .pieces()
        .filter(|(_, piece)| {
            let kind = variant.kind(piece.kind);
            kind.castling || kind.castle_partner
        })
        .collect();
    for (square, mut piece) in castlers {
        piece.moved = true;
        board.set(square, Some(piece));
    }
    if rights == "-" {
        return Ok(());
    }
    for letter in rights.chars() {
        let color = if letter.is_ascii_uppercase() {
            Color::White
        } else {
            Color::Black
        };
        let home = match color {
            Color::White => 0,
            _ => variant.height - 1,
        };
        let nobody = || format!("castling field '{rights}': no king and rook for '{letter}'");
        let king = board
            .pieces()
            .find(|(square, piece)| square.rank == home && piece.color == color && variant.kind(piece.kind).castling)
            .map(|(square, _)| square)
            .ok_or_else(nobody)?;
        let partners = partners_on_rank(variant, board, color, king);
        let found = match letter.to_ascii_uppercase() {
            'K' => partners.last().filter(|(square, _)| square.file > king.file),
            'Q' => partners.first().filter(|(square, _)| square.file < king.file),
            file @ 'A'..='P' => partners
                .iter()
                .find(|(square, _)| u32::from(square.file) == u32::from(file) - u32::from('A')),
            _ => {
                return Err(format!(
                    "castling field '{rights}' must be - or letters from KQkq or A to P"
                ));
            }
        };
        let partner = found.map(|(square, _)| *square).ok_or_else(nobody)?;
        for square in [king, partner] {
            if let Some(mut piece) = board.get(square) {
                piece.moved = false;
                board.set(square, Some(piece));
            }
        }
    }
    Ok(())
}

/// Marks as moved every castling partner of `color` that stands on the `direction` side of one of
/// its castling pieces, on the same rank.
fn revoke_castling(variant: &Variant, board: &mut Board, color: Color, direction: i8) {
    let kings: Vec<Square> = board
        .pieces()
        .filter(|(_, piece)| piece.color == color && variant.kind(piece.kind).castling)
        .map(|(square, _)| square)
        .collect();
    for king in kings {
        let mut current = king;
        while let Some(next) = current.offset(direction, 0, board.width(), board.height()) {
            current = next;
            if let Some(mut piece) = board.get(current)
                && piece.color == color
                && variant.kind(piece.kind).castle_partner
            {
                piece.moved = true;
                board.set(current, Some(piece));
            }
        }
    }
}
