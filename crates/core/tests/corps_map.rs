//! Roadmap 30: Cờ Tư Lệnh on the maps of the other games. Units go through portals, stick in mud,
//! fall into traps, blow up on bombs, crack the ice, shelter in sanctuaries and are pushed by the
//! terrain that changes; the tiles a mode lays on the mainland keep the ships out.

mod common;

use chess_core::{
    Board, Color, EventDef, GameState, Move, Piece, Rng, Variant, VariantDef, ViewCell, is_shot_down, view_for,
};
use common::{build, build_error, mv, sq, tile_defs, variant_def};

const WHITE: Color = Color::White;

/// A game of `variant` with the given pieces, White to move: `"Ce1 (TI)f4 tf9"` is a Commander on
/// e1, a tank carrying infantry on f4 and a black tank on f9.
fn game(variant: &Variant, pieces: &str) -> GameState {
    let mut rows = vec![vec![String::new(); usize::from(variant.width)]; usize::from(variant.height)];
    for token in pieces.split_whitespace() {
        let at = token
            .find(|c: char| c.is_ascii_digit())
            .map(|digit| digit - 1)
            .expect("a piece, then its square");
        let square = sq(&token[at..]);
        rows[usize::from(square.rank)][usize::from(square.file)] = token[..at].to_string();
    }
    let rows: Vec<String> = rows
        .iter()
        .rev()
        .map(|row| {
            let mut text = String::new();
            let mut empty = 0;
            for cell in row {
                if cell.is_empty() {
                    empty += 1;
                } else {
                    if empty > 0 {
                        text += &empty.to_string();
                    }
                    empty = 0;
                    text += cell;
                }
            }
            if empty > 0 {
                text += &empty.to_string();
            }
            text
        })
        .collect();
    let fen = format!("{} w - - 0 1", rows.join("/"));
    GameState::from_fen(variant, &fen).unwrap_or_else(|error| panic!("{pieces} ({fen}): {error}"))
}

/// What keeps both sides in the game, far from everything: a commander, a ship, an aircraft and
/// troops each.
const RESERVES: &str = "Ce1 Nk1 Fa1 Ib1 ce12 nk12 fa12 ib12";

fn with_reserves(variant: &Variant, pieces: &str) -> GameState {
    game(variant, &format!("{pieces} {RESERVES}"))
}

/// Cờ Tư Lệnh with `tiles` laid on its map, each `(square, tile)`; with `over`, they lie over the
/// mainland as a mode lays them.
fn laid(tiles: &[(&str, &str)], over: bool) -> VariantDef {
    let mut def = variant_def("commander-chess");
    let defs = tile_defs();
    for &(square, id) in tiles {
        if !def.tiles.iter().any(|known| known == id) {
            def.tiles.push(id.to_string());
        }
        let symbol = defs
            .iter()
            .find(|tile| tile.id == id)
            .unwrap_or_else(|| panic!("no tile '{id}'"))
            .symbol_char();
        let square = sq(square);
        let row = usize::from(def.height - 1 - square.rank);
        let mut cells: Vec<char> = def.map[row].chars().collect();
        cells[usize::from(square.file)] = symbol;
        def.map[row] = cells.into_iter().collect();
        if over {
            def.over.insert(id.to_string(), "ground".to_string());
        }
    }
    def
}

/// The moves of the side to move that start on `from`, as text, sorted.
fn from(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut moves: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from))
        .map(ToString::to_string)
        .collect();
    moves.sort();
    moves
}

fn has(variant: &Variant, state: &GameState, text: &str) -> bool {
    state.legal_moves(variant).contains(&mv(text))
}

/// The ids of the pieces on `square`, the carrier first.
fn on(variant: &Variant, board: &Board, square: &str) -> Vec<String> {
    board.get(sq(square)).map_or_else(Vec::new, |piece| {
        piece.members().map(|kind| variant.kind(kind).id.clone()).collect()
    })
}

fn tile(variant: &Variant, board: &Board, square: &str) -> String {
    variant.tile_kind(board.tile(sq(square))).id.clone()
}

// --- Portals ------------------------------------------------------------------------------

