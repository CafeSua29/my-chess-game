//! Racing kings, horde and duck chess (roadmap 45).

// Only src/ has to be pure (crates/core/clippy.toml): these tests use the shipped files.
#![allow(clippy::disallowed_methods)]

mod common;

use chess_core::{
    Color, DUCK_ACTION, DrawReason, GameState, Move, Outcome, Rng, Square, Variant, VariantDef, WinReason, perft,
    view_for,
};
use common::{piece_defs, tile_defs, variant};

fn file(id: &str) -> VariantDef {
    let path = format!("{}/../../data/variants/{id}.toml", env!("CARGO_MANIFEST_DIR"));
    VariantDef::from_toml(&std::fs::read_to_string(path).expect("a shipped variant")).expect("it parses")
}

fn built(def: &VariantDef) -> Result<Variant, String> {
    Variant::build(def, &piece_defs(), &tile_defs()).map_err(|error| error.to_string())
}

fn play(variant: &Variant, state: &mut GameState, moves: &[&str]) {
    for text in moves {
        let mv: Move = text.parse().expect("a move");
        state
            .apply(variant, &mv)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
}

fn from(variant: &Variant, fen: &str) -> GameState {
    GameState::from_fen(variant, fen).unwrap_or_else(|error| panic!("{fen}: {error}"))
}

fn legal(variant: &Variant, state: &GameState) -> Vec<String> {
    state.legal_moves(variant).iter().map(ToString::to_string).collect()
}

fn win(winner: Color, reason: WinReason) -> Option<Outcome> {
    Some(Outcome::Win { winner, reason })
}

/// The numbers published for both games (Lichess, Fairy-Stockfish).
#[test]
fn the_move_counts_are_the_known_ones() {
    let race = variant("racing-kings");
    let horde = variant("horde");
    let count = |variant: &Variant, depth| perft(variant, &GameState::new(variant), depth);
    assert_eq!([1, 2, 3].map(|depth| count(&race, depth)), [21, 421, 11_264]);
    assert_eq!([1, 2, 3, 4].map(|depth| count(&horde, depth)), [8, 128, 1_274, 23_310]);
}

#[test]
fn nobody_gives_check_in_racing_kings() {
    let race = variant("racing-kings");
    let state = from(&race, "8/8/8/8/k7/8/8/K6R w - - 0 1");
    let moves = legal(&race, &state);
    // Rh4 would check the king on a4; the king itself goes on.
    assert!(
        !moves.contains(&"h1h4".to_string()) && moves.contains(&"h1h5".to_string()),
        "{moves:?}"
    );
    assert!(moves.contains(&"a1b2".to_string()));
    let mut refused = state.clone();
    assert!(refused.apply(&race, &"h1h4".parse().unwrap()).is_err());
    assert_eq!(refused, state);
}

#[test]
fn black_has_a_last_move_when_white_gets_there_first() {
    let race = variant("racing-kings");
    // Black cannot follow: White has won at once.
    let mut alone = from(&race, "8/K7/8/8/7k/8/8/8 w - - 0 1");
    play(&race, &mut alone, &["a7a8"]);
    assert_eq!(alone.outcome, win(Color::White, WinReason::Goal));
    // Black can: the game goes on for one move, and is drawn when the king gets there.
    let near = from(&race, "8/K6k/8/8/8/8/8/8 w - - 0 1");
    let mut both = near.clone();
    play(&race, &mut both, &["a7a8"]);
    assert_eq!(both.outcome, None);
    let mut slow = both.clone();
    play(&race, &mut both, &["h7h8"]);
    assert_eq!(
        both.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::BothGoals
        })
    );
    play(&race, &mut slow, &["h7h6"]);
    assert_eq!(slow.outcome, win(Color::White, WinReason::Goal));
    // Black first: no answer for White, who has had as many moves.
    let mut black = from(&race, "8/K6k/8/8/8/8/8/8 b - - 0 1");
    play(&race, &mut black, &["h7h8"]);
    assert_eq!(black.outcome, win(Color::Black, WinReason::Goal));
}

#[test]
fn the_horde_has_no_king_and_loses_with_its_last_pawn() {
    let horde = variant("horde");
    assert_eq!(horde.kingless, Some(Color::White));
    let mut state = from(&horde, "4k3/8/8/8/8/3r4/3P4/8 b - - 0 1");
    play(&horde, &mut state, &["d3d2"]);
    assert_eq!(state.outcome, win(Color::Black, WinReason::AllCaptured));
    // White mates like anybody.
    let mut mate = from(&horde, "4k3/7R/8/8/8/8/8/R7 w - - 0 1");
    play(&horde, &mut mate, &["a1a8"]);
    assert_eq!(mate.outcome, win(Color::White, WinReason::Checkmate));
}

