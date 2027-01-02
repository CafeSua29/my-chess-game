//! What a bot can rebuild from its own view: a [`GameState`] holding only what the view shows.
//! Squares in the fog are taken to be empty, and enemy pieces whose history the view does not
//! give are taken to have moved. What the enemy copying pieces may borrow is guessed from the
//! last move of the bot itself.

use chess_core::{
    Board, Cargo, Color, Face, GameState, HandPiece, Hands, KindId, LastEnemy, MAX_CARGO, Pending, Piece, PlayerView,
    Setup, Square, Variant, ViewCell,
};

/// A position to think about, rebuilt from a [`PlayerView`]. It is the bot's own model: it never
/// knows more than the view does.
#[derive(Debug, Clone)]
pub struct Position {
    pub state: GameState,
}

/// Why a view cannot be turned into a position the rules engine accepts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PositionError {
    /// A royal piece of this side is not in sight (fog): the engine would end the game at once.
    NoRoyalInSight(Color),
    /// The view does not fit the variant (unknown piece id, wrong size).
    Mismatch(String),
}

impl Position {
    /// The position the view shows, of its own table where two teams play. Fails when a royal piece is
    /// out of sight.
    pub fn from_view(variant: &Variant, view: &PlayerView) -> Result<Position, PositionError> {
        Position::from_view_and_board(variant, view, view_board(variant, view)?)
    }

    /// The position of `view` with `board` in place of the board it shows: that board plus guesses
    /// about the pieces in the fog ([`crate::belief`]). Fails when a royal piece is missing.
    pub fn from_view_and_board(variant: &Variant, view: &PlayerView, board: Board) -> Result<Position, PositionError> {
        let state = Position::whole(variant, view, board)?.at_its_table(variant);
        Ok(Position { state })
    }

    /// The position of `view` with `board`, of both tables where two teams play.
    pub(crate) fn whole(variant: &Variant, view: &PlayerView, mut board: Board) -> Result<GameState, PositionError> {
        let mismatch = |message: String| PositionError::Mismatch(message);
        // With more than two players those who are out have no royal piece any more.
        for &color in variant.players().iter().filter(|color| !view.out.contains(color)) {
            let has_royal = board
                .pieces()
                .any(|(_, piece)| piece.color == color && variant.holds_vital(piece));
            if !has_royal {
                return Err(PositionError::NoRoyalInSight(color));
            }
        }
        if let Some(copying) = &view.copying {
            // The enemy kinds in sight are worked out again from the board by the engine.
            let me = view.perspective;
            let mut mine = board.borrowed(me).clone();
            mine.last_enemy = match &copying.last_enemy {
                Some(kind) => LastEnemy::Kind(
                    variant
                        .kind_by_id(kind)
                        .ok_or_else(|| mismatch(format!("unknown piece '{kind}'")))?,
                ),
                None => LastEnemy::Unseen,
            };
            board.set_borrowed(me, mine);
            // The enemies are assumed to have seen the bot's last move.
            let seen = match view.my_last_landing.and_then(|square| board.get(square)) {
                Some(piece) if piece.color == me => LastEnemy::Kind(piece.kind),
                _ => LastEnemy::NotYet,
            };
            for &enemy in variant.players().iter().filter(|&&color| color != me) {
                let mut theirs = board.borrowed(enemy).clone();
                theirs.last_enemy = seen;
                board.set_borrowed(enemy, theirs);
            }
        }
        let pending = view.continuation.as_ref().map(|continuation| {
            // The pieces of a stack that have moved this turn (roadmap 23).
            let mut spent = [None; MAX_CARGO + 1];
            for (slot, id) in spent.iter_mut().zip(&continuation.spent) {
                *slot = variant.kind_by_id(id);
            }
            Pending {
                square: continuation.square,
                moves_left: continuation.moves_left,
                may_stop: continuation.may_stop,
                chain: continuation.chain,
                any_piece: continuation.any_piece,
                deploy: continuation.deploy,
                spent,
                again: continuation.again,
                duck: continuation.duck,
                spares_royals: continuation.spares_royals,
            }
        });
        let mut hands = Hands::default();
        if variant.teams {
            // Nobody holds anything in secret there.
            for held in &view.hands {
                hands[held.color.index()] = hand_counts(variant, &held.pieces)?;
            }
        } else if variant.drops.is_some() {
            let me = view.perspective.index();
            hands[me] = hand_counts(variant, &view.hand)?;
            // What the opponent holds is unknown under fog: the caller may guess it.
            hands[1 - me] = hand_counts(variant, view.opponent_hand.as_deref().unwrap_or_default())?;
        }
        GameState::from_setup(
            variant,
            Setup {
                en_passant: view.en_passant,
                halfmove_clock: view.halfmove_clock.unwrap_or(0),
                ply: view.ply,
                pending,
                struck: view
                    .continuation
                    .as_ref()
                    .map(|continuation| continuation.struck.clone())
                    .unwrap_or_default(),
                hands,
                // The checks given so far are public where they are counted (roadmap 21).
                checks: <[u8; 2]>::try_from(view.checks.as_slice()).unwrap_or_default(),
                count: view.count,
                // Under fog this is what the bot knows of, like everything else.
                points: <[u32; 2]>::try_from(view.points.as_slice()).unwrap_or_default(),
                passed: view.passed,
                ..Setup::new(board, view.to_move)
            },
        )
        .map_err(|error| mismatch(error.to_string()))
    }
}

