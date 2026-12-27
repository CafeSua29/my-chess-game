//! Roadmap 33: in janggi under fog the bot knows how the other side set out its pieces, as the
//! players do, and plays from the choice of a lineup on.

use std::path::Path;

use chess_brain::belief::Belief;
use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain};
use chess_core::{ARRANGE_ACTION, Choices, Color, GameState, Variant, view_for};
use chess_data::Catalog;

fn fog_janggi() -> Variant {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    let catalog = Catalog::load(&dir).expect("the shipped data directory is valid");
    catalog
        .compose_with("fog", "janggi", 3, &Choices::default())
        .expect("fog on the janggi board")
}

fn arrange(variant: &Variant, state: &mut GameState, lineup: &str) {
    let mv = state
        .legal_moves(variant)
        .into_iter()
        .find(|mv| mv.action.as_deref() == Some(ARRANGE_ACTION) && mv.promotion.as_deref() == Some(lineup))
        .unwrap_or_else(|| panic!("{} may set out '{lineup}'", state.to_move));
    state.apply(variant, &mv).expect("the arrangement is legal");
}

#[test]
fn the_ghosts_stand_where_the_other_side_set_its_pieces_out() {
    let variant = fog_janggi();
    for (black, white) in [("outer", "left"), ("right", "outer")] {
        let mut state = GameState::new(&variant);
        arrange(&variant, &mut state, black);
        arrange(&variant, &mut state, white);
        for (me, enemy, chosen) in [(Color::White, Color::Black, black), (Color::Black, Color::White, white)] {
            let mut belief = Belief::new();
            belief.update(&variant, &view_for(&variant, &state, me));
            let lineup = variant
                .lineups()
                .iter()
                .find(|lineup| lineup.id == chosen)
                .expect("a lineup of janggi");
            for &(square, kind) in lineup.places(enemy) {
                let ghost = belief
                    .ghosts()
                    .iter()
                    .find(|ghost| ghost.square == square)
                    .unwrap_or_else(|| panic!("{me} believes in a piece on {square}"));
                assert_eq!(ghost.kind, kind, "{me}: {enemy} chose '{chosen}', so on {square}");
            }
        }
    }
}

#[test]
fn the_bot_sets_out_its_pieces_and_plays_janggi_in_the_fog() {
    let variant = fog_janggi();
    for seed in 0..3 {
        let limits = Limits {
            depth: 2,
            ..Limits::nodes(20_000)
        };
        let mut bots = [
            AlphaBetaBrain::with_limits(seed, limits),
            AlphaBetaBrain::with_limits(seed + 10, limits),
        ];
        let mut state = GameState::new(&variant);
        let mut arranged = 0;
        for _ in 0..24 {
            if state.outcome.is_some() {
                break;
            }
            let color = state.to_move;
            let view = view_for(&variant, &state, color);
            let bot = &mut bots[usize::from(color == Color::Black)];
            let mv = bot.choose_move(&variant, &view).expect("a move");
            assert!(view.legal_moves.contains(&mv), "seed {seed}: {mv} is legal");
            arranged += usize::from(mv.action.as_deref() == Some(ARRANGE_ACTION));
            bot.observe(&variant, &view, &mv);
            state.apply(&variant, &mv).expect("the move is legal");
        }
        assert_eq!(arranged, 2, "seed {seed}: both bots set out their pieces");
    }
}