fn with_portal(def: &mut VariantDef, ends: [&str; 2]) {
    def.portals.push([ends[0].to_string(), ends[1].to_string()]);
}

#[test]
fn a_unit_steps_through_a_portal_and_comes_out_at_the_other_end() {
    let mut def = variant_def("commander-chess");
    with_portal(&mut def, ["f6", "d9"]);
    let variant = build(&def);
    let mut state = with_reserves(&variant, "If5 (TI)f4 td10");
    // Infantry steps on the portal and comes out on d9.
    let event = state.apply(&variant, &mv("f5f6")).expect("through the portal");
    assert_eq!(event.landed, sq("d9"));
    assert_eq!(on(&variant, &state.board, "d9"), ["infantry"]);
    assert!(state.board.get(sq("f6")).is_none());
    // A piece standing on a portal keeps it shut: the black tank takes the infantry on d9.
    let event = state.apply(&variant, &mv("d10d9")).expect("onto the infantry");
    assert_eq!(event.landed, sq("d9"));
    assert!(event.captured.is_some());
    let mut state = with_reserves(&variant, "If5 td9");
    let event = state
        .apply(&variant, &mv("f5f6"))
        .expect("a capture through the portal");
    assert_eq!(
        event
            .captured
            .map(|piece| variant.kind(piece.kind).id.clone())
            .as_deref(),
        Some("tank")
    );
    assert_eq!(event.captured_on, Some(sq("d9")));
}

#[test]
fn a_portal_ends_the_way_and_shots_fly_over_it() {
    let mut def = variant_def("commander-chess");
    with_portal(&mut def, ["f5", "d9"]);
    let variant = build(&def);
    let state = with_reserves(&variant, "Tf4 Ag4 id5");
    // The tank stops on the portal: it comes out on d9 and never gets to f6.
    let tank = from(&variant, &state, "f4");
    assert!(
        tank.contains(&"f4f5".to_string()) && !tank.contains(&"f4f6".to_string()),
        "{tank:?}"
    );
    // Artillery on g4 fires at f5's other side? No: shots aim at squares, and over the portal.
    assert!(!has(&variant, &state, "g4d9"));
    let state = with_reserves(&variant, "Tf3 If4 if6");
    assert!(
        !has(&variant, &state, "f3f5"),
        "the infantry on f4 is in the way of the tank"
    );
    // The tank's shell flies over the free portal on f5 at the infantry on f6.
    let state = with_reserves(&variant, "Tf4 if6");
    assert!(has(&variant, &state, "f4f6*fire"), "{:?}", from(&variant, &state, "f4"));
}

#[test]
fn coming_back_out_where_it_started_is_no_move() {
    let mut def = variant_def("commander-chess");
    with_portal(&mut def, ["f5", "f6"]);
    let variant = build(&def);
    let state = with_reserves(&variant, "If5");
    assert!(!has(&variant, &state, "f5f6"), "f6 leads back to f5");
}

#[test]
fn anti_air_fire_covers_the_other_end_of_a_portal() {
    let mut def = variant_def("commander-chess");
    with_portal(&mut def, ["f6", "d9"]);
    let variant = build(&def);
    // A black anti-air gun next to d9 covers it: the aircraft would come out under its fire.
    let state = with_reserves(&variant, "Ff4 gd10");
    assert!(!has(&variant, &state, "f4f6"), "shot down coming out on d9");
    assert!(is_shot_down(&variant, &state.board, &mv("f4f6")));
    let state = with_reserves(&variant, "Ff4 ga9");
    assert!(has(&variant, &state, "f4f6"));
    assert!(!is_shot_down(&variant, &state.board, &mv("f4f6")));
}

#[test]
fn a_ship_carries_troops_through_a_portal_in_the_sea() {
    let mut def = variant_def("commander-chess");
    with_portal(&mut def, ["k4", "j9"]);
    let variant = build(&def);
    let mut state = with_reserves(&variant, "(NI)k3");
    let event = state.apply(&variant, &mv("k3k4")).expect("the ship sails through");
    assert_eq!(event.landed, sq("j9"));
    assert_eq!(on(&variant, &state.board, "j9"), ["navy", "infantry"]);
    // Infantry alone may not go onto the sea, so it may not use that portal.
    let state = with_reserves(&variant, "Ii4 Nj3");
    assert!(!has(&variant, &state, "i4j4"));
}

