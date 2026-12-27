//! FEN and UCI moves in the dialect of Fairy-Stockfish, from what one player sees.

use chess_core::{Color, Count, HandPiece, KindId, Move, PASS_ACTION, PlayerView, Square, Variant, ViewCell};

use crate::config::{FsfVariant, PromotionStyle};

/// `(colour, kind, never moved)` of the piece on a square.
pub(crate) type PieceAt<'a> = dyn Fn(Square) -> Option<(Color, KindId, bool)> + 'a;

fn letter(fsf: &FsfVariant, color: Color, kind: KindId) -> char {
    let letter = fsf.letter(kind);
    // Fairy-Stockfish only plays two-player variants: every colour other than White is Black.
    match color {
        Color::White => letter.to_ascii_uppercase(),
        _ => letter,
    }
}

/// The castling field. The engine takes `K`/`Q` to mean the outermost partner on that side, so a
/// right that belongs to an inner one is written with its file instead (Shredder style).
fn castling_field(fsf: &FsfVariant, piece_at: &PieceAt) -> String {
    let Some(castling) = fsf.castling else {
        return "-".to_string();
    };
    let mut field = String::new();
    for color in [Color::White, Color::Black] {
        let rank = match color {
            Color::White => castling.rank,
            _ => fsf.height - 1 - castling.rank,
        };
        if castling.fischer {
            // Every unmoved partner by its file: no doubt which one it is.
            let on = |file: u8, kind: KindId| piece_at(Square::new(file, rank)) == Some((color, kind, true));
            if (0..fsf.width).any(|file| on(file, castling.king)) {
                let files = (0..fsf.width).rev().filter(|&file| on(file, castling.partner));
                field.extend(files.map(|file| {
                    let symbol = char::from(b'A' + file);
                    if color == Color::White {
                        symbol
                    } else {
                        symbol.to_ascii_lowercase()
                    }
                }));
            }
            continue;
        }
        let king = Square::new(castling.king_file, rank);
        if piece_at(king) != Some((color, castling.king, true)) {
            continue;
        }
        let partner_on =
            |file: u8| piece_at(Square::new(file, rank)).filter(|&(c, kind, _)| c == color && kind == castling.partner);
        let kingside: Vec<u8> = (castling.king_file + 1..fsf.width).collect();
        let queenside: Vec<u8> = (0..castling.king_file).rev().collect();
        for (files, edge) in [(kingside, 'K'), (queenside, 'Q')] {
            // The nearest unmoved partner is the one that may castle; a moved one does not count.
            let Some(position) = files
                .iter()
                .position(|&file| partner_on(file).is_some_and(|(_, _, unmoved)| unmoved))
            else {
                continue;
            };
            let file = files[position];
            if file.abs_diff(castling.king_file) < 3 {
                continue;
            }
            let outermost = !files[position + 1..].iter().any(|&outer| partner_on(outer).is_some());
            let symbol = if outermost { edge } else { char::from(b'A' + file) };
            field.push(match color {
                Color::White => symbol,
                _ => symbol.to_ascii_lowercase(),
            });
        }
    }
    if field.is_empty() { "-".to_string() } else { field }
}

/// What a FEN says beside the board: only the rules that need them write these fields.
#[derive(Debug, Clone, Default)]
pub(crate) struct Extras {
    /// Under `[drops]`: the hands of White and of Black.
    pub hands: [Vec<(KindId, u8)>; 2],
    /// Under `[drops]`: the promoted pieces and what they promoted from.
    pub promoted: Vec<(Square, KindId)>,
    /// Under `checks_to_win`: the checks White and Black have given.
    pub checks: [u8; 2],
    /// The running count of the counting rule.
    pub count: Option<Count>,
}

