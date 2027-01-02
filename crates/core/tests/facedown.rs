//! Pieces that start shuffled and face down (`facedown`, cờ úp, roadmap 44).

// Only src/ has to be pure (crates/core/clippy.toml): these tests use threads.
#![allow(clippy::disallowed_methods)]

mod common;

use chess_core::{
    Board, Color, Face, GameState, KindId, Outcome, Piece, PlayerView, Rng, Setup, Square, Variant, VariantDef,
    ViewCell, WinReason, revealed_view, view_for, watched_view,
};
use common::{VARIANT_IDS, build, build_error, custom_def, play, sq, variant_def};

/// A shipped variant with its pieces shuffled and face down.
fn down_def(id: &str) -> VariantDef {
    let mut def = variant_def(id);
    def.facedown = true;
    def.lineups.clear();
    def
}

fn down(id: &str) -> Variant {
    let def = down_def(id);
    chess_core::scatter::scattered(&def, &common::piece_defs(), &common::tile_defs(), 0)
        .unwrap_or_else(|error| panic!("{id} face down: {error}"))
}

fn kind(variant: &Variant, id: &str) -> KindId {
    variant
        .kind_by_id(id)
        .unwrap_or_else(|| panic!("{id} is in the variant"))
}

/// The starting position with what lies under some squares said by hand; the other pieces stay up,
/// so that a test says all that matters.
fn dealt_by_hand(variant: &Variant, under: &[(&str, &str)]) -> GameState {
    let mut board = variant.initial_board();
    for (square, real) in under {
        let square = sq(square);
        let piece = board.get(square).expect("a piece stands there");
        board.set(
            square,
            Some(Piece {
                face: Face::Down(kind(variant, real)),
                ..piece
            }),
        );
    }
    GameState::from_setup(variant, Setup::new(board, Color::White)).expect("the position is playable")
}

fn piece_on(state: &GameState, square: &str) -> Piece {
    state
        .board
        .get(sq(square))
        .unwrap_or_else(|| panic!("a piece stands on {square}"))
}

/// The kinds of the pieces of `color` that lie face down, as `(squares, covers, what they are)`, the
/// last two sorted.
fn dealt(state: &GameState, color: Color) -> (Vec<Square>, Vec<u16>, Vec<u16>) {
    let mine = || {
        state
            .board
            .pieces()
            .filter(move |(_, piece)| piece.color == color && piece.is_down())
    };
    let sorted = |mut kinds: Vec<u16>| {
        kinds.sort_unstable();
        kinds
    };
    (
        mine().map(|(square, _)| square).collect(),
        sorted(mine().map(|(_, piece)| piece.kind.0).collect()),
        sorted(mine().map(|(_, piece)| piece.real().0).collect()),
    )
}

fn pool_of(view: &PlayerView, color: Color) -> Vec<(String, u8)> {
    let known = view.facedown.as_ref().expect("the game has pieces face down");
    known
        .pools
        .iter()
        .find(|pool| pool.color == color)
        .map(|pool| {
            pool.pieces
                .iter()
                .map(|piece| (piece.kind.clone(), piece.count))
                .collect()
        })
        .unwrap_or_default()
}

fn taken_of(view: &PlayerView, color: Color) -> Vec<(String, u8)> {
    let known = view.facedown.as_ref().expect("the game has pieces face down");
    known
        .taken
        .iter()
        .find(|pool| pool.color == color)
        .map(|pool| {
            pool.pieces
                .iter()
                .map(|piece| (piece.kind.clone(), piece.count))
                .collect()
        })
        .unwrap_or_default()
}

fn moves_from(variant: &Variant, state: &GameState, square: &str) -> Vec<String> {
    let mut found: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(square))
        .map(ToString::to_string)
        .collect();
    found.sort();
    found
}