#[test]
fn a_horde_pawn_goes_two_squares_out_of_its_camp_only() {
    let horde = variant("horde");
    let first = from(&horde, "4k3/8/8/8/1p6/8/8/2H5 w - - 0 1");
    assert_eq!(legal(&horde, &first), ["c1c2", "c1c3"]);
    // From the first rank to the second, and two squares again.
    let mut slow = first.clone();
    play(&horde, &mut slow, &["c1c2", "e8e7"]);
    assert_eq!(legal(&horde, &slow), ["c2c3", "c2c4"]);
    // A double step off the second rank can be taken in passing, one off the first cannot.
    play(&horde, &mut slow, &["c2c4"]);
    assert!(legal(&horde, &slow).contains(&"b4c3".to_string()));
    let mut quick = from(&horde, "4k3/8/8/8/8/1p6/8/2H5 w - - 0 1");
    play(&horde, &mut quick, &["c1c3"]);
    assert!(!legal(&horde, &quick).contains(&"b3c2".to_string()));
    assert!(quick.en_passant.is_none());
}

#[test]
fn a_turn_ends_with_the_duck() {
    let ducks = variant("duck");
    let duck = ducks.duck.expect("the duck");
    let mut state = GameState::new(&ducks);
    assert_eq!(state.legal_moves(&ducks).len(), 20);
    play(&ducks, &mut state, &["e2e4"]);
    // Still White's turn, with nothing but the duck to move: any of the 32 empty squares.
    assert!(state.moves_duck() && state.to_move == Color::White && state.ply == 0);
    let places = state.legal_moves(&ducks);
    assert_eq!(places.len(), 32);
    assert!(places.iter().all(|mv| mv.action.as_deref() == Some(DUCK_ACTION)));
    for wrong in ["d2d4", "e4e4*duck", "e5e6*duck", "e5e5*stop"] {
        assert!(state.apply(&ducks, &wrong.parse().unwrap()).is_err(), "{wrong}");
    }
    play(&ducks, &mut state, &["e5e5*duck"]);
    assert!(!state.moves_duck() && state.to_move == Color::Black && state.ply == 1);
    let square = |text: &str| text.parse::<Square>().unwrap();
    assert_eq!(state.board.tile(square("e5")), duck);
    // Nothing goes onto it or through it: one step for the pawn behind, none for the one before it.
    let moves = legal(&ducks, &state);
    assert!(moves.contains(&"e7e6".to_string()) && !moves.contains(&"e7e5".to_string()));
    assert!(
        state.apply(&ducks, &"d5d5*duck".parse().unwrap()).is_err(),
        "a move first"
    );
    play(&ducks, &mut state, &["g8f6"]);
    // It has to go somewhere else.
    assert!(!legal(&ducks, &state).contains(&"e5e5*duck".to_string()));
    play(&ducks, &mut state, &["e6e6*duck"]);
    assert_eq!(
        (state.board.tile(square("e5")), state.board.tile(square("e6"))),
        (0, duck)
    );
}

#[test]
fn taking_the_king_ends_the_game_without_the_duck() {
    let ducks = variant("duck");
    let mut state = from(&ducks, "4k3/8/8/8/8/8/8/K3R3 w - - 0 1");
    play(&ducks, &mut state, &["e1e8"]);
    assert_eq!(state.outcome, win(Color::White, WinReason::RoyalCaptured));
    assert!(state.pending.is_none());
}

#[test]
fn a_side_without_a_move_wins_under_the_duck() {
    let ducks = variant("duck");
    // Black is shut in by its own pieces but for b7. There is no check, so the duck alone decides.
    let mut state = from(&ducks, "kb6/p1p5/P1P5/8/8/8/8/K7 w - - 0 1");
    play(&ducks, &mut state, &["a1a2"]);
    let after = |place: &str| {
        let mut next = state.clone();
        play(&ducks, &mut next, &[place]);
        next.outcome
    };
    assert_eq!(after("h1h1*duck"), None);
    assert_eq!(after("b7b7*duck"), win(Color::Black, WinReason::GaveAway));
}