/// A FEN of the position described by `piece_at`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn fen(
    fsf: &FsfVariant,
    variant: &Variant,
    piece_at: &PieceAt,
    extras: &Extras,
    to_move: Color,
    en_passant: Option<Square>,
    halfmove: u32,
    fullmove: u32,
) -> String {
    let mut rows = Vec::new();
    for rank in (0..fsf.height).rev() {
        let mut row = String::new();
        let mut empty = 0;
        for file in 0..fsf.width {
            let square = Square::new(file, rank);
            match piece_at(square) {
                Some((color, kind, _)) => {
                    if empty > 0 {
                        row.push_str(&empty.to_string());
                        empty = 0;
                    }
                    // A promoted piece goes back to what it was once it is taken: `+` and the
                    // letter it had for a shogi piece, `~` after the new letter for a pawn.
                    let origin = extras
                        .promoted
                        .iter()
                        .find(|(at, _)| *at == square)
                        .map(|(_, kind)| *kind);
                    match origin.map(|origin| (origin, fsf.promotion_style(origin))) {
                        Some((origin, PromotionStyle::Shogi)) => {
                            row.push('+');
                            row.push(letter(fsf, color, origin));
                        }
                        Some((_, PromotionStyle::Pawn)) => {
                            row.push(letter(fsf, color, kind));
                            row.push('~');
                        }
                        _ => row.push(letter(fsf, color, kind)),
                    }
                }
                None => empty += 1,
            }
        }
        if empty > 0 {
            row.push_str(&empty.to_string());
        }
        rows.push(row);
    }
    let side = match to_move {
        Color::White => "w",
        _ => "b",
    };
    let mut board = rows.join("/");
    if variant.drops.is_some() {
        board.push('[');
        for (color, hand) in [Color::White, Color::Black].into_iter().zip(&extras.hands) {
            for &(kind, count) in hand {
                for _ in 0..count {
                    board.push(letter(fsf, color, kind));
                }
            }
        }
        board.push(']');
    }
    let castling = castling_field(fsf, piece_at);
    // While a count runs, the engine reads it in place of the en passant square and the halfmove
    // clock, in plies: the side that counts has just moved when it is the other one's turn.
    if let Some(count) = &extras.count {
        let plies = (2 * count.count).saturating_sub(u32::from(to_move != count.color));
        return format!("{board} {side} {castling} {} {plies} {fullmove}", 2 * count.limit);
    }
    let en_passant = en_passant.map_or("-".to_string(), |square| square.to_string());
    // The checks each side still has to give.
    let checks = if variant.checks_to_win > 0 {
        let left = |given: u8| variant.checks_to_win.saturating_sub(given);
        format!(" {}+{}", left(extras.checks[0]), left(extras.checks[1]))
    } else {
        String::new()
    };
    format!("{board} {side} {castling} {en_passant}{checks} {halfmove} {fullmove}")
}

/// The FEN of what `view` shows. Fails when the view hides part of the board.
pub fn view_fen(fsf: &FsfVariant, variant: &Variant, view: &PlayerView) -> Result<String, String> {
    view_fen_at(
        fsf,
        variant,
        view,
        view.to_move,
        view.halfmove_clock.unwrap_or(0),
        view.ply,
    )
}

/// When the opponent has just given its turn away (`view.passed`, janggi): the position before it
/// did, and its pass in UCI. Played on the engine's board, they tell the engine that passing again
/// ends the game, which the FEN alone cannot say.
pub fn before_the_pass(
    fsf: &FsfVariant,
    variant: &Variant,
    view: &PlayerView,
) -> Result<Option<(String, String)>, String> {
    if !view.passed || view.ply == 0 {
        return Ok(None);
    }
    // Only janggi passes, and it has two players.
    let opponent = view.to_move.opposite();
    let width = usize::from(view.width);
    let royal = view.cells.iter().enumerate().find_map(|(index, cell)| match cell {
        ViewCell::Piece { color, kind, .. }
            if *color == opponent && variant.kind_by_id(kind).is_some_and(|id| variant.kind(id).royal) =>
        {
            Some(Square::new((index % width) as u8, (index / width) as u8))
        }
        _ => None,
    });
    let Some(royal) = royal else {
        return Err("the side that passed has no royal piece".to_string());
    };
    let halfmove = view.halfmove_clock.unwrap_or(0).saturating_sub(1);
    let fen = view_fen_at(fsf, variant, view, opponent, halfmove, view.ply - 1)?;
    // The engine's janggi writes a pass as the general moving to its own square.
    Ok(Some((fen, format!("{royal}{royal}"))))
}

/// `square` as the engine names it: where two teams play it only knows the board of one table.
fn on_its_board(variant: &Variant, square: Square) -> Square {
    Square::new(variant.on_its_table(square).0, square.rank)
}