// --- Tiles --------------------------------------------------------------------------------

#[test]
fn tiles_laid_over_the_mainland_keep_the_ships_out() {
    // h4 is mainland. Mud on its own lets everybody in, ships too; mud over the mainland does not.
    let plain = build(&laid(&[("h4", "mud")], false));
    let state = with_reserves(&plain, "Ni4");
    assert!(has(&plain, &state, "i4h4"));
    let over = build(&laid(&[("h4", "mud")], true));
    let state = with_reserves(&over, "Ni4");
    assert!(!has(&over, &state, "i4h4"));
    // Aircraft fly over rocks, and troops do not.
    let rocks = build(&laid(&[("f6", "rock")], true));
    let state = with_reserves(&rocks, "Ff4 Tf5");
    assert!(has(&rocks, &state, "f4f7"), "{:?}", from(&rocks, &state, "f4"));
    assert!(!has(&rocks, &state, "f5f7"));
    assert!(!has(&rocks, &state, "f5f6"));
}

#[test]
fn an_aircraft_shot_down_from_a_rock_loses_its_load_with_it() {
    let variant = build(&laid(&[("c7", "rock"), ("c4", "mud")], true));
    let bomb = |pieces: &str, mv_text: &str| {
        let mut state = with_reserves(&variant, pieces);
        let event = state.apply(&variant, &mv(mv_text)).expect("the bomb falls");
        let mut lost: Vec<String> = Vec::new();
        for (square, piece) in &event.destroyed {
            lost.push(format!("{} {square}", variant.kind(piece.kind).id));
        }
        (state, event, lost)
    };
    // The missile takes the aircraft along. A tank cannot stay on the rock by itself.
    let (state, event, lost) = bomb("(FT)c7 se5", "c7e5@air_force*fire");
    assert!(event.captured.is_some());
    assert_eq!(lost, ["air_force e5", "tank c7"]);
    assert!(state.board.get(sq("c7")).is_none());
    // On the ground it can, and goes on without its aircraft.
    let (state, _, lost) = bomb("(FT)c4 se6", "c4e6@air_force*fire");
    assert_eq!(lost, ["air_force e6"]);
    assert_eq!(on(&variant, &state.board, "c4"), ["tank"]);
}

#[test]
fn over_is_validated() {
    let mut def = laid(&[("h4", "mud")], true);
    def.over.insert("mud".to_string(), "lava".to_string());
    assert!(build_error(&def).contains("lava"));
    let mut def = laid(&[("h4", "mud")], true);
    def.over.insert("mud".to_string(), "mud".to_string());
    assert!(build_error(&def).contains("over"));
    let mut def = laid(&[("h4", "mud"), ("h5", "trap")], false);
    def.over.insert("mud".to_string(), "trap".to_string());
    assert!(build_error(&def).contains("does nothing by itself"));
}

#[test]
fn mud_holds_a_unit_but_not_the_shot_of_its_gun() {
    let variant = build(&laid(&[("f4", "mud"), ("g4", "mud")], true));
    let state = with_reserves(&variant, "Tf4 Ag4 ig7");
    assert_eq!(from(&variant, &state, "f4"), ["f4e4", "f4f3", "f4f5"]);
    assert!(has(&variant, &state, "g4g7*fire"), "{:?}", from(&variant, &state, "g4"));
}

#[test]
fn a_trap_swallows_a_stack_but_not_the_commander() {
    let variant = build(&laid(&[("f5", "trap"), ("e2", "trap")], true));
    let mut state = with_reserves(&variant, "(TI)f4");
    let event = state.apply(&variant, &mv("f4f5")).expect("onto the trap");
    let lost: Vec<String> = event
        .destroyed
        .iter()
        .flat_map(|(_, piece)| piece.members().map(|kind| variant.kind(kind).id.clone()))
        .collect();
    assert_eq!(lost, ["tank", "infantry"]);
    assert!(state.board.get(sq("f5")).is_none());
    assert_eq!(
        tile(&variant, &state.board, "f5"),
        "ground",
        "the sprung trap leaves the mainland"
    );
    let mut state = with_reserves(&variant, "");
    state
        .apply(&variant, &mv("e1e2"))
        .expect("the commander steps on a trap");
    assert_eq!(on(&variant, &state.board, "e2"), ["commander"]);
    assert_eq!(tile(&variant, &state.board, "e2"), "trap");
}

