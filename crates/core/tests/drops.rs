//! Roadmap 22: captured pieces dropped again (`[drops]`): crazyhouse and shogi, with the proofs
//! that nothing about a hand leaks through the fog. The perft numbers are those of
//! Fairy-Stockfish for the same positions.

mod common;

use chess_core::{
    Color, DrawReason, DropDef, GameState, HandPiece, Move, Outcome, Promoted, Rng, Setup, Variant, VariantDef,
    ViewCell, WinReason, hands_of, perft, view_for, visible_squares,
};
use common::{build, build_error, cell, custom_def, mv, play, sq, variant, variant_def};

/// How many pieces of `kind` `color` holds.
fn held(variant: &Variant, state: &GameState, color: Color, kind: &str) -> u8 {
    let kind = variant.kind_by_id(kind).expect("a piece of the variant");
    state.hands[color.index()][usize::from(kind.0)]
}

fn at(variant: &Variant, state: &GameState, square: &str) -> Option<(Color, String)> {
    state
        .board
        .get(sq(square))
        .map(|piece| (piece.color, variant.kind(piece.kind).id.clone()))
}

fn drops_of(variant: &Variant, state: &GameState) -> Vec<String> {
    state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.is_drop())
        .map(Move::to_string)
        .collect()
}

fn refusal(variant: &Variant, state: &GameState, text: &str) -> String {
    let before = state.clone();
    let mut after = state.clone();
    let error = after.apply(variant, &mv(text)).expect_err("the move is illegal");
    assert_eq!(before, after, "a refused move changes nothing");
    error.to_string()
}

fn fen(variant: &Variant, text: &str) -> GameState {
    GameState::from_fen(variant, text).expect("a valid position")
}

/// A test variant with drops on the pieces of `custom_def`.
fn dropping(fog: bool, setup: &[&str]) -> VariantDef {
    VariantDef {
        drops: Some(DropDef {
            not_first_rank: vec!["pawn".to_string()],
            ..DropDef::default()
        }),
        ..custom_def(8, fog, setup)
    }
}

// --- What goes to a hand, and back ---

#[test]
fn a_captured_piece_can_be_dropped_by_its_captor() {
    let variant = variant("crazyhouse");
    let mut state = GameState::new(&variant);
    assert!(drops_of(&variant, &state).is_empty(), "nothing in hand yet");
    play(&variant, &mut state, &["e2e4", "d7d5", "e4d5"]);
    assert_eq!(held(&variant, &state, Color::White, "pawn"), 1);
    assert_eq!(held(&variant, &state, Color::Black, "pawn"), 0);
    play(&variant, &mut state, &["d8d5", "b1c3", "d5d8"]);
    assert_eq!(held(&variant, &state, Color::Black, "pawn"), 1);
    // White drops its pawn instead of moving; it is White's now.
    let event = state.apply(&variant, &mv("d5d5=pawn*drop")).expect("a legal drop");
    assert_eq!((event.landed, event.captured, event.revealed), (sq("d5"), None, None));
    assert_eq!(at(&variant, &state, "d5"), Some((Color::White, "pawn".to_string())));
    assert_eq!(held(&variant, &state, Color::White, "pawn"), 0);
    assert_eq!(state.to_move, Color::Black);
    // The opponent saw it.
    let view = view_for(&variant, &state, Color::Black);
    assert_eq!(view.opponent_last_move, Some(mv("d5d5=pawn*drop")));
    assert_eq!(
        view.hand,
        [HandPiece {
            kind: "pawn".to_string(),
            count: 1
        }]
    );
    assert_eq!(view.opponent_hand, Some(Vec::new()));
    // A drop is written with the piece it puts down.
    assert_eq!(Move::drop(sq("d5"), "pawn"), mv("d5d5=pawn*drop"));
    assert!(mv("d5d5=pawn*drop").is_drop() && !mv("d1d1*ambush").is_drop());
}

