//! Roadmap 10: the new tiles (watchtower, forest, sanctuary, mud, currents, treasures, levers and
//! gates), one-way portals, the goal rule, atomic captures, jump captures and pieces that leave
//! tiles behind. Roadmap 12: the draughts rules (forced captures, chains of jumps).

mod common;

use chess_core::{
    AmbushRules, Color, Continuation, GameState, Outcome, Pending, PieceDef, Rng, TileDef, Variant, VariantDef,
    ViewCell, WinReason, movegen, view_for,
};
use common::{build, build_error, cell, custom_def, mv, play, sq, variant, variant_with_setup};

fn rows(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|row| row.to_string()).collect()
}

/// An 8-file test variant with the chess pieces, the dragon, mage and scout, and a map.
fn mapped(fog: bool, setup: &[&str], tiles: &[&str], map: &[&str]) -> VariantDef {
    let mut def = custom_def(8, fog, setup);
    def.tiles = rows(tiles);
    def.map = rows(map);
    def
}

/// A test variant with exactly the given pieces.
fn with_pieces(width: u8, fog: bool, pieces: &[&str], symbols: &[(&str, &str)], setup: &[&str]) -> VariantDef {
    VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: "Test position".to_string(),
        width,
        height: u8::try_from(setup.len()).expect("test setups are small"),
        pieces: rows(pieces),
        symbols: symbols
            .iter()
            .map(|(id, letter)| (id.to_string(), letter.to_string()))
            .collect(),
        fog,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: rows(setup),
        ..VariantDef::default()
    }
}

fn targets(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut out: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|candidate| candidate.from == sq(from) && candidate.action.is_none())
        .map(|candidate| candidate.to.to_string())
        .collect();
    out.sort();
    out
}

fn kind_at(variant: &Variant, state: &GameState, square: &str) -> Option<String> {
    state
        .board
        .get(sq(square))
        .map(|piece| variant.kind(piece.kind).id.clone())
}

fn tile_at(variant: &Variant, state: &GameState, square: &str) -> String {
    variant.tile_kind(state.board.tile(sq(square))).id.clone()
}

fn is_piece(view_cell: &ViewCell) -> bool {
    matches!(view_cell, ViewCell::Piece { .. })
}

// --- Watchtower ---

#[test]
fn a_watchtower_lets_the_piece_on_it_see_three_squares_around() {
    let setup = ["7k", "6p1", "8", "8", "3N4", "8", "8", "K7"];
    let plain = build(&custom_def(8, true, &setup));
    let tower = build(&mapped(
        true,
        &setup,
        &["watchtower"],
        &["8", "8", "8", "8", "3!4", "8", "8", "8"],
    ));
    let view = |variant: &Variant| view_for(variant, &GameState::new(variant), Color::White);
    // The knight on d4 cannot reach g7; from the tower it sees it.
    assert_eq!(cell(&view(&plain), "g7"), &ViewCell::Fog);
    assert!(is_piece(cell(&view(&tower), "g7")));
    // Four squares away stays dark.
    assert_eq!(cell(&view(&tower), "h8"), &ViewCell::Fog);
}

// --- Forest ---

const FOREST_MAP: [&str; 8] = ["8", "8", "8", "3&&3", "8", "8", "8", "8"];

fn forest(setup: &[&str]) -> Variant {
    build(&mapped(true, setup, &["forest"], &FOREST_MAP))
}

#[test]
fn a_piece_in_the_forest_is_hidden_wherever_it_stands_there() {
    // The black knight stands in the forest on d5 or on e5; the white rook on d1 is too far to
    // detect it.
    let on_d5 = forest(&["k7", "8", "8", "3n4", "8", "8", "8", "3RK3"]);
    let on_e5 = forest(&["k7", "8", "8", "4n3", "8", "8", "8", "3RK3"]);
    let (a, b) = (GameState::new(&on_d5), GameState::new(&on_e5));
    let (view_a, view_b) = (view_for(&on_d5, &a, Color::White), view_for(&on_e5, &b, Color::White));
    assert_eq!(view_a, view_b, "where a covered piece stands does not change the view");
    assert_eq!(cell(&view_a, "d5"), &ViewCell::Empty);
    assert!(view_a.legal_moves.contains(&mv("d1d8")));
    // Its own side sees it, of course.
    assert!(is_piece(cell(&view_for(&on_d5, &a, Color::Black), "d5")));
}

#[test]
fn a_slide_through_the_forest_stops_before_the_hidden_piece_and_finds_it() {
    let variant = forest(&["k7", "8", "8", "3n4", "8", "8", "8", "3RK3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d1d8")).unwrap();
    assert_eq!(event.landed, sq("d4"));
    assert_eq!(event.revealed, Some(sq("d5")));
    assert!(event.captured.is_none());
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(view.collision.map(|collision| collision.blocker), Some(sq("d5")));
    // The rook now stands next to it, close enough to see it.
    assert!(is_piece(cell(&view, "d5")));
}