#[test]
fn a_bomb_blows_up_the_stacks_around_it() {
    let variant = build(&laid(&[("f6", "bomb")], true));
    let mut state = with_reserves(&variant, "If5 (NI)i6 te7 ig6 Tg5");
    let event = state.apply(&variant, &mv("f5f6")).expect("onto the bomb");
    let mut lost: Vec<String> = event.destroyed.iter().map(|(square, _)| square.to_string()).collect();
    lost.sort();
    assert_eq!(lost, ["e7", "f6", "g5", "g6"]);
    assert!(state.board.get(sq("i6")).is_some(), "two squares away");
    assert_eq!(tile(&variant, &state.board, "f6"), "ground");
}

#[test]
fn the_ice_cracks_behind_a_unit_and_soft_ground_gives_way() {
    let mut def = laid(&[("f4", "thin_ice"), ("f6", "soft_ground")], true);
    for id in ["cracked_ice", "water", "mud"] {
        def.tiles.push(id.to_string());
        def.over.insert(id.to_string(), "ground".to_string());
    }
    let variant = build(&def);
    let mut state = with_reserves(&variant, "(TI)f4 if8");
    // Only part of the stack leaves: the ice holds.
    state.apply(&variant, &mv("f4f5@infantry")).expect("the infantry goes");
    assert_eq!(tile(&variant, &state.board, "f4"), "thin_ice");
    state.apply(&variant, &mv("f4f4*stop")).expect("the turn ends");
    state.apply(&variant, &mv("f8f7")).expect("black");
    state.apply(&variant, &mv("f4e4")).expect("the tank goes");
    assert_eq!(tile(&variant, &state.board, "f4"), "cracked_ice");
    state.apply(&variant, &mv("f7f8")).expect("black");
    state.apply(&variant, &mv("f5f6")).expect("onto soft ground");
    assert_eq!(tile(&variant, &state.board, "f6"), "mud");
    assert_eq!(on(&variant, &state.board, "f6"), ["infantry"]);
}

#[test]
fn a_sanctuary_shelters_a_stack_but_not_the_commander() {
    let variant = build(&laid(&[("f6", "sanctuary"), ("d6", "sanctuary")], true));
    let state = with_reserves(&variant, "Tf4 (ti)f6 Ag4");
    assert!(!has(&variant, &state, "f4f6"));
    assert!(!has(&variant, &state, "g4f5") || !has(&variant, &state, "g4f6*fire"));
    assert!(!has(&variant, &state, "g4f6*fire"));
    // A headquarters carrying the black commander is no shelter.
    let mut state = game(&variant, "Nk1 Fa1 Ib1 Ce1 Td4 (hc)d6 nk12 fa12 ib12");
    assert!(has(&variant, &state, "d4d6"));
    state.apply(&variant, &mv("d4d6")).expect("the commander is taken");
    assert!(state.outcome.is_some());
}

#[test]
fn terrain_events_push_stacks_off_squares_they_cannot_stand_on() {
    let mut def = variant_def("commander-chess");
    // The tide floods the coast at White's second move.
    def.events.push(EventDef {
        at_ply: Some(2),
        every: None,
        first: None,
        set: vec![
            ["i4".to_string(), "sea".to_string()],
            ["i5".to_string(), "sea".to_string()],
        ],
    });
    let variant = build(&def);
    let mut state = with_reserves(&variant, "(TI)i4 Ni5 ig10");
    state.apply(&variant, &mv("b1b2")).expect("white waits");
    let event = state
        .apply(&variant, &mv("g10g9"))
        .expect("black waits, and the tide comes in");
    assert_eq!(tile(&variant, &state.board, "i4"), "sea");
    // The ship may stay on the sea; the tank and its infantry are pushed onto the mainland.
    assert_eq!(on(&variant, &state.board, "i5"), ["navy"]);
    assert!(state.board.get(sq("i4")).is_none());
    let pushed: Vec<String> = event
        .pushed
        .iter()
        .filter_map(|push| push.to.map(|to| format!("{}{to}", push.from)))
        .collect();
    assert_eq!(pushed.len(), 1, "{pushed:?}");
    let to = event.pushed[0].to.expect("a refuge");
    assert_eq!(on(&variant, &state.board, &to.to_string()), ["tank", "infantry"]);
}

