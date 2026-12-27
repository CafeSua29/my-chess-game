//! Roadmap 24: ground that reacts to the pieces (traps, tiles that change when a piece steps on them
//! or leaves them) and portals that move on a schedule.

mod common;

use chess_core::{
    AmbushRules, Color, GameState, Outcome, Portal, PortalCycleDef, Rng, TileDef, Variant, VariantDef, WinReason,
    movegen, view_for,
};
use common::{build, build_error, custom_def, mv, play, sq, variant};

/// An 8x8 test variant with the shipped test pieces, some tiles and a map.
fn mapped(fog: bool, setup: [&str; 8], tiles: &[&str], map: [&str; 8]) -> VariantDef {
    VariantDef {
        tiles: tiles.iter().map(|id| id.to_string()).collect(),
        map: map.iter().map(|row| row.to_string()).collect(),
        ..custom_def(8, fog, &setup)
    }
}

fn tile(variant: &Variant, state: &GameState, square: &str) -> String {
    variant.tile_kind(state.board.tile(sq(square))).id.clone()
}

fn kind(variant: &Variant, state: &GameState, square: &str) -> Option<String> {
    state
        .board
        .get(sq(square))
        .map(|piece| variant.kind(piece.kind).id.clone())
}

#[test]
fn a_trap_swallows_the_first_piece_and_is_gone() {
    let def = mapped(
        false,
        ["4k3", "8", "8", "8", "8", "8", "8", "R2QK3"],
        &["trap"],
        ["8", "8", "8", "8", "8", "(7", "8", "8"],
    );
    let variant = build(&def);
    let start = GameState::new(&variant);
    // The rook slides over the trap, but stopping there is the end of it.
    let mut state = start.clone();
    play(&variant, &mut state, &["a1a4"]);
    assert_eq!(kind(&variant, &state, "a4").as_deref(), Some("rook"));
    let mut state = start.clone();
    let event = state.apply(&variant, &mv("a1a3")).unwrap();
    assert_eq!(event.destroyed.len(), 1);
    assert_eq!(
        (kind(&variant, &state, "a3"), tile(&variant, &state, "a3")),
        (None, "plain".to_string())
    );
    assert_eq!(state.to_move, Color::Black);
    // The next one finds plain ground.
    play(&variant, &mut state, &["e8f8", "d1d3", "f8e8", "d3a3"]);
    assert_eq!(kind(&variant, &state, "a3").as_deref(), Some("queen"));
}

#[test]
fn kings_do_not_fall_into_a_trap_and_a_bomb_proof_piece_climbs_out() {
    let mut def = variant_with_trap();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1e2"]);
    assert_eq!(kind(&variant, &state, "e2").as_deref(), Some("king"));
    assert_eq!(
        tile(&variant, &state, "e2"),
        "trap",
        "it is still there for the next piece"
    );
    def.pieces.push("zealot".to_string());
    def.setup[7] = "3ZK3".to_string();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    assert!(variant.kind(variant.kind_by_id("zealot").unwrap()).bomb_proof);
    play(&variant, &mut state, &["d1e2"]);
    assert_eq!(kind(&variant, &state, "e2").as_deref(), Some("zealot"));
    assert_eq!(tile(&variant, &state, "e2"), "plain");
}

fn variant_with_trap() -> VariantDef {
    mapped(
        false,
        ["4k3", "8", "8", "8", "8", "8", "8", "4K3"],
        &["trap"],
        ["8", "8", "8", "8", "8", "8", "....(3", "8"],
    )
}

#[test]
fn ice_cracks_and_melts_as_pieces_leave_it() {
    let variant = build(&mapped(
        false,
        ["4k3", "8", "8", "8", "8", "8", "8", "R3K3"],
        &["thin_ice", "cracked_ice", "water"],
        ["8", "8", "8", "8", "//6", "8", "8", "8"],
    ));
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a4"]);
    assert_eq!(tile(&variant, &state, "a4"), "thin_ice", "it holds the piece");
    play(&variant, &mut state, &["e8f8", "a4b4", "f8e8"]);
    assert_eq!(tile(&variant, &state, "a4"), "cracked_ice");
    play(&variant, &mut state, &["b4a4", "e8f8", "a4a8", "f8e8"]);
    assert_eq!(tile(&variant, &state, "a4"), "water");
    assert_eq!(tile(&variant, &state, "b4"), "cracked_ice");
    // A rook no longer slides past the water.
    let reached = movegen::destinations_from(&variant, &state.board, sq("a8"));
    assert!(reached.contains(&sq("a4")) && !reached.contains(&sq("a3")));
    // Both players see the ice go: the map is public.
    for color in [Color::White, Color::Black] {
        assert_eq!(view_for(&variant, &state, color).tiles, state.board.tiles());
    }
}

