//! Bughouse (roadmap 46): two tables, two teams, and captured pieces that go to the partner.

mod common;

use chess_core::{
    Board, Color, DrawReason, DropDef, GameState, Move, Outcome, Piece, Rng, Setup, Square, Variant, VariantDef,
    WinReason, hands_of, view_for, watched_view,
};
use common::{build, build_error, mv, play, sq, variant, variant_def};

const PLAYERS: [Color; 4] = [Color::White, Color::Black, Color::Red, Color::Blue];

fn held(variant: &Variant, state: &GameState, color: Color, kind: &str) -> u8 {
    let kind = variant.kind_by_id(kind).expect("a chess piece");
    state.hands[color.index()][usize::from(kind.0)]
}

fn position(variant: &Variant, pieces: &[(&str, Color, &str)], to_move: Color) -> GameState {
    let mut board = Board::empty(variant.width, variant.height);
    board.set_tiles(variant.initial_board().tiles().to_vec());
    for &(square, color, kind) in pieces {
        let mut piece = Piece::new(color, variant.kind_by_id(kind).expect("a chess piece"));
        piece.moved = true;
        board.set(sq(square), Some(piece));
    }
    GameState::from_setup(variant, Setup::new(board, to_move)).expect("the position is playable")
}

const KINGS: [(&str, Color, &str); 4] = [
    ("e1", Color::White, "king"),
    ("o8", Color::Black, "king"),
    ("o1", Color::Red, "king"),
    ("e8", Color::Blue, "king"),
];

fn with_kings(more: &[(&'static str, Color, &'static str)]) -> Vec<(&'static str, Color, &'static str)> {
    KINGS.into_iter().chain(more.iter().copied()).collect()
}

#[test]
fn four_players_sit_at_two_tables() {
    let bughouse = variant("bughouse");
    let state = GameState::new(&bughouse);
    let rank = |rank: u8| -> String {
        (0..bughouse.width)
            .map(|file| match state.board.get(Square { file, rank }) {
                Some(piece) => bughouse.kind(piece.kind).symbol,
                None => '.',
            })
            .collect()
    };
    for home in [0, 7] {
        assert_eq!(rank(home), "RNBQKBNR..RNBQKBNR");
    }
    let owner = |square: &str| state.board.get(sq(square)).map(|piece| piece.color);
    assert_eq!(owner("e1"), Some(Color::White));
    assert_eq!(owner("e8"), Some(Color::Blue));
    assert_eq!(owner("o1"), Some(Color::Red));
    assert_eq!(owner("o8"), Some(Color::Black));
    for color in PLAYERS {
        let partner = bughouse.partner(color).expect("two teams");
        let rival = bughouse.rival(color).expect("two teams");
        assert_eq!(bughouse.partner(partner), Some(color));
        assert_eq!(bughouse.rival(rival), Some(color));
        assert!(bughouse.same_side(color, partner) && !bughouse.same_side(color, rival));
        assert_eq!(bughouse.table(color), bughouse.table(rival));
        assert_ne!(bughouse.table(color), bughouse.table(partner));
        // The turns go from one side to the other.
        assert!(!bughouse.same_side(color, bughouse.next_player(color)));
    }
    assert_eq!(bughouse.partner(Color::White), Some(Color::Red));
    assert_eq!(
        bughouse.info().partners,
        vec![Color::Red, Color::Blue, Color::White, Color::Black]
    );
    let crazyhouse = variant("crazyhouse");
    assert_eq!(
        (crazyhouse.partner(Color::White), crazyhouse.rival(Color::White)),
        (None, None)
    );
    assert!(crazyhouse.info().partners.is_empty());
}