#[test]
fn every_side_gets_its_own_pieces_shuffled_on_its_squares() {
    for id in ["standard", "xiangqi", "shogi", "janggi", "makruk", "chu-shogi"] {
        let variant = down(id);
        let state = GameState::dealt(&variant, 7);
        assert_eq!(
            state,
            GameState::dealt(&variant, 7),
            "{id}: the same seed deals the same"
        );
        let mut shuffled = false;
        for color in [Color::White, Color::Black] {
            let (squares, covers, real) = dealt(&state, color);
            assert!(squares.len() >= 8, "{id}: {color} has {} pieces down", squares.len());
            assert_eq!(covers, real, "{id}: {color} has the pieces it starts with");
            shuffled |= squares.iter().any(|&square| {
                let piece = state.board.get(square).expect("it stands there");
                piece.kind != piece.real()
            });
        }
        assert!(shuffled, "{id}: the pieces are shuffled");
        assert_ne!(
            state.board,
            GameState::dealt(&variant, 8).board,
            "{id}: another seed deals another game"
        );
        // Royal pieces are for everybody to see, on their squares.
        for (square, piece) in state.board.pieces() {
            if variant.kind(piece.kind).royal {
                assert!(!piece.is_down(), "{id}: the king on {square} lies face up");
            }
        }
    }
}

#[test]
fn nothing_is_dealt_in_other_games() {
    for id in ["standard", "xiangqi", "fog"] {
        let variant = common::variant(id);
        assert_eq!(GameState::dealt(&variant, 5), GameState::new(&variant), "{id}");
        assert!(
            view_for(&variant, &GameState::new(&variant), Color::White)
                .facedown
                .is_none()
        );
    }
}

#[test]
fn a_piece_moves_like_its_square_and_then_shows_what_it_is() {
    let variant = down("standard");
    let mut state = dealt_by_hand(&variant, &[("b1", "queen"), ("a2", "rook"), ("d8", "knight")]);
    assert_eq!(moves_from(&variant, &state, "b1"), ["b1a3", "b1c3"]);
    assert_eq!(moves_from(&variant, &state, "a2"), ["a2a3", "a2a4"]);

    play(&variant, &mut state, &["b1c3"]);
    let queen = kind(&variant, "queen");
    assert_eq!(state.history.last().expect("a move was made").turned_up, Some(queen));
    assert_eq!(piece_on(&state, "c3").kind, queen);
    assert!(!piece_on(&state, "c3").is_down());

    play(&variant, &mut state, &["a7a6"]);
    assert!(
        moves_from(&variant, &state, "c3").contains(&"c3f6".to_string()),
        "it moves like a queen now"
    );
    // The piece on the queen's square moves like a queen until then.
    play(&variant, &mut state, &["a2a4", "d7d6", "c3c4"]);
    assert_eq!(moves_from(&variant, &state, "d8"), ["d8d7"]);
    play(&variant, &mut state, &["d8d7"]);
    assert_eq!(piece_on(&state, "d7").kind, kind(&variant, "knight"));
    assert_eq!(
        state.history[..]
            .iter()
            .filter(|event| event.turned_up.is_some())
            .count(),
        3,
        "a piece is turned up once"
    );
}

#[test]
fn a_turned_up_guard_leaves_the_palace_and_the_general_does_not() {
    let variant = down("xiangqi");
    let mut state = dealt_by_hand(
        &variant,
        &[
            ("a1", "advisor"),
            ("b1", "elephant"),
            ("d1", "chariot"),
            ("a4", "elephant"),
        ],
    );
    // Under its cover the piece on the advisor's square is held in the palace.
    assert_eq!(moves_from(&variant, &state, "d1"), ["d1e2"]);
    play(&variant, &mut state, &["a1a3", "i7i6"]);
    // An advisor in the corner of the board, with the river ahead.
    assert_eq!(moves_from(&variant, &state, "a3"), ["a3b2", "a3b4"]);
    play(&variant, &mut state, &["a3b2", "i6i5"]);
    // All four ways but the one to c1, where a piece of its own stands.
    assert_eq!(moves_from(&variant, &state, "b2"), ["b2a1", "b2a3", "b2c3"]);

    // An elephant turned up from under a soldier crosses the river.
    play(&variant, &mut state, &["a4a5", "i5i4", "a5c7", "a10a9"]);
    assert_eq!(piece_on(&state, "c7").kind, kind(&variant, "elephant"));
    // The general, always face up, stays home.
    play(&variant, &mut state, &["e1e2", "a9a10", "e2e3", "a10a9"]);
    assert!(!moves_from(&variant, &state, "e3").contains(&"e3e4".to_string()));
}

