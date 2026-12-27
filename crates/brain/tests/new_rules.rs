//! Roadmap 22: the bots know about goals, hands, forced captures, side captures and pieces that
//! change sides. Every test gives the bot a position where not knowing the rule picks another move.

use std::path::Path;

use chess_brain::belief::Belief;
use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain, GreedyBrain, draw, eval};
use chess_core::{Color, GameState, Move, Outcome, PlayerView, Variant, VariantDef, WinReason, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn from_fen<'a>(catalog: &'a Catalog, id: &str, fen: &str) -> (&'a Variant, GameState) {
    let variant = catalog.variant(id).expect("catalog variant");
    let state = GameState::from_fen(variant, fen).unwrap_or_else(|error| panic!("{id}, {fen}: {error}"));
    (variant, state)
}

fn view(variant: &Variant, state: &GameState) -> PlayerView {
    view_for(variant, state, state.to_move)
}

/// A search that stops after one full-width ply: what it knows of the replies is the quiescence
/// search.
fn shallow(seed: u64) -> AlphaBetaBrain {
    AlphaBetaBrain::with_limits(
        seed,
        Limits {
            depth: 1,
            ..Limits::nodes(100_000)
        },
    )
}

fn result_of(variant: &Variant, state: &GameState, mv: &Move) -> Option<Outcome> {
    let mut after = state.clone();
    after.apply(variant, mv).expect("a legal move");
    after.outcome
}

#[test]
fn the_bots_walk_into_the_goal_rather_than_take_a_queen() {
    let catalog = catalog();
    let (variant, state) = from_fen(&catalog, "hill", "7k/8/8/7q/8/3K4/8/7R w - - 0 1");
    let view = view(variant, &state);
    for seed in 0..6 {
        let greedy = GreedyBrain::new(seed).choose_move(variant, &view).expect("a move");
        let deep = AlphaBetaBrain::with_limits(seed, Limits::nodes(2_000))
            .choose_move(variant, &view)
            .expect("a move");
        for mv in [greedy, deep] {
            assert_eq!(
                result_of(variant, &state, &mv),
                Some(Outcome::Win {
                    winner: Color::White,
                    reason: WinReason::Goal
                }),
                "seed {seed}: {mv}"
            );
        }
    }
}

#[test]
fn a_piece_in_hand_counts_like_one_on_the_board() {
    let catalog = catalog();
    let (variant, without) = from_fen(&catalog, "crazyhouse", "7k/8/8/8/8/8/8/K7[] w - - 0 1");
    let (_, with) = from_fen(&catalog, "crazyhouse", "7k/8/8/8/8/8/8/K7[Q] w - - 0 1");
    let queen = i32::try_from(variant.kind(variant.kind_by_id("queen").unwrap()).value).unwrap();
    assert_eq!(
        eval::evaluate(variant, &with) - eval::evaluate(variant, &without),
        queen
    );
    let (_, theirs) = from_fen(&catalog, "crazyhouse", "7k/8/8/8/8/8/8/K7[q] w - - 0 1");
    assert_eq!(
        eval::evaluate(variant, &theirs) - eval::evaluate(variant, &without),
        -queen
    );
    // The same for a draw offer: nobody who holds a queen is behind.
    assert!(!draw::accepts_draw(variant, &view(variant, &with)));
    assert!(draw::accepts_draw(variant, &view(variant, &theirs)));
}

#[test]
fn alphabeta_mates_with_a_drop() {
    let catalog = catalog();
    // The back rank is empty but for the king: only a drop gives mate at once.
    let (variant, state) = from_fen(&catalog, "crazyhouse", "6k1/5ppp/8/8/8/8/5PPP/6K1[R] w - - 0 1");
    for seed in 0..4 {
        let mv = AlphaBetaBrain::with_limits(seed, Limits::nodes(3_000))
            .choose_move(variant, &view(variant, &state))
            .expect("a move");
        assert!(mv.is_drop(), "seed {seed}: {mv}");
        assert_eq!(
            result_of(variant, &state, &mv),
            Some(Outcome::Win {
                winner: Color::White,
                reason: WinReason::Checkmate
            }),
            "seed {seed}: {mv}"
        );
    }
}

#[test]
fn the_quiescence_search_sees_a_capture_that_must_be_made() {
    let catalog = catalog();
    // c3-d4 is the most advanced move, but Black must then take the man and nothing takes back.
    let (variant, state) = from_fen(&catalog, "checkers", "8/8/8/4m3/8/2M5/8/M7 w - - 0 1");
    let gift = Move::parse("c3d4").unwrap();
    let view = view(variant, &state);
    assert!(view.legal_moves.contains(&gift), "{:?}", view.legal_moves);
    for seed in 0..4 {
        let mv = shallow(seed).choose_move(variant, &view).expect("a move");
        assert_ne!(mv, gift, "seed {seed}");
    }
}