#[test]
fn a_promoted_piece_goes_to_the_hand_as_what_it_was() {
    let variant = variant("crazyhouse");
    let mut state = fen(&variant, "1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    play(&variant, &mut state, &["a7b8=queen"]);
    assert_eq!(held(&variant, &state, Color::White, "rook"), 1);
    let view = view_for(&variant, &state, Color::Black);
    assert_eq!(
        view.promoted,
        [Promoted {
            square: sq("b8"),
            from: "pawn".to_string()
        }],
        "both sides saw it promote"
    );
    let mut state = fen(&variant, "1Q~2k3/8/1r6/8/8/8/8/4K3[r] b - - 0 1");
    assert_eq!(held(&variant, &state, Color::Black, "rook"), 1);
    play(&variant, &mut state, &["b6b8"]);
    assert_eq!(held(&variant, &state, Color::Black, "pawn"), 1);
    assert_eq!(held(&variant, &state, Color::Black, "queen"), 0);
    // Without the mark it is a queen, and stays one.
    let mut state = fen(&variant, "1Q2k3/8/1r6/8/8/8/8/4K3 b - - 0 1");
    play(&variant, &mut state, &["b6b8"]);
    assert_eq!(held(&variant, &state, Color::Black, "queen"), 1);
}

#[test]
fn a_dropped_piece_has_lost_its_castling_but_a_pawn_may_still_advance_two_squares() {
    let variant = variant("crazyhouse");
    let mut state = fen(&variant, "4k3/8/8/8/8/8/8/4K3[RPp] w - - 0 1");
    play(&variant, &mut state, &["h1h1=rook*drop", "e8d8"]);
    assert!(refusal(&variant, &state, "e1g1").contains("cannot move there"));
    play(&variant, &mut state, &["a2a2=pawn*drop", "d8e8", "a2a4"]);
    assert_eq!(state.en_passant.map(|ep| ep.target), Some(sq("a3")));
    play(&variant, &mut state, &["b4b4=pawn*drop"]);
    assert_eq!(state.en_passant, None, "a drop lets the chance go");
}

// --- Where pieces may be dropped ---

#[test]
fn drops_go_to_empty_squares_where_the_piece_can_still_move() {
    let variant = variant("crazyhouse");
    let state = fen(&variant, "4k3/8/8/8/8/8/8/4K3[PN] w - - 0 1");
    let drops = drops_of(&variant, &state);
    // A knight goes on any of the 62 empty squares, a pawn on ranks 2 to 7.
    assert_eq!(drops.iter().filter(|text| text.contains("knight")).count(), 62);
    assert_eq!(drops.iter().filter(|text| text.contains("pawn")).count(), 48);
    assert!(refusal(&variant, &state, "a1a1=pawn*drop").contains("first rank"));
    assert!(refusal(&variant, &state, "a8a8=pawn*drop").contains("never move again"));
    assert!(refusal(&variant, &state, "e1e1=knight*drop").contains("empty squares"));
    assert!(refusal(&variant, &state, "a1a1=rook*drop").contains("no rook in hand"));
    assert!(refusal(&variant, &state, "a1a1=wizard*drop").contains("no wizard in hand"));
    assert!(refusal(&variant, &state, "a1a1*drop").contains("names its square twice"));
    assert!(refusal(&variant, &state, "a1a2=knight*drop").contains("names its square twice"));
    assert!(refusal(&variant, &state, "a9a9=knight*drop").contains("no such square"));
    // Black's first rank is the eighth.
    let state = fen(&variant, "4k3/8/8/8/8/8/8/4K3[p] b - - 0 1");
    assert!(refusal(&variant, &state, "a8a8=pawn*drop").contains("first rank"));
    assert!(refusal(&variant, &state, "a1a1=pawn*drop").contains("never move again"));
    let standard = common::variant("standard");
    assert!(refusal(&standard, &GameState::new(&standard), "e4e4=knight*drop").contains("no drops"));
}

#[test]
fn a_piece_bound_to_a_zone_is_dropped_inside_it() {
    let mut def = variant_def("xiangqi");
    def.drops = Some(DropDef::default());
    let variant = build(&def);
    let mut hands = [vec![0; variant.kinds().len()], Vec::new()];
    let advisor = variant.kind_by_id("advisor").expect("a xiangqi piece");
    hands[0][usize::from(advisor.0)] = 1;
    let state = GameState::from_setup(
        &variant,
        Setup {
            hands: hands_of(hands),
            ..Setup::new(variant.initial_board(), Color::White)
        },
    )
    .expect("a valid position");
    let drops = drops_of(&variant, &state);
    // Two advisors and the general stand in the palace, and the rest of its nine squares are
    // only worth a drop where an advisor can step from.
    assert!(
        !drops.is_empty() && drops.iter().all(|text| "def".contains(&text[..1])),
        "{drops:?}"
    );
    assert!(
        drops
            .iter()
            .all(|text| ["1=", "2=", "3="].iter().any(|rank| text[1..].contains(rank))),
        "{drops:?}"
    );
}

#[test]
fn a_piece_is_not_dropped_into_its_goal_nor_on_a_square_that_does_something() {
    let mut def = dropping(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.tiles = vec!["bomb".to_string(), "treasure".to_string(), "rock".to_string()];
    def.map = ["8", "8", "8", "8", "8", "8", "8", "8"].map(str::to_string).to_vec();
    let symbol = |id: &str| {
        common::tile_defs()
            .iter()
            .find(|tile| tile.id == id)
            .map(|tile| tile.symbol.clone())
            .expect("a shipped tile")
    };
    def.map[4] = format!("{}{}{}5", symbol("bomb"), symbol("treasure"), symbol("rock"));
    def.zones = vec![chess_core::ZoneDef {
        id: "target".to_string(),
        squares: vec!["h8".to_string()],
        shared: false,
    }];
    def.goal = Some(chess_core::GoalDef {
        zone: "target".to_string(),
        pieces: vec!["knight".to_string()],
        reply: false,
    });
    let variant = build(&def);
    let mut hands = [vec![0; variant.kinds().len()], Vec::new()];
    for kind in ["knight", "bishop"] {
        hands[0][usize::from(variant.kind_by_id(kind).expect("a test piece").0)] = 1;
    }
    let state = GameState::from_setup(
        &variant,
        Setup {
            hands: hands_of(hands),
            ..Setup::new(variant.initial_board(), Color::White)
        },
    )
    .expect("a valid position");
    for square in ["a4", "b4"] {
        assert!(refusal(&variant, &state, &format!("{square}{square}=knight*drop")).contains("do something"));
    }
    assert!(refusal(&variant, &state, "c4c4=knight*drop").contains("cannot stand"));
    assert!(refusal(&variant, &state, "h8h8=knight*drop").contains("goal"));
    play(&variant, &mut state.clone(), &["h8h8=bishop*drop"]);
}

// --- Check ---

#[test]
fn a_drop_can_block_a_check_and_give_mate() {
    let variant = variant("crazyhouse");
    let mut state = fen(&variant, "4k3/8/8/8/8/8/3P1P2/q3K2R[N] w - - 0 1");
    assert!(state.in_check(&variant));
    let drops = drops_of(&variant, &state);
    assert_eq!(drops, ["b1b1=knight*drop", "c1c1=knight*drop", "d1d1=knight*drop"]);
    assert!(refusal(&variant, &state, "e5e5=knight*drop").contains("in check"));
    play(&variant, &mut state, &["d1d1=knight*drop"]);
    // Dropping the piece that mates is as good as moving it.
    let mut state = fen(&variant, "6k1/5ppp/8/8/8/8/8/4K3[R] w - - 0 1");
    play(&variant, &mut state, &["e8e8=rook*drop"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Checkmate
        })
    );
    // With a piece to put in between, the same check is not mate.
    let mut state = fen(&variant, "6k1/5ppp/8/8/8/8/8/4K3[Rb] w - - 0 1");
    play(&variant, &mut state, &["e8e8=rook*drop"]);
    assert_eq!(state.outcome, None);
    assert_eq!(drops_of(&variant, &state), ["f8f8=bishop*drop"]);
}

#[test]
fn crazyhouse_perft_matches_fairy_stockfish() {
    let variant = variant("crazyhouse");
    let start = GameState::new(&variant);
    assert_eq!(perft(&variant, &start, 3), 8902);
    for (position, depth, nodes) in [
        ("2k5/8/8/8/8/8/8/4K3[QRBNPqrbnp] w - - 0 1", 2, 75_353),
        ("2k5/8/8/8/8/8/8/4K3[Qn] w - - 0 1", 3, 88_634),
        (
            "r1bqk2r/pppp1ppp/2n1p3/4P3/1b1Pn3/2NB1N2/PPP2PPP/R1BQK2R[] b KQkq - 0 1",
            3,
            58_057,
        ),
    ] {
        assert_eq!(perft(&variant, &fen(&variant, position), depth), nodes, "{position}");
    }
}

// --- Shogi ---

#[test]
fn shogi_perft_matches_fairy_stockfish() {
    let shogi = variant("shogi");
    assert_eq!(perft(&shogi, &GameState::new(&shogi), 3), 25_470);
    // A famous position with almost everything in it: hands, promotions, both pawn rules.
    let busy = "l6nl/5T1gk/2np1S3/p1p4Pp/3P2Sp1/1PPb2P1P/P5GS1/R8/LN4bKL[GRgsnppppp] b - - 0 1";
    assert_eq!(perft(&shogi, &fen(&shogi, busy), 1), 207);
    assert_eq!(perft(&shogi, &fen(&shogi, busy), 2), 28_684);
    let mini = variant("minishogi");
    assert_eq!(perft(&mini, &GameState::new(&mini), 4), 35_401);
}

#[test]
fn shogi_pawns_do_not_double_up_and_do_not_mate_by_a_drop() {
    let variant = variant("shogi");
    let state = fen(&variant, "4k4/9/9/9/9/9/P8/9/4K4[P] w - - 0 1");
    assert!(refusal(&variant, &state, "a5a5=shogi_pawn*drop").contains("on that file"));
    play(&variant, &mut state.clone(), &["b5b5=shogi_pawn*drop"]);
    // A promoted pawn on the file does not count.
    let state = fen(&variant, "4k4/9/9/9/9/9/T8/9/4K4[P] w - - 0 1");
    play(&variant, &mut state.clone(), &["a5a5=shogi_pawn*drop"]);
    // The king in the corner, its way out shut and the pawn's square guarded: a pawn dropped there
    // would be mate, a gold is allowed to.
    let corner = "7lk/7p1/7G1/9/9/9/9/9/K8";
    let state = fen(&variant, &format!("{corner}[P] w - - 0 1"));
    let mate = "i8i8=shogi_pawn*drop";
    assert!(refusal(&variant, &state, mate).contains("may not give checkmate"));
    assert!(!drops_of(&variant, &state).contains(&mate.to_string()));
    let state = fen(&variant, &format!("{corner}[G] w - - 0 1"));
    let mut after = state.clone();
    play(&variant, &mut after, &["i8i8=gold*drop"]);
    assert!(matches!(
        after.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Checkmate
        })
    ));
    // A pawn that only gives check is fine.
    let state = fen(&variant, "8k/7p1/9/9/9/9/9/9/K8[P] w - - 0 1");
    play(&variant, &mut state.clone(), &[mate]);
}