#[test]
fn only_who_takes_a_piece_face_down_learns_what_it_was() {
    let variant = down("standard");
    let mut state = dealt_by_hand(
        &variant,
        &[("d1", "bishop"), ("e2", "queen"), ("d7", "rook"), ("a8", "pawn")],
    );
    play(&variant, &mut state, &["e2e4", "d7d5"]);
    // Both are turned up: the queen on e4 takes the rook on d5, in sight of both.
    play(&variant, &mut state, &["e4d5"]);
    assert!(state.history.last().is_some_and(|event| {
        event
            .captured
            .is_some_and(|taken| !taken.fell_face_down() && taken.kind == kind(&variant, "rook"))
    }));
    for color in [Color::White, Color::Black] {
        let view = view_for(&variant, &state, color);
        assert_eq!(pool_of(&view, Color::Black), [("pawn".to_string(), 1)]);
        assert!(taken_of(&view, Color::Black).is_empty(), "everybody saw that rook");
    }

    // The queen takes the piece on the rook's square, a pawn face down.
    play(&variant, &mut state, &["h7h6", "d5b7", "h6h5", "b7a8"]);
    let event = state.history.last().expect("a move was made");
    let taken = event.captured.expect("it took a piece");
    assert!(taken.fell_face_down());
    assert_eq!(taken.kind, kind(&variant, "pawn"), "it dies as what it is");

    let white = view_for(&variant, &state, Color::White);
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(taken_of(&white, Color::Black), [("pawn".to_string(), 1)]);
    assert!(
        pool_of(&white, Color::Black).is_empty(),
        "White knows that nothing is left"
    );
    assert!(taken_of(&black, Color::Black).is_empty(), "Black is not told");
    assert_eq!(
        pool_of(&black, Color::Black),
        [("pawn".to_string(), 1)],
        "Black only knows that it was turned up nowhere"
    );
    for side in [Color::White, Color::Black] {
        let watcher = watched_view(&variant, &state, side, false);
        assert!(taken_of(&watcher, Color::Black).is_empty(), "nor is anybody else");
        assert_eq!(pool_of(&watcher, Color::Black), [("pawn".to_string(), 1)]);
    }
    // What still lies there is told as the piece it moves like.
    assert_eq!(
        white.facedown.as_ref().map(|known| known.squares.clone()),
        Some(vec![sq("d1")])
    );
    assert!(white.facedown.is_some_and(|known| known.real.is_empty()));
    assert!(matches!(common::cell(&black, "d1"), ViewCell::Piece { kind, .. } if kind == "queen"));
}

#[test]
fn the_end_of_the_game_turns_everything_up() {
    let variant = down("standard");
    let mut state = GameState::dealt(&variant, 3);
    let running = view_for(&variant, &state, Color::White);
    assert!(running.facedown.is_some_and(|known| known.real.is_empty()));
    state.resign(&variant, Color::White).expect("a player may resign");
    let over = view_for(&variant, &state, Color::White);
    let known = over.facedown.expect("it is a game of pieces face down");
    let real: Vec<String> = known
        .squares
        .iter()
        .map(|&square| {
            let piece = state.board.get(square).expect("it stands there");
            variant.kind(piece.real()).id.clone()
        })
        .collect();
    assert!(!real.is_empty());
    assert_eq!(known.real, real);
    assert_eq!(
        revealed_view(&variant, &state, Color::Black)
            .facedown
            .map(|known| known.real),
        Some(real)
    );
}

#[test]
fn a_capture_turns_up_the_piece_that_makes_it_and_gives_check() {
    let variant = down("standard");
    let mut state = dealt_by_hand(&variant, &[("g1", "bishop"), ("f7", "knight"), ("g8", "queen")]);
    // The knight's square holds a bishop: on f3, then h5, it looks at the king through f7.
    play(&variant, &mut state, &["g1f3", "f7f6", "e2e4"]);
    assert_eq!(piece_on(&state, "f6").kind, kind(&variant, "knight"));
    play(&variant, &mut state, &["a7a6", "f3h5"]);
    assert!(state.in_check(&variant), "the bishop checks along the open diagonal");
    // The piece on g8 moves like a knight: it cannot come between, so the king has to.
    let answers = state.legal_moves(&variant);
    assert!(answers.iter().all(|answer| {
        let mut next = state.clone();
        next.apply(&variant, answer).expect("the answer is legal");
        next.outcome.is_none()
    }));
    assert!(moves_from(&variant, &state, "g8").is_empty());
}