/// How many pieces of each kind of `variant` are in `hand`.
fn hand_counts(variant: &Variant, hand: &[HandPiece]) -> Result<Vec<u8>, PositionError> {
    let mut counts = vec![0; variant.kinds().len()];
    for piece in hand {
        let kind = variant
            .kind_by_id(&piece.kind)
            .ok_or_else(|| PositionError::Mismatch(format!("unknown piece '{}' in hand", piece.kind)))?;
        counts[usize::from(kind.0)] = piece.count;
    }
    Ok(counts)
}

/// The pieces and the map `view` shows, with nothing in the fog.
pub fn view_board(variant: &Variant, view: &PlayerView) -> Result<Board, PositionError> {
    let mismatch = |message: String| PositionError::Mismatch(message);
    if (view.width, view.height) != (variant.width, variant.height)
        || view.cells.len() != usize::from(view.width) * usize::from(view.height)
        || view.tiles.len() != view.cells.len()
    {
        return Err(mismatch("the view does not have the variant's size".to_string()));
    }
    let mut board = Board::empty(view.width, view.height);
    board.set_tiles(view.tiles.clone());
    board.set_portal_stop(variant.portal_stop(view.ply));
    for (index, cell) in view.cells.iter().enumerate() {
        let ViewCell::Piece { color, kind, hidden } = cell else {
            continue;
        };
        let kind_id = variant
            .kind_by_id(kind)
            .ok_or_else(|| mismatch(format!("unknown piece '{kind}'")))?;
        let square = square_at(view.width, index);
        // What it goes to a hand as, under drops: told for the bot's own pieces, else worked out.
        let told = || {
            view.promoted
                .iter()
                .find(|promoted| promoted.square == square)
                .and_then(|promoted| variant.kind_by_id(&promoted.from))
                .or_else(|| variant.implied_origin(kind_id))
        };
        let origin = variant.remembers_promotions().then(told).flatten();
        board.set(
            square,
            Some(Piece {
                color: *color,
                kind: kind_id,
                moved: !view.unmoved.contains(&square),
                hidden: *hidden,
                origin,
                cargo: cargo_at(variant, view, square),
                face: face_at(view, square, kind_id),
            }),
        );
    }
    Ok(board)
}

/// Which side of the piece of `kind` on `square` is up. What lies under one that is face down nobody
/// knows: here it is what it moves like, until a bot guesses better ([`crate::facedown`]).
pub(crate) fn face_at(view: &PlayerView, square: Square, kind: KindId) -> Face {
    if crate::facedown::lies(view, square) {
        Face::Down(kind)
    } else {
        Face::Up
    }
}

/// The kinds of the pieces `view` shows on board of the one on `square` (roadmap 23).
pub(crate) fn carried_at(variant: &Variant, view: &PlayerView, square: Square) -> Vec<KindId> {
    view.carried
        .iter()
        .filter(|carried| carried.square == square)
        .flat_map(|carried| &carried.pieces)
        .filter_map(|id| variant.kind_by_id(id))
        .collect()
}

/// [`carried_at`] as the load of a piece.
pub(crate) fn cargo_at(variant: &Variant, view: &PlayerView, square: Square) -> Cargo {
    if view.carried.is_empty() {
        return Cargo::EMPTY;
    }
    Cargo::new(&carried_at(variant, view, square)).unwrap_or(Cargo::EMPTY)
}

/// The value of `piece` with everything on board, in centipawns, royal pieces left out: of what it
/// is, or is taken to be, when it lies face down.
pub(crate) fn army_value(variant: &Variant, piece: Piece) -> u32 {
    piece
        .real_members()
        .map(|kind| variant.kind(kind))
        .filter(|kind| !kind.royal)
        .map(|kind| kind.value)
        .sum()
}

/// The square of cell `index` on a board `width` files wide.
pub(crate) fn square_at(width: u8, index: usize) -> Square {
    let width = usize::from(width);
    // Boards are at most 16x16, so both parts fit in a u8.
    Square {
        file: u8::try_from(index % width).unwrap_or(u8::MAX),
        rank: u8::try_from(index / width).unwrap_or(u8::MAX),
    }
}