#[test]
fn the_forest_does_not_hide_royal_pieces_nor_pieces_near_an_enemy() {
    let variant = forest(&["8", "8", "8", "3nk3", "3P4", "8", "8", "K3R3"]);
    let view = view_for(&variant, &GameState::new(&variant), Color::White);
    // The rook on e1 sees the king on e5, four squares away; the knight on d5 is next to the white
    // pawn on d4, which detects it.
    assert!(is_piece(cell(&view, "e5")));
    assert!(is_piece(cell(&view, "d5")));
    // Without the pawn, the knight stays hidden.
    let far = forest(&["8", "8", "8", "3nk3", "8", "8", "8", "K3R3"]);
    assert_eq!(
        cell(&view_for(&far, &GameState::new(&far), Color::White), "d5"),
        &ViewCell::Fog
    );
}

#[test]
fn the_forest_needs_fog() {
    let error = build_error(&mapped(
        false,
        &["k7", "8", "8", "8", "8", "8", "8", "K7"],
        &["forest"],
        &FOREST_MAP,
    ));
    assert!(error.contains("needs fog"), "{error}");
}

// --- Sanctuary ---

const SANCTUARY_MAP: [&str; 8] = ["8", "8", "8", "3++3", "8", "8", "8", "8"];

#[test]
fn no_move_takes_a_piece_on_a_sanctuary_except_a_royal_one() {
    let variant = build(&mapped(
        false,
        &["8", "8", "8", "3nk3", "8", "8", "8", "3RRK2"],
        &["sanctuary"],
        &SANCTUARY_MAP,
    ));
    let state = GameState::new(&variant);
    let rook = targets(&variant, &state, "d1");
    assert!(rook.contains(&"d4".to_string()) && !rook.contains(&"d5".to_string()));
    assert!(targets(&variant, &state, "e1").contains(&"e5".to_string()));
    assert!(!movegen::is_attacked(&variant, &state.board, sq("d5"), Color::White));
}

#[test]
fn an_explosion_still_kills_on_a_sanctuary() {
    let mut def = mapped(
        false,
        &["7k", "8", "8", "3n4", "4p3", "8", "8", "4RK2"],
        &["sanctuary"],
        &SANCTUARY_MAP,
    );
    def.atomic = 1;
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("e1e4")).unwrap();
    assert!(event.destroyed.iter().any(|(square, _)| *square == sq("d5")));
    assert_eq!(state.board.get(sq("d5")), None);
}

#[test]
fn a_hidden_piece_on_a_sanctuary_stops_the_move_meant_to_end_there() {
    let mut def = mapped(
        true,
        &["k7", "8", "8", "3n4", "8", "8", "8", "3RK3"],
        &["sanctuary"],
        &SANCTUARY_MAP,
    );
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    let mut knight = state.board.get(sq("d5")).unwrap();
    knight.hidden = true;
    state.board.set(sq("d5"), Some(knight));
    let event = state.apply(&variant, &mv("d1d5")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("d4"), Some(sq("d5"))));
    assert!(event.captured.is_none());
    assert_eq!(kind_at(&variant, &state, "d5").as_deref(), Some("knight"));
}

// --- Mud ---

#[test]
fn a_piece_in_the_mud_only_moves_one_square_but_sliders_cross_it() {
    let map = ["8", "8", "8", "8", "3%4", "8", "8", "8"];
    let stuck = build(&mapped(
        false,
        &["7k", "8", "8", "8", "3R4", "8", "8", "K7"],
        &["mud"],
        &map,
    ));
    let state = GameState::new(&stuck);
    assert_eq!(targets(&stuck, &state, "d4"), ["c4", "d3", "d5", "e4"]);
    let crossing = build(&mapped(
        false,
        &["7k", "8", "8", "8", "R7", "8", "8", "K7"],
        &["mud"],
        &map,
    ));
    let state = GameState::new(&crossing);
    assert!(targets(&crossing, &state, "a4").contains(&"h4".to_string()));
}

// --- Currents ---

#[test]
fn a_current_carries_the_pieces_of_the_side_that_just_moved() {
    let variant = build(&mapped(
        false,
        &["4k3", "8", "8", "8", "RB1n4", "8", "8", "4K3"],
        &["current_east"],
        &["8", "8", "8", "8", ">>>>>>>>", "8", "8", "8"],
    ));
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("e1e2")).unwrap();
    // The bishop moves first and makes room for the rook; the black knight waits for its turn.
    assert_eq!(kind_at(&variant, &state, "b4").as_deref(), Some("rook"));
    assert_eq!(kind_at(&variant, &state, "c4").as_deref(), Some("bishop"));
    assert_eq!(kind_at(&variant, &state, "d4").as_deref(), Some("knight"));
    assert_eq!(event.pushed.len(), 2);
    play(&variant, &mut state, &["e8e7"]);
    assert_eq!(kind_at(&variant, &state, "e4").as_deref(), Some("knight"));
    play(&variant, &mut state, &["e2e1", "e7e8", "e1e2", "e8e7", "e2e1", "e7e8"]);
    assert_eq!(kind_at(&variant, &state, "h4").as_deref(), Some("knight"));
    // At the edge it has nowhere to go and stays.
    play(&variant, &mut state, &["e1e2", "e8e7"]);
    assert_eq!(kind_at(&variant, &state, "h4").as_deref(), Some("knight"));
}