#[test]
fn castling_and_the_far_rank_turn_pieces_up() {
    let mut def = down_def("standard");
    def.setup = ["r3k2r", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "R3K2R"]
        .map(String::from)
        .to_vec();
    let variant = build(&def);
    let mut state = dealt_by_hand(&variant, &[("h1", "pawn"), ("a1", "queen")]);
    play(&variant, &mut state, &["e1g1"]);
    let rook = piece_on(&state, "f1");
    assert!(!rook.is_down(), "the partner has moved as well");
    assert_eq!(rook.kind, kind(&variant, "pawn"));

    // A pawn that is turned up on the last rank could never move: it promotes there.
    let mut def = down_def("standard");
    def.setup = ["5k2", "1pn4p", "8", "8", "8", "8", "1P5P", "R3K3"]
        .map(String::from)
        .to_vec();
    let variant = build(&def);
    let mut state = dealt_by_hand(&variant, &[("a1", "pawn")]);
    play(&variant, &mut state, &["a1a8"]);
    let event = state.history.last().expect("a move was made");
    assert_eq!(event.turned_up, Some(kind(&variant, "pawn")));
    assert_eq!(event.promoted_to, Some(kind(&variant, "queen")));
    assert_eq!(piece_on(&state, "a8").kind, kind(&variant, "queen"));
}

#[test]
fn a_piece_taken_face_down_goes_to_the_hand_as_what_it_is() {
    let variant = down("crazyhouse");
    let mut state = dealt_by_hand(&variant, &[("d7", "queen"), ("e2", "knight")]);
    play(&variant, &mut state, &["g1f3", "a7a6", "f3e5", "a6a5", "e5d7"]);
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.hand.iter().map(|held| held.kind.as_str()).collect::<Vec<_>>(),
        ["queen"]
    );
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(
        black.opponent_hand.as_deref(),
        Some(&white.hand[..]),
        "a hand is public"
    );
    assert!(taken_of(&white, Color::Black).is_empty(), "so there is no secret left");
    assert!(pool_of(&black, Color::Black).is_empty());
}