#[test]
fn the_rules_of_the_map_that_stay_refused_say_why() {
    let mut def = laid(&[("f6", "treasure")], true);
    def.pieces.push("dragon".to_string());
    def.symbols.insert("dragon".to_string(), "D".to_string());
    let error = build_error(&def);
    assert!(error.contains("treasure") && error.contains("roadmap 30"), "{error}");
}

// --- Random games -------------------------------------------------------------------------

/// Random games on Cờ Tư Lệnh with portals, traps, bombs, mud, ice, soft ground, sanctuaries and a
/// tide: every move offered is played, no piece appears or vanishes unaccounted for, and nothing
/// stands where it may not.
#[test]
fn random_games_on_a_map_account_for_every_piece() {
    let mut def = laid(
        &[
            ("f6", "bomb"),
            ("d6", "trap"),
            ("g6", "mud"),
            ("b6", "thin_ice"),
            ("e6", "soft_ground"),
            ("a6", "sanctuary"),
            ("c6", "rock"),
        ],
        true,
    );
    for id in ["cracked_ice", "water"] {
        def.tiles.push(id.to_string());
        def.over.insert(id.to_string(), "ground".to_string());
    }
    // The other half, as a mode would lay it.
    let defs = tile_defs();
    for (square, id) in [
        ("f7", "bomb"),
        ("d7", "trap"),
        ("g7", "mud"),
        ("b7", "thin_ice"),
        ("e7", "soft_ground"),
        ("a7", "sanctuary"),
        ("c7", "rock"),
    ] {
        let symbol = defs.iter().find(|tile| tile.id == id).expect("a tile").symbol_char();
        let square = sq(square);
        let row = usize::from(def.height - 1 - square.rank);
        let mut cells: Vec<char> = def.map[row].chars().collect();
        cells[usize::from(square.file)] = symbol;
        def.map[row] = cells.into_iter().collect();
    }
    def.portals.push(["h6".to_string(), "h7".to_string()]);
    def.events.push(EventDef {
        at_ply: None,
        every: Some(20),
        first: Some(10),
        set: vec![
            ["i6".to_string(), "sea".to_string()],
            ["i7".to_string(), "sea".to_string()],
        ],
    });
    def.events.push(EventDef {
        at_ply: None,
        every: Some(20),
        first: Some(20),
        set: vec![
            ["i6".to_string(), "plain".to_string()],
            ["i7".to_string(), "plain".to_string()],
        ],
    });
    let mut fog = def.clone();
    fog.fog = true;
    let (mut effects, mut through) = (0, 0);
    for (name, def) in [("map", def), ("map with fog", fog)] {
        let variant = build(&def);
        let count = |board: &Board| board.pieces().map(|(_, piece)| piece.members().count()).sum::<usize>();
        for seed in 300..306 {
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            let mut left = count(&state.board);
            while state.outcome.is_none() {
                let moves = state.legal_moves(&variant);
                let choice: Move = moves[rng.index(moves.len())].clone();
                let event = state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("{name} {seed}: {choice} was offered but refused: {error}"));
                left -= event.captured.map_or(0, |piece: Piece| piece.members().count());
                left -= event
                    .destroyed
                    .iter()
                    .map(|(_, piece)| piece.members().count())
                    .sum::<usize>();
                left -= event
                    .pushed
                    .iter()
                    .filter(|push| push.to.is_none())
                    .map(|push| push.piece.members().count())
                    .sum::<usize>();
                assert_eq!(count(&state.board), left, "{name} {seed}: {choice}");
                effects += usize::from(!event.destroyed.is_empty() || !event.pushed.is_empty());
                through += usize::from(event.landed != choice.to && event.landed != choice.from);
                for (square, piece) in state.board.pieces() {
                    let kind = variant.kind(piece.kind);
                    assert!(
                        kind.enter[usize::from(state.board.tile(square))],
                        "{name} {seed}: {choice} left {} on {square}",
                        kind.id
                    );
                }
            }
        }
    }
    assert!(
        effects > 10 && through > 2,
        "{effects} moves set the map off, {through} went through the portal"
    );
    let _ = WHITE;
}