// --- Treasure ---

#[test]
fn a_treasure_turns_the_first_piece_to_reach_it_and_vanishes() {
    let variant = build(&mapped(
        false,
        &["4k3", "8", "8", "8", "8", "8", "1N6", "4K3"],
        &["treasure"],
        &["8", "8", "8", "8", "8", "3$4", "3$4", "8"],
    ));
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("b2d3")).unwrap();
    assert_eq!(kind_at(&variant, &state, "d3").as_deref(), Some("dragon"));
    assert_eq!(tile_at(&variant, &state, "d3"), "plain");
    assert_eq!(event.transformed, variant.kind_by_id("dragon"));
    // A royal piece leaves it alone.
    play(&variant, &mut state, &["e8e7", "e1d2"]);
    assert_eq!(kind_at(&variant, &state, "d2").as_deref(), Some("king"));
    assert_eq!(tile_at(&variant, &state, "d2"), "treasure");
}

// --- Levers and gates ---

#[test]
fn a_lever_flips_every_gate_and_pushes_the_pieces_out_of_closing_gates() {
    let variant = build(&mapped(
        false,
        &["4k3", "8", "8", "5p2", "8", "8", "8", "1N2K3"],
        &["lever", "gate", "gate_open"],
        &["8", "8", "8", "||||::::", "8", "2?5", "8", "8"],
    ));
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("b1c3")).unwrap();
    assert_eq!(tile_at(&variant, &state, "a5"), "gate_open");
    assert_eq!(tile_at(&variant, &state, "f5"), "gate");
    // The pawn on f5 falls back towards its own side, then away from the a-file.
    assert_eq!(kind_at(&variant, &state, "g6").as_deref(), Some("pawn"));
    assert_eq!(event.pushed.len(), 1);
    // Pressing it again flips them back.
    play(&variant, &mut state, &["e8e7", "c3b1", "e7e8", "b1c3"]);
    assert_eq!(tile_at(&variant, &state, "a5"), "gate");
    assert_eq!(tile_at(&variant, &state, "f5"), "gate_open");
}

#[test]
fn switches_need_capture_royal_and_gates_to_flip() {
    let setup = ["4k3", "8", "8", "8", "8", "8", "8", "4K3"];
    let mut def = mapped(
        false,
        &setup,
        &["lever", "gate", "gate_open"],
        &["8", "8", "8", "8", "8", "2?5", "8", "8"],
    );
    def.win = "checkmate".to_string();
    assert!(build_error(&def).contains("capture_royal"));
    let lonely = mapped(false, &setup, &["lever"], &["8", "8", "8", "8", "8", "2?5", "8", "8"]);
    assert!(build_error(&lonely).contains("no tile of this variant flips"));
    let half = mapped(
        false,
        &setup,
        &["lever", "gate"],
        &["8", "8", "8", "8", "8", "2?5", "8", "8"],
    );
    assert!(build_error(&half).contains("gate_open"));
}

#[test]
fn bad_tiles_are_rejected() {
    let base = "id = \"odd\"\nname = \"Odd\"\nsymbol = \"~\"\n";
    for (extra, expected) in [
        ("drift = [2, 0]\n", "one king step"),
        ("drift = [0, 0]\n", "one king step"),
        ("switch = true\nflips_to = \"gate\"\n", "cannot flip itself"),
        ("explodes = 1\nswitch = true\n", "cannot be combined"),
        ("explodes = 1\nslows = true\n", "no other effect"),
        ("enter = \"none\"\nsanctuary = true\n", "enter = \"none\""),
        ("flips_to = \"odd\"\n", "another tile"),
        ("sight = 40\n", "larger than the largest board"),
        ("transforms_to = \"Queen\"\n", "not a valid piece id"),
    ] {
        let error = TileDef::from_toml(&format!("{base}{extra}")).unwrap_err().to_string();
        assert!(error.contains(expected), "{extra}: {error}");
    }
}

#[test]
fn treasures_must_name_a_piece_of_the_variant_that_is_not_royal() {
    let setup = ["4k3", "8", "8", "8", "8", "8", "8", "4K3"];
    let map = ["8", "8", "8", "8", "8", "3$4", "8", "8"];
    let mut def = mapped(false, &setup, &["treasure"], &map);
    def.pieces.retain(|id| id != "dragon");
    assert!(build_error(&def).contains("'dragon', which is not in the pieces"));
}