#[test]
fn what_is_taken_goes_to_the_partner() {
    let bughouse = variant("bughouse");
    let mut state = GameState::new(&bughouse);
    play(&bughouse, &mut state, &["e2e4", "n7n5", "k2k3", "d7d5", "e4d5"]);
    assert_eq!(held(&bughouse, &state, Color::Red, "pawn"), 1);
    assert_eq!(
        state.hands.iter().flatten().map(|&count| u32::from(count)).sum::<u32>(),
        1
    );
    // Everybody sees every hand.
    for viewer in PLAYERS {
        let view = view_for(&bughouse, &state, viewer);
        assert_eq!(view.hands.len(), 4);
        let hand = |color: Color| {
            &view
                .hands
                .iter()
                .find(|hand| hand.color == color)
                .expect("all four")
                .pieces
        };
        assert_eq!(hand(Color::Red).len(), 1);
        assert!(hand(Color::White).is_empty());
        assert_eq!(&view.hand, hand(viewer));
        assert_eq!(view.opponent_hand, None);
    }
    assert_eq!(watched_view(&bughouse, &state, Color::White, false).hands.len(), 4);
    // Red drops it on its own board only, not on the first or the last rank.
    play(&bughouse, &mut state, &["k7k6"]);
    assert_eq!(state.to_move, Color::Red);
    let drops: Vec<Square> = state
        .legal_moves(&bughouse)
        .iter()
        .filter(|mv| mv.is_drop())
        .map(|mv| mv.to)
        .collect();
    assert!(!drops.is_empty());
    assert!(
        drops
            .iter()
            .all(|square| square.file >= 10 && (1..7).contains(&square.rank)),
        "{drops:?}"
    );
    let refused = |text: &str| {
        state
            .clone()
            .apply(&bughouse, &mv(text))
            .expect_err("not allowed")
            .to_string()
    };
    assert!(refused("e4e4=pawn*drop").contains("other board"));
    assert!(refused("m5m5=knight*drop").contains("no knight in hand"));
    play(&bughouse, &mut state, &["m5m5=pawn*drop"]);
    assert_eq!(held(&bughouse, &state, Color::Red, "pawn"), 0);
    assert_eq!(state.board.get(sq("m5")).map(|piece| piece.color), Some(Color::Red));
}

#[test]
fn a_promoted_pawn_goes_over_as_a_pawn() {
    let bughouse = variant("bughouse");
    let mut state = position(
        &bughouse,
        &with_kings(&[
            ("a7", Color::White, "pawn"),
            ("h8", Color::Blue, "rook"),
            ("k2", Color::Red, "pawn"),
            ("k7", Color::Black, "pawn"),
        ]),
        Color::White,
    );
    play(
        &bughouse,
        &mut state,
        &["a7a8=queen", "k7k6", "k2k3", "e8d7", "a8h8", "k6k5", "k3k4", "d7e7"],
    );
    assert_eq!(held(&bughouse, &state, Color::Red, "rook"), 1);
    // Blue's king takes the promoted queen: its partner Black gets a pawn.
    play(&bughouse, &mut state, &["h8e8", "o8n8", "o1n1", "e7e8"]);
    assert_eq!(held(&bughouse, &state, Color::Black, "pawn"), 1);
    assert_eq!(held(&bughouse, &state, Color::Black, "queen"), 0);
}

#[test]
fn en_passant_waits_for_the_other_table() {
    let bughouse = variant("bughouse");
    let start = position(
        &bughouse,
        &with_kings(&[
            ("d2", Color::White, "pawn"),
            ("e4", Color::Blue, "pawn"),
            ("k7", Color::Black, "pawn"),
            ("l5", Color::Red, "pawn"),
        ]),
        Color::White,
    );
    let mut state = start.clone();
    // Both tables advance a pawn two squares, one after the other.
    let double = |state: &mut GameState, text: &str| {
        // The hand-made pawns count as moved: put them back on their first step.
        let from = mv(text).from;
        let mut piece = state.board.get(from).expect("a pawn");
        piece.moved = false;
        state.board.set(from, Some(piece));
        state.apply(&bughouse, &mv(text)).expect("two squares");
    };
    double(&mut state, "d2d4");
    double(&mut state, "k7k5");
    assert!(
        state.legal_moves(&bughouse).contains(&mv("l5k6")),
        "Red takes en passant at its table"
    );
    let mut taken = state.clone();
    play(&bughouse, &mut taken, &["l5k6"]);
    assert_eq!(taken.board.get(sq("k5")), None);
    assert_eq!(held(&bughouse, &taken, Color::White, "pawn"), 1);
    // Blue still may, whatever happened at the other table.
    for reply in ["l5k6", "o1o2"] {
        let mut next = state.clone();
        play(&bughouse, &mut next, &[reply]);
        assert_eq!(next.to_move, Color::Blue);
        assert!(next.legal_moves(&bughouse).contains(&mv("e4d3")));
        play(&bughouse, &mut next, &["e4d3"]);
        assert_eq!(next.board.get(sq("d4")), None);
        assert_eq!(held(&bughouse, &next, Color::Black, "pawn"), 1);
    }
    // One turn later it is too late, at both tables.
    let mut late = state;
    play(&bughouse, &mut late, &["o1o2", "e8e7", "e1f1", "o8o7"]);
    assert!(!late.legal_moves(&bughouse).contains(&mv("l5k6")));
    play(&bughouse, &mut late, &["o2o1"]);
    assert!(!late.legal_moves(&bughouse).contains(&mv("e4d3")));
}

