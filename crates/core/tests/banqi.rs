//! Banqi, half chess (roadmap 46): the pieces of both sides start covered and shuffled together, a
//! turn may turn one up, and pieces take each other by rank.

mod common;

use chess_core::{
    Board, Color, DrawReason, FLIP_ACTION, Face, GameState, KindId, Move, NOBODY, ObstacleKind, Outcome, Piece, Rng,
    Setup, Square, Variant, ViewCell, WinReason, revealed_view, view_for, watched_view,
};
use common::{build_error, mv, play, sq, variant, variant_def};

const RANKS: [&str; 7] = [
    "general", "advisor", "elephant", "chariot", "horse", "cannon", "soldier",
];

fn kind(variant: &Variant, name: &str) -> KindId {
    variant
        .kind_by_id(&format!("banqi_{name}"))
        .unwrap_or_else(|| panic!("banqi_{name} is in the variant"))
}

/// A position from `(square, colour, piece)`; a piece written with a `?` in front is still covered.
fn position(variant: &Variant, pieces: &[(&str, Color, &str)], to_move: Color) -> GameState {
    let mut board = Board::empty(variant.width, variant.height);
    for &(square, color, name) in pieces {
        let (covered, name) = name.strip_prefix('?').map_or((false, name), |name| (true, name));
        let real = kind(variant, name);
        let piece = if covered {
            Piece {
                face: Face::Down(real),
                ..Piece::new(color, kind(variant, "covered"))
            }
        } else {
            Piece::new(color, real)
        };
        board.set(sq(square), Some(piece));
    }
    GameState::from_setup(variant, Setup::new(board, to_move)).expect("the position is playable")
}

fn allowed(variant: &Variant, state: &GameState, text: &str) -> bool {
    state.legal_moves(variant).contains(&mv(text))
}

#[test]
fn everything_starts_covered_and_shuffled_together() {
    let banqi = variant("banqi");
    let state = GameState::dealt(&banqi, 7);
    assert_eq!(state.board.pieces().count(), 32);
    assert!(state.board.pieces().all(|(_, piece)| piece.is_down()));
    let real = |state: &GameState| -> Vec<(Color, KindId)> {
        state
            .board
            .pieces()
            .map(|(_, piece)| (piece.color, piece.real()))
            .collect()
    };
    let sorted = |state: &GameState| {
        let mut all: Vec<(usize, u16)> = real(state)
            .iter()
            .map(|(color, kind)| (color.index(), kind.0))
            .collect();
        all.sort_unstable();
        all
    };
    let other = GameState::dealt(&banqi, 8);
    assert_eq!(real(&state), real(&GameState::dealt(&banqi, 7)), "the seed decides");
    assert_ne!(real(&state), real(&other));
    assert_eq!(sorted(&state), sorted(&other), "both have the same pieces");
    // Nobody has a move but to turn a piece up, and every one may be.
    let moves = state.legal_moves(&banqi);
    assert_eq!(moves.len(), 32);
    assert!(moves.iter().all(|mv| mv.action.as_deref() == Some(FLIP_ACTION)));
    // The pieces of a side are not kept to its half.
    let mixed = (0..20).any(|seed| {
        let state = GameState::dealt(&banqi, seed);
        state
            .board
            .pieces()
            .any(|(square, piece)| (square.rank < 2) != (piece.color == Color::White))
    });
    assert!(mixed);
}