#[test]
fn a_shogi_piece_must_promote_where_it_could_not_move_any_more() {
    let variant = variant("shogi");
    let state = fen(&variant, "4k4/P1N6/9/9/9/9/9/9/4K4 w - - 0 1");
    let texts: Vec<String> = state.legal_moves(&variant).iter().map(Move::to_string).collect();
    assert!(texts.contains(&"a8a9=tokin".to_string()) && !texts.contains(&"a8a9".to_string()));
    assert!(refusal(&variant, &state, "a8a9").contains("promotion piece is required"));
    // A knight may stay one on the third rank from the end, not on the last two.
    let state = fen(&variant, "4k4/9/9/9/N8/9/9/9/4K4 w - - 0 1");
    play(&variant, &mut state.clone(), &["a5b7"]);
    play(&variant, &mut state.clone(), &["a5b7=gold"]);
    let state = fen(&variant, "4k4/9/9/N8/9/9/9/9/4K4[NLP] w - - 0 1");
    assert!(refusal(&variant, &state, "a6b8").contains("promotion piece is required"));
    for refused in ["b8b8=shogi_knight*drop", "b9b9=lance*drop", "b9b9=shogi_pawn*drop"] {
        assert!(
            refusal(&variant, &state, refused).contains("never move again"),
            "{refused}"
        );
    }
    // A captured promoted knight is a knight again, though it looks like any gold.
    let mut state = fen(&variant, "4k4/9/1r7/9/N8/9/9/9/4K4 w - - 0 1");
    play(&variant, &mut state, &["a5b7=gold", "e9d9", "e1d1", "d9d8", "d1e1"]);
    assert_eq!(held(&variant, &state, Color::White, "shogi_rook"), 1);
    // Black's lance comes down on it.
    let lance = usize::from(variant.kind_by_id("lance").expect("a shogi piece").0);
    state.hands[1][lance] = 1;
    play(&variant, &mut state, &["b9b9=lance*drop", "e1d1", "b9b7"]);
    assert_eq!(held(&variant, &state, Color::Black, "shogi_knight"), 1);
}