// --- One-way portals ---

#[test]
fn a_one_way_portal_only_sends_pieces_from_its_entrance() {
    let mut def = custom_def(8, false, &["4k3", "8", "7R", "8", "8", "8", "8", "3RK3"]);
    def.one_way_portals = vec![["d3".to_string(), "d6".to_string()]];
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    // The exit is an ordinary square: a slide crosses it.
    assert!(targets(&variant, &state, "h6").contains(&"a6".to_string()));
    let event = state.apply(&variant, &mv("d1d3")).unwrap();
    assert_eq!(event.landed, sq("d6"));
    play(&variant, &mut state, &["e8e7", "d6d4"]);
    assert_eq!(kind_at(&variant, &state, "d4").as_deref(), Some("rook"));
    let portal = variant.info().portals[0];
    assert!(portal.one_way && portal.a == sq("d3") && portal.b == sq("d6"));
}

#[test]
fn terrain_events_may_not_touch_a_portal_exit() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.tiles = vec!["rock".to_string()];
    def.one_way_portals = vec![["d3".to_string(), "d6".to_string()]];
    def.events = vec![chess_core::EventDef {
        at_ply: Some(4),
        every: None,
        first: None,
        set: vec![["d6".to_string(), "rock".to_string()]],
    }];
    assert!(build_error(&def).contains("portal end"));
}

// --- Goal ---

#[test]
fn the_king_that_reaches_the_hill_wins() {
    let variant = variant("hill");
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e2e3", "e7e6", "e1e2", "e8e7", "e2d3", "e7d6"]);
    assert_eq!(state.outcome, None);
    play(&variant, &mut state, &["d3d4"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Goal,
        })
    );
    assert_eq!(
        variant.info().goal.map(|goal| goal.pieces),
        Some(vec!["king".to_string()])
    );
}

#[test]
fn a_goal_piece_may_not_start_inside_its_goal() {
    let mut def = common::variant_def("hill");
    def.setup = rows(&["4k3", "8", "8", "8", "3K4", "8", "8", "8"]);
    assert!(build_error(&def).contains("inside its goal"));
    let mut def = common::variant_def("hill");
    def.goal.as_mut().unwrap().zone = "nowhere".to_string();
    assert!(build_error(&def).contains("does not define"));
}

#[test]
fn the_race_is_won_on_the_far_side() {
    let variant = variant_with_setup("race-fog", &["8", "8", "1K6", "8", "8", "8", "6k1", "8"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["b6b7", "g2g3", "b7b8"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Goal,
        })
    );
}

// --- Atomic ---

#[test]
fn an_atomic_capture_blows_up_the_neighbours_and_the_capturer() {
    let variant = variant_with_setup("atomic", &["8", "8", "8", "3nk3", "8", "8", "8", "3RK3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d1d5")).unwrap();
    assert_eq!(event.captured_on, Some(sq("d5")));
    let dead: Vec<_> = event.destroyed.iter().map(|(square, _)| *square).collect();
    assert!(dead.contains(&sq("d5")) && dead.contains(&sq("e5")), "{dead:?}");
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured,
        })
    );
}

#[test]
fn when_both_kings_blow_up_the_mover_wins() {
    let variant = variant_with_setup("atomic", &["8", "8", "4k3", "4n3", "4K3", "8", "8", "8"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e4e5"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured,
        })
    );
    let mut def = common::variant_def("atomic");
    def.win = "checkmate".to_string();
    assert!(build_error(&def).contains("capture_royal"));
}

// --- Jump captures ---

fn draughts(width: u8, fog: bool, setup: &[&str]) -> Variant {
    build(&with_pieces(
        width,
        fog,
        &["king", "checker", "checker_king", "locust", "panther"],
        &[("checker_king", "D"), ("panther", "A")],
        setup,
    ))
}

#[test]
fn a_checker_jumps_an_enemy_next_to_it_onto_the_empty_square_behind() {
    let variant = draughts(8, false, &["k7", "8", "8", "4c3", "3C4", "2c5", "8", "7K"]);
    let state = GameState::new(&variant);
    // Forward step to c5 (e5 is taken); jumps over e5 to f6 and back over c3 to b2.
    assert_eq!(targets(&variant, &state, "d4"), ["b2", "c5", "f6"]);
    let mut after = state.clone();
    let event = after.apply(&variant, &mv("d4f6")).unwrap();
    assert_eq!(event.captured_on, Some(sq("e5")));
    assert_eq!(after.board.get(sq("e5")), None);
    assert_eq!(kind_at(&variant, &after, "f6").as_deref(), Some("checker"));
    // With the square behind taken there is no jump.
    let blocked = draughts(8, false, &["k7", "8", "5c2", "4c3", "3C4", "8", "8", "7K"]);
    assert_eq!(targets(&blocked, &GameState::new(&blocked), "d4"), ["c5"]);
}