#[test]
fn the_quiescence_search_sees_a_capture_by_withdrawing() {
    let catalog = catalog();
    let def = VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        width: 8,
        height: 8,
        pieces: ["king", "queen", "rook", "bishop", "knight", "pawn", "withdrawer"]
            .map(String::from)
            .to_vec(),
        win: "capture_royal".to_string(),
        max_plies: 200,
        setup: ["7k", "3w4", "3p4", "8", "8", "8", "8", "3QK3"]
            .map(String::from)
            .to_vec(),
        ..VariantDef::default()
    };
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("test setup is valid");
    let state = GameState::new(&variant);
    // Taking the pawn puts the queen next to the withdrawer, which then steps away from it.
    let trap = Move::parse("d1d6").unwrap();
    let mut after = state.clone();
    after.apply(&variant, &trap).expect("the pawn can be taken");
    let reply = Move::parse("d7d8").unwrap();
    let event = after.apply(&variant, &reply).expect("the withdrawer steps back");
    assert!(event.captured.is_some() || !event.destroyed.is_empty(), "{event:?}");
    let view = view(&variant, &state);
    for seed in 0..4 {
        let mv = shallow(seed).choose_move(&variant, &view).expect("a move");
        assert_ne!(mv, trap, "seed {seed}");
    }
}

#[test]
fn greedy_turns_the_most_valuable_piece_under_benedict() {
    let catalog = catalog();
    // From a4 the rook attacks the queen on h4; from a8, the knight on b8.
    let (variant, state) = from_fen(&catalog, "benedict", "1n2k3/8/8/8/7q/8/8/R3K3 w - - 0 1");
    let view = view(variant, &state);
    for seed in 0..10 {
        assert_eq!(
            GreedyBrain::new(seed).choose_move(variant, &view),
            Some(Move::parse("a1a4").unwrap()),
            "seed {seed}"
        );
    }
}

/// The views of Black after each of its turns, in a fog game that went `moves`.
fn black_views(variant: &Variant, moves: &[&str]) -> Vec<PlayerView> {
    let mut state = GameState::new(variant);
    let mut views = Vec::new();
    for text in moves {
        state
            .apply(variant, &Move::parse(text).unwrap())
            .unwrap_or_else(|error| panic!("{text}: {error}"));
        if state.to_move == Color::Black {
            views.push(view_for(variant, &state, Color::Black));
        }
    }
    views
}

#[test]
fn the_enemy_hand_is_worked_out_from_what_was_lost() {
    let catalog = catalog();
    let variant = catalog.variant("crazyhouse-fog").expect("crazyhouse-fog");
    let pawn = usize::from(variant.kind_by_id("pawn").unwrap().0);
    let mut belief = Belief::new();
    // The knight that took the pawn leaves no doubt about which pawn is where.
    let views = black_views(variant, &["b1c3", "d7d5", "c3d5", "d8d5", "g1h3"]);
    belief.update(variant, &views[0]);
    belief.chose(variant, &views[0], &Move::parse("d7d5").unwrap());
    assert_eq!(belief.hand().iter().map(|&count| u32::from(count)).sum::<u32>(), 0);
    belief.update(variant, &views[1]);
    assert_eq!(belief.hand()[pawn], 1, "White took a pawn: it holds one");
    belief.chose(variant, &views[1], &Move::parse("d8d5").unwrap());
    belief.update(variant, &views[2]);
    assert_eq!(belief.hand()[pawn], 1, "nothing was seen to be dropped");
}

/// A pawn dropped on a3 or a knight moved there look the same to Black: the bot answers the same.
#[test]
fn a_bot_cannot_tell_an_unseen_drop_from_an_unseen_move() {
    let catalog = catalog();
    let variant = catalog.variant("crazyhouse-fog").expect("crazyhouse-fog");
    let answer = |last: &str, seed: u64| {
        let views = black_views(variant, &["e2e4", "d7d5", "e4d5", "d8d5", last]);
        let mut brain = AlphaBetaBrain::with_limits(seed, Limits::nodes(2_000));
        for (view, played) in views.iter().zip(["d7d5", "d8d5"]) {
            brain.observe(variant, view, &Move::parse(played).unwrap());
        }
        brain.choose_move(variant, &views[2])
    };
    for seed in 0..4 {
        let dropped = answer("a3a3=pawn*drop", seed);
        assert!(dropped.is_some());
        assert_eq!(dropped, answer("b1a3", seed), "seed {seed}");
    }
}