#[test]
fn the_first_king_taken_ends_the_game_for_both_teams() {
    let bughouse = variant("bughouse");
    let mut state = position(
        &bughouse,
        &with_kings(&[("k5", Color::Red, "rook"), ("k8", Color::Red, "rook")]),
        Color::Red,
    );
    // There is no check: the king is simply taken.
    let event = state.apply(&bughouse, &mv("k8o8")).expect("the way is free");
    assert!(event.captured.is_some());
    let win = |winner, reason| Some(Outcome::Win { winner, reason });
    assert_eq!(state.outcome, win(Color::Red, WinReason::RoyalCaptured));
    // Giving up, or running out of time, loses for the partner too.
    for color in PLAYERS {
        let rival = bughouse.rival(color).expect("two teams");
        let mut state = GameState::new(&bughouse);
        state.resign(&bughouse, color).expect("the game runs");
        assert_eq!(state.outcome, win(rival, WinReason::Resignation));
        assert_eq!(state.board, bughouse.initial_board(), "nobody's pieces leave the board");
        let mut state = GameState::new(&bughouse);
        state.time_out(&bughouse, color).expect("the game runs");
        assert_eq!(state.outcome, win(rival, WinReason::Timeout));
    }
}

#[test]
fn a_player_without_a_move_waits_for_their_partner() {
    let bughouse = variant("bughouse");
    // Blue's king is walled in by pawns that all stand in each other's way, down to the last rank.
    let mut pieces = vec![
        ("e1", Color::White, "king"),
        ("o8", Color::Black, "king"),
        ("o1", Color::Red, "king"),
        ("a8", Color::Blue, "king"),
        ("b8", Color::Blue, "pawn"),
        ("k5", Color::Black, "pawn"),
        ("l4", Color::Red, "pawn"),
    ];
    pieces.extend(
        [
            "a1", "a2", "a3", "a4", "a5", "a6", "a7", "b1", "b2", "b3", "b4", "b5", "b6", "b7",
        ]
        .map(|square| (square, Color::Blue, "pawn")),
    );
    let mut state = position(&bughouse, &pieces, Color::Black);
    play(&bughouse, &mut state, &["o8n8"]);
    // Red takes a pawn; it goes to White, not to Blue, who is passed over.
    play(&bughouse, &mut state, &["l4k5"]);
    assert_eq!((state.to_move, state.outcome), (Color::White, None));
    assert_eq!(held(&bughouse, &state, Color::White, "pawn"), 1);
    // Once Black has taken something for Blue, Blue moves again.
    play(&bughouse, &mut state, &["e1e2", "n8m8", "k5k6"]);
    assert_eq!(state.to_move, Color::White);
    play(&bughouse, &mut state, &["e2e1", "m8l7", "o1o2"]);
    assert_eq!(state.to_move, Color::White);
    play(&bughouse, &mut state, &["e1e2", "l7k6", "o2o1"]);
    assert_eq!(state.to_move, Color::Blue);
    let moves = state.legal_moves(&bughouse);
    assert!(!moves.is_empty() && moves.iter().all(Move::is_drop));
}