#[test]
fn a_crowned_checker_jumps_from_afar_and_a_checker_is_crowned_on_the_last_rank() {
    let variant = draughts(8, false, &["k7", "1C6", "8", "8", "3c4", "8", "8", "D6K"]);
    let state = GameState::new(&variant);
    let king = targets(&variant, &state, "a1");
    assert!(
        king.contains(&"e5".to_string()) && !king.contains(&"f6".to_string()),
        "{king:?}"
    );
    let moves = state.legal_moves(&variant);
    assert!(moves.contains(&mv("b7c8=checker_king")));
    assert!(!moves.contains(&mv("b7c8")));
}

#[test]
fn a_locust_gives_check_by_jumping_the_king() {
    let mut def = with_pieces(
        8,
        false,
        &["king", "locust"],
        &[],
        &["8", "8", "8", "4k3", "8", "8", "8", "L6K"],
    );
    def.win = "checkmate".to_string();
    let variant = build(&def);
    let state = GameState::from_board(&variant, variant.initial_board(), Color::Black, None, 0, 0, None).unwrap();
    assert!(state.in_check(&variant));
    let escapes = targets(&variant, &state, "e5");
    assert!(
        !escapes.contains(&"d4".to_string()) && escapes.contains(&"e6".to_string()),
        "{escapes:?}"
    );
    // A piece on the landing square blocks the jump.
    let mut def = with_pieces(
        8,
        false,
        &["king", "locust"],
        &[],
        &["8", "8", "5l2", "4k3", "8", "8", "8", "L6K"],
    );
    def.win = "checkmate".to_string();
    let variant = build(&def);
    let state = GameState::from_board(&variant, variant.initial_board(), Color::Black, None, 0, 0, None).unwrap();
    assert!(!state.in_check(&variant));
}

#[test]
fn under_fog_a_jumper_sees_where_it_would_land_and_nothing_further() {
    // A black piece on f6 or none: the white checker sees f6 either way, so the views differ only
    // there, and nothing beyond it is seen.
    let full = draughts(8, true, &["k7", "6c1", "5c2", "4c3", "3C4", "8", "8", "7K"]);
    let view = view_for(&full, &GameState::new(&full), Color::White);
    assert!(is_piece(cell(&view, "f6")));
    assert_eq!(cell(&view, "g7"), &ViewCell::Fog);
    assert!(!view.legal_moves.contains(&mv("d4f6")));
    // What stands beyond the landing square does not change the view.
    let empty_far = draughts(8, true, &["k7", "8", "5c2", "4c3", "3C4", "8", "8", "7K"]);
    assert_eq!(view, view_for(&empty_far, &GameState::new(&empty_far), Color::White));
}

#[test]
fn a_hidden_piece_on_the_landing_square_stops_the_jump() {
    let mut def = with_pieces(
        8,
        true,
        &["king", "checker", "checker_king"],
        &[("checker_king", "D")],
        &["k7", "8", "5c2", "4c3", "3C4", "8", "8", "7K"],
    );
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    let mut hidden = state.board.get(sq("f6")).unwrap();
    hidden.hidden = true;
    state.board.set(sq("f6"), Some(hidden));
    assert!(state.legal_moves(&variant).contains(&mv("d4f6")));
    let event = state.apply(&variant, &mv("d4f6")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("d4"), Some(sq("f6"))));
    assert!(event.captured.is_none());
    assert_eq!(kind_at(&variant, &state, "e5").as_deref(), Some("checker"));
}

#[test]
fn jump_rules_only_capture() {
    let text = "id = \"hopper\"\nname = \"Hopper\"\nsymbol = \"H\"\nvalue = 100\n\n[[moves]]\nkind = \"jump\"\nvectors = [[1, 1]]\n";
    let error = PieceDef::from_toml(text).unwrap_err().to_string();
    assert!(error.contains("only captures"), "{error}");
}

// --- Draughts rules: forced captures and chains of jumps ---

/// The draughts test variant with `forced_capture` and `chain_captures` set as asked.
fn draughts_rules(fog: bool, forced: bool, chain: bool, setup: &[&str]) -> Variant {
    let mut def = with_pieces(
        8,
        fog,
        &["king", "checker", "checker_king"],
        &[("checker_king", "D")],
        setup,
    );
    def.forced_capture = forced;
    def.chain_captures = chain;
    build(&def)
}

fn chain_at(square: &str) -> Option<Pending> {
    Some(Pending {
        square: sq(square),
        moves_left: 1,
        may_stop: false,
        chain: true,
        any_piece: false,
        ..Pending::default()
    })
}