/// Roadmap 26: every bot sets its pieces out before a game of janggi, and not always the same way.
#[test]
fn the_bots_set_their_pieces_out() {
    let catalog = catalog();
    let janggi = catalog.variant("janggi").expect("catalog variant");
    let mut chosen: Vec<String> = Vec::new();
    for seed in 0..12 {
        let bots: [Box<dyn Brain>; 3] = [
            Box::new(AlphaBetaBrain::with_limits(seed, Limits::nodes(100))),
            Box::new(GreedyBrain::new(seed)),
            Box::new(chess_brain::RandomBrain::new(seed)),
        ];
        for mut bot in bots {
            let mut state = GameState::new(janggi);
            while state.is_arranging() {
                let mv = bot.choose_move(janggi, &view(janggi, &state)).expect("a choice");
                state.apply(janggi, &mv).expect("a legal choice");
                chosen.extend(mv.promotion);
            }
        }
    }
    chosen.sort();
    chosen.dedup();
    assert_eq!(chosen, ["inner", "left", "outer", "right"]);
}

/// Where a drawn game goes by points, the side ahead lets it end: after White's pass Black wins by
/// passing too, although it could take a soldier for nothing first.
#[test]
fn the_side_ahead_on_points_ends_the_game() {
    let catalog = catalog();
    let (janggi, mut state) = from_fen(&catalog, "janggi", "3g5/9/9/9/9/8s/8S/9/5G3/9 w");
    state
        .apply(janggi, &Move::parse("f2f2*pass").unwrap())
        .expect("White passes");
    for seed in 0..4 {
        let mv = AlphaBetaBrain::with_limits(seed, Limits::nodes(3_000))
            .choose_move(janggi, &view(janggi, &state))
            .expect("a move");
        assert_eq!(
            result_of(janggi, &state, &mv),
            Some(Outcome::Win {
                winner: Color::Black,
                reason: WinReason::Points
            }),
            "seed {seed}: {mv}"
        );
        // The greedy bot sees that much too, and does not hand the game over when it is behind.
        let mv = GreedyBrain::new(seed).choose_move(janggi, &view(janggi, &state));
        assert_eq!(mv, Some(Move::parse("d10d10*pass").unwrap()), "seed {seed}");
    }
    let (_, mut behind) = from_fen(&catalog, "janggi", "3g5/9/9/9/9/9/8S/9/5G3/9 w");
    behind
        .apply(janggi, &Move::parse("f2f2*pass").unwrap())
        .expect("White passes");
    for seed in 0..20 {
        let mv = GreedyBrain::new(seed)
            .choose_move(janggi, &view(janggi, &behind))
            .expect("a move");
        assert_eq!(result_of(janggi, &behind, &mv), None, "seed {seed}: {mv}");
    }
}

/// A bot in the fog does not chase or check until the rule takes the game from it.
#[test]
fn the_bot_in_the_fog_does_not_lose_by_perpetual_moves() {
    let catalog = catalog();
    let fog = catalog.variant("xiangqi-fog").expect("catalog variant");
    for seed in 0..4 {
        let mut strong = AlphaBetaBrain::with_limits(seed, Limits::nodes(3_000));
        let mut weak = GreedyBrain::new(seed);
        let end = chess_brain::arena::play_game(fog, &mut strong, &mut weak);
        assert!(
            !matches!(
                end.outcome,
                Some(Outcome::Win {
                    winner: Color::Black,
                    reason: WinReason::PerpetualCheck | WinReason::PerpetualChase
                })
            ),
            "seed {seed}: {:?} after {} plies",
            end.outcome,
            end.ply
        );
    }
}

#[test]
fn in_losing_chess_the_bots_give_their_pieces_away() {
    // Roadmap 29. White may push the b-pawn where nothing can take it, or put the queen where the
    // black rook must take it: both bots offer the queen.
    let catalog = catalog();
    let (variant, state) = from_fen(&catalog, "antichess", "r6k/8/8/8/8/8/1P6/3Q3K w - - 0 1");
    let view = view(variant, &state);
    let offers = ["d1a1", "d1a4", "d1d8"];
    for seed in 0..4 {
        let chosen = GreedyBrain::new(seed).choose_move(variant, &view).expect("a move");
        assert!(offers.contains(&chosen.to_string().as_str()), "greedy {chosen}");
    }
    // Two pieces against one: losing the queen at once leaves White a pawn against the rook and
    // king. The search sees that fewer pieces is better.
    let chosen = shallow(1).choose_move(variant, &view).expect("a move");
    assert!(offers.contains(&chosen.to_string().as_str()), "alphabeta {chosen}");
    // A draw is taken when the bot has more pieces left, not fewer.
    assert!(
        !draw::accepts_draw(variant, &view),
        "one piece more than Black is not enough"
    );
    let (variant, ahead) = from_fen(&catalog, "antichess", "rr5k/8/8/8/8/8/8/7K w - - 0 1");
    assert!(!draw::accepts_draw(variant, &view_for(variant, &ahead, Color::White)));
    assert!(draw::accepts_draw(variant, &view_for(variant, &ahead, Color::Black)));
}