/// Zobrist-style key of everything the search cares about: pieces with their flags, the side to
/// move, the pieces in hand, the en passant square, a turn in progress, what copying pieces may borrow and, on maps
/// that change (by events, bombs, broken or left tiles, treasures, switches), the tiles and the
/// time to the next change.
pub fn position_key(variant: &Variant, state: &GameState) -> u64 {
    let mut key = match state.to_move {
        Color::White => 0x51_7C_C1_B7_27_22_0A_95,
        Color::Black => 0x2F_A8_6D_93_1E_C4_5B_07,
        other => mix(0x2F_A8_6D_93_1E_C4_5B_07_u64.wrapping_add(other.index() as u64)),
    };
    for (square, piece) in state.board.pieces() {
        let packed = u64::from(piece.origin.is_some()) << 40
            | (state.board.index(square) as u64) << 24
            | u64::from(piece.kind.0) << 8
            | (piece.color.index() as u64) << 2
            | u64::from(piece.moved) << 1
            | u64::from(piece.hidden);
        key ^= mix(packed.wrapping_add(0xA24B_AED4_963E_E407));
        if piece.is_down() {
            let packed = (state.board.index(square) as u64) << 24 | u64::from(piece.real().0);
            key ^= mix(packed.wrapping_add(0xD807_AA98_A303_0242));
        }
        // Two pieces of one kind on board count twice: the slot is part of the key.
        for (slot, kind) in (1u64..).zip(piece.cargo.iter()) {
            let packed = slot << 48 | (state.board.index(square) as u64) << 24 | u64::from(kind.0);
            key ^= mix(packed.wrapping_add(0x7137_4491_1CF1_5E3D));
        }
    }
    for (side, hand) in (0u64..).zip(&state.hands) {
        for (kind, &count) in (0u64..).zip(hand) {
            if count > 0 {
                key ^= mix((side << 32 | kind << 8 | u64::from(count)).wrapping_add(0x5BE0_CD19_137E_2179));
            }
        }
    }
    for &square in &state.struck {
        key ^= mix((state.board.index(square) as u64).wrapping_add(0x4528_21E6_38D0_1377));
    }
    if let Some(ep) = state.en_passant {
        key ^= mix((state.board.index(ep.target) as u64).wrapping_add(0x3C79_AC49_2BA7_B653));
    }
    if let Some(ep) = state.far_en_passant() {
        key ^= mix((state.board.index(ep.target) as u64).wrapping_add(0x9159_015A_3070_DD17));
    }
    if let Some(pending) = state.pending {
        let packed = u64::from(pending.duck) << 35
            | u64::from(pending.any_piece) << 34
            | u64::from(pending.chain) << 33
            | u64::from(pending.may_stop) << 32
            | (state.board.index(pending.square) as u64) << 8
            | u64::from(pending.moves_left);
        key ^= mix(packed.wrapping_add(0xBB67_AE85_84CA_A73B));
        for (slot, kind) in (1u64..).zip(pending.spent.into_iter().flatten()) {
            key ^= mix((slot << 32 | u64::from(kind.0)).wrapping_add(0x428A_2F98_D728_AE22));
        }
    }
    if state.after_pass() {
        key ^= 0x1F83_D9AB_FB41_BD6B;
    }
    if variant.checks_to_win > 0 {
        let packed = u64::from(state.checks[0]) << 8 | u64::from(state.checks[1]);
        key ^= mix(packed.wrapping_add(0x9E37_79B9_7F4A_7C15));
    }
    if variant.points.is_some() {
        let packed = u64::from(state.points[0]) << 32 | u64::from(state.points[1]);
        key ^= mix(packed.wrapping_add(0x510E_527F_ADE6_82D1));
    }
    if variant.has_copiers() {
        for (side, color) in [Color::White, Color::Black].into_iter().enumerate() {
            let borrowed = state.board.borrowed(color);
            let last = match borrowed.last_enemy {
                LastEnemy::NotYet | LastEnemy::Unseen => 0,
                LastEnemy::Kind(kind) => u64::from(kind.0) + 1,
            };
            key ^= mix(((side as u64) << 32 | last).wrapping_add(0x3C6E_F372_FE94_F82B));
            for kind in &borrowed.enemy_kinds {
                key ^= mix(((side as u64) << 32 | u64::from(kind.0)).wrapping_add(0xA54F_F53A_5F1D_36F1));
            }
        }
    }
    if variant.map_may_change() || variant.has_bombs() {
        for (index, &tile) in state.board.tiles().iter().enumerate() {
            if tile != 0 {
                key ^= mix(((index as u64) << 8 | u64::from(tile)).wrapping_add(0x1F83_D9AB_FB41_BD6B));
            }
        }
    }
    if variant.portals_move() {
        key ^= mix(u64::from(state.board.portal_stop()).wrapping_add(0x9B05_688C_2B3E_6C1F));
    }
    if !variant.events().is_empty() || variant.portals_move() {
        let until = variant
            .next_terrain_change(state.ply)
            .map_or(0, |next| u64::from(next.saturating_sub(state.ply)));
        key ^= mix(until.wrapping_add(0x6A09_E667_F3BC_C909));
    }
    key
}

/// SplitMix64 finalizer.
pub(crate) fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