#[test]
fn the_first_piece_turned_up_is_the_first_players() {
    let banqi = variant("banqi");
    let mut swapped = 0;
    for seed in 0..12 {
        let start = GameState::dealt(&banqi, seed);
        for square in [sq("a1"), sq("h4")] {
            let before = start.board.get(square).expect("a covered piece");
            let mut state = start.clone();
            let event = state
                .apply(&banqi, &Move::action(square, FLIP_ACTION))
                .expect("a covered piece is turned up");
            assert_eq!(event.turned_up, Some(before.real()));
            let shown = state.board.get(square).expect("it stays there");
            assert_eq!(
                (shown.color, shown.kind, shown.face),
                (Color::White, before.real(), Face::Up)
            );
            swapped += usize::from(before.color == Color::Black);
            // The others change owner with it, or keep theirs.
            for (at, piece) in start.board.pieces().filter(|(at, _)| *at != square) {
                let now = state.board.get(at).expect("nothing else moved");
                assert_eq!(now.color == piece.color, before.color == Color::White, "{at}");
                assert_eq!(now.real(), piece.real());
            }
            // From then on nothing changes hands.
            let next = state
                .board
                .pieces()
                .find(|(_, piece)| piece.is_down() && piece.color == Color::White)
                .expect("White has more pieces");
            state
                .apply(&banqi, &Move::action(next.0, FLIP_ACTION))
                .expect("Black may turn up any piece");
            assert_eq!(state.board.get(next.0).map(|piece| piece.color), Some(Color::White));
        }
    }
    assert!(swapped > 0, "some game starts with a piece of the other colour");
}

#[test]
fn pieces_take_by_rank() {
    let banqi = variant("banqi");
    for (attacker, one) in RANKS.iter().enumerate() {
        for (victim, two) in RANKS.iter().enumerate() {
            let state = position(
                &banqi,
                &[
                    ("c2", Color::White, one),
                    ("d2", Color::Black, two),
                    ("h4", Color::Black, "soldier"),
                ],
                Color::White,
            );
            let expected = match (*one, *two) {
                ("general", "soldier") | ("cannon", _) => false,
                ("soldier", "general") => true,
                _ => attacker <= victim,
            };
            assert_eq!(allowed(&banqi, &state, "c2d2"), expected, "{one} takes {two}");
            if !expected {
                let why = state.obstacle(&banqi, sq("c2"), Some(sq("d2"))).map(|found| found.kind);
                assert_eq!(
                    why,
                    (*one != "cannon").then_some(ObstacleKind::NotPrey),
                    "{one} on {two}"
                );
            }
            // One step, along files and ranks only.
            assert!(allowed(&banqi, &state, "c2c3") && !allowed(&banqi, &state, "c2c4"));
            assert!(!allowed(&banqi, &state, "c2d3"));
        }
    }
}

#[test]
fn a_cannon_jumps_over_one_piece_to_take_any_rank() {
    let banqi = variant("banqi");
    let state = position(
        &banqi,
        &[
            ("a2", Color::White, "cannon"),
            ("c2", Color::Black, "?soldier"),
            ("f2", Color::Black, "general"),
            ("h2", Color::Black, "soldier"),
            ("a4", Color::Black, "?advisor"),
            ("a3", Color::White, "horse"),
        ],
        Color::White,
    );
    assert!(
        allowed(&banqi, &state, "a2f2"),
        "a covered piece is a screen like any other"
    );
    assert!(!allowed(&banqi, &state, "a2h2"), "over two pieces");
    assert!(!allowed(&banqi, &state, "a2a4"), "nobody takes a covered piece");
    assert!(allowed(&banqi, &state, "a2b2") && allowed(&banqi, &state, "a2a1"));
    assert!(!allowed(&banqi, &state, "a2c2"));
    let why = |to: &str| state.obstacle(&banqi, sq("a2"), Some(sq(to))).map(|found| found.kind);
    assert_eq!(why("a4"), Some(ObstacleKind::Covered));
}

#[test]
fn a_flip_is_a_whole_turn_and_only_of_a_covered_piece() {
    let banqi = variant("banqi");
    let mut state = position(
        &banqi,
        &[
            ("a1", Color::White, "horse"),
            ("b1", Color::Black, "?soldier"),
            ("c1", Color::Black, "chariot"),
        ],
        Color::White,
    );
    let refused = |state: &GameState, text: &str| {
        let mut state = state.clone();
        let before = state.clone();
        let error = state
            .apply(&banqi, &mv(text))
            .expect_err("not a legal move")
            .to_string();
        assert_eq!(state, before);
        error
    };
    assert!(refused(&state, "a1a1*flip").contains("no covered piece"));
    assert!(refused(&state, "d1d1*flip").contains("no covered piece"));
    assert!(refused(&state, "b1c1*flip").contains("names its square twice"));
    assert!(refused(&state, "a1b1").contains("cannot move there"));
    play(&banqi, &mut state, &["b1b1*flip"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));
    // Colours are settled: a piece is up already.
    assert_eq!(state.board.get(sq("b1")).map(|piece| piece.color), Some(Color::Black));
    let open = common::variant("open");
    let mut chess = GameState::new(&open);
    assert!(chess.apply(&open, &mv("e2e2*flip")).is_err());
}

