//! Roadmap 46: the bots in banqi, where nobody knows whose a covered piece is, and in bughouse, where
//! each plays at one of two tables. Roadmap 48: what the two of a team do for each other.

use std::path::Path;

use chess_brain::arena::play_match;
use chess_brain::eval::evaluate;
use chess_brain::partner::needs;
use chess_brain::position::Position;
use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain, Call, GreedyBrain, RandomBrain, draw};
use chess_core::{
    Board, COLORS, Color, FLIP_ACTION, Face, GameState, Move, Outcome, Piece, Setup, Square, Variant, view_for,
};
use chess_data::Catalog;

fn variant(id: &str) -> Variant {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    let catalog = Catalog::load(&dir).expect("the shipped data directory is valid");
    catalog.variant(id).expect("a shipped variant").clone()
}

fn alphabeta(seed: u64, nodes: u64) -> AlphaBetaBrain {
    AlphaBetaBrain::with_limits(seed, Limits::nodes(nodes))
}

fn sq(text: &str) -> Square {
    text.parse().expect("a square")
}

/// A position from `(square, colour, piece)`; a piece with a `?` in front is covered.
fn position(variant: &Variant, pieces: &[(&str, Color, &str)], to_move: Color) -> GameState {
    let mut board = variant.initial_board();
    let taken: Vec<Square> = board.pieces().map(|(square, _)| square).collect();
    for square in taken {
        board.set(square, None);
    }
    put(variant, &mut board, pieces);
    GameState::from_setup(variant, Setup::new(board, to_move)).expect("the position is playable")
}

fn put(variant: &Variant, board: &mut Board, pieces: &[(&str, Color, &str)]) {
    for &(square, color, id) in pieces {
        let (covered, id) = id.strip_prefix('?').map_or((false, id), |id| (true, id));
        let real = variant.kind_by_id(id).expect("a piece of the variant");
        let piece = match variant.covered.filter(|_| covered) {
            Some(cover) => Piece {
                face: Face::Down(real),
                ..Piece::new(color, cover)
            },
            None => Piece::new(color, real),
        };
        board.set(sq(square), Some(piece));
    }
}

#[test]
fn what_lies_under_a_cover_changes_no_move() {
    let banqi = variant("banqi");
    let mut state = GameState::dealt(&banqi, 4);
    state
        .apply(&banqi, &Move::action(sq("d2"), FLIP_ACTION))
        .expect("a covered piece");
    let mut other = state.clone();
    let covered: Vec<Square> = state
        .board
        .pieces()
        .filter(|(_, piece)| piece.is_down())
        .map(|(square, _)| square)
        .collect();
    // The same pieces the other way round.
    for (&to, &from) in covered.iter().zip(covered.iter().rev()) {
        other.board.set(to, state.board.get(from));
    }
    assert_ne!(state.board, other.board);
    for seed in 0..3 {
        let choose =
            |state: &GameState| alphabeta(seed, 4_000).choose_move(&banqi, &view_for(&banqi, state, Color::Black));
        let chosen = choose(&state).expect("a move");
        assert_eq!(Some(&chosen), choose(&other).as_ref());
        assert!(state.legal_moves(&banqi).contains(&chosen));
    }
}

#[test]
fn the_bot_takes_what_it_may_and_runs_from_what_takes_it() {
    let banqi = variant("banqi");
    let state = position(
        &banqi,
        &[
            ("b2", Color::White, "banqi_soldier"),
            ("b3", Color::Black, "banqi_general"),
            ("h1", Color::White, "?banqi_horse"),
            ("h2", Color::Black, "?banqi_horse"),
            ("h3", Color::Black, "?banqi_soldier"),
        ],
        Color::White,
    );
    for seed in 0..4 {
        let chosen = alphabeta(seed, 4_000).choose_move(&banqi, &view_for(&banqi, &state, Color::White));
        assert_eq!(chosen.expect("a move").to_string(), "b2b3", "seed {seed}");
    }
    // Black's general does not take the soldier: it walks away from it.
    let mut state = state;
    state.to_move = Color::Black;
    for seed in 0..4 {
        let chosen = alphabeta(seed, 4_000).choose_move(&banqi, &view_for(&banqi, &state, Color::Black));
        assert_eq!(chosen.expect("a move").from, sq("b3"), "seed {seed}");
    }
}

#[test]
fn an_offer_of_a_draw_counts_the_pieces_left_under_covers() {
    let banqi = variant("banqi");
    let state = position(
        &banqi,
        &[
            ("a1", Color::White, "banqi_horse"),
            ("h1", Color::Black, "banqi_horse"),
            ("d2", Color::Black, "?banqi_general"),
            ("e2", Color::Black, "?banqi_advisor"),
        ],
        Color::White,
    );
    assert!(draw::accepts_draw(&banqi, &view_for(&banqi, &state, Color::White)));
    assert!(!draw::accepts_draw(&banqi, &view_for(&banqi, &state, Color::Black)));
}