#[test]
fn a_position_with_pieces_face_down_has_no_fen() {
    let variant = down("standard");
    let state = GameState::dealt(&variant, 1);
    assert_eq!(state.to_fen(&variant), None);
    let up = GameState::from_fen(&variant, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert!(
        up.expect("FEN names pieces that lie face up")
            .to_fen(&variant)
            .is_some()
    );
}

#[test]
fn what_cannot_be_dealt_is_refused() {
    let mut def = variant_def("checkers");
    def.facedown = true;
    assert!(build_error(&def).contains("needs pieces to shuffle"));
    let mut def = variant_def("janggi");
    def.facedown = true;
    assert!(build_error(&def).contains("[[lineups]]"));
    let variant = common::variant("standard");
    let mut board = variant.initial_board();
    let piece = board.get(sq("b1")).expect("a knight stands there");
    let hidden = Piece {
        face: Face::Down(piece.kind),
        ..piece
    };
    board.set(sq("b1"), Some(hidden));
    assert!(
        GameState::from_setup(&variant, Setup::new(board, Color::White)).is_err(),
        "no piece lies face down in a game without the rule"
    );
}

#[test]
fn ships_and_tanks_are_shuffled_apart() {
    let variant = down("commander-chess");
    for seed in 0..20 {
        let state = GameState::dealt(&variant, seed);
        for (square, piece) in state.board.pieces() {
            let tile = variant.tile_kind(state.board.tile(square));
            for kind in [piece.kind, piece.real()] {
                assert!(
                    tile.lets_in(&variant.kind(kind).tags),
                    "seed {seed}: the {} on {square} may stand there",
                    variant.kind(kind).id
                );
            }
        }
    }
}

/// The swap of what lies under two pieces of one side that both lie face down on `board`.
fn swapped(board: &Board, one: Square, other: Square) -> Board {
    let mut board = board.clone();
    let (first, second) = (
        board.get(one).expect("a piece stands there"),
        board.get(other).expect("a piece stands there"),
    );
    board.set(
        one,
        Some(Piece {
            face: Face::Down(second.real()),
            ..first
        }),
    );
    board.set(
        other,
        Some(Piece {
            face: Face::Down(first.real()),
            ..second
        }),
    );
    board
}

/// Plays a random game twice, the second time with what lies under two pieces of one side swapped.
/// Until one of them is turned up or taken nobody may see a difference; once one is taken, only who
/// took it may. Returns how many positions were compared.
fn compare_two_deals(id: &str, variant: &Variant, seed: u64) -> usize {
    [40, 20, 10, 5, 2]
        .into_iter()
        .map(|known| compare_after(id, variant, seed, known))
        .find(|&compared| compared > 0)
        .unwrap_or(0)
}

/// [`compare_two_deals`] with two pieces that lie face down for `known` moves at least.
fn compare_after(id: &str, variant: &Variant, seed: u64, known: usize) -> usize {
    let start = GameState::dealt(variant, seed);
    let deal = |board: Board| GameState::from_setup(variant, Setup::new(board, Color::White)).expect("it is playable");
    let mut rng = Rng::new(seed);
    // First play on to learn which pieces stay face down for a while.
    let mut state = deal(start.board.clone());
    let mut moves = Vec::new();
    for _ in 0..known {
        if state.outcome.is_some() {
            break;
        }
        let legal = state.legal_moves(variant);
        let choice = legal[rng.index(legal.len())].clone();
        state.apply(variant, &choice).expect("generated moves are legal");
        moves.push(choice);
    }
    let mut pairs = Vec::new();
    for (one, first) in state.board.pieces().filter(|(_, piece)| piece.is_down()) {
        for (other, second) in state.board.pieces().filter(|(_, piece)| piece.is_down()) {
            let still = |square: Square, piece: Piece| {
                start
                    .board
                    .get(square)
                    .is_some_and(|dealt| dealt.is_down() && dealt.real() == piece.real() && dealt.color == piece.color)
            };
            if one != other
                && first.color == second.color
                && first.real() != second.real()
                && variant.kind(first.real()).enter == variant.kind(second.real()).enter
                && still(one, first)
                && still(other, second)
            {
                pairs.push((one, other));
            }
        }
    }
    if pairs.is_empty() {
        return 0;
    }
    let (one, other) = pairs[rng.index(pairs.len())];
    let owner = start.board.get(one).expect("a piece stands there").color;
    let mut a = deal(start.board.clone());
    let mut b = deal(swapped(&start.board, one, other));
    let down = |state: &GameState| {
        state
            .board
            .pieces()
            .filter(|(_, piece)| piece.is_down() && piece.color == owner)
            .count()
    };
    let mut told: Vec<Color> = Vec::new();
    let mut compared = 0;
    for turn in 0..160 {
        for &color in variant.players() {
            if !told.contains(&color) {
                assert_eq!(
                    view_for(variant, &a, color),
                    view_for(variant, &b, color),
                    "{id}, seed {seed}, turn {turn}: {color} sees what lies under {one} and {other}"
                );
            }
        }
        assert_eq!(
            watched_view(variant, &a, Color::White, false),
            watched_view(variant, &b, Color::White, false),
            "{id}, seed {seed}, turn {turn}: a watcher sees what lies under {one} and {other}"
        );
        compared += 1;
        let choice = match moves.get(turn) {
            Some(choice) => choice.clone(),
            None => {
                let legal = a.legal_moves(variant);
                assert_eq!(legal, b.legal_moves(variant), "{id}, seed {seed}, turn {turn}");
                legal[rng.index(legal.len())].clone()
            }
        };
        let (mover, before) = (a.to_move, down(&a));
        a.apply(variant, &choice).expect("generated moves are legal");
        b.apply(variant, &choice)
            .unwrap_or_else(|error| panic!("{id}, seed {seed}, turn {turn}: {choice} gives the deal away: {error}"));
        // The pieces that differ: gone from the board or face up in one of the two games.
        let differ = |state: &GameState| {
            [one, other].iter().all(|&square| {
                state
                    .board
                    .get(square)
                    .is_some_and(|piece| piece.is_down() && piece.color == owner)
            })
        };
        if a.outcome.is_some() || b.outcome.is_some() {
            break;
        }
        if !differ(&a) {
            // Taken face down and gone for good: a secret of the player who took it.
            let event = a.history.last().expect("a move was made");
            let gone = event
                .captured
                .is_some_and(|piece| piece.fell_face_down() && piece.color == owner)
                && event.captured_on.is_some_and(|on| on == one || on == other)
                && event.destroyed.is_empty()
                && before == down(&a) + 1
                && a.hands.iter().flatten().all(|&count| count == 0);
            if !gone || !told.is_empty() {
                break;
            }
            told.push(mover);
        }
    }
    compared
}

#[test]
fn what_lies_under_a_piece_shows_nowhere() {
    let ids: Vec<&str> = VARIANT_IDS
        .into_iter()
        .filter(|id| !["checkers", "checkers-10", "draughts-10"].contains(id))
        .collect();
    std::thread::scope(|scope| {
        for ids in ids.chunks(ids.len().div_ceil(8)) {
            scope.spawn(move || {
                for id in ids {
                    let variant = down(id);
                    let compared: usize = (0..4).map(|seed| compare_two_deals(id, &variant, seed)).sum();
                    assert!(compared > 10, "{id}: only {compared} positions were compared");
                }
            });
        }
    });
}

/// Every piece of the start is accounted for, on the board or among those taken face down, as long as
/// nothing else is taken or born.
fn check_what_everybody_knows(id: &str, variant: &Variant, state: &GameState) {
    let over = state.outcome.is_some();
    for &color in variant.players() {
        let view = view_for(variant, state, color);
        let known = view
            .facedown
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: the view says it"));
        assert_eq!(known.real.is_empty(), !over || known.squares.is_empty(), "{id}");
        for &square in &known.squares {
            let piece = state.board.get(square).expect("a piece in sight stands there");
            assert!(piece.is_down(), "{id}: {square}");
            let index = usize::from(square.rank) * usize::from(view.width) + usize::from(square.file);
            assert!(
                matches!(&view.cells[index], ViewCell::Piece { kind, .. } if *kind == variant.kind(piece.kind).id),
                "{id}: {square} shows its cover"
            );
        }
        for pool in &known.pools {
            let held: usize = pool.pieces.iter().map(|piece| usize::from(piece.count)).sum();
            let lying = state
                .board
                .pieces()
                .filter(|(_, piece)| piece.color == pool.color && piece.is_down())
                .count();
            // Under fog a queen in sight counts as the one it started with, though it may be a pawn
            // that promoted.
            let exact = !(variant.hides() || variant.has_cover()) || over || pool.color == color;
            assert!(
                held >= lying || !exact,
                "{id}: {held} pieces for the {lying} of {} face down",
                pool.color
            );
            assert!(
                held <= variant.dealt_squares(pool.color).len(),
                "{id}: {held} pieces of {}",
                pool.color
            );
        }
    }
}

#[test]
fn random_games_of_every_variant_play_on_face_down() {
    let ids: Vec<&str> = VARIANT_IDS
        .into_iter()
        .filter(|id| !["checkers", "checkers-10", "draughts-10"].contains(id))
        .collect();
    std::thread::scope(|scope| {
        for ids in ids.chunks(ids.len().div_ceil(8)) {
            scope.spawn(move || {
                for id in ids {
                    let variant = down(id);
                    for seed in 0..3 {
                        let mut rng = Rng::new(seed);
                        let mut state = GameState::dealt(&variant, seed);
                        let mut turned = 0;
                        for turn in 0..250 {
                            if state.outcome.is_some() {
                                break;
                            }
                            if turn % 10 == 0 {
                                check_what_everybody_knows(id, &variant, &state);
                            }
                            let legal = state.legal_moves(&variant);
                            let choice = legal[rng.index(legal.len())].clone();
                            state
                                .apply(&variant, &choice)
                                .unwrap_or_else(|error| panic!("{id}, seed {seed}: {choice}: {error}"));
                            turned += usize::from(state.history.last().is_some_and(|event| event.turned_up.is_some()));
                        }
                        check_what_everybody_knows(id, &variant, &state);
                        assert!(turned > 0, "{id}, seed {seed}: pieces are turned up as they move");
                    }
                }
            });
        }
    });
}

#[test]
fn a_king_left_open_by_what_was_turned_up_can_be_taken() {
    // The basilisk's square on d7 holds the rook on e8 fast, and so would a basilisk on d8, as far as
    // anybody knows. What is turned up there is a rook that holds nothing.
    let mut def = custom_def(8, false, &["4r3", "3S2pk", "8", "8", "8", "8", "P7", "4K3"]);
    def.pieces = ["pawn", "knight", "bishop", "rook", "queen", "king", "basilisk"]
        .map(String::from)
        .to_vec();
    def.win = "checkmate".to_string();
    def.facedown = true;
    let variant = build(&def);
    let mut state = dealt_by_hand(&variant, &[("d7", "rook")]);
    assert!(!state.in_check(&variant));
    assert!(!moves_from(&variant, &state, "d7").contains(&"d7d5".to_string()));
    play(&variant, &mut state, &["d7d8"]);
    assert_eq!(state.outcome, None);
    play(&variant, &mut state, &["e8e1"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::RoyalCaptured
        })
    );
}