#[test]
fn a_position_comes_back_whatever_moved_in_between() {
    // A silver may promote, so its moves start the fifty-move count again, but they can be taken
    // back: the fourth time the same position stands on the board the game is drawn.
    for id in ["shogi", "shogi-lite"] {
        let variant = variant(id);
        let mut state = GameState::new(&variant);
        let shuffle = ["c1d2", "c9d8", "d2c1", "d8c9"];
        play(&variant, &mut state, &shuffle);
        play(&variant, &mut state, &shuffle);
        assert_eq!(state.outcome, None);
        play(&variant, &mut state, &shuffle);
        assert_eq!(
            state.outcome,
            Some(Outcome::Draw {
                reason: DrawReason::Repetition
            }),
            "{id}"
        );
    }
    // The same pieces on the board with other hands are another position.
    let crazyhouse = variant("crazyhouse");
    let mut state = fen(&crazyhouse, "4k3/8/8/8/8/8/8/4K3[NNNNnnnn] w - - 0 1");
    for _ in 0..2 {
        for text in ["a4a4=knight*drop", "e8d8", "e1d1", "d8e8"] {
            if state.outcome.is_none() && state.legal_moves(&crazyhouse).contains(&mv(text)) {
                play(&crazyhouse, &mut state, &[text]);
            }
        }
    }
    assert_eq!(state.outcome, None);
}