// --- Rules of other games -------------------------------------------------------------------

#[test]
fn a_capture_is_forced_when_one_is_there() {
    let mut def = variant_def("commander-chess");
    def.forced_capture = true;
    let variant = build(&def);
    // The infantry on e2 keeps the Commanders from taking each other down the open file.
    let state = with_reserves(&variant, "Tf4 if6 Ie2");
    let moves = state.legal_moves(&variant);
    assert!(!moves.is_empty());
    for found in &moves {
        assert!(
            state
                .board
                .get(found.to)
                .is_some_and(|piece| piece.color == Color::Black),
            "{found} takes nothing"
        );
    }
    let error = state
        .clone()
        .apply(&variant, &mv("f4g4"))
        .expect_err("a quiet move while a capture is there")
        .to_string();
    assert!(error.contains("capturing is forced"), "{error}");
    state.clone().apply(&variant, &mv("f4f6")).expect("the capture");

    // Without anything to take, any move goes.
    let quiet = with_reserves(&variant, "Tf4 Ie2");
    assert!(has(&variant, &quiet, "f4g4"));
}

#[test]
fn a_carried_piece_keeps_its_kind_alive() {
    let mut def = variant_def("commander-chess");
    def.extinction = true;
    // Each side starts with its infantry on board its tank only.
    def.setup = [
        "3fc(ti)5", "10n", "11", "11", "11", "11", "11", "11", "11", "11", "10N", "3FC(TI)5",
    ]
    .map(str::to_string)
    .to_vec();
    let variant = build(&def);
    let infantry = variant.kind_by_id("infantry").expect("a piece of the game");
    for color in [Color::White, Color::Black] {
        assert!(
            variant.start_kinds(color).contains(&infantry),
            "the carried infantry is a kind {color} starts with"
        );
    }

    // White takes the infantry on f6; Black still has one, carried by its tank.
    let mut state = game(&variant, "Ce1 Nk1 Fa1 Ib1 Tf4 ce12 nk12 fa12 if6 (ti)a9");
    state.apply(&variant, &mv("f4f6")).expect("the capture");
    assert_eq!(state.outcome, None, "Black still has infantry, carried");

    // Without the carried one, Black has lost every infantry.
    let mut state = game(&variant, "Ce1 Nk1 Fa1 Ib1 Tf4 ce12 nk12 fa12 if6 ta9");
    state.apply(&variant, &mv("f4f6")).expect("the capture");
    assert_eq!(
        state.outcome,
        Some(chess_core::Outcome::Win {
            winner: WHITE,
            reason: chess_core::WinReason::Extinction
        })
    );
}

#[test]
fn checking_the_commander_counts_toward_a_win() {
    let mut def = variant_def("commander-chess");
    def.checks_to_win = 2;
    let variant = build(&def);
    let mut state = game(&variant, "Ce1 Nk1 Fa1 Ib1 Td2 cd6 nk12 fa12 ib12");
    state.apply(&variant, &mv("d2d4")).expect("a check");
    assert_eq!(state.checks, [1, 0]);
    assert_eq!(state.outcome, None);
    state.apply(&variant, &mv("d6c6")).expect("away");
    state.apply(&variant, &mv("d4c4")).expect("checks again");
    assert_eq!(
        state.outcome,
        Some(chess_core::Outcome::Win {
            winner: WHITE,
            reason: chess_core::WinReason::Checks
        })
    );
}

// --- Ambush and cover -------------------------------------------------------------------------

fn with_ambush() -> Variant {
    let mut def = variant_def("commander-chess");
    def.ambush = Some(chess_core::AmbushRules { max_hidden: 2 });
    build(&def)
}