/// The FEN of what `view` shows, with `to_move` to move after `ply` plies. Where two teams play: of the
/// table of `to_move`, with whoever sits at the bottom of it as White.
fn view_fen_at(
    fsf: &FsfVariant,
    variant: &Variant,
    view: &PlayerView,
    to_move: Color,
    halfmove: u32,
    ply: u32,
) -> Result<String, String> {
    let width = usize::from(view.width);
    let table = variant.table(to_move);
    let (near, far) = if variant.teams {
        variant.at_the_table(table)
    } else {
        (Color::White, Color::Black)
    };
    // The engine only plays two-player games: every colour other than White is Black.
    let side = |color: Color| if color == near { Color::White } else { Color::Black };
    let mut pieces = Vec::with_capacity(view.cells.len());
    for cell in &view.cells {
        pieces.push(match cell {
            ViewCell::Empty => None,
            ViewCell::Fog => return Err("the view has fog".to_string()),
            ViewCell::Piece { hidden: true, .. } => return Err("the view has a piece in ambush".to_string()),
            ViewCell::Piece { color, kind, .. } => {
                let id = variant
                    .kind_by_id(kind)
                    .ok_or_else(|| format!("piece '{kind}' is not part of the variant"))?;
                Some((side(*color), id))
            }
        });
    }
    let piece_at = |square: Square| {
        let square = variant.square_at_table(table, square.file, square.rank);
        let index = usize::from(square.rank) * width + usize::from(square.file);
        pieces
            .get(index)
            .copied()
            .flatten()
            .map(|(color, kind)| (color, kind, view.unmoved.contains(&square)))
    };
    let kind_of = |id: &str| {
        variant
            .kind_by_id(id)
            .ok_or_else(|| format!("piece '{id}' is not part of the variant"))
    };
    let hand = |pieces: &[HandPiece]| -> Result<Vec<(KindId, u8)>, String> {
        pieces
            .iter()
            .map(|held| Ok((kind_of(&held.kind)?, held.count)))
            .collect()
    };
    let mut extras = Extras {
        count: view.count,
        ..Extras::default()
    };
    if variant.teams {
        let of = |color: Color| {
            let held = view.hands.iter().find(|held| held.color == color);
            hand(held.map_or(&[][..], |held| &held.pieces))
        };
        extras.hands = [of(near)?, of(far)?];
    } else if variant.drops.is_some() {
        let own = hand(&view.hand)?;
        let enemy = hand(
            view.opponent_hand
                .as_deref()
                .ok_or("the view hides the opponent's hand")?,
        )?;
        extras.hands = match view.perspective {
            Color::White => [own, enemy],
            _ => [enemy, own],
        };
    }
    if variant.drops.is_some() {
        for promoted in view
            .promoted
            .iter()
            .filter(|promoted| variant.table_at(promoted.square) == table)
        {
            extras
                .promoted
                .push((on_its_board(variant, promoted.square), kind_of(&promoted.from)?));
        }
    }
    for (given, checks) in extras.checks.iter_mut().zip(&view.checks) {
        *given = *checks;
    }
    Ok(fen(
        fsf,
        variant,
        &piece_at,
        &extras,
        side(to_move),
        view.en_passant
            .map(|passed| passed.target)
            .filter(|&target| variant.table_at(target) == table)
            .map(|target| on_its_board(variant, target)),
        halfmove,
        ply / 2 + 1,
    ))
}

/// `mv` in UCI notation as the engine writes it.
pub fn uci_move(fsf: &FsfVariant, variant: &Variant, view: &PlayerView, mv: &Move) -> Result<String, String> {
    if mv.is_drop() {
        let kind = mv
            .promotion
            .as_deref()
            .and_then(|id| variant.kind_by_id(id))
            .ok_or_else(|| format!("{mv} drops an unknown piece"))?;
        let to = on_its_board(variant, mv.to);
        return Ok(format!("{}@{to}", fsf.letter(kind).to_ascii_uppercase()));
    }
    if mv.action.as_deref() == Some(PASS_ACTION) {
        // The engine's janggi writes a pass as the general moving to its own square.
        return Ok(format!("{}{}", mv.from, mv.to));
    }
    if mv.action.is_some() {
        return Err(format!("{mv} is an action"));
    }
    let mut text = format!("{}{}", on_its_board(variant, mv.from), on_its_board(variant, mv.to));
    if let Some(target) = &mv.promotion {
        let index = usize::from(mv.from.rank) * usize::from(view.width) + usize::from(mv.from.file);
        let Some(ViewCell::Piece { kind, .. }) = view.cells.get(index) else {
            return Err(format!("no piece on {}", mv.from));
        };
        let mover = variant
            .kind_by_id(kind)
            .ok_or_else(|| format!("unknown piece '{kind}'"))?;
        match fsf.promotion_style(mover) {
            PromotionStyle::Pawn => {
                let target = variant
                    .kind_by_id(target)
                    .ok_or_else(|| format!("unknown piece '{target}'"))?;
                text.push(fsf.letter(target));
            }
            PromotionStyle::Shogi => text.push('+'),
            PromotionStyle::None => return Err(format!("{kind} does not promote")),
        }
    }
    Ok(text)
}

/// The legal move of `view` that the engine writes as `uci`.
pub fn find_move(fsf: &FsfVariant, variant: &Variant, view: &PlayerView, uci: &str) -> Option<Move> {
    view.legal_moves
        .iter()
        .find(|mv| uci_move(fsf, variant, view, mv).is_ok_and(|text| text == uci))
        .cloned()
}