#[test]
fn a_forced_capture_leaves_only_the_captures() {
    let setup = ["k7", "8", "8", "4c3", "3C4", "8", "8", "7K"];
    let free = draughts_rules(false, false, false, &setup);
    let free_moves = GameState::new(&free).legal_moves(&free);
    assert!(free_moves.contains(&mv("d4c5")) && free_moves.contains(&mv("h1g1")));
    let forced = draughts_rules(false, true, false, &setup);
    let mut state = GameState::new(&forced);
    assert_eq!(state.legal_moves(&forced), [mv("d4f6")]);
    for quiet in ["d4c5", "h1g1"] {
        let error = state.clone().apply(&forced, &mv(quiet)).unwrap_err().to_string();
        assert!(error.contains("capturing is forced"), "{error}");
    }
    // Any capture will do, the king's too.
    let both = draughts_rules(false, true, false, &["k7", "8", "8", "4c3", "3C4", "8", "6c1", "7K"]);
    let mut moves = GameState::new(&both).legal_moves(&both);
    moves.sort_by_key(ToString::to_string);
    assert_eq!(moves, [mv("d4f6"), mv("h1g2")]);
    // With nothing to take every move is open.
    play(&forced, &mut state, &["d4f6"]);
    assert!(state.legal_moves(&forced).len() > 1);
}

#[test]
fn under_checkmate_a_forced_capture_must_still_answer_the_check() {
    // The rook on a1 checks the king on h1; the jump c3e5 takes a piece but leaves the check.
    let mut def = with_pieces(
        8,
        false,
        &["king", "rook", "checker", "checker_king"],
        &[("checker_king", "D")],
        &["k7", "8", "8", "8", "3c4", "2C5", "8", "r6K"],
    );
    def.win = "checkmate".to_string();
    def.forced_capture = true;
    let variant = build(&def);
    let state = GameState::new(&variant);
    assert!(state.in_check(&variant));
    let mut moves = state.legal_moves(&variant);
    moves.sort_by_key(ToString::to_string);
    assert_eq!(moves, [mv("h1g2"), mv("h1h2")]);
    assert!(state.clone().apply(&variant, &mv("h1g2")).is_ok());
}

#[test]
fn a_forced_capture_also_rules_out_the_ambush() {
    let mut def = with_pieces(
        8,
        true,
        &["king", "checker", "checker_king"],
        &[("checker_king", "D")],
        &["k7", "8", "8", "4c3", "3C4", "8", "C7", "7K"],
    );
    def.forced_capture = true;
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    let variant = build(&def);
    let state = GameState::new(&variant);
    assert_eq!(state.legal_moves(&variant), [mv("d4f6")]);
    let error = state
        .clone()
        .apply(&variant, &mv("a2a2*ambush"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("capturing is forced"), "{error}");
    // Without a capture the ambush is back.
    let quiet = {
        let mut def = def.clone();
        def.setup = rows(&["k7", "8", "8", "8", "3C4", "8", "C7", "7K"]);
        build(&def)
    };
    assert!(GameState::new(&quiet).legal_moves(&quiet).contains(&mv("a2a2*ambush")));
}

#[test]
fn under_fog_a_forced_capture_counts_only_pieces_in_sight() {
    // A blinker may teleport onto d5 in the fog: what stands there must not force anything.
    let build_fogged = |setup: &[&str]| {
        let mut def = with_pieces(
            8,
            true,
            &["king", "blinker", "checker", "checker_king"],
            &[("checker_king", "D")],
            setup,
        );
        def.forced_capture = true;
        build(&def)
    };
    let hidden = build_fogged(&["7k", "8", "8", "3c4", "8", "8", "8", "T6K"]);
    let empty = build_fogged(&["7k", "8", "8", "8", "8", "8", "8", "T6K"]);
    let view = view_for(&hidden, &GameState::new(&hidden), Color::White);
    assert_eq!(cell(&view, "d5"), &ViewCell::Fog);
    assert_eq!(view, view_for(&empty, &GameState::new(&empty), Color::White));
    assert!(view.legal_moves.contains(&mv("h1g1")) && view.legal_moves.contains(&mv("a1d5")));
    // A piece in sight does force the capture.
    let seen = build_fogged(&["7k", "8", "8", "3c4", "8", "8", "1c6", "T6K"]);
    assert_eq!(GameState::new(&seen).legal_moves(&seen), [mv("a1b2")]);
}

#[test]
fn a_chain_of_jumps_goes_on_with_the_same_piece() {
    let setup = ["k7", "8", "8", "4c3", "8", "2c5", "1C6", "7K"];
    let variant = draughts_rules(false, true, true, &setup);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("b2d4")).unwrap();
    assert_eq!(event.captured_on, Some(sq("c3")));
    assert_eq!(state.pending, chain_at("d4"));
    assert_eq!((state.to_move, state.ply), (Color::White, 0));
    // Only the next jump: no quiet step, no other piece, no stop.
    assert_eq!(state.legal_moves(&variant), [mv("d4f6")]);
    for wrong in ["d4c5", "h1g1", "d4d4*stop"] {
        assert!(state.clone().apply(&variant, &mv(wrong)).is_err(), "{wrong}");
    }
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.continuation,
        Some(Continuation {
            square: sq("d4"),
            moves_left: 1,
            may_stop: false,
            chain: true,
            any_piece: false,
            struck: Vec::new(),
            deploy: false,
            again: None,
            duck: false,
            spares_royals: false,
            spent: Vec::new(),
        })
    );
    assert_eq!(view_for(&variant, &state, Color::Black).continuation, None);
    // The second jump ends the turn: nothing is left to take.
    play(&variant, &mut state, &["d4f6"]);
    assert_eq!((state.to_move, state.ply, state.pending), (Color::Black, 1, None));
    assert_eq!(state.board.get(sq("e5")), None);
    // Without the rule the first jump ends the turn.
    let single = draughts_rules(false, true, false, &setup);
    let mut state = GameState::new(&single);
    play(&single, &mut state, &["b2d4"]);
    assert_eq!((state.to_move, state.pending), (Color::Black, None));
}