/// Puts the piece on `square` into ambush, as the action would.
fn hide(state: &mut GameState, square: &str) {
    let mut piece = state.board.get(sq(square)).expect("a piece to hide");
    piece.hidden = true;
    state.board.set(sq(square), Some(piece));
}

fn shows(variant: &Variant, state: &GameState, viewer: Color, square: &str) -> bool {
    let view = view_for(variant, state, viewer);
    matches!(view.cells[state.board.index(sq(square))], ViewCell::Piece { .. })
}

/// What both sides keep far from the fighting: a Commander, a ship, an aircraft and troops each.
const BACK: &str = "Ce1 Nj1 Fa1 Ib1 ce12 nj12 fa12 ib12";

#[test]
fn a_stack_goes_into_ambush_but_not_one_with_the_commander() {
    let variant = with_ambush();
    let mut state = game(
        &variant,
        &format!("(TI)f4 (FC)d4 {}", "Nj1 Fa1 Ib1 ce12 nj12 fa12 ib12"),
    );
    assert!(has(&variant, &state, "f4f4*ambush"));
    assert!(!has(&variant, &state, "d4d4*ambush"), "the stack carries the Commander");
    assert!(state.apply(&variant, &mv("d4d4*ambush")).is_err());
    let event = state.apply(&variant, &mv("f4f4*ambush")).expect("the stack hides");
    assert!(event.secret);
    assert!(!shows(&variant, &state, Color::Black, "f4"), "Black sees nothing there");
    assert!(shows(&variant, &state, WHITE, "f4"));
    assert_eq!(on(&variant, &state.board, "f4"), ["tank", "infantry"]);
}

#[test]
fn where_a_hidden_stack_stands_does_not_change_the_view_of_the_enemy() {
    let variant = with_ambush();
    let views: Vec<_> = ["f4", "d4"]
        .iter()
        .map(|square| {
            let mut state = game(&variant, &format!("(TI){square} {BACK}"));
            hide(&mut state, square);
            state.apply(&variant, &mv("b1b2")).expect("a quiet move");
            view_for(&variant, &state, Color::Black)
        })
        .collect();
    assert_eq!(views[0].cells, views[1].cells);
    assert_eq!(views[0].legal_moves, views[1].legal_moves);
}

#[test]
fn a_unit_leaving_a_hidden_stack_stays_hidden_and_a_capture_shows_it() {
    let variant = with_ambush();
    let mut state = game(&variant, &format!("(TI)f4 id7 {BACK}"));
    hide(&mut state, "f4");
    state
        .apply(&variant, &mv("f4f5@infantry"))
        .expect("the infantry leaves");
    for square in ["f4", "f5"] {
        assert!(
            state.board.get(sq(square)).is_some_and(|piece| piece.hidden),
            "{square}"
        );
        assert!(!shows(&variant, &state, Color::Black, square), "{square}");
    }
    // The tank may still go in the same turn; it stays.
    state.apply(&variant, &mv("f4f4*stop")).expect("the turn ends");
    state.apply(&variant, &mv("d7d8")).expect("Black moves away");
    state
        .apply(&variant, &mv("f5f6"))
        .expect("the infantry goes on, hidden");
    assert!(state.board.get(sq("f6")).is_some_and(|piece| piece.hidden));
}

#[test]
fn a_move_ends_before_a_hidden_ship_and_shows_it() {
    let variant = with_ambush();
    let mut state = game(&variant, "Ce1 Nk1 Fa1 Ib1 ce12 nk3 fa12 ib12");
    hide(&mut state, "k3");
    assert!(has(&variant, &state, "k1k4"), "k3 looks empty to White");
    let event = state.apply(&variant, &mv("k1k4")).expect("the move is played");
    assert_eq!(event.landed, sq("k2"));
    assert_eq!(event.revealed, Some(sq("k3")));
    assert!(event.captured.is_none());
    assert_eq!(on(&variant, &state.board, "k2"), ["navy"]);
    assert!(state.board.get(sq("k3")).is_some_and(|piece| !piece.hidden));
    assert_eq!(state.to_move, Color::Black, "the turn is over");
    let view = view_for(&variant, &state, WHITE);
    let collision = view.collision.expect("White learns what stopped it");
    assert_eq!((collision.landed, collision.blocker), (sq("k2"), sq("k3")));
}