#[test]
fn a_piece_left_behind_keeps_the_ground_as_it_is() {
    // The square is only left when nothing stands on it: here a lure changes places with its king.
    let mut def = mapped(
        false,
        ["4k3", "8", "8", "8", "8", "8", "8", "L3K3"],
        &["thin_ice", "cracked_ice", "water"],
        ["8", "8", "8", "8", "8", "8", "8", "/7"],
    );
    def.pieces.push("lure".to_string());
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    let swap = state
        .legal_moves(&variant)
        .into_iter()
        .find(|mv| mv.from == sq("a1") && mv.to == sq("e1"))
        .expect("the lure swaps with the king");
    state.apply(&variant, &swap).unwrap();
    assert_eq!(kind(&variant, &state, "a1").as_deref(), Some("king"));
    assert_eq!(tile(&variant, &state, "a1"), "thin_ice");
}

#[test]
fn soft_ground_turns_to_mud_and_may_throw_a_piece_off() {
    let variant = build(&mapped(
        false,
        ["4k3", "8", "8", "8", "8", "8", "8", "R3K3"],
        &["soft_ground", "mud"],
        ["8", "8", "8", "8", "}7", "8", "8", "8"],
    ));
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a4"]);
    assert_eq!(tile(&variant, &state, "a4"), "mud");
    play(&variant, &mut state, &["e8f8"]);
    assert_eq!(
        movegen::destinations_from(&variant, &state.board, sq("a4")).len(),
        3,
        "stuck: one square at a time"
    );

    // A tile that closes under the piece pushes it to the nearest free square.
    let shut =
        TileDef::from_toml("id = \"trapdoor\"\nname = \"Trapdoor\"\nsymbol = \"(\"\ntrodden_to = \"wall\"\n").unwrap();
    let mut tiles = common::tile_defs();
    tiles.push(shut);
    let def = mapped(
        false,
        ["4k3", "8", "8", "8", "8", "8", "8", "R3K3"],
        &["trapdoor", "wall"],
        ["8", "8", "8", "8", "(7", "8", "8", "8"],
    );
    let variant = Variant::build(&def, &common::piece_defs(), &tiles).unwrap();
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1a4")).unwrap();
    assert_eq!(event.pushed.len(), 1);
    assert_eq!(tile(&variant, &state, "a4"), "wall");
    // White falls back towards its own side.
    assert_eq!(kind(&variant, &state, "a3").as_deref(), Some("rook"));
}

#[test]
fn a_sapling_hides_the_piece_it_grows_around() {
    let variant = build(&mapped(
        true,
        ["r3k3", "8", "8", "8", "8", "8", "8", "R3K3"],
        &["sapling", "forest"],
        ["8", "8", "8", "8", "[7", "8", "8", "8"],
    ));
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a4"]);
    assert_eq!(tile(&variant, &state, "a4"), "forest");
    let black = view_for(&variant, &state, Color::Black);
    // The rook on a8 looks down the file, and is not told of a piece on a4.
    assert_eq!(common::cell(&black, "a4"), &chess_core::ViewCell::Empty);
    assert!(black.legal_moves.contains(&mv("a8a1")));
    // The tile is public, like every change of the map.
    assert_eq!(black.tiles, state.board.tiles());
}

/// Kings and a white rook; the portals start at a4-h5, then stand at c3-f6, then are closed.
fn wandering(win: &str) -> VariantDef {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "R3K3"]);
    def.win = win.to_string();
    if win == "checkmate" {
        def.pieces = ["king", "rook"].map(String::from).to_vec();
    }
    def.portals = vec![["a4", "h5"].map(String::from)];
    def.portal_cycle = Some(PortalCycleDef {
        every: 2,
        stops: vec![vec![["c3", "f6"].map(String::from)], Vec::new()],
    });
    def
}