// --- Fog ---

#[test]
fn under_fog_pieces_are_dropped_in_sight_only() {
    let variant = build(&dropping(true, &["4k3", "8", "8", "8", "8", "8", "8", "R3K3"]));
    let knight = usize::from(variant.kind_by_id("knight").expect("a test piece").0);
    let mut hands = [vec![0; variant.kinds().len()], vec![0; variant.kinds().len()]];
    hands[0][knight] = 1;
    let state = GameState::from_setup(
        &variant,
        Setup {
            hands: hands_of(hands),
            ..Setup::new(variant.initial_board(), Color::White)
        },
    )
    .expect("a valid position");
    let visible = visible_squares(&variant, &state.board, Color::White);
    let drops = drops_of(&variant, &state);
    let empty_in_sight = state
        .board
        .squares()
        .filter(|&square| visible[state.board.index(square)] && state.board.get(square).is_none())
        .count();
    assert_eq!(drops.len(), empty_in_sight);
    assert!(refusal(&variant, &state, "h8h8=knight*drop").contains("in sight"));
    play(&variant, &mut state.clone(), &["a8a8=knight*drop"]);
}

#[test]
fn the_fog_hides_the_opponents_hand_and_their_drops() {
    let variant = variant("crazyhouse-fog");
    let kinds = variant.kinds().len();
    let index = |id: &str| usize::from(variant.kind_by_id(id).expect("a chess piece").0);
    // White moves nothing but knights and sees at most five ranks.
    let state_with = |black: &[(&str, u8)]| {
        let mut hands = [vec![0; kinds], vec![0; kinds]];
        hands[0][index("pawn")] = 2;
        for (kind, count) in black {
            hands[1][index(kind)] = *count;
        }
        GameState::from_setup(
            &variant,
            Setup {
                hands: hands_of(hands),
                ..Setup::new(variant.initial_board(), Color::White)
            },
        )
        .expect("a valid position")
    };
    let bare = state_with(&[]);
    let rich = state_with(&[("queen", 2), ("knight", 3)]);
    let (first, second) = (
        view_for(&variant, &bare, Color::White),
        view_for(&variant, &rich, Color::White),
    );
    assert_eq!(first, second, "the opponent's hand is nobody else's business");
    assert_eq!(first.opponent_hand, None);
    assert_eq!(
        first.hand,
        [HandPiece {
            kind: "pawn".to_string(),
            count: 2
        }]
    );
    // What Black drops out of sight leaves no trace, and no more do two different drops.
    let after = |reply: &str| {
        let mut state = rich.clone();
        play(&variant, &mut state, &["g1f3", reply]);
        view_for(&variant, &state, Color::White)
    };
    let dropped = after("a6a6=queen*drop");
    assert_eq!(dropped, after("h6h6=knight*drop"));
    assert_eq!(dropped, after("a7a6"));
    assert_eq!(dropped.opponent_last_move, None);
    // In sight it is seen like any piece.
    let seen = after("e5e5=knight*drop");
    assert!(matches!(
        cell(&seen, "e5"),
        ViewCell::Piece {
            color: Color::Black,
            ..
        }
    ));
    // A promotion out of sight is not told either: `promoted` only lists White's own.
    assert!(seen.promoted.is_empty());
}