#[test]
fn a_hidden_piece_where_the_move_lands_is_taken() {
    let variant = with_ambush();
    let mut state = game(&variant, &format!("Tf4 if6 {BACK}"));
    hide(&mut state, "f6");
    let event = state.apply(&variant, &mv("f4f6")).expect("the move is played");
    assert!(event.captured.is_some(), "the infantry is taken");
    assert_eq!(on(&variant, &state.board, "f6"), ["tank"]);
}

#[test]
fn a_hidden_gun_that_fires_gives_itself_away() {
    let variant = with_ambush();
    let mut state = game(&variant, &format!("Ff4 gg6 {BACK}"));
    hide(&mut state, "g6");
    assert!(has(&variant, &state, "f4f8"));
    let event = state.apply(&variant, &mv("f4f8")).expect("the flight");
    assert_eq!(event.shot_down, Some(sq("f6")));
    assert!(state.board.get(sq("f4")).is_none() && state.board.get(sq("f8")).is_none());
    assert!(
        state.board.get(sq("g6")).is_some_and(|piece| !piece.hidden),
        "the gun shows"
    );
}

#[test]
fn the_forest_covers_a_stack_but_not_one_with_the_commander() {
    let mut def = laid(&[("f4", "forest"), ("d4", "forest")], true);
    def.fog = true;
    let variant = build(&def);
    // The aircraft on f8 and d8 see both squares, too far away to find what hides there.
    let state = game(&variant, "(TI)f4 (FC)d4 Nj1 Fa1 Ib1 ce12 nj12 ff8 fd8 ib12");
    assert!(!shows(&variant, &state, Color::Black, "f4"));
    assert!(shows(&variant, &state, Color::Black, "d4"));
    let open = game(&variant, "(TI)f5 (FC)d4 Nj1 Fa1 Ib1 ce12 nj12 ff8 fd8 ib12");
    assert!(shows(&variant, &open, Color::Black, "f5"), "out of the forest it shows");
}

#[test]
fn random_ambush_games_never_show_a_concealed_stack() {
    let (mut hidden, mut collisions) = (0, 0);
    for fog in [false, true] {
        // The forest needs the fog.
        let mut def = if fog {
            laid(
                &[("f5", "forest"), ("d8", "forest"), ("g5", "forest"), ("e8", "forest")],
                true,
            )
        } else {
            variant_def("commander-chess")
        };
        def.ambush = Some(chess_core::AmbushRules { max_hidden: 2 });
        def.fog = fog;
        let variant = build(&def);
        let mut rng = Rng::new(if fog { 31 } else { 30 });
        for _ in 0..40 {
            let mut state = GameState::new(&variant);
            for _ in 0..120 {
                let moves = state.legal_moves(&variant);
                if state.outcome.is_some() || moves.is_empty() {
                    break;
                }
                for viewer in [WHITE, Color::Black] {
                    let view = view_for(&variant, &state, viewer);
                    for (square, piece) in state.board.pieces().filter(|(_, piece)| piece.color != viewer) {
                        let covered = piece.hidden
                            || (variant.tile_kind(state.board.tile(square)).conceals && !variant.holds_royal(piece));
                        let near = state.board.pieces().any(|(other, mine)| {
                            mine.color == viewer
                                && other.file.abs_diff(square.file).max(other.rank.abs_diff(square.rank))
                                    <= variant.kind(mine.kind).detect
                        });
                        if covered && !near {
                            assert!(
                                !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                                "{square} shows to {viewer}"
                            );
                        }
                    }
                }
                hidden += state.board.pieces().filter(|(_, piece)| piece.hidden).count();
                let mv = moves[rng.index(moves.len())].clone();
                let event = state
                    .apply(&variant, &mv)
                    .unwrap_or_else(|error| panic!("{mv}: {error}"));
                collisions += usize::from(event.revealed.is_some());
            }
        }
    }
    eprintln!("hidden {hidden}, collisions {collisions}");
    assert!(hidden > 200, "only {hidden} hidden pieces");
    assert!(collisions > 0, "no move ran into a concealed piece");
}