/// The duck is in sight of everybody, and so is where it may go; the move before it stays the last
/// move of the opponent.
#[test]
fn the_view_tells_of_the_duck() {
    let ducks = variant("duck");
    let mut state = GameState::new(&ducks);
    play(&ducks, &mut state, &["e2e4"]);
    let mine = view_for(&ducks, &state, Color::White);
    assert!(
        mine.continuation
            .as_ref()
            .is_some_and(|turn| turn.duck && !turn.may_stop)
    );
    assert_eq!(mine.legal_moves.len(), 32);
    let theirs = view_for(&ducks, &state, Color::Black);
    assert!(theirs.continuation.is_none() && theirs.legal_moves.is_empty());
    play(&ducks, &mut state, &["d5d5*duck"]);
    let theirs = view_for(&ducks, &state, Color::Black);
    assert_eq!(theirs.opponent_last_move, Some("e2e4".parse().unwrap()));
    assert_eq!(theirs.tiles.iter().filter(|&&tile| Some(tile) == ducks.duck).count(), 1);
}

#[test]
fn random_duck_games_keep_one_duck_and_end() {
    let ducks = variant("duck");
    let duck = ducks.duck.expect("the duck");
    for seed in 0..20 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&ducks);
        while state.outcome.is_none() {
            let moves = state.legal_moves(&ducks);
            assert!(!moves.is_empty(), "seed {seed}: a game without an outcome has moves");
            let mv = moves[rng.index(moves.len())].clone();
            state
                .apply(&ducks, &mv)
                .unwrap_or_else(|error| panic!("seed {seed}: {mv}: {error}"));
            let ducks_out = state
                .board
                .squares()
                .filter(|&square| state.board.tile(square) == duck)
                .inspect(|&square| assert!(state.board.get(square).is_none(), "seed {seed}: {square}"))
                .count();
            assert!(ducks_out <= 1);
        }
    }
}

/// The new rules refuse what they do not work with, instead of doing something odd in silence.
#[test]
fn odd_combinations_are_refused() {
    let refused = |id: &str, change: fn(&mut VariantDef), word: &str| {
        let mut def = file(id);
        assert!(built(&def).is_ok(), "{id}");
        change(&mut def);
        let error = built(&def)
            .err()
            .unwrap_or_else(|| panic!("{id}: {word} is let through"));
        assert!(error.contains(word), "{id}: '{word}' is not in: {error}");
    };
    refused("duck", |def| def.fog = true, "duck");
    refused("duck", |def| def.win = "checkmate".to_string(), "duck");
    refused("duck", |def| def.tiles.clear(), "duck");
    refused("duck", |def| def.pass = true, "duck");
    refused("duck", |def| def.stalemate_loses = true, "stalemate_wins");
    refused("racing-kings", |def| def.win = "capture_royal".to_string(), "no_checks");
    refused("racing-kings", |def| def.checks_to_win = 3, "no_checks");
    refused("racing-kings", |def| def.players = Some(4), "players");
    refused("horde", |def| def.kingless = Some(Color::Black), "royal");
    refused("horde", |def| def.kingless = None, "royal");
}

/// FEN names the duck with a `*` (roadmap 46): a position copied out of a game is read back with it.
#[test]
fn fen_tells_where_the_duck_is() {
    let ducks = variant("duck");
    let duck = ducks.duck.expect("the duck");
    let mut state = GameState::new(&ducks);
    let start = state.to_fen(&ducks).expect("a FEN");
    assert!(!start.contains('*'), "{start}");
    play(&ducks, &mut state, &["e2e4", "e5e5*duck"]);
    let fen = state.to_fen(&ducks).expect("a FEN");
    assert!(
        fen.starts_with("rnbqkbnr/pppppppp/8/4*3/4P3/8/PPPP1PPP/RNBQKBNR b "),
        "{fen}"
    );
    let back = GameState::from_fen(&ducks, &fen).expect("the same position");
    assert_eq!(back.board.tile(Square::parse("e5").expect("a square")), duck);
    assert_eq!(back.to_fen(&ducks).as_deref(), Some(fen.as_str()));
    assert_eq!(legal(&ducks, &back), legal(&ducks, &state));
    // At the edges of a row, and between two pieces.
    for row in ["*7", "7*", "3*4", "P*P5"] {
        let text = format!("4k3/8/{row}/8/8/8/8/4K3 w - - 0 1");
        let read = GameState::from_fen(&ducks, &text).unwrap_or_else(|error| panic!("{row}: {error}"));
        assert_eq!(read.to_fen(&ducks).as_deref(), Some(text.as_str()));
    }
    for wrong in [
        "4k3/8/8*/8/8/8/8/4K3",
        "4k3/8/*6/8/8/8/8/4K3",
        "4k3/8/*7/*7/8/8/8/4K3",
        "4k3/8/**6/8/8/8/8/4K3",
    ] {
        assert!(GameState::from_fen(&ducks, wrong).is_err(), "{wrong}");
    }
    // Where there is no duck, FEN has no such letter.
    assert!(GameState::from_fen(&variant("standard"), "4k3/8/*7/8/8/8/8/4K3").is_err());
}