#[test]
fn once_the_game_is_over_both_hands_are_shown() {
    let variant = variant("crazyhouse-fog");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e4", "d7d5", "e4d5"]);
    assert_eq!(view_for(&variant, &state, Color::Black).opponent_hand, None);
    state.resign(&variant, Color::Black).expect("the game is on");
    assert_eq!(
        view_for(&variant, &state, Color::Black).opponent_hand,
        Some(vec![HandPiece {
            kind: "pawn".to_string(),
            count: 1
        }])
    );
}

#[test]
fn a_drop_on_a_piece_in_ambush_fails_and_shows_it() {
    let mut def = dropping(false, &["4k3", "8", "8", "8", "3r4", "8", "8", "4K3"]);
    def.ambush = Some(chess_core::AmbushRules { max_hidden: 2 });
    let variant = build(&def);
    let knight = usize::from(variant.kind_by_id("knight").expect("a test piece").0);
    let mut hands = [vec![0; variant.kinds().len()], Vec::new()];
    hands[0][knight] = 1;
    let mut state = GameState::from_setup(
        &variant,
        Setup {
            hands: hands_of(hands),
            ..Setup::new(variant.initial_board(), Color::Black)
        },
    )
    .expect("a valid position");
    assert_eq!(
        view_for(&variant, &state, Color::Black).opponent_hand,
        None,
        "a capture by a piece in ambush is not shown, so hands are not either"
    );
    play(&variant, &mut state, &["d4d4*ambush"]);
    // White does not know: the square is offered like any other.
    assert!(drops_of(&variant, &state).contains(&"d4d4=knight*drop".to_string()));
    let event = state.apply(&variant, &mv("d4d4=knight*drop")).expect("it is tried");
    assert_eq!((event.revealed, event.landed), (Some(sq("d4")), sq("d4")));
    assert_eq!(state.hands[0][knight], 1, "the knight stays in hand");
    assert_eq!(state.to_move, Color::Black, "the turn is used up");
    let view = view_for(&variant, &state, Color::White);
    assert!(matches!(
        cell(&view, "d4"),
        ViewCell::Piece {
            color: Color::Black,
            ..
        }
    ));
    assert_eq!(view.collision.map(|collision| collision.blocker), Some(sq("d4")));
    assert_eq!(
        view_for(&variant, &state, Color::Black).opponent_last_move,
        None,
        "nothing was put on the board"
    );
}