#[test]
fn a_side_without_pieces_or_moves_loses() {
    let banqi = variant("banqi");
    let mut state = position(
        &banqi,
        &[("a1", Color::White, "soldier"), ("b1", Color::Black, "general")],
        Color::White,
    );
    play(&banqi, &mut state, &["a1b1"]);
    let won = |reason| {
        Some(Outcome::Win {
            winner: Color::White,
            reason,
        })
    };
    assert_eq!(state.outcome, won(WinReason::AllCaptured));
    // A covered piece is still one of its side.
    let mut state = position(
        &banqi,
        &[
            ("a1", Color::White, "soldier"),
            ("b1", Color::Black, "general"),
            ("h4", Color::Black, "?soldier"),
        ],
        Color::White,
    );
    play(&banqi, &mut state, &["a1b1"]);
    assert_eq!(state.outcome, None);
    assert_eq!(state.legal_moves(&banqi), vec![mv("h4h4*flip")]);
    // Shut in: the horse in the corner has nowhere to go.
    let mut state = position(
        &banqi,
        &[
            ("a1", Color::Black, "horse"),
            ("b1", Color::White, "elephant"),
            ("a3", Color::White, "chariot"),
        ],
        Color::White,
    );
    play(&banqi, &mut state, &["a3a2"]);
    assert_eq!(state.outcome, won(WinReason::Stalemate));
}

#[test]
fn forty_quiet_moves_draw() {
    let banqi = variant("banqi");
    assert_eq!(banqi.quiet_limit, 80);
    assert_eq!(banqi.info().quiet_limit, Some(80));
    let start = |clock| {
        let mut board = Board::empty(8, 4);
        for (square, color, name) in [
            ("a1", Color::White, "horse"),
            ("h4", Color::Black, "horse"),
            ("d4", Color::Black, "covered"),
        ] {
            let mut piece = Piece::new(color, kind(&banqi, name));
            if name == "covered" {
                piece.face = Face::Down(kind(&banqi, "soldier"));
            }
            board.set(sq(square), Some(piece));
        }
        let setup = Setup {
            halfmove_clock: clock,
            ..Setup::new(board, Color::White)
        };
        GameState::from_setup(&banqi, setup).expect("playable")
    };
    let mut state = start(79);
    play(&banqi, &mut state, &["a1a2"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::FiftyMoves
        })
    );
    let mut state = start(79);
    play(&banqi, &mut state, &["d4d4*flip"]);
    assert_eq!(
        (state.outcome, state.halfmove_clock),
        (None, 0),
        "turning a piece up starts the count again"
    );
    assert_eq!(variant("standard").quiet_limit, 100);
    assert_eq!(variant("standard").info().quiet_limit, None);
}