#[test]
fn a_player_of_two_tables_thinks_about_its_own() {
    let bughouse = variant("bughouse");
    let start = GameState::new(&bughouse);
    let view = view_for(&bughouse, &start, Color::White);
    let own = Position::from_view(&bughouse, &view)
        .expect("everything is in sight")
        .state;
    assert_eq!(own.board.pieces().count(), 32);
    assert!(own.board.pieces().all(|(square, _)| bughouse.table_at(square) == 0));
    assert_eq!(own.legal_moves(&bughouse), start.legal_moves(&bughouse));
    // White and Blue take turns there.
    let mut own = own;
    for expected in [Color::Blue, Color::White, Color::Blue] {
        let mv = own.legal_moves(&bughouse).remove(0);
        own.apply(&bughouse, &mv).expect("legal");
        assert_eq!(own.to_move, expected);
    }
    // What happens at the other table does not change its mind, but for the pieces in hand.
    let mut other = start.clone();
    other.board.set(sq("k2"), None);
    for seed in 0..3 {
        let choose = |state: &GameState| {
            alphabeta(seed, 2_000).choose_move(&bughouse, &view_for(&bughouse, state, Color::White))
        };
        assert_eq!(choose(&start), choose(&other), "seed {seed}");
    }
}

#[test]
fn pieces_in_a_partners_hand_count_for_both() {
    let bughouse = variant("bughouse");
    let mut state = GameState::new(&bughouse);
    let queen = bughouse.kind_by_id("queen").expect("a queen");
    let even = evaluate(&bughouse, &state);
    let kinds = bughouse.kinds().len();
    for color in COLORS.into_iter().filter(|&color| bughouse.plays(color)) {
        state.hands = Default::default();
        state.hands[color.index()] = vec![0; kinds];
        state.hands[color.index()][usize::from(queen.0)] = 1;
        let worth = i32::try_from(bughouse.kind(queen).value).expect("a small number");
        let sign = if bughouse.same_side(color, Color::White) { 1 } else { -1 };
        assert_eq!(evaluate(&bughouse, &state) - even, sign * worth, "{color}");
    }
}

#[test]
fn the_bot_drops_what_its_partner_took() {
    // The king in the corner is shut in by its own pawns: a knight dropped on f7 attacks it, and
    // nothing takes the knight. Whatever Blue does then, White takes the king.
    let bughouse = variant("bughouse");
    let mut state = position(
        &bughouse,
        &[
            ("a1", Color::White, "king"),
            ("h8", Color::Blue, "king"),
            ("g8", Color::Blue, "rook"),
            ("g7", Color::Blue, "pawn"),
            ("h7", Color::Blue, "pawn"),
            ("k1", Color::Red, "king"),
            ("k8", Color::Black, "king"),
        ],
        Color::White,
    );
    let knight = bughouse.kind_by_id("knight").expect("a knight");
    state.hands[Color::White.index()] = vec![0; bughouse.kinds().len()];
    state.hands[Color::White.index()][usize::from(knight.0)] = 1;
    for seed in 0..4 {
        let view = view_for(&bughouse, &state, Color::White);
        let chosen = alphabeta(seed, 20_000).choose_move(&bughouse, &view).expect("a move");
        assert!(chosen.is_drop() && chosen.to == sq("f7"), "seed {seed}: {chosen}");
    }
}

fn call(wants: &[&str], keep: &[&str]) -> Call {
    let ids = |list: &[&str]| list.iter().map(|id| id.to_string()).collect();
    Call {
        wants: ids(wants),
        keep: ids(keep),
    }
}

/// The two kings of the other table, which has nothing to do with it.
const ELSEWHERE: [(&str, Color, &str); 2] = [("k1", Color::Red, "king"), ("k8", Color::Black, "king")];

#[test]
fn a_bot_takes_what_its_partner_asks_for() {
    // The rook may take a knight or a bishop, and nothing takes it back.
    let bughouse = variant("bughouse");
    let pieces = [
        ("a1", Color::White, "king"),
        ("d4", Color::White, "rook"),
        ("d7", Color::Blue, "knight"),
        ("h4", Color::Blue, "bishop"),
        ("h8", Color::Blue, "king"),
    ];
    let state = position(&bughouse, &[&pieces[..], &ELSEWHERE].concat(), Color::White);
    let view = view_for(&bughouse, &state, Color::White);
    for (wanted, square) in [("knight", "d7"), ("bishop", "h4")] {
        for seed in 0..3 {
            let bots: [Box<dyn Brain>; 2] = [Box::new(alphabeta(seed, 4_000)), Box::new(GreedyBrain::new(seed))];
            for mut bot in bots {
                bot.hear(&call(&[wanted], &[]));
                let chosen = bot.choose_move(&bughouse, &view).expect("a move");
                assert_eq!(chosen.to, sq(square), "{} was asked for a {wanted}: {chosen}", bot.id());
            }
        }
    }
}

