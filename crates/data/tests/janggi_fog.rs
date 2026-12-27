//! Roadmap 33: janggi under fog and ambush keeps its ways to set the pieces out, which both sides
//! know, and its points of the pieces kept, which the players are told once the game is over.

use std::path::Path;

use chess_core::{
    ARRANGE_ACTION, Choices, Color, GameState, Move, Outcome, PointsCount, Rng, Variant, WinReason, view_for,
};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn janggi(catalog: &Catalog, mode: &str, choices: &Choices) -> Variant {
    catalog
        .compose_with(mode, "janggi", 7, choices)
        .unwrap_or_else(|error| panic!("{mode} on the janggi board: {error}"))
}

/// The side to move sets its pieces out as `lineup` says.
fn arrange(variant: &Variant, state: &mut GameState, lineup: &str) {
    let mv = state
        .legal_moves(variant)
        .into_iter()
        .find(|mv| mv.action.as_deref() == Some(ARRANGE_ACTION) && mv.promotion.as_deref() == Some(lineup))
        .unwrap_or_else(|| panic!("{} may set out '{lineup}'", state.to_move));
    state.apply(variant, &mv).expect("the arrangement is legal");
}

fn pass(variant: &Variant, state: &mut GameState) {
    let mv = state
        .legal_moves(variant)
        .into_iter()
        .find(|mv| mv.action.as_deref() == Some("pass"))
        .unwrap_or_else(|| panic!("{} may pass", state.to_move));
    state.apply(variant, &mv).expect("the pass is legal");
}

#[test]
fn under_fog_and_ambush_janggi_keeps_its_lineups_and_points() {
    let catalog = catalog();
    for mode in ["fog", "ambush"] {
        let variant = janggi(&catalog, mode, &Choices::default());
        assert!(variant.fog || variant.ambush.is_some(), "{mode} hides something");
        let ids: Vec<&str> = variant.lineups().iter().map(|lineup| lineup.id.as_str()).collect();
        assert_eq!(ids, ["inner", "outer", "left", "right"], "{mode}");
        let points = variant.points.as_ref().expect("the points of the pieces kept");
        assert_eq!(points.counts, PointsCount::Kept, "{mode}");
        assert!(GameState::new(&variant).is_arranging(), "{mode}: Black sets out first");

        // The games saved before roadmap 33 compose as they did.
        let old = Choices {
            legacy_lineups: true,
            ..Choices::default()
        };
        let variant = janggi(&catalog, mode, &old);
        assert!(
            variant.lineups().is_empty() && variant.points.is_none(),
            "{mode}, saved before"
        );
        assert!(!GameState::new(&variant).is_arranging(), "{mode}, saved before");
    }
}

#[test]
fn both_sides_know_the_lineups_and_nothing_else_of_the_other_side() {
    let catalog = catalog();
    for mode in ["fog", "ambush"] {
        let variant = janggi(&catalog, mode, &Choices::default());
        let mut cells = Vec::new();
        for black in ["inner", "outer"] {
            let mut state = GameState::new(&variant);
            arrange(&variant, &mut state, black);
            let white = view_for(&variant, &state, Color::White);
            assert!(white.arranging, "{mode}: White sets out next");
            assert_eq!(white.lineups, [black], "{mode}: White knows what Black chose");
            assert!(
                white.points.is_empty(),
                "{mode}: the points are told when the game is over"
            );
            cells.push(white.cells.clone());

            arrange(&variant, &mut state, "left");
            for color in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, color);
                assert!(!view.arranging, "{mode}: the game has begun");
                assert_eq!(view.lineups, [black, "left"], "{mode}, {color}");
                assert!(view.points.is_empty(), "{mode}, {color}: no points while the game runs");
            }
        }
        // Under fog, how Black set out its pieces changes nothing White sees on the board; without
        // it the board shows them.
        assert_eq!(
            cells[0] == cells[1],
            variant.fog,
            "{mode}: the back rank of Black is out of sight"
        );
    }
}

#[test]
fn the_points_are_told_when_both_sides_pass() {
    let catalog = catalog();
    let variant = janggi(&catalog, "fog", &Choices::default());
    let mut state = GameState::new(&variant);
    arrange(&variant, &mut state, "outer");
    arrange(&variant, &mut state, "inner");
    pass(&variant, &mut state);
    // Under fog nobody is told that the other side passed.
    assert!(!view_for(&variant, &state, Color::Black).passed);
    pass(&variant, &mut state);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Points
        }),
        "72 points a side, and 1.5 more for Black"
    );
    for color in [Color::White, Color::Black] {
        assert_eq!(view_for(&variant, &state, color).points, [72, 72], "{color}");
    }
}

#[test]
fn random_games_of_janggi_in_the_fog_keep_the_points_until_the_end() {
    let catalog = catalog();
    for mode in ["fog", "ambush"] {
        let variant = janggi(&catalog, mode, &Choices::default());
        for seed in 0..6 {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            let mut chosen: Vec<String> = Vec::new();
            for _ in 0..160 {
                if state.outcome.is_some() {
                    break;
                }
                let moves = state.legal_moves(&variant);
                let mv: Move = moves[rng.index(moves.len())].clone();
                if mv.action.as_deref() == Some(ARRANGE_ACTION) {
                    chosen.extend(mv.promotion.clone());
                }
                state.apply(&variant, &mv).expect("a legal move");
                for color in [Color::White, Color::Black] {
                    let view = view_for(&variant, &state, color);
                    assert_eq!(view.lineups, chosen, "{mode}, seed {seed}, {color}");
                    assert_eq!(
                        view.points.is_empty(),
                        state.outcome.is_none(),
                        "{mode}, seed {seed}, {color}: the points wait for the end"
                    );
                }
            }
            assert_eq!(chosen.len(), 2, "{mode}, seed {seed}: both sides set out their pieces");
        }
    }
}