/// What a view may not tell: the same game with two covered pieces changed over looks the same.
#[test]
fn what_is_covered_shows_nowhere() {
    let banqi = variant("banqi");
    let mut compared = 0;
    for seed in 0..12 {
        let mut state = GameState::dealt(&banqi, seed);
        let mut rng = Rng::new(seed);
        for _ in 0..60 {
            if state.outcome.is_some() {
                break;
            }
            let covered: Vec<Square> = state
                .board
                .pieces()
                .filter(|(_, piece)| piece.is_down())
                .map(|(square, _)| square)
                .collect();
            // Not before the first piece is up: until then the colours stand for nothing.
            if covered.len() > 1 && covered.len() < 32 {
                let (one, two) = (covered[rng.index(covered.len())], covered[rng.index(covered.len())]);
                let mut other = state.clone();
                other.board.set(one, state.board.get(two));
                other.board.set(two, state.board.get(one));
                for viewer in [Color::White, Color::Black] {
                    assert_eq!(view_for(&banqi, &state, viewer), view_for(&banqi, &other, viewer));
                    for shown in [false, true] {
                        assert_eq!(
                            watched_view(&banqi, &state, viewer, shown),
                            watched_view(&banqi, &other, viewer, shown)
                        );
                    }
                }
                compared += 1;
            }
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&banqi, &state, viewer);
                let known = view.facedown.as_ref().expect("such a game says what is covered");
                assert_eq!(known.squares, covered);
                assert!(known.real.is_empty() && known.taken.is_empty());
                let left: u32 = known
                    .pools
                    .iter()
                    .flat_map(|pool| &pool.pieces)
                    .map(|piece| u32::from(piece.count))
                    .sum();
                assert_eq!(left as usize, covered.len(), "everybody can count what is left");
                for (square, cell) in state.board.squares().zip(&view.cells) {
                    if covered.contains(&square) {
                        assert!(
                            matches!(cell, ViewCell::Piece { color, kind, .. } if *color == NOBODY && kind == "banqi_covered")
                        );
                    }
                }
            }
            let moves = state.legal_moves(&banqi);
            state.apply(&banqi, &moves[rng.index(moves.len())]).expect("legal");
        }
    }
    assert!(compared > 200, "{compared}");
}

#[test]
fn the_end_of_the_game_shows_everything() {
    let banqi = variant("banqi");
    let mut state = GameState::dealt(&banqi, 3);
    play(&banqi, &mut state, &["a1a1*flip"]);
    state.resign(&banqi, Color::White).expect("the game runs");
    for view in [
        view_for(&banqi, &state, Color::Black),
        revealed_view(&banqi, &state, Color::White),
    ] {
        let known = view.facedown.expect("covered pieces");
        assert_eq!(known.real.len(), 31);
        for (square, cell) in state.board.squares().zip(&view.cells) {
            let piece = state.board.get(square).expect("the board is full");
            assert!(matches!(cell, ViewCell::Piece { color, .. } if *color == piece.color));
        }
    }
}

#[test]
fn random_games_come_to_an_end() {
    let banqi = variant("banqi");
    let mut ends = [0usize; 3];
    for seed in 0..60 {
        let mut state = GameState::dealt(&banqi, seed);
        let mut rng = Rng::new(seed ^ 0x5EED);
        while state.outcome.is_none() {
            let moves = state.legal_moves(&banqi);
            assert!(!moves.is_empty());
            for mv in &moves {
                // Every move of the list is a turn of its own: the other side is next.
                let mut next = state.clone();
                next.apply(&banqi, mv).expect("a listed move is legal");
                assert_ne!(next.to_move, state.to_move);
            }
            state.apply(&banqi, &moves[rng.index(moves.len())]).expect("legal");
            assert!(state.ply < 3_000);
        }
        match state.outcome {
            Some(Outcome::Win { winner, .. }) => ends[winner.index()] += 1,
            _ => ends[2] += 1,
        }
    }
    assert!(ends.iter().all(|&count| count > 0), "{ends:?}");
}

#[test]
fn what_does_not_go_with_covered_pieces_is_refused() {
    let refused = |change: fn(&mut chess_core::VariantDef), what: &str| {
        let mut def = variant_def("banqi");
        change(&mut def);
        let error = build_error(&def);
        assert!(error.contains(what), "{what}: {error}");
    };
    refused(|def| def.covered = "banqi_ghost".to_string(), "banqi_ghost");
    refused(|def| def.covered = "banqi_horse".to_string(), "immobile");
    refused(|def| def.facedown = true, "facedown");
    refused(|def| def.atomic = 1, "atomic");
    refused(|def| def.moves_per_turn = 2, "several moves");
    refused(|def| def.pass = true, "pass");
    refused(|def| def.quiet_limit = Some(0), "quiet_limit");
    refused(|def| def.setup[0] = "xaaeerrh".to_string(), "not what covers them");
    refused(|def| def.fog = true, "fog");
    let mut def = variant_def("open");
    def.quiet_limit = Some(10);
    assert!(build_error(&def).contains("quiet_limit"));
    let banqi = variant("banqi");
    assert!(banqi.clone().with_handicap(&[sq("a1")]).is_err());
    assert_eq!(banqi.info().covered, "banqi_covered");
}