/// Every table on its own is a game of two with drops: the moves are the same.
#[test]
fn every_table_plays_like_a_game_of_two() {
    let bughouse = variant("bughouse");
    let mut def: VariantDef = variant_def("open");
    def.drops = Some(DropDef {
        not_first_rank: vec!["pawn".to_string()],
        ..DropDef::default()
    });
    def.pieces = variant_def("bughouse").pieces;
    let single = build(&def);
    let mut compared = 0;
    for seed in 0..10 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&bughouse);
        while state.outcome.is_none() && state.ply < 160 {
            let color = state.to_move;
            let shift = 10 * bughouse.table(color);
            let below = matches!(color, Color::White | Color::Red);
            let as_white = |owner: Color| {
                if matches!(owner, Color::White | Color::Red) {
                    Color::White
                } else {
                    Color::Black
                }
            };
            let mut board = Board::empty(8, 8);
            for (square, piece) in state.board.pieces() {
                if bughouse.table_at(square) == bughouse.table(color) {
                    let at = Square::new(square.file - shift, square.rank);
                    board.set(
                        at,
                        Some(Piece {
                            color: as_white(piece.color),
                            ..piece
                        }),
                    );
                }
            }
            let mut hands = [Vec::new(), Vec::new()];
            hands[usize::from(!below)] = state.hands[color.index()].clone();
            let en_passant = state.en_passant.map(|ep| chess_core::EnPassant {
                target: Square::new(ep.target.file - shift, ep.target.rank),
                victim: Square::new(ep.victim.file - shift, ep.victim.rank),
            });
            let alone = GameState::from_setup(
                &single,
                Setup {
                    hands: hands_of(hands),
                    en_passant,
                    ..Setup::new(board, as_white(color))
                },
            )
            .expect("one table is a game of two");
            let sorted = |mut moves: Vec<String>| {
                moves.sort_unstable();
                moves
            };
            let moved = |mv: &Move| {
                let mut mv = mv.clone();
                mv.from.file += shift;
                mv.to.file += shift;
                mv.to_string()
            };
            let moves = state.legal_moves(&bughouse);
            assert_eq!(
                sorted(moves.iter().map(Move::to_string).collect()),
                sorted(alone.legal_moves(&single).iter().map(moved).collect()),
                "seed {seed}, ply {}",
                state.ply
            );
            compared += 1;
            state.apply(&bughouse, &moves[rng.index(moves.len())]).expect("legal");
        }
    }
    assert!(compared > 800, "{compared}");
}

#[test]
fn random_games_come_to_an_end_and_lose_no_piece() {
    let bughouse = variant("bughouse");
    let mut winners = [0usize; 5];
    for seed in 0..40 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&bughouse);
        while state.outcome.is_none() {
            let moves = state.legal_moves(&bughouse);
            assert!(!moves.is_empty());
            state.apply(&bughouse, &moves[rng.index(moves.len())]).expect("legal");
            let held: u32 = state.hands.iter().flatten().map(|&count| u32::from(count)).sum();
            let there = u32::try_from(state.board.pieces().count()).expect("few");
            assert_eq!(
                held + there,
                if state.outcome.is_some() && held + there == 63 {
                    63
                } else {
                    64
                }
            );
        }
        match state.outcome {
            Some(Outcome::Win { winner, .. }) => winners[winner.index()] += 1,
            Some(Outcome::Draw { reason }) => {
                assert!(matches!(reason, DrawReason::MoveLimit | DrawReason::Repetition));
                winners[4] += 1;
            }
            None => unreachable!("the loop ends with the game"),
        }
    }
    assert!(winners[..4].iter().sum::<usize>() > 20, "{winners:?}");
}

#[test]
fn what_does_not_go_with_two_tables_is_refused() {
    let refused = |change: fn(&mut VariantDef), what: &str| {
        let mut def = variant_def("bughouse");
        change(&mut def);
        let error = build_error(&def);
        assert!(error.contains(what), "{what}: {error}");
    };
    refused(|def| def.players = None, "four players");
    refused(|def| def.drops = None, "[drops]");
    refused(|def| def.win = "checkmate".to_string(), "capture_royal");
    refused(|def| def.fog = true, "fog");
    refused(|def| def.atomic = 1, "atomic");
    refused(|def| def.tables = 3, "one or two");
    refused(|def| def.map.clear(), "two files between");
    refused(|def| def.pieces.push("camel".to_string()), "camel");
    let mut def = variant_def("crazyhouse");
    def.tables = 2;
    assert!(build_error(&def).contains("four players"));
    // Four players on one board still have no drops.
    let mut def = variant_def("bughouse");
    def.tables = 0;
    assert!(build_error(&def).contains("width"));
}

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR[]|rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR[] \
                     w KQkq|KQkq -|- 0 1";