#[test]
fn portals_move_on_schedule() {
    let variant = build(&wandering("capture_royal"));
    let mut state = GameState::new(&variant);
    let ends = |state: &GameState| -> Vec<(String, String)> {
        let view = view_for(&variant, state, state.to_move);
        let portals: Vec<Portal> = view.portals.expect("they move");
        portals.iter().map(|p| (p.a.to_string(), p.b.to_string())).collect()
    };
    let pair = |a: &str, b: &str| vec![(a.to_string(), b.to_string())];
    assert_eq!(ends(&state), pair("a4", "h5"));
    assert_eq!(view_for(&variant, &state, Color::White).next_terrain_change, Some(2));
    // Stepping on the portal goes through it.
    let mut through = state.clone();
    assert_eq!(through.apply(&variant, &mv("a1a4")).unwrap().landed, sq("h5"));
    play(&variant, &mut state, &["e1e2", "e8e7"]);
    assert_eq!(ends(&state), pair("c3", "f6"));
    // a4 is an ordinary square now, and the rook slides on past it.
    let mut slid = state.clone();
    assert_eq!(slid.apply(&variant, &mv("a1a4")).unwrap().landed, sq("a4"));
    play(&variant, &mut state, &["a1a3", "e7e8"]);
    // Ply 4: the portals are closed.
    assert_eq!(ends(&state), Vec::new());
    let event = state.clone().apply(&variant, &mv("a3c3")).unwrap();
    assert_eq!(event.landed, sq("c3"));
    play(&variant, &mut state, &["a3a2", "e8e7"]);
    // Ply 6: back where they started.
    assert_eq!(ends(&state), pair("a4", "h5"));

    let info = variant.info();
    let cycle = info.portal_cycle.expect("the schedule is public");
    assert_eq!((cycle.every, cycle.stops.len()), (2, 3));
    assert_eq!(info.portals, cycle.stops[0]);
    // A position from outside stands on the map of its ply.
    let state = GameState::from_fen(&variant, "4k3/8/8/8/8/R7/8/4K3 w - - 0 2").unwrap();
    assert_eq!(ends(&state), pair("c3", "f6"));
}

#[test]
fn a_portal_that_arrives_may_not_open_a_line_to_your_king() {
    // At ply 2 the portal c3-f6 opens. Black's rook on a3 then steps on c3 and comes out on f6, next
    // to nothing; with the black king on f7 White's rook does the same to it.
    let mut def = wandering("checkmate");
    def.setup = ["8", "5k2", "8", "8", "8", "R7", "8", "4K3"].map(String::from).to_vec();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1e2"]);
    // Any king move leads to ply 2. On f6 the king would stand on the portal end itself, where the
    // rook comes out: taken.
    let moves: Vec<String> = state.legal_moves(&variant).iter().map(ToString::to_string).collect();
    assert!(!moves.contains(&"f7f6".to_string()), "{moves:?}");
    assert!(moves.contains(&"f7g7".to_string()), "{moves:?}");
    // With portals that stay it is a fine move.
    def.portal_cycle = None;
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1e2"]);
    assert!(state.legal_moves(&variant).contains(&mv("f7f6")));
}

#[test]
fn random_games_on_moving_ground_hold_together() {
    for (id, seeds) in [("glacier-10", 4u64), ("ruins-fog", 8)] {
        let variant = variant(id);
        let (mut changed, mut lost) = (0, 0);
        for seed in 0..seeds {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            while state.outcome.is_none() {
                let before = state.board.tiles().to_vec();
                let moves = state.legal_moves(&variant);
                let choice = moves[rng.index(moves.len())].clone();
                let event = state.apply(&variant, &choice).expect("generated moves are legal");
                changed += u32::from(before != state.board.tiles());
                lost += event.destroyed.len();
                assert_eq!(state.board.portal_stop(), variant.portal_stop(state.ply));
                for (square, piece) in state.board.pieces() {
                    let tile = variant.tile_kind(state.board.tile(square));
                    assert!(tile.lets_in(&variant.kind(piece.kind).tags));
                    assert!(
                        !tile.fatal || variant.kind(piece.kind).royal,
                        "{id}: a piece sits on a trap"
                    );
                }
                for viewer in [Color::White, Color::Black] {
                    let view = view_for(&variant, &state, viewer);
                    assert_eq!(view.tiles, state.board.tiles(), "the map is public");
                    if variant.portals_move() {
                        assert_eq!(
                            view.portals.as_deref(),
                            Some(variant.portals_at(state.board.portal_stop()))
                        );
                    }
                    if viewer != state.to_move {
                        assert!(view.legal_moves.is_empty());
                    }
                    // Nothing in a forest shows unless a piece is near enough to find it.
                    if state.outcome.is_some() {
                        continue;
                    }
                    for (square, piece) in state.board.pieces() {
                        let kind = variant.kind(piece.kind);
                        if piece.color == viewer
                            || kind.royal
                            || variant.tile_kind(state.board.tile(square)).id != "forest"
                        {
                            continue;
                        }
                        let near = state.board.pieces().any(|(at, other)| {
                            let range = variant.kind(other.kind).detect;
                            other.color == viewer
                                && at.file.abs_diff(square.file) <= range
                                && at.rank.abs_diff(square.rank) <= range
                        });
                        let shown = matches!(
                            common::cell(&view, &square.to_string()),
                            chess_core::ViewCell::Piece { .. }
                        );
                        assert!(near || !shown, "{id} seed {seed}: {square} leaks");
                    }
                }
            }
            assert!(matches!(
                state.outcome,
                Some(
                    Outcome::Win {
                        reason: WinReason::RoyalCaptured,
                        ..
                    } | Outcome::Draw { .. }
                )
            ));
        }
        assert!(changed > 0, "{id}: the ground never moved");
        if id == "ruins-fog" {
            assert!(lost > 0, "no piece fell into a trap");
        }
    }
}