#[test]
fn a_bot_does_not_trade_what_its_partner_asks_it_to_keep() {
    // A knight for a rook is a good trade, unless the knight wins the other table for the opponents.
    let bughouse = variant("bughouse");
    let pieces = [
        ("g1", Color::White, "king"),
        ("e5", Color::White, "knight"),
        ("f7", Color::Blue, "rook"),
        ("g8", Color::Blue, "king"),
    ];
    let state = position(&bughouse, &[&pieces[..], &ELSEWHERE].concat(), Color::White);
    let view = view_for(&bughouse, &state, Color::White);
    for seed in 0..3 {
        let mut bot = alphabeta(seed, 4_000);
        assert_eq!(bot.choose_move(&bughouse, &view).expect("a move").to, sq("f7"));
        let mut bot = alphabeta(seed, 4_000);
        bot.hear(&call(&[], &["knight"]));
        assert_ne!(bot.choose_move(&bughouse, &view).expect("a move").to, sq("f7"));
        // Once the partner has taken its word back the bot trades again.
        bot.hear(&Call::default());
        assert_eq!(bot.choose_move(&bughouse, &view).expect("a move").to, sq("f7"));
    }
}

/// White gives a rook for a knight, and Red drops the knight next to the king that is shut in: neither
/// table tells White so.
const TOGETHER: &str = "4k3/8/1p6/n7/8/8/8/R3K3[]|5brk/6pp/6pp/8/8/8/8/7K[] w Q|- -|- 0 1";

#[test]
fn a_bot_sees_the_win_of_both_partners() {
    let bughouse = variant("bughouse");
    let state = GameState::from_fen(&bughouse, TOGETHER).expect("a position");
    for seed in 0..3 {
        let mut bot = alphabeta(seed, 20_000);
        let chosen = bot.choose_move(&bughouse, &view_for(&bughouse, &state, Color::White));
        assert_eq!(chosen.expect("a move").to_string(), "a1a5", "seed {seed}");
    }
}

#[test]
fn a_player_needs_the_piece_that_wins_its_table() {
    let bughouse = variant("bughouse");
    let state = GameState::from_fen(&bughouse, TOGETHER).expect("a position");
    let needed = |color: Color| needs(&bughouse, &view_for(&bughouse, &state, color));
    assert_eq!(needed(Color::Red), call(&["knight"], &[]));
    // Black asks its partner not to let that knight go.
    assert_eq!(needed(Color::Black), call(&[], &["knight"]));
    // Nothing is decided at the other table, nor in a game without partners.
    assert_eq!(needed(Color::White), Call::default());
    let standard = variant("standard");
    let start = GameState::new(&standard);
    assert_eq!(
        needs(&standard, &view_for(&standard, &start, Color::White)),
        Call::default()
    );
}

/// Alpha-beta wins most games against the bots that do not think ahead.
fn beats_the_others(id: &str, games: u32, nodes: u64) {
    let variant = variant(id);
    let make = |seed: u64| -> Box<dyn Brain> { Box::new(alphabeta(seed, nodes)) };
    let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
    let random = |seed: u64| -> Box<dyn Brain> { Box::new(RandomBrain::new(seed)) };
    let result = play_match(&variant, games, 46, &make, &greedy, &mut |_| {});
    assert!(result.score_rate() >= 0.75, "{id} against greedy: {result:?}");
    let result = play_match(&variant, games, 46, &make, &random, &mut |record| {
        assert!(!matches!(
            record.outcome,
            Some(Outcome::Win {
                reason: chess_core::WinReason::Resignation,
                ..
            })
        ));
    });
    assert!(result.score_rate() >= 0.75, "{id} against random: {result:?}");
}

#[test]
fn alphabeta_beats_the_others_in_banqi() {
    beats_the_others("banqi", 4, 1_000);
}

#[test]
fn alphabeta_beats_the_others_in_bughouse() {
    beats_the_others("bughouse", 8, 1_000);
}

/// In a match a bot sits on both chairs of its team.
#[test]
fn a_match_between_teams_is_fair() {
    let bughouse = variant("bughouse");
    let make = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
    let mut seats = Vec::new();
    let result = play_match(&bughouse, 40, 3, &make, &make, &mut |record| seats.push(record.a_color));
    assert_eq!(seats[..4], [Color::White, Color::Black, Color::Red, Color::Blue]);
    assert!((0.25..=0.75).contains(&result.score_rate()), "{result:?}");
}