#[test]
fn a_crowned_checker_chains_its_long_jumps() {
    let variant = draughts_rules(false, true, true, &["k7", "8", "5c2", "8", "8", "2c5", "8", "D6K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1d4"]);
    assert_eq!(state.pending, chain_at("d4"));
    assert_eq!(state.legal_moves(&variant), [mv("d4g7")]);
    play(&variant, &mut state, &["d4g7"]);
    assert_eq!((state.to_move, state.pending), (Color::Black, None));
    assert_eq!(
        state
            .board
            .pieces()
            .filter(|(_, piece)| piece.color == Color::Black)
            .count(),
        1
    );
}

#[test]
fn a_checker_crowned_by_a_jump_ends_the_chain() {
    // From h8 the new crowned checker could jump d4, but the crowning ends the turn.
    let variant = draughts_rules(false, true, true, &["k7", "6c1", "5C2", "8", "3c4", "8", "8", "7K"]);
    let mut state = GameState::new(&variant);
    assert_eq!(state.legal_moves(&variant), [mv("f6h8=checker_king")]);
    play(&variant, &mut state, &["f6h8=checker_king"]);
    assert_eq!((state.to_move, state.pending), (Color::Black, None));
    assert_eq!(kind_at(&variant, &state, "h8").as_deref(), Some("checker_king"));
}

#[test]
fn taking_the_king_ends_the_chain_and_the_game() {
    let variant = draughts_rules(false, true, true, &["8", "8", "8", "4c3", "8", "2k5", "1C6", "7K"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["b2d4"]);
    assert_eq!(state.pending, None);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured,
        })
    );
}

#[test]
fn chain_captures_need_a_jumping_piece_and_capture_royal() {
    let mut def = with_pieces(
        8,
        false,
        &["king", "queen"],
        &[],
        &["k7", "8", "8", "8", "8", "8", "8", "Q6K"],
    );
    def.chain_captures = true;
    let error = build_error(&def);
    assert!(error.contains("needs a piece that captures by jumping"), "{error}");
    let mut def = with_pieces(
        8,
        false,
        &["king", "checker", "checker_king"],
        &[("checker_king", "D")],
        &["k7", "8", "8", "8", "8", "8", "C7", "7K"],
    );
    def.chain_captures = true;
    def.win = "checkmate".to_string();
    let error = build_error(&def);
    assert!(error.contains("only works with win = \"capture_royal\""), "{error}");
    // A forced capture goes with check: the captures are picked among the legal moves.
    def.chain_captures = false;
    def.forced_capture = true;
    build(&def);
}

#[test]
fn checkers_10_plays_by_the_draughts_rules() {
    let variant = variant("checkers-10");
    assert!(variant.forced_capture && variant.chain_captures);
    // In random games every move list either captures with every move or with none, and a
    // chain only offers the jumps of its piece.
    let mut chains = 0;
    for seed in 0..3 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() {
            let moves = state.legal_moves(&variant);
            let captures: Vec<bool> = moves
                .iter()
                .map(|mv| state.clone().apply(&variant, mv).unwrap().captured.is_some())
                .collect();
            assert!(
                captures.iter().all(|&takes| takes) || captures.iter().all(|&takes| !takes),
                "seed {seed}, ply {}: {moves:?}",
                state.ply
            );
            if let Some(pending) = state.pending {
                chains += 1;
                assert!(pending.chain);
                assert!(moves.iter().all(|mv| mv.from == pending.square) && captures.iter().all(|&takes| takes));
            }
            let choice = moves[rng.index(moves.len())].clone();
            state.apply(&variant, &choice).unwrap();
        }
    }
    assert!(chains > 0, "random games should run into a chain of jumps");
}