#[test]
fn a_collision_with_a_hidden_piece_still_follows_the_ground() {
    // White's rook runs into a hidden rook on a5 and stops on the trap before it.
    let mut def = mapped(
        false,
        ["4k3", "8", "8", "r7", "8", "8", "8", "R3K3"],
        &["trap"],
        ["8", "8", "8", "8", "(7", "8", "8", "8"],
    );
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["e1e2", "a5a5*ambush"]);
    let event = state.apply(&variant, &mv("a1a6")).unwrap();
    assert_eq!((event.landed, event.revealed), (sq("a4"), Some(sq("a5"))));
    assert_eq!(kind(&variant, &state, "a4"), None);
    assert_eq!(tile(&variant, &state, "a4"), "plain");
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(white.collision.map(|collision| collision.blocker), Some(sq("a5")));
}

#[test]
fn bad_ground_and_bad_cycles_say_why() {
    let tile_error = |text: &str| TileDef::from_toml(text).unwrap_err().to_string();
    let head = "id = \"odd\"\nname = \"Odd\"\nsymbol = \"(\"\n";
    for (rest, word) in [
        ("fatal = true\nexplodes = 1\n", "cannot be combined"),
        ("fatal = true\ntrodden_to = \"mud\"\n", "cannot be combined"),
        ("trodden_to = \"odd\"\n", "another tile"),
        ("crumbles_to = \"Odd one\"\n", "not a valid tile id"),
        ("enter = \"none\"\ncrumbles_to = \"mud\"\n", "needs pieces to stand"),
        ("enter = \"none\"\nfatal = true\n", "needs pieces to stand"),
        ("explodes = 1\ncrumbles_to = \"mud\"\n", "no other effect"),
    ] {
        let error = tile_error(&format!("{head}{rest}"));
        assert!(error.contains(word), "{rest}: {error}");
    }

    let kings = ["4k3", "8", "8", "8", "8", "8", "8", "4K3"];
    let map = |symbol: &str| {
        let mut rows = ["8"; 8].map(String::from);
        rows[4] = format!("{symbol}7");
        rows
    };
    let with = |tiles: &[&str], symbol: &str, win: &str| {
        let mut def = custom_def(8, false, &kings);
        def.tiles = tiles.iter().map(|id| id.to_string()).collect();
        def.map = map(symbol).to_vec();
        def.win = win.to_string();
        if win == "checkmate" {
            def.pieces = vec!["king".to_string()];
        }
        def
    };
    for (def, words) in [
        (
            with(&["thin_ice"], "/", "capture_royal"),
            "crumbles_to = 'cracked_ice', which is not in the tiles",
        ),
        (
            with(&["soft_ground"], "}", "capture_royal"),
            "trodden_to = 'mud', which is not in the tiles",
        ),
        (
            with(&["trap"], "(", "checkmate"),
            "sets fatal, which only works with win = \"capture_royal\"",
        ),
        (
            with(&["soft_ground", "mud"], "}", "checkmate"),
            "sets trodden_to, which only works",
        ),
    ] {
        let error = build_error(&def);
        assert!(error.contains(words), "{error}");
    }
    let mut on_trap = with(&["trap"], "(", "capture_royal");
    on_trap.map[7] = "....(3".to_string();
    assert!(build_error(&on_trap).contains("a bomb or a trap"));

    let cycle = |every: u32, stops: &[&[[&str; 2]]]| {
        let mut def = wandering("capture_royal");
        def.portal_cycle = Some(PortalCycleDef {
            every,
            stops: stops
                .iter()
                .map(|stop| stop.iter().map(|pair| pair.map(String::from)).collect())
                .collect(),
        });
        def
    };
    for (def, words) in [
        (cycle(0, &[&[["c3", "f6"]]]), "every must be at least 1"),
        (cycle(4, &[]), "0 stops"),
        (cycle(4, &[&[["c3", "c3"]]]), "stop 1, portal 1 joins c3 to itself"),
        (
            cycle(4, &[&[["c3", "f6"], ["f6", "a5"]]]),
            "f6 already belongs to another portal",
        ),
        (cycle(4, &[&[["c3", "z9"]]]), "stop 1, portal 1"),
    ] {
        let error = build_error(&def);
        assert!(error.contains(words), "{error}");
    }
    let mut nothing = cycle(4, &[&[]]);
    nothing.portals.clear();
    assert!(build_error(&nothing).contains("no portal to move"));
}