#[test]
fn random_fog_games_with_drops_keep_the_secrets() {
    let variant = variant("crazyhouse-fog");
    let (mut dropped, mut unseen) = (0, 0);
    for seed in 0..8 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() {
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, viewer);
                assert_eq!(view.opponent_hand, None);
                assert_eq!(view.opponent_last_move, None);
                // The view does not change with what the opponent holds.
                let mut other = state.clone();
                other.hands[viewer.opposite().index()] = vec![0; variant.kinds().len()];
                assert_eq!(view, view_for(&variant, &other, viewer), "seed {seed}");
                for promoted in &view.promoted {
                    assert_eq!(
                        state.board.get(promoted.square).map(|piece| piece.color),
                        Some(viewer),
                        "only its own"
                    );
                }
                for mv in view.legal_moves.iter().filter(|mv| mv.is_drop()) {
                    assert_eq!(
                        view.cells[state.board.index(mv.to)],
                        ViewCell::Empty,
                        "drops go to squares seen empty"
                    );
                }
            }
            let moves = state.legal_moves(&variant);
            let choice = moves[rng.index(moves.len())].clone();
            let mover = state.to_move;
            let event = state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
            if choice.is_drop() {
                dropped += 1;
                assert_eq!(event.revealed, None, "nothing is concealed in this variant");
                let seen = visible_squares(&variant, &state.board, mover.opposite());
                unseen += usize::from(!seen[state.board.index(choice.to)]);
            }
        }
    }
    assert!(dropped > 100 && unseen > 50, "{dropped} drops, {unseen} out of sight");
}

#[test]
fn every_offered_drop_is_accepted_and_the_pieces_are_never_lost() {
    for (id, total) in [("crazyhouse", 32), ("shogi", 40), ("minishogi", 12)] {
        let variant = variant(id);
        for seed in 0..4 {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            let mut turns = 0;
            while state.outcome.is_none() && turns < 160 {
                turns += 1;
                let moves = state.legal_moves(&variant);
                let choice = moves[rng.index(moves.len())].clone();
                state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("{id} {seed}: {choice} was offered but refused: {error}"));
                let in_hand: u32 = state.hands.iter().flatten().map(|&count| u32::from(count)).sum();
                let on_board = u32::try_from(state.board.pieces().count()).expect("a small board");
                assert_eq!(
                    on_board + in_hand,
                    total,
                    "{id} {seed}: pieces change hands, none vanishes"
                );
            }
        }
    }
}

// --- With the other rules ---