// --- Pieces that leave tiles ---

#[test]
fn a_mason_leaves_a_rock_on_the_plain_squares_it_leaves() {
    let mut def = with_pieces(
        8,
        false,
        &["king", "mason"],
        &[],
        &["4k3", "8", "8", "8", "M7", "8", "8", "4K3"],
    );
    def.tiles = vec!["rock".to_string()];
    def.portals = vec![["a4".to_string(), "h5".to_string()]];
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    // It starts on a portal end, which stays plain.
    play(&variant, &mut state, &["a4b4", "e8e7"]);
    assert_eq!(tile_at(&variant, &state, "a4"), "plain");
    play(&variant, &mut state, &["b4c4"]);
    assert_eq!(tile_at(&variant, &state, "b4"), "rock");
    // It may not go back onto its own rock.
    let back = movegen::destinations_from(&variant, &state.board, sq("c4"));
    assert!(!back.contains(&sq("b4")) && back.contains(&sq("d4")), "{back:?}");
    assert!(variant.map_changes_with_moves());
}

#[test]
fn a_tile_left_behind_must_be_in_the_variant() {
    let def = with_pieces(
        8,
        false,
        &["king", "mason"],
        &[],
        &["4k3", "8", "8", "8", "M7", "8", "8", "4K3"],
    );
    assert!(build_error(&def).contains("not in the tiles of this variant"));
    let mut def = def;
    def.tiles = vec!["bomb".to_string()];
    let mason = common::piece_defs()
        .into_iter()
        .find(|piece| piece.id == "mason")
        .unwrap();
    let mut bomber = mason.clone();
    bomber.leaves_tile = "bomb".to_string();
    let pieces: Vec<PieceDef> = common::piece_defs()
        .into_iter()
        .map(|piece| if piece.id == "mason" { bomber.clone() } else { piece })
        .collect();
    let error = Variant::build(&def, &pieces, &common::tile_defs())
        .unwrap_err()
        .to_string();
    assert!(error.contains("may not lay bombs"), "{error}");
    let mut both = mason;
    both.leaves = "pawn".to_string();
    assert!(both.validate().unwrap_err().to_string().contains("pick one"));
}

// --- The new variants keep their secrets ---

/// True when some piece of `viewer` stands close enough to `square` to detect what is there.
fn detected(variant: &Variant, state: &GameState, square: chess_core::Square, viewer: Color) -> bool {
    state.board.pieces().any(|(at, piece)| {
        let range = variant.kind(piece.kind).detect;
        piece.color == viewer
            && range > 0
            && at.file.abs_diff(square.file) <= range
            && at.rank.abs_diff(square.rank) <= range
    })
}

#[test]
fn random_games_on_the_new_fog_maps_keep_the_secrets() {
    for id in [
        "forest-fog",
        "marsh-fog",
        "builders-fog",
        "necropolis-fog",
        "legends-12",
        "hill-fog",
        "race-fog",
        "flag-fog",
    ] {
        let variant = variant(id);
        for seed in 0..3 {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            let mut steps = 0;
            while state.outcome.is_none() && steps < 300 {
                steps += 1;
                for viewer in [Color::White, Color::Black] {
                    let view = view_for(&variant, &state, viewer);
                    assert_eq!(view.tiles, state.board.tiles(), "{id}: the map is public");
                    assert_eq!(view.opponent_last_move, None, "{id}: played in the fog");
                    for (square, piece) in state.board.pieces() {
                        let covered =
                            variant.tile_kind(state.board.tile(square)).conceals && !variant.kind(piece.kind).royal;
                        if (piece.hidden || covered)
                            && piece.color != viewer
                            && !detected(&variant, &state, square, viewer)
                        {
                            assert!(
                                !is_piece(&view.cells[state.board.index(square)]),
                                "{id}, seed {seed}: {viewer} sees the concealed piece on {square}"
                            );
                        }
                    }
                }
                let moves = view_for(&variant, &state, state.to_move).legal_moves;
                assert_eq!(moves, state.legal_moves(&variant));
                let choice = moves[rng.index(moves.len())].clone();
                state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("{id}, seed {seed}: {choice} was offered but refused: {error}"));
            }
        }
    }
}

#[test]
fn every_new_variant_plays_to_the_end() {
    for id in [
        "atomic",
        "beasts-10",
        "checkers-10",
        "hill",
        "labyrinth-12",
        "sanctum-10",
        "forest-fog",
        "marsh-fog",
        "builders-fog",
        "necropolis-fog",
        "legends-12",
        "hill-fog",
        "race-fog",
        "flag-fog",
    ] {
        let variant = variant(id);
        let first = common::random_game(&variant, 5);
        assert!(first.outcome.is_some(), "{id}: the game should be over");
        let again = common::random_game(&variant, 5);
        assert_eq!(first.history, again.history, "{id}: same seed, same game");
    }
}