/// Roadmap 48: a FEN tells the position of both tables.
#[test]
fn fen_describes_both_tables() {
    let bughouse = variant("bughouse");
    let start = GameState::new(&bughouse);
    assert_eq!(start.to_fen(&bughouse).as_deref(), Some(START));
    let read = GameState::from_fen(&bughouse, START).expect("its own FEN");
    assert_eq!(read.board, start.board);
    assert_eq!(read.legal_moves(&bughouse), start.legal_moves(&bughouse));

    // An en passant square at each table, a piece in hand, a king that moved.
    let mut state = start;
    play(
        &bughouse,
        &mut state,
        &["e2e4", "n7n5", "o2o3", "d7d5", "e4d5", "k7k6", "o1o2", "h7h6"],
    );
    play(&bughouse, &mut state, &["a2a4", "n5n4"]);
    play(&bughouse, &mut state, &["m2m4"]);
    let fen = state.to_fen(&bughouse).expect("two tables");
    assert_eq!(
        fen,
        "rnbqkbnr/ppp1ppp1/7p/3P4/P7/8/1PPP1PPP/RNBQKBNR[]|rnbqkbnr/1pp1pppp/p7/8/2Pp4/4P3/PP1PKPPP/RNBQ1BNR[P] \
         u KQkq|kq a3|m3 0 3"
    );
    let mut read = GameState::from_fen(&bughouse, &fen).expect("its own FEN");
    assert_eq!(read.to_fen(&bughouse), Some(fen));
    assert_eq!((read.to_move, read.ply), (state.to_move, state.ply));
    play(&bughouse, &mut read, &["h6h5", "b2b3"]);
    // Black takes in passing what Red pushed two turns ago.
    let event = read
        .apply(&bughouse, &mv("n4m3"))
        .expect("en passant at the other table");
    assert!(event.captured.is_some());
    assert_eq!(held(&bughouse, &read, Color::Blue, "pawn"), 1);
}

#[test]
fn games_at_two_tables_go_through_fen_unchanged() {
    let bughouse = variant("bughouse");
    for seed in 0..12 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&bughouse);
        for _ in 0..90 {
            let legal = state.legal_moves(&bughouse);
            if state.outcome.is_some() || legal.is_empty() {
                break;
            }
            let fen = state.to_fen(&bughouse).expect("two tables");
            let read = GameState::from_fen(&bughouse, &fen).unwrap_or_else(|error| panic!("{fen}: {error}"));
            assert_eq!(read.to_fen(&bughouse).as_ref(), Some(&fen));
            assert_eq!(read.legal_moves(&bughouse), legal, "{fen}");
            assert_eq!(read.hands, state.hands, "{fen}");
            state
                .apply(&bughouse, &legal[rng.index(legal.len())])
                .expect("a legal move");
        }
    }
}

#[test]
fn a_fen_of_two_tables_that_makes_no_sense_is_refused() {
    let bughouse = variant("bughouse");
    let board = "4k3/8/8/8/8/8/8/4K3[]";
    let refused = |fen: String, why: &str| {
        let error = GameState::from_fen(&bughouse, &fen)
            .expect_err("it makes no sense")
            .to_string();
        assert!(error.contains(why), "{fen}: {error}");
    };
    assert!(GameState::from_fen(&bughouse, &format!("{board}|{board}")).is_ok());
    refused(board.to_string(), "a part for each table");
    refused(format!("{board}|{board}|{board}"), "a part for each table");
    refused(format!("{board}|4k3/8/8/8/8/8/8/8[]"), "Red has no royal piece");
    refused(format!("{board}|4k3/8/8/8/8/8/4K3[]"), "table 2 has 7 rows");
    refused(format!("{board}|4k3/9/8/8/8/8/8/4K3[]"), "table 2, row");
    refused(format!("{board}|4k3/8/8/8/8/8/8/4K3[K]"), "'K' cannot be in hand");
    refused(format!("{board}|{board} x"), "must be w, b, r or u");
    refused(format!("{board}|{board} w KQ"), "a part for each table");
    refused(format!("{board}|{board} w X|- "), "letters from KQkq");
    refused(format!("{board}|{board} w -|- e3|-"), "no pawn has just passed e3");
    // One table is one board.
    let standard = variant("standard");
    assert!(GameState::from_fen(&standard, START).is_err());
}