#[test]
fn a_drop_is_one_of_the_moves_of_a_long_turn() {
    let mut def = dropping(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.moves_per_turn = 2;
    let variant = build(&def);
    let knight = usize::from(variant.kind_by_id("knight").expect("a test piece").0);
    let mut hands = [vec![0; variant.kinds().len()], Vec::new()];
    hands[0][knight] = 2;
    let mut state = GameState::from_setup(
        &variant,
        Setup {
            hands: hands_of(hands),
            // The very first turn only has one move.
            ply: 2,
            ..Setup::new(variant.initial_board(), Color::White)
        },
    )
    .expect("a valid position");
    play(&variant, &mut state, &["a1a1=knight*drop"]);
    assert_eq!((state.to_move, state.ply), (Color::White, 2), "one more move to play");
    play(&variant, &mut state, &["b1b1=knight*drop"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 3));
}

#[test]
fn a_forced_capture_comes_before_a_drop() {
    let mut def = dropping(false, &["4k3", "8", "8", "8", "3p4", "4P3", "8", "4K3"]);
    def.forced_capture = true;
    let variant = build(&def);
    let knight = usize::from(variant.kind_by_id("knight").expect("a test piece").0);
    let mut hands = [vec![0; variant.kinds().len()], Vec::new()];
    hands[0][knight] = 1;
    let state = GameState::from_setup(
        &variant,
        Setup {
            hands: hands_of(hands),
            ..Setup::new(variant.initial_board(), Color::White)
        },
    )
    .expect("a valid position");
    assert_eq!(state.legal_moves(&variant), [mv("e3d4")]);
    assert!(refusal(&variant, &state, "a1a1=knight*drop").contains("forced"));
}

// --- Validation ---

#[test]
fn drops_refuse_what_they_do_not_go_with() {
    let base = || dropping(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    let mut def = base();
    def.circe = true;
    assert!(build_error(&def).contains("where a captured piece goes"));
    let mut def = base();
    def.drops = Some(DropDef {
        no_mate: vec!["pawn".to_string()],
        ..DropDef::default()
    });
    assert!(build_error(&def).contains("no mate to forbid"));
    let mut def = base();
    def.drops = Some(DropDef {
        one_per_file: vec!["wizard".to_string()],
        ..DropDef::default()
    });
    assert!(build_error(&def).contains("'wizard'"));
    let error = VariantDef::from_toml("id = \"x\"\n[drops]\nanywhere = true\n").expect_err("an unknown key");
    assert!(error.to_string().contains("anywhere"), "{error}");
    // Hands only exist under drops, and hold no king.
    let open = variant("open");
    let setup = |hands: [Vec<u8>; 2], variant: &Variant| {
        GameState::from_setup(
            variant,
            Setup {
                hands: hands_of(hands),
                ..Setup::new(variant.initial_board(), Color::White)
            },
        )
    };
    assert!(setup([vec![1], Vec::new()], &open).is_err());
    let crazyhouse = variant("crazyhouse");
    let mut king = vec![0; crazyhouse.kinds().len()];
    king[usize::from(crazyhouse.kind_by_id("king").expect("a chess piece").0)] = 1;
    assert!(setup([king, Vec::new()], &crazyhouse).is_err());
    assert!(setup([vec![0; 99], Vec::new()], &crazyhouse).is_ok(), "nothing in it");
    assert!(setup([vec![1; 99], Vec::new()], &crazyhouse).is_err());
}

#[test]
fn fen_reads_hands_and_promoted_pieces() {
    let crazyhouse = variant("crazyhouse");
    for (text, why) in [
        ("4k3/8/8/8/8/8/8/4K3[P w - - 0 1", "end with ']'"),
        ("4k3/8/8/8/8/8/8/4K3[K] w - - 0 1", "cannot be in hand"),
        ("4k3/8/8/8/8/8/8/4K3[Z] w - - 0 1", "cannot be in hand"),
    ] {
        let error = GameState::from_fen(&crazyhouse, text).expect_err("a bad hand");
        assert!(error.to_string().contains(why), "{text}: {error}");
    }
    let standard = variant("standard");
    for text in ["4k3/8/8/8/8/8/8/4K3[P] w - - 0 1", "4k3/Q~7/8/8/8/8/8/4K3 w - - 0 1"] {
        assert!(GameState::from_fen(&standard, text).is_err(), "{text}");
    }
    // A tokin can only be a promoted pawn; a gold may be anything.
    let shogi = variant("shogi");
    let state = fen(&shogi, "4k4/9/9/9/9/9/T1G6/9/4K4[] w - - 0 1");
    let view = view_for(&shogi, &state, Color::White);
    assert_eq!(
        view.promoted,
        [Promoted {
            square: sq("a3"),
            from: "shogi_pawn".to_string()
        }]
    );
}
