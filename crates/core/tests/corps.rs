//! Combined arms (roadmap 23, Cờ Tư Lệnh): stacks, deployment, shots, anti-air fire, heroes, the sea
//! and the river, the new ways of losing, and what the fog must keep to itself. Roadmap 25: two pieces
//! of three that leave together, and the points of the "total war" form. Roadmap 37: pieces of other
//! games that fight beside the troops.

mod common;

use chess_core::{
    Board, Cargo, Color, DrawReason, GameState, KindId, Move, Outcome, Piece, PieceDef, PointsDef, Rng, Setup, Square,
    Variant, VariantDef, ViewCell, WinReason, flak_covers, is_shot_down, movegen, revealed_view, view_for,
    visible_squares,
};
use common::{build_error, corps_game as game, mv, piece_defs, sq, tile_defs, variant, variant_def};

const WHITE: Color = Color::White;
const BLACK: Color = Color::Black;

/// What keeps both sides in the game, far from everything: a ship, an aircraft and troops each.
const RESERVES: &str = "Nk1 Fa1 Ib1 nk12 fa12 ib12";

fn with_reserves(variant: &Variant, pieces: &str) -> GameState {
    game(variant, &format!("{pieces} {RESERVES}"))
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

/// The squares the piece alone on `from` may go to.
fn reach(variant: &Variant, piece: &str, from: &str) -> Vec<String> {
    let mut board = variant.initial_board();
    let occupied: Vec<Square> = board.pieces().map(|(square, _)| square).collect();
    for square in occupied {
        board.set(square, None);
    }
    board.set(sq(from), Some(Piece::new(WHITE, kind(variant, piece))));
    let mut squares: Vec<String> = movegen::destinations_from(variant, &board, sq(from))
        .iter()
        .map(ToString::to_string)
        .collect();
    squares.sort();
    squares
}

fn has(variant: &Variant, state: &GameState, text: &str) -> bool {
    state.legal_moves(variant).contains(&mv(text))
}

fn kind(variant: &Variant, id: &str) -> KindId {
    variant.kind_by_id(id).expect("a piece of the variant")
}

/// The ids of the pieces on `square`, the carrier first.
fn on(variant: &Variant, board: &Board, square: &str) -> Vec<String> {
    board.get(sq(square)).map_or_else(Vec::new, |piece| {
        piece.members().map(|kind| variant.kind(kind).id.clone()).collect()
    })
}

fn play(variant: &Variant, state: &mut GameState, moves: &[&str]) {
    for text in moves {
        state
            .apply(variant, &mv(text))
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
}

/// The new heroes of an event as text, sorted.
fn raised(variant: &Variant, heroes: &[(Square, KindId)]) -> Vec<String> {
    let mut heroes: Vec<String> = heroes
        .iter()
        .map(|(square, kind)| format!("{square} {}", variant.kind(*kind).id))
        .collect();
    heroes.sort();
    heroes
}

fn won_by(winner: Color, reason: WinReason) -> Option<Outcome> {
    Some(Outcome::Win { winner, reason })
}

// --- The board -----------------------------------------------------------------------------

#[test]
fn both_sides_start_with_the_same_nineteen_pieces() {
    let variant = variant("commander-chess");
    let state = GameState::new(&variant);
    for color in [WHITE, BLACK] {
        assert_eq!(
            state.board.pieces().filter(|(_, piece)| piece.color == color).count(),
            19
        );
    }
    let white = movegen::moves_for(&variant, &state.board, WHITE);
    let black = movegen::moves_for(&variant, &state.board, BLACK);
    let flip = |square: Square| Square {
        rank: variant.height - 1 - square.rank,
        ..square
    };
    assert_eq!(white.len(), black.len());
    for mv in &white {
        let mirrored = Move {
            from: flip(mv.from),
            to: flip(mv.to),
            ..mv.clone()
        };
        assert!(black.contains(&mirrored), "{mv} has no mirror image");
        assert!(!mv.is_fire(), "nothing is in range at the start: {mv}");
    }
}

#[test]
fn ships_keep_to_the_water_and_troops_to_the_land() {
    let variant = variant("commander-chess");
    // Files a and b are the sea, c the coast; the way on to h4 ends on the shore.
    assert_eq!(
        reach(&variant, "navy", "j2"),
        ["i1", "i2", "i3", "j1", "j3", "j4", "j5", "j6", "k1", "k2", "k3"]
    );
    // Up the river as far as g6 and g7.
    let river = reach(&variant, "navy", "i6");
    assert!(river.contains(&"g6".to_string()) && river.contains(&"h7".to_string()));
    assert!(!river.contains(&"f6".to_string()) && !river.contains(&"h5".to_string()));
    // Two squares for a tank, but not into the sea.
    assert_eq!(
        reach(&variant, "tank", "h5"),
        ["f5", "g5", "h3", "h4", "h6", "h7", "i5"]
    );
    assert_eq!(reach(&variant, "infantry", "i4"), ["h4", "i3", "i5"]);
    assert_eq!(reach(&variant, "militia", "i4"), ["h3", "h4", "h5", "i3", "i5"]);
    // Aircraft cross everything but do not come down on the sea: k2, k6, k10, j3, j6 and j9 are out.
    assert_eq!(reach(&variant, "air_force", "g6").len(), 8 * 4 - 6);
    // Headquarters do not move.
    assert!(reach(&variant, "headquarters", "f5").is_empty());
}

#[test]
fn heavy_pieces_cross_the_river_at_the_fords() {
    let variant = variant("commander-chess");
    let crosses = |piece: &str, from: &str| {
        reach(&variant, piece, from)
            .into_iter()
            .filter(|square| sq(square).rank >= 6)
            .collect::<Vec<_>>()
    };
    assert_eq!(crosses("artillery", "f5"), ["f7", "f8"]);
    assert_eq!(crosses("artillery", "d6"), ["d7", "d8", "d9"]);
    assert!(crosses("artillery", "e5").is_empty());
    assert_eq!(crosses("anti_air", "f6"), ["f7"]);
    assert!(crosses("anti_air", "e6").is_empty());
    assert_eq!(crosses("missile", "d5"), ["d7"]);
    assert!(crosses("missile", "c6").is_empty());
    // The others cross anywhere.
    assert_eq!(crosses("tank", "e6"), ["e7", "e8"]);
    assert_eq!(crosses("infantry", "e6"), ["e7"]);
    // A capture is not a crossing, and an engineer brings guns over.
    let mut state = with_reserves(&variant, "Ce1 ce12 Ae5 te8 Ec6 Gc5");
    assert!(has(&variant, &state, "e5e8"));
    play(&variant, &mut state, &["c5c6", "e8e7", "c6c7"]);
    assert_eq!(on(&variant, &state.board, "c7"), ["engineer", "anti_air"]);
}

#[test]
fn the_commander_goes_far_and_takes_near() {
    let variant = variant("commander-chess");
    let state = with_reserves(&variant, "Ce3 te5 ig3 ch12");
    let moves = from(&variant, &state, "e3");
    assert!(moves.contains(&"e3e4".to_string()) && moves.contains(&"e3a3".to_string()));
    assert!(!moves.contains(&"e3e5".to_string()), "two squares away");
    assert!(!moves.contains(&"e3g3".to_string()));
    assert!(!moves.contains(&"e3d4".to_string()), "never diagonally");
    let state = with_reserves(&variant, "Ce3 te4 ch12");
    assert!(has(&variant, &state, "e3e4"));
    // Two Commanders that face each other take each other.
    let mut state = with_reserves(&variant, "Ce3 ce11");
    play(&variant, &mut state, &["e3e11"]);
    assert_eq!(state.outcome, won_by(WHITE, WinReason::RoyalCaptured));
    let state = with_reserves(&variant, "Ce3 ce11 Me6");
    assert!(!has(&variant, &state, "e3e11"), "a piece stands in between");
}

// --- Captures ------------------------------------------------------------------------------

#[test]
fn guns_shoot_over_pieces_and_tanks_do_not() {
    let variant = variant("commander-chess");
    let state = with_reserves(&variant, "Ce1 ce12 Ag4 Mg5 tg7 id7 tc4");
    let moves = from(&variant, &state, "g4");
    assert!(moves.contains(&"g4g7".to_string()), "over the militia");
    assert!(moves.contains(&"g4d7".to_string()));
    assert!(!moves.contains(&"g4g6".to_string()), "it cannot walk over it");
    assert!(!moves.contains(&"g4c4".to_string()), "four squares away");
    let state = with_reserves(&variant, "Ce1 ce12 Tg4 Hg5 tg6 te4");
    assert_eq!(
        from(&variant, &state, "g4"),
        ["g4e4", "g4f4", "g4g2", "g4g3", "g4h4", "g4i4"],
        "its own headquarters stand in the way"
    );
}

#[test]
fn a_piece_fires_at_what_stands_where_it_cannot_go() {
    let variant = variant("commander-chess");
    // A tank on the coast, a ship at sea: it fires and stays.
    let mut state = with_reserves(&variant, "Ce1 ce12 Ti5 nk5 nj3");
    let moves = from(&variant, &state, "i5");
    assert!(moves.contains(&"i5k5*fire".to_string()), "{moves:?}");
    assert!(!moves.contains(&"i5k5".to_string()));
    let event = state.apply(&variant, &mv("i5k5*fire")).expect("a legal shot");
    assert_eq!(event.landed, sq("i5"));
    assert_eq!(event.captured_on, Some(sq("k5")));
    assert_eq!(on(&variant, &state.board, "i5"), ["tank"]);
    assert!(state.board.get(sq("k5")).is_none());
    assert_eq!(state.to_move, BLACK, "a shot is the whole turn");
    // A ship shells the land from the sea and occupies the coast.
    let state = with_reserves(&variant, "Ce1 ce12 Nj5 tg5 ti4 tf5");
    let moves = from(&variant, &state, "j5");
    assert!(moves.contains(&"j5g5*fire".to_string()) && !moves.contains(&"j5g5".to_string()));
    assert!(moves.contains(&"j5i4".to_string()) && !moves.contains(&"j5i4*fire".to_string()));
    assert!(!moves.contains(&"j5f5*fire".to_string()), "four squares away");
    // Other ships are in range up to four squares away, and stop the way behind them.
    let state = with_reserves(&variant, "Ce1 ce12 Nj2 nj6 nj7");
    assert!(has(&variant, &state, "j2j6") && !has(&variant, &state, "j2j7"));
    let state = with_reserves(&variant, "Ce1 ce12 Nj2 nj4 nj6");
    assert!(has(&variant, &state, "j2j4") && !has(&variant, &state, "j2j6"));
    assert!(!has(&variant, &state, "j2j5"), "no sailing past a ship");
}

#[test]
fn aircraft_bomb_or_stay_and_must_meet_other_aircraft() {
    let variant = variant("commander-chess");
    let state = with_reserves(&variant, "Ce1 ce12 Fg5 td5 fg8 nj5 nj8");
    let moves = from(&variant, &state, "g5");
    assert!(moves.contains(&"g5d5".to_string()) && moves.contains(&"g5d5*fire".to_string()));
    assert!(moves.contains(&"g5g8".to_string()) && !moves.contains(&"g5g8*fire".to_string()));
    // Over the sea it can only bomb, and a ship that fires back takes it along.
    assert!(moves.contains(&"g5j5*fire".to_string()) && !moves.contains(&"g5j5".to_string()));
    let mut after = state.clone();
    play(&variant, &mut after, &["g5d5*fire"]);
    assert_eq!(on(&variant, &after.board, "g5"), ["air_force"]);
    assert!(after.board.get(sq("d5")).is_none());
    let mut after = state.clone();
    let event = after.apply(&variant, &mv("g5j5*fire")).expect("a suicide attack");
    assert_eq!(event.shot_down, Some(sq("j5")));
    assert_eq!(event.captured.map(|piece| piece.color), Some(BLACK));
    assert!(after.board.get(sq("j5")).is_none() && after.board.get(sq("g5")).is_none());
}

#[test]
fn anti_air_fire_closes_the_sky() {
    let variant = variant("commander-chess");
    // Ranges: one square for anti-air guns and ships, two straight and one diagonal for missiles.
    assert!(flak_covers([1, 0], sq("g5"), sq("g6")) && !flak_covers([1, 0], sq("g5"), sq("f6")));
    assert!(flak_covers([2, 1], sq("g5"), sq("g7")) && flak_covers([2, 1], sq("g5"), sq("f6")));
    assert!(!flak_covers([2, 1], sq("g5"), sq("e7")) && !flak_covers([2, 1], sq("g5"), sq("f7")));
    assert!(
        flak_covers([1, 0], sq("g5"), sq("g5")),
        "a gun covers the square it stands on"
    );

    // An anti-air gun on g7 covers g6, g8, h7 and f7: no way through along the file.
    let state = with_reserves(&variant, "Ce1 ce12 Fg5 gg7 tg9");
    let moves = from(&variant, &state, "g5");
    for text in ["g5g6", "g5g8", "g5g9", "g5g9*fire"] {
        assert!(!moves.contains(&text.to_string()), "{text}");
    }
    // The gun itself may be taken, at the price of the aircraft.
    assert!(moves.contains(&"g5g7".to_string()) && !moves.contains(&"g5g7*fire".to_string()));
    // So may what it guards: the way to h8 only meets fire that covers h8.
    let mut state = with_reserves(&variant, "Ce1 ce12 Fh5 gg8 th8");
    let event = state.apply(&variant, &mv("h5h8")).expect("an exchange");
    assert_eq!(event.shot_down, Some(sq("h8")));
    assert!(state.board.get(sq("h8")).is_none());
    // Two guns, of which one does not reach the target: it never gets there.
    let state = with_reserves(&variant, "Ce1 ce12 Fh5 gg8 gg6 th8");
    assert!(!has(&variant, &state, "h5h8"));
    // Its own guns do not fire at it, nor do guns on board of a carrier.
    let state = with_reserves(&variant, "Ce1 ce12 Fh5 Gg7 (eg)g8 th8");
    assert!(has(&variant, &state, "h5h8*fire"));
}

// --- Stacks --------------------------------------------------------------------------------

#[test]
fn troops_board_a_ship_and_land_somewhere_else() {
    let variant = variant("commander-chess");
    let mut state = with_reserves(&variant, "Ce1 ce12 Ni4 Th4 Ii5 ta9 Ma5");
    let event = state.apply(&variant, &mv("h4i4")).expect("boarding");
    assert!(event.boarded && event.captured.is_none());
    assert_eq!(on(&variant, &state.board, "i4"), ["navy", "tank"]);
    play(&variant, &mut state, &["a9a8", "i5i4", "a8a9"]);
    assert_eq!(on(&variant, &state.board, "i4"), ["navy", "infantry", "tank"]);
    // Two on board is all it carries; the ship goes with them.
    play(&variant, &mut state, &["i4i8", "a9a8"]);
    assert_eq!(on(&variant, &state.board, "i8"), ["navy", "infantry", "tank"]);
    assert!(state.board.get(sq("i4")).is_none());
    // Everybody lands in one turn, each once.
    play(&variant, &mut state, &["i8h8@tank"]);
    assert_eq!(state.to_move, WHITE, "the turn goes on");
    let moves = state.legal_moves(&variant);
    assert!(moves.iter().all(|mv| mv.from == sq("i8")), "only the stack goes on");
    assert!(moves.contains(&mv("i8i8*stop")));
    assert!(
        moves.contains(&mv("i8i7")),
        "the ship and the infantry may also go together (roadmap 25)"
    );
    play(&variant, &mut state, &["i8i9@infantry"]);
    assert_eq!(state.to_move, WHITE, "the ship may go too");
    assert!(state.apply(&variant, &mv("h8h9")).is_err(), "the tank has moved");
    play(&variant, &mut state, &["i8i7"]);
    assert_eq!(state.to_move, BLACK, "nobody is left");
    assert_eq!(on(&variant, &state.board, "h8"), ["tank"]);
    assert_eq!(on(&variant, &state.board, "i9"), ["infantry"]);
    assert_eq!(on(&variant, &state.board, "i7"), ["navy"]);
}

#[test]
fn a_stack_moves_as_one_or_piece_by_piece() {
    let variant = variant("commander-chess");
    let state = with_reserves(&variant, "Ce1 ce12 (TI)f5 tf8 ie5");
    let moves = from(&variant, &state, "f5");
    for text in [
        "f5f7",
        "f5f6@tank",
        "f5e5@tank",
        "f5g5@infantry",
        "f5e5",
        "f5e5@infantry",
    ] {
        assert!(moves.contains(&text.to_string()), "{text} is missing: {moves:?}");
    }
    // The whole stack moves: the turn is over.
    let mut whole = state.clone();
    play(&variant, &mut whole, &["f5f7"]);
    assert_eq!(whole.to_move, BLACK);
    assert_eq!(on(&variant, &whole.board, "f7"), ["tank", "infantry"]);
    // Losing the carrier loses all.
    let event = whole.apply(&variant, &mv("f8f7")).expect("a capture");
    let taken = event.captured.expect("the stack");
    assert_eq!(taken.members().count(), 2);
    assert_eq!(variant.piece_value(taken), 300);
    // The tank leaves, and the infantry may stop there.
    let mut split = state;
    play(&variant, &mut split, &["f5f6@tank"]);
    assert_eq!(
        split.pending.map(|pending| (pending.square, pending.deploy)),
        Some((sq("f5"), true))
    );
    play(&variant, &mut split, &["f5f5*stop"]);
    assert_eq!(split.to_move, BLACK);
    assert_eq!(on(&variant, &split.board, "f5"), ["infantry"]);
}

#[test]
fn a_carrier_picks_up_what_it_drives_onto() {
    let variant = variant("commander-chess");
    let mut state = with_reserves(&variant, "Ce1 ce12 Tf4 Mf5 tf8");
    assert!(has(&variant, &state, "f4f5") && has(&variant, &state, "f5f4"));
    assert!(!has(&variant, &state, "f4f6"), "but it does not drive past");
    play(&variant, &mut state, &["f4f5"]);
    assert_eq!(on(&variant, &state.board, "f5"), ["tank", "militia"]);
    assert_eq!(state.to_move, BLACK);
}

#[test]
fn a_member_that_fired_stays_and_has_moved() {
    let variant = variant("commander-chess");
    // An aircraft on a ship bombs and comes back; then the ship goes, and the aircraft is done.
    let mut state = with_reserves(&variant, "Ce1 ce12 (NF)i4 tg4 ii3");
    play(&variant, &mut state, &["i4g4@air_force*fire"]);
    assert_eq!(on(&variant, &state.board, "i4"), ["navy", "air_force"]);
    let moves = state.legal_moves(&variant);
    assert!(
        moves.iter().all(|mv| mv.unit.as_deref() != Some("air_force")),
        "{moves:?}"
    );
    play(&variant, &mut state, &["i4i3@navy"]);
    assert_eq!(state.to_move, BLACK, "the aircraft has moved already");
    assert_eq!(on(&variant, &state.board, "i4"), ["air_force"]);
    // At sea the ship cannot leave it behind: nothing is left to do, and the turn is over.
    let mut state = with_reserves(&variant, "Ce1 ce12 (NF)j4 th4");
    play(&variant, &mut state, &["j4h4@air_force*fire"]);
    assert_eq!(on(&variant, &state.board, "j4"), ["navy", "air_force"]);
    assert_eq!(state.to_move, BLACK);
}

#[test]
fn two_of_three_leave_together() {
    let variant = variant("commander-chess");
    // On the coast anyone may stay behind; the ship takes one along, or the aircraft the tank.
    let state = with_reserves(&variant, "Ce1 ce12 (NFT)i4");
    let moves = from(&variant, &state, "i4");
    for text in [
        "i4i5",
        "i4i5@navy",
        "i4i5@air_force",
        "i4i5@tank",
        "i4i5@navy+air_force",
        "i4i5@navy+tank",
        "i4i5@air_force+tank",
    ] {
        assert!(moves.contains(&text.to_string()), "{text} is missing: {moves:?}");
    }
    assert!(!moves.iter().any(|text| text.contains("tank+")), "{moves:?}");
    // They go as the one that carries the other goes: two squares for a tank, four for an aircraft.
    assert!(has(&variant, &state, "i4e4@air_force+tank") && !has(&variant, &state, "i4e4@tank"));
    let mut state = state;
    let event = state.apply(&variant, &mv("i4e4@air_force+tank")).expect("a move");
    assert_eq!((event.piece, event.cargo.len()), (kind(&variant, "air_force"), 1));
    assert_eq!(on(&variant, &state.board, "e4"), ["air_force", "tank"]);
    assert_eq!(on(&variant, &state.board, "i4"), ["navy"]);
    // The ship may still go in this turn, those that left may not.
    assert_eq!(state.to_move, WHITE);
    assert!(state.legal_moves(&variant).iter().all(|mv| mv.from == sq("i4")));
    play(&variant, &mut state, &["i4j4"]);
    assert_eq!((state.to_move, state.ply), (BLACK, 1));
}

#[test]
fn two_leave_together_only_when_the_third_can_stay() {
    let variant = variant("commander-chess");
    // At sea the ship leaves nobody behind, but the others may leave it.
    let state = with_reserves(&variant, "Ce1 ce12 (NFT)j4");
    let units: std::collections::BTreeSet<String> = state
        .legal_moves(&variant)
        .into_iter()
        .filter(|mv| mv.from == sq("j4"))
        .map(|mv| mv.unit.unwrap_or_else(|| "all".to_string()))
        .collect();
    assert_eq!(
        units.iter().map(String::as_str).collect::<Vec<_>>(),
        ["air_force", "air_force+tank", "all", "tank"]
    );
    // Neither of two infantry carries the other, and the ship with either of them is one choice.
    let state = with_reserves(&variant, "Ce1 ce12 (NII)i4");
    let mut there: Vec<String> = from(&variant, &state, "i4");
    there.retain(|text| text.starts_with("i4i5"));
    assert_eq!(there, ["i4i5", "i4i5@infantry", "i4i5@navy+infantry"]);
}

#[test]
fn what_is_left_of_a_stack_may_go_on_together() {
    let variant = variant("commander-chess");
    // The aircraft first, then the ship with the tank: all that is left goes in one move.
    let mut state = with_reserves(&variant, "Ce1 ce12 (NFT)i4");
    play(&variant, &mut state, &["i4e4@air_force", "i4j4"]);
    assert_eq!(on(&variant, &state.board, "j4"), ["navy", "tank"]);
    assert_eq!(state.to_move, BLACK);
    // An aircraft that bombed and came back has moved: only the two others may go together.
    let mut state = with_reserves(&variant, "Ce1 ce12 (NFT)i4 tg4 ii8");
    play(&variant, &mut state, &["i4g4@air_force*fire"]);
    let moves = from(&variant, &state, "i4");
    assert!(moves.contains(&"i4j4@navy+tank".to_string()), "{moves:?}");
    assert!(
        moves
            .iter()
            .all(|text| !text.contains("air_force") && (text.contains('@') || text.ends_with("*stop"))),
        "{moves:?}"
    );
    play(&variant, &mut state, &["i4j4@navy+tank"]);
    assert_eq!(on(&variant, &state.board, "i4"), ["air_force"]);
    assert_eq!(state.to_move, BLACK, "the aircraft is done for this turn");
}

#[test]
fn two_go_on_board_and_down_together() {
    let variant = variant("commander-chess");
    // From one ship to another, which has room for both.
    let mut state = with_reserves(&variant, "Ce1 ce12 (NFT)i4 Ni7");
    let event = state.apply(&variant, &mv("i4i7@air_force+tank")).expect("a move");
    assert!(event.boarded);
    assert_eq!(on(&variant, &state.board, "i7"), ["navy", "tank", "air_force"]);
    // A full one takes neither.
    let state = with_reserves(&variant, "Ce1 ce12 (NFT)i4 (NI)i7");
    assert!(!has(&variant, &state, "i4i7@air_force+tank"));
    // Shot down on the way, the aircraft takes the tank with it; the ship is where it was.
    let fog = common::variant("commander-fog");
    let mut state = with_reserves(&fog, "Cc1 ce12 (NFT)i4 ge3");
    let event = state
        .apply(&fog, &mv("i4e4@air_force+tank"))
        .expect("a move in the dark");
    assert_eq!(event.shot_down, Some(sq("e4")));
    assert_eq!(
        event
            .destroyed
            .iter()
            .map(|(_, piece)| piece.members().count())
            .sum::<usize>(),
        2
    );
    assert_eq!(on(&fog, &state.board, "i4"), ["navy"]);
    assert!(state.board.get(sq("e4")).is_none());
}

#[test]
fn nobody_is_left_where_they_cannot_stand() {
    let variant = variant("commander-chess");
    // At sea the ship does not leave its tank behind; on the coast it does.
    let state = with_reserves(&variant, "Ce1 ce12 (NT)j5");
    let moves = from(&variant, &state, "j5");
    assert!(moves.iter().all(|mv| !mv.contains("@navy")), "{moves:?}");
    assert!(moves.contains(&"j5i5@tank".to_string()) && moves.contains(&"j5h5@tank".to_string()));
    let state = with_reserves(&variant, "Ce1 ce12 (NT)i5");
    assert!(has(&variant, &state, "i5j5@navy"));
}

#[test]
fn only_what_fits_goes_on_board() {
    let variant = variant("commander-chess");
    let stack = |ids: &[&str]| {
        let kinds: Vec<KindId> = ids.iter().map(|id| kind(&variant, id)).collect();
        variant.stack(WHITE, &kinds)
    };
    // The carrier carries the others, whoever arrives.
    let both = stack(&["infantry", "navy", "tank"]).expect("a loaded ship");
    assert_eq!(both.kind, kind(&variant, "navy"));
    assert_eq!(both.cargo.len(), 2);
    for fits in [
        &["tank", "infantry"][..],
        &["engineer", "artillery"],
        &["headquarters", "commander"],
        &["navy", "air_force", "air_force"],
        &["air_force", "tank"],
        &["tank_hero", "commander"],
    ] {
        assert!(stack(fits).is_some(), "{fits:?}");
    }
    for refused in [
        &["tank", "tank"][..],
        &["tank", "artillery"],
        &["engineer", "infantry"],
        &["navy", "artillery"],
        &["navy", "navy"],
        &["navy", "tank", "tank", "infantry"],
        &["air_force", "infantry", "tank"],
        &["headquarters", "infantry"],
    ] {
        assert!(stack(refused).is_none(), "{refused:?}");
    }
    let cargo = Cargo::new(&[kind(&variant, "tank"), kind(&variant, "infantry")]).expect("two pieces");
    assert!(cargo.contains(kind(&variant, "tank")) && !cargo.contains(kind(&variant, "navy")));
    assert_eq!(cargo.without(kind(&variant, "tank")).len(), 1);
}

#[test]
fn the_commander_on_board_is_taken_with_its_carrier() {
    let variant = variant("commander-chess");
    let mut state = with_reserves(&variant, "Ce1 (tc)e9 Ae7");
    assert!(
        state
            .board
            .get(sq("e9"))
            .is_some_and(|piece| variant.holds_royal(piece))
    );
    play(&variant, &mut state, &["e7e9"]);
    assert_eq!(state.outcome, won_by(WHITE, WinReason::RoyalCaptured));
}

// --- Heroes and the end --------------------------------------------------------------------

#[test]
fn a_piece_that_threatens_the_commander_becomes_a_hero() {
    let variant = variant("commander-chess");
    let mut state = with_reserves(&variant, "Ce1 ce10 Tf7 Ad5");
    let event = state.apply(&variant, &mv("f7e7")).expect("a move");
    assert!(event.heroes.is_empty(), "three squares away");
    play(&variant, &mut state, &["a12a11"]);
    let event = state.apply(&variant, &mv("e7e8")).expect("a threat");
    assert_eq!(raised(&variant, &event.heroes), ["e8 tank_hero"]);
    assert_eq!(on(&variant, &state.board, "e8"), ["tank_hero"]);
    // It goes three squares, diagonally too.
    play(&variant, &mut state, &["a11a12"]);
    assert!(has(&variant, &state, "e8h5") && has(&variant, &state, "e8e10"));

    // Opening a line counts as well: the piece that did not move becomes a hero too.
    let mut state = with_reserves(&variant, "Ce1 ce10 Te8 Me9");
    let event = state.apply(&variant, &mv("e9d9")).expect("a discovered threat");
    assert_eq!(raised(&variant, &event.heroes), ["d9 militia_hero", "e8 tank_hero"]);

    // So does a piece on board that could go out and take it.
    let mut state = with_reserves(&variant, "Ce1 ce10 (TM)e7");
    let event = state.apply(&variant, &mv("e7e9")).expect("a threat");
    assert_eq!(raised(&variant, &event.heroes), ["e9 militia_hero", "e9 tank_hero"]);
    assert_eq!(on(&variant, &state.board, "e9"), ["tank_hero", "militia_hero"]);
}

#[test]
fn the_last_piece_of_a_side_becomes_a_hero() {
    // Without the losses the game goes on to the last piece.
    let variant = common::build(&VariantDef {
        losses: Vec::new(),
        lineups: Vec::new(),
        repetition: None,
        perpetual: None,
        trade: None,
        promotions: None,
        pass: false,
        bikjang: false,
        ..variant_def("commander-chess")
    });
    let mut state = game(&variant, "Ce1 Tf5 ch12 if6 ia9");
    let event = state.apply(&variant, &mv("f5f6")).expect("a capture");
    assert_eq!(raised(&variant, &event.heroes), ["a9 infantry_hero", "f6 tank_hero"]);
    assert_eq!(state.outcome, None);
}

#[test]
fn a_hero_aircraft_is_never_shot_down() {
    let variant = variant("commander-chess");
    let state = with_reserves(&variant, "Ce1 ce12 Pg5 gg8 tg9 sh9");
    let moves = from(&variant, &state, "g5");
    for text in ["g5g7", "g5g8", "g5g8*fire", "g5g9", "g5g9*fire", "g5g10", "g5b10"] {
        assert!(moves.contains(&text.to_string()), "{text}: {moves:?}");
    }
}

#[test]
fn losing_a_whole_arm_loses_the_game() {
    let variant = variant("commander-chess");
    let after = |pieces: &str, text: &str| {
        let mut state = game(&variant, pieces);
        play(&variant, &mut state, &[text]);
        state.outcome
    };
    let white = won_by(WHITE, WinReason::GroupLost);
    // The last ship.
    assert_eq!(after("Ce1 Nk1 Fa1 Ib1 ce12 nj1 fa12 ib12 Ta6", "k1j1"), white);
    // The last aircraft, on board of a ship that sinks.
    assert_eq!(after("Ce1 Nk1 Fa1 Ib1 ce12 nk12 (nf)j1 ib12 Ta6", "k1j1"), white);
    // The army is infantry, tanks and artillery: militia and engineers do not count.
    assert_eq!(after("Ce1 Nk1 Fa1 Ib1 ce12 nk12 fa12 te6 me7 ec7 Te5", "e5e6"), white);
    // A hero counts as what it was, and so does a piece on board.
    assert_eq!(after("Ce1 Nk1 Fa1 Ib1 ce12 nk12 fa12 wa9 te6 Te5", "e5e6"), None);
    assert_eq!(after("Ce1 Nk1 Fa1 Ib1 ce12 (ni)k12 fa12 te6 Te5", "e5e6"), None);
    // Sending its own last aircraft to its death loses.
    assert_eq!(
        after("Ce1 Nk1 Fg5 Ib1 ce12 nk12 fa12 ib12 gg8 gb9", "g5g8"),
        won_by(BLACK, WinReason::GroupLost)
    );
}

// --- Text ----------------------------------------------------------------------------------

// --- Points: the "total war" form (roadmap 25) ----------------------------------------------

/// `state` as it would be at `ply`, with these points for White and Black.
fn at(variant: &Variant, state: &GameState, ply: u32, points: [u32; 2]) -> GameState {
    let setup = Setup {
        ply,
        points,
        ..Setup::new(state.board.clone(), state.to_move)
    };
    GameState::from_setup(variant, setup).expect("a position")
}

#[test]
fn total_war_scores_what_each_side_loses() {
    let variant = variant("commander-total");
    // A tank is worth 20 and an aircraft 40; a ship goes down with all it carries.
    let mut state = with_reserves(&variant, "Ce1 ce12 Tf5 tf7 (nf)i8 Ai5 ib6 Ib5");
    play(&variant, &mut state, &["f5f7"]);
    assert_eq!(state.points, [20, 0]);
    play(&variant, &mut state, &["b6b5"]);
    assert_eq!(state.points, [20, 10]);
    play(&variant, &mut state, &["i5i8"]);
    assert_eq!(state.points, [140, 10], "80 for the ship and 40 for the aircraft on it");
    assert_eq!(view_for(&variant, &state, BLACK).points, [140, 10]);
    // An aircraft that dies with the gun it attacks gives both sides points; a headquarters none.
    let mut state = with_reserves(&variant, "Ce1 ce12 Fg5 gg8 ha4 Ta3");
    play(&variant, &mut state, &["g5g8", "e12e11", "a3a4"]);
    assert_eq!(state.points, [10, 40]);
}

#[test]
fn total_war_is_only_won_by_the_commander() {
    let variant = variant("commander-total");
    // White loses its last ship, its last aircraft and its last troops, and plays on.
    let mut state = game(&variant, "Ce1 Nk5 ai7 ce12 nk12 fa12 ib12 Ea5");
    play(&variant, &mut state, &["a5a4", "i7k5*fire"]);
    assert_eq!((state.outcome, state.points), (None, [0, 80]));
    // The Commander brings its 100 points and the bonus of 100.
    let mut state = with_reserves(&variant, "Ce1 ce12 Te10");
    play(&variant, &mut state, &["e10e12"]);
    assert_eq!(state.outcome, won_by(WHITE, WinReason::RoyalCaptured));
    assert_eq!(state.points, [200, 0]);
    // The other form still ends with the last ship, and counts no points.
    let variant = common::variant("commander-chess");
    let mut state = game(&variant, "Ce1 Nk5 Fa1 Ib1 ai7 ce12 nk12 fa12 ib12 Ea5");
    play(&variant, &mut state, &["a5a4", "i7k5*fire"]);
    assert_eq!(state.outcome, won_by(BLACK, WinReason::GroupLost));
    assert_eq!(state.points, [0, 0]);
    assert!(view_for(&variant, &state, WHITE).points.is_empty());
}

#[test]
fn points_decide_a_game_that_nobody_won_in_time() {
    let variant = variant("commander-total");
    let start = with_reserves(&variant, "Ce1 ce12 Tf5 tf7");
    let limit = variant.max_plies;
    let end = |points: [u32; 2], last: &str| {
        let mut state = at(&variant, &start, limit - 1, points);
        play(&variant, &mut state, &[last]);
        state.outcome
    };
    assert_eq!(end([30, 20], "e1e2"), won_by(WHITE, WinReason::Points));
    assert_eq!(end([20, 30], "e1e2"), won_by(BLACK, WinReason::Points));
    // The last move counts.
    assert_eq!(end([20, 30], "f5f7"), won_by(WHITE, WinReason::Points));
    let draw = Some(Outcome::Draw {
        reason: DrawReason::MoveLimit,
    });
    assert_eq!(end([30, 30], "e1e2"), draw);
    // Not a ply earlier.
    let mut state = at(&variant, &start, limit - 2, [30, 20]);
    play(&variant, &mut state, &["e1e2"]);
    assert_eq!(state.outcome, None);
}

#[test]
fn leaving_a_game_of_a_match_costs_the_commander() {
    let variant = variant("commander-total");
    let scored = |end: &dyn Fn(&mut GameState)| {
        let mut state = at(&variant, &with_reserves(&variant, "Ce1 ce12 Te10"), 20, [30, 40]);
        end(&mut state);
        (state.points, state.match_points(&variant))
    };
    // While the game runs, and when it ends on the board or by agreement: the points as they are.
    assert_eq!(scored(&|_| ()), ([30, 40], [30, 40]));
    assert_eq!(
        scored(&|state| state.agree_draw(&variant).expect("a running game")),
        ([30, 40], [30, 40])
    );
    assert_eq!(
        scored(&|state| play(&variant, state, &["e10e12"])),
        ([230, 40], [230, 40]),
        "the Commander and the bonus are counted once"
    );
    // Whoever gives up or runs out of time loses the same 200.
    assert_eq!(
        scored(&|state| state.resign(&variant, BLACK).expect("a running game")),
        ([30, 40], [230, 40])
    );
    assert_eq!(
        scored(&|state| state.time_out(&variant, WHITE).expect("a running game")),
        ([30, 40], [30, 240])
    );
    // A variant without the rule scores nothing.
    let plain = common::variant("commander-chess");
    let mut state = with_reserves(&plain, "Ce1 ce12");
    state.resign(&plain, BLACK).expect("a running game");
    assert_eq!(state.match_points(&plain), [0, 0]);
}

#[test]
fn the_fog_hides_the_points_of_an_unseen_shot() {
    let variant = variant("commander-total-fog");
    // A missile out of sight shoots the aircraft with the tank on board down.
    let mut state = with_reserves(&variant, "Cc1 ce12 (FT)g5 se8 ta7 Ia5");
    let before = view_for(&variant, &state, BLACK);
    play(&variant, &mut state, &["g5g9"]);
    assert_eq!(state.points, [0, 60]);
    assert_eq!(
        view_for(&variant, &state, WHITE).points,
        [0, 60],
        "its owner saw it fall"
    );
    let after = view_for(&variant, &state, BLACK);
    assert_eq!(after.points, before.points, "the side of the gun is not told");
    // What it takes with its own hands it knows of.
    play(&variant, &mut state, &["a7a5"]);
    assert_eq!(state.points, [0, 70]);
    assert_eq!(view_for(&variant, &state, BLACK).points, [0, 10]);
    // Going over the finished game shows everything.
    assert_eq!(revealed_view(&variant, &state, BLACK).points, [0, 70]);
    let mut end = state.clone();
    end.resign(&variant, WHITE).expect("a running game");
    assert_eq!(view_for(&variant, &end, BLACK).points, [0, 70]);
}

#[test]
fn points_are_validated() {
    let refused = |change: &dyn Fn(&mut VariantDef)| {
        let mut def = variant_def("commander-total");
        change(&mut def);
        build_error(&def)
    };
    let table = |def: &mut VariantDef| def.points.clone().unwrap_or_default();
    assert!(
        refused(&|def| {
            let mut points = table(def);
            points.pieces.remove("tank_hero");
            def.points = Some(points);
        })
        .contains("does not say what 'tank_hero' is worth")
    );
    assert!(
        refused(&|def| {
            let mut points = table(def);
            points.pieces.insert("queen".to_string(), 90);
            def.points = Some(points);
        })
        .contains("lists 'queen'")
    );
    assert!(refused(&|def| def.max_plies = 0).contains("needs max_plies"));
    let mut plain = variant_def("open");
    plain.points = Some(PointsDef::default());
    assert!(build_error(&plain).contains("[points]"));
}

#[test]
fn moves_and_stacks_have_a_text_form() {
    for text in [
        "i5k5*fire",
        "i8h8@tank",
        "i8h8@air_force+tank",
        "j4h4@air_force*fire",
        "i8i8*stop",
        "f5f7",
    ] {
        assert_eq!(Move::parse(text).expect("parses").to_string(), text);
    }
    assert_eq!(mv("i8h8@tank").unit.as_deref(), Some("tank"));
    let named = |text: &str| mv(text).unit_ids().map(String::from).collect::<Vec<_>>();
    assert_eq!(named("i8h8@air_force+tank"), ["air_force", "tank"]);
    assert!(named("i8h8").is_empty());
    assert!(mv("i5k5*fire").is_fire() && !mv("i5k5*fire").is_in_place());
    assert!(mv("i8i8*stop").is_in_place());
    for bad in [
        "i8h8@",
        "i8h8@*fire",
        "i8h8@tank@navy",
        "i8h8@+tank",
        "i8h8@tank+",
        "i8h8@tank++navy",
    ] {
        assert!(Move::parse(bad).is_err(), "{bad}");
    }
    let variant = variant("commander-chess");
    let state = with_reserves(&variant, "Ce1 ce12 (NTI)i4 (tm)f8");
    assert_eq!(on(&variant, &state.board, "i4"), ["navy", "infantry", "tank"]);
    assert_eq!(on(&variant, &state.board, "f8"), ["tank", "militia"]);
    assert_eq!(state.board.get(sq("f8")).map(|piece| piece.color), Some(BLACK));
    for bad in ["(TT)", "(Tt)", "()", "(TI", "(IT)", "(NTTI)"] {
        let fen = format!("6i4/11/11/11/11/11/11/11/11/11/11/{bad}5C4 w - - 0 1");
        assert!(GameState::from_fen(&variant, &fen).is_err(), "{bad}");
    }
}

#[test]
fn wrong_moves_are_refused_and_change_nothing() {
    let variant = variant("commander-chess");
    let mut state = with_reserves(&variant, "Ce1 ce12 (NT)i5 (NFT)i3 Tf5 nk5 tf7");
    let before = state.clone();
    for (text, why) in [
        ("i5k5@navy*fire", "a ship goes there"),
        ("i5i6@infantry", "not on board"),
        ("i5i6@navy+tank", "that is everything on the square"),
        ("i3i4@tank+air_force", "the tank does not carry the aircraft"),
        ("i3i4@air_force+infantry", "not on board"),
        ("i3i4@navy+air_force+tank", "that is everything on the square"),
        ("f5f6@tank", "it stands alone"),
        ("f5f7*fire", "it can go there"),
        ("f5f7*ambush", "no such action"),
        ("f5f5*ambush", "no such action"),
        ("f5f5*stop", "no turn in progress"),
        ("f5f8", "too far"),
        ("i5h5@tank=queen", "no promotion"),
    ] {
        assert!(state.apply(&variant, &mv(text)).is_err(), "{text}: {why}");
        assert_eq!(state.board, before.board, "{text}");
        assert_eq!(
            (state.to_move, state.ply, state.pending),
            (before.to_move, before.ply, before.pending)
        );
    }
}

// --- Data that does not fit -----------------------------------------------------------------

#[test]
fn combined_arms_refuse_the_rules_they_do_not_know() {
    type Change = Box<dyn Fn(&mut VariantDef)>;
    let base = variant_def("commander-chess");
    let with = |pieces: &'static [(&'static str, &'static str)]| -> Change {
        Box::new(move |def| {
            for (id, symbol) in pieces {
                def.pieces.push(id.to_string());
                def.symbols.insert(id.to_string(), symbol.to_string());
            }
        })
    };
    let cases: Vec<(Change, &str)> = vec![
        (
            Box::new(|def| def.win = "checkmate".to_string()),
            "win = \"capture_royal\"",
        ),
        (Box::new(|def| def.atomic = 1), "atomic"),
        // extinction, forced_capture, checks_to_win and [ambush] go since roadmap 30 (corps_map.rs).
        (Box::new(|def| def.rifle = true), "rifle"),
        (Box::new(|def| def.moves_per_turn = 2), "moves_per_turn"),
        (Box::new(|def| def.circe = true), "circe"),
        (with(&[("king", "X")]), "piece 'king'"),
        (with(&[("pawn", "X"), ("queen", "Y")]), "piece 'pawn'"),
        (with(&[("cannon", "X")]), "piece 'cannon'"),
        (Box::new(|def| def.pieces.retain(|id| id != "tank_hero")), "tank_hero"),
        (
            Box::new(|def| def.losses[0].pieces = vec!["submarine".to_string()]),
            "submarine",
        ),
        (Box::new(|def| def.losses[0].pieces.clear()), "losses"),
    ];
    for (change, expected) in cases {
        let mut def = base.clone();
        change(&mut def);
        let error = build_error(&def);
        assert!(error.contains(expected), "expected '{expected}' in: {error}");
    }
}

#[test]
fn piece_files_with_combined_arms_are_validated() {
    let defs = piece_defs();
    let refused = |change: &dyn Fn(&mut PieceDef)| {
        let defs: Vec<PieceDef> = defs
            .iter()
            .cloned()
            .map(|mut def| {
                if def.id == "tank" {
                    change(&mut def);
                }
                def
            })
            .collect();
        match Variant::build(&variant_def("commander-chess"), &defs, &tile_defs()) {
            Ok(_) => panic!("the piece should have been rejected"),
            Err(error) => error.to_string(),
        }
    };
    for (change, expected) in [
        (
            Box::new(|def: &mut PieceDef| def.carries = 3) as Box<dyn Fn(&mut PieceDef)>,
            "carries",
        ),
        (Box::new(|def| def.carries_tags.clear()), "carries"),
        (Box::new(|def| def.hero = "commander".to_string()), "hero"),
        (Box::new(|def| def.hero = "infantry_hero".to_string()), "hero"),
        (Box::new(|def| def.freezes = true), "freezes"),
    ] {
        let error = refused(&*change);
        assert!(error.contains(expected), "expected '{expected}' in: {error}");
    }
    // Words nobody knows are no data either.
    assert!(PieceDef::from_toml("id = \"x\"\nname = \"X\"\nsymbol = \"X\"\nvalue = 1\ncarry = 2").is_err());
}

// --- Pieces of other games (roadmap 37) -------------------------------------------------------

/// The guests of the tests and their letters: a light piece, one that flies, two that swim and a
/// heavy one.
const GUESTS: [(&str, &str); 5] = [
    ("knight", "X"),
    ("bat", "Y"),
    ("kraken", "Z"),
    ("pirate", "U"),
    ("ghost", "D"),
];

fn guest_def(id: &str) -> VariantDef {
    let mut def = variant_def(id);
    for (guest, symbol) in GUESTS {
        def.pieces.push(guest.to_string());
        def.symbols.insert(guest.to_string(), symbol.to_string());
        def.enlisted.push(guest.to_string());
    }
    def
}

/// `id` with the guests among its pieces.
fn with_guests(id: &str) -> Variant {
    Variant::build(&guest_def(id), &piece_defs(), &tile_defs()).expect("a variant with guests")
}

#[test]
fn guests_keep_to_the_part_of_the_map_they_belong_to() {
    let variant = with_guests("commander-chess");
    // Files a and b are the sea.
    assert_eq!(
        reach(&variant, "knight", "h4"),
        ["f3", "f5", "g2", "g6", "i2", "i6"],
        "a troop of the mainland"
    );
    assert_eq!(
        reach(&variant, "pirate", "j2"),
        ["h1", "h2", "h3", "i2", "i4", "j1", "j3", "j4", "k2", "k4"],
        "one that swims goes on the sea and on the land"
    );
    // One that flies crosses the sea and does not come down on it.
    assert_eq!(
        reach(&variant, "bat", "h3"),
        ["f1", "f3", "f5", "g2", "g4", "h1", "h5", "i2", "i4"]
    );
    for (guest, _) in GUESTS {
        let kind = variant.kind(kind(&variant, guest));
        assert_eq!(kind.warded, guest == "ghost", "{guest}");
        assert!(kind.carries == 0 && !kind.own_ways, "{guest}");
        assert_eq!(kind.airborne, guest == "bat", "{guest}");
    }
}

#[test]
fn guests_shoot_what_stands_where_they_cannot_go() {
    let variant = with_guests("commander-chess");
    let mut state = with_reserves(&variant, "Ce1 ce12 Xh4 nj5 tf5");
    let moves = from(&variant, &state, "h4");
    assert!(moves.contains(&"h4j5*fire".to_string()) && !moves.contains(&"h4j5".to_string()));
    assert!(moves.contains(&"h4f5".to_string()) && !moves.contains(&"h4f5*fire".to_string()));
    let event = state.apply(&variant, &mv("h4j5*fire")).expect("a legal shot");
    assert_eq!((event.landed, event.captured_on), (sq("h4"), Some(sq("j5"))));
    assert_eq!(on(&variant, &state.board, "h4"), ["knight"]);
    assert!(state.board.get(sq("j5")).is_none());
    // A swimmer takes the ship and its place; a ship shells it on the land and meets it at sea.
    let state = with_reserves(&variant, "Ce1 ce12 Uj3 nj5");
    assert!(has(&variant, &state, "j3j5"));
    let state = with_reserves(&variant, "Ce1 ce12 Nj2 zj5 zh4");
    let moves = from(&variant, &state, "j2");
    assert!(moves.contains(&"j2j5".to_string()) && !moves.contains(&"j2j6".to_string()));
    assert!(moves.contains(&"j2h4*fire".to_string()), "{moves:?}");
}

#[test]
fn anti_air_fire_meets_guests_that_fly() {
    let variant = with_guests("commander-chess");
    // The gun on d7 covers e7, d6 and d8; the one on g7 stands two squares away.
    let state = with_reserves(&variant, "Ce1 ce12 Yg5 gd7 gg7");
    let moves = from(&variant, &state, "g5");
    assert!(!moves.contains(&"g5e7".to_string()), "{moves:?}");
    assert!(moves.contains(&"g5f6".to_string()));
    let mut after = state.clone();
    let event = after.apply(&variant, &mv("g5g7")).expect("an exchange");
    assert_eq!(event.shot_down, Some(sq("g7")));
    assert!(after.board.get(sq("g5")).is_none() && after.board.get(sq("g7")).is_none());
    // Nobody fires at a piece on the ground.
    let state = with_reserves(&variant, "Ce1 ce12 Xg5 ge7 tf7");
    assert!(has(&variant, &state, "g5f7"));
}

#[test]
fn light_guests_go_on_board() {
    let variant = with_guests("commander-chess");
    let mut state = with_reserves(&variant, "Ce1 ce12 Xg2 Ni3 Tf4 Fh4 Df3 Zg4");
    for (text, boards) in [
        ("g2i3", true),
        ("g2f4", true),
        ("g2h4", true),
        // The ghost is too heavy, and the kraken a ship.
        ("f3f4", false),
        ("g4h4", false),
    ] {
        assert_eq!(has(&variant, &state, text), boards, "{text}");
    }
    play(&variant, &mut state, &["g2i3", "e12e11"]);
    assert_eq!(on(&variant, &state.board, "i3"), ["navy", "knight"]);
    // It leaves the ship by a move of its own, or goes along.
    assert!(has(&variant, &state, "i3g4@knight") || has(&variant, &state, "i3h5@knight"));
    play(&variant, &mut state, &["i3j3"]);
    assert_eq!(on(&variant, &state.board, "j3"), ["navy", "knight"]);
    // Nobody goes on board of a guest.
    let state = with_reserves(&variant, "Ce1 ce12 Ig5 Dg6");
    assert!(!has(&variant, &state, "g5g6"));
}

#[test]
fn guests_never_become_heroes() {
    let variant = with_guests("commander-chess");
    // The knight attacks the Commander on e9 from f7; a tank that did so would be raised.
    let mut state = with_reserves(&variant, "Cc1 ce9 Xg5");
    let event = state.apply(&variant, &mv("g5f7")).expect("a move");
    assert!(event.heroes.is_empty(), "{:?}", event.heroes);
    let mut state = with_reserves(&variant, "Cc1 ce9 Te5");
    let event = state.apply(&variant, &mv("e5e7")).expect("a move");
    assert_eq!(raised(&variant, &event.heroes), ["e7 tank_hero"]);
}

#[test]
fn enlisted_pieces_are_validated() {
    type Change = Box<dyn Fn(&mut VariantDef)>;
    let enlist = |id: &'static str| -> Change {
        Box::new(move |def| {
            def.pieces.push(id.to_string());
            def.symbols.insert(id.to_string(), "Þ".to_string());
            def.enlisted.push(id.to_string());
        })
    };
    let cases: Vec<(Change, &str)> = vec![
        (
            Box::new(|def| def.enlisted.push("queen".to_string())),
            "'queen', which is not in the pieces",
        ),
        (Box::new(|def| def.enlisted.push("bat".to_string())), "'bat' twice"),
        (enlist("king"), "'king'"),
        (enlist("chameleon"), "'chameleon'"),
        (enlist("hex_bishop"), "'hex_bishop'"),
        // What a piece turns into has to fight along as well.
        (enlist("martyr"), "'martyr', which turns into or leaves 'queen'"),
        (Box::new(|def| def.enlisted.push("tank".to_string())), "'tank'"),
    ];
    for (change, expected) in cases {
        let mut def = guest_def("commander-chess");
        change(&mut def);
        let error = build_error(&def);
        assert!(error.contains(expected), "expected '{expected}' in: {error}");
    }
    let mut def = variant_def("open");
    def.enlisted.push("knight".to_string());
    let error = build_error(&def);
    assert!(error.contains("beside"), "{error}");
}

// --- The fog -------------------------------------------------------------------------------

#[test]
fn guns_out_of_sight_change_nothing_until_they_fire() {
    let variant = variant("commander-fog");
    // The aircraft on g5 sees four squares in eight directions, so not e8; a missile there covers
    // g8, on the way to g9.
    let hidden = with_reserves(&variant, "Cc1 ce12 Fg5 se8");
    let without = with_reserves(&variant, "Cc1 ce12 Fg5 sa8");
    let seen = visible_squares(&variant, &hidden.board, WHITE);
    assert!(!seen[hidden.board.index(sq("e8"))], "the missile is in the fog");
    assert_eq!(
        view_for(&variant, &hidden, WHITE),
        view_for(&variant, &without, WHITE),
        "neither the view nor its moves tell that it is there"
    );
    // It fires all the same.
    let mut state = hidden;
    let event = state.apply(&variant, &mv("g5g9")).expect("a move in the dark");
    assert_eq!(event.shot_down, Some(sq("g8")));
    assert!(state.board.get(sq("g5")).is_none() && state.board.get(sq("g9")).is_none());
    // The owner of the aircraft learns where it fell, the other side learns nothing.
    assert_eq!(view_for(&variant, &state, WHITE).shot_down, Some(sq("g8")));
    let theirs = view_for(&variant, &state, BLACK);
    assert_eq!((theirs.shot_down, theirs.opponent_last_move), (None, None));
}

#[test]
fn a_hidden_gun_neither_makes_nor_prevents_a_hero() {
    let variant = variant("commander-fog");
    // The aircraft attacks the Commander it sees. Whether a gun out of sight covers the way must
    // not show in whether it becomes a hero.
    let heroes = |pieces: &str| {
        let mut state = with_reserves(&variant, pieces);
        let event = state.apply(&variant, &mv("g4g5")).expect("a move");
        raised(&variant, &event.heroes)
    };
    assert_eq!(heroes("Cc1 cg9 Fg4 sa8"), ["g5 air_force_hero"]);
    assert_eq!(heroes("Cc1 cg9 Fg4 se8"), ["g5 air_force_hero"]);
}

#[test]
fn the_view_shows_the_load_of_the_stacks_in_sight_only() {
    let variant = variant("commander-fog");
    let state = with_reserves(&variant, "Cc1 ce12 (TI)g5 (tm)g7 (eg)a8");
    let view = view_for(&variant, &state, WHITE);
    let carried: Vec<String> = view
        .carried
        .iter()
        .map(|carried| format!("{} {}", carried.square, carried.pieces.join("+")))
        .collect();
    assert_eq!(carried, ["g5 infantry", "g7 militia"], "the gun on a8 is in the fog");
}

#[test]
fn a_unit_sees_what_it_could_reach() {
    let variant = variant("commander-fog");
    let state = with_reserves(&variant, "Cc1 ch12 Tf5 tf7 ie6");
    let view = view_for(&variant, &state, WHITE);
    assert!(matches!(common::cell(&view, "f7"), ViewCell::Piece { .. }));
    assert_eq!(common::cell(&view, "f6"), &ViewCell::Empty);
    assert_eq!(common::cell(&view, "e6"), &ViewCell::Fog, "a tank looks straight ahead");
    // With a militia on board it sees what the militia sees.
    let state = with_reserves(&variant, "Cc1 ch12 (TM)f5 tf7 ie6");
    let view = view_for(&variant, &state, WHITE);
    assert!(matches!(common::cell(&view, "e6"), ViewCell::Piece { .. }));
}

/// Plays random games under fog. At every turn the view of each side must not change when the
/// pieces it does not see change places, kinds or loads.
#[test]
fn random_fog_games_keep_the_secrets_of_the_stacks() {
    let variant = variant("commander-total-fog");
    let [fired, shot, stacked, changes] = play_in_fog(&variant, &GameState::new(&variant), 0..6);
    assert!(
        fired > 5 && shot > 5 && stacked > 100 && changes > 1_000,
        "{fired} shots, {shot} shot down, {stacked} loads seen, {changes} changes"
    );
}

/// The same with pieces of other games on both sides (roadmap 37), some of them on board.
#[test]
fn random_fog_games_keep_the_secrets_of_guests() {
    let variant = with_guests("commander-fog");
    let [fired, shot, stacked, changes] = play_in_fog(&variant, &guests_at_war(&variant), 40..60);
    assert!(
        fired > 5 && shot > 2 && stacked > 50 && changes > 500,
        "{fired} shots, {shot} shot down, {stacked} loads seen, {changes} changes"
    );
}

fn guests_at_war(variant: &Variant) -> GameState {
    with_reserves(
        variant,
        "Ce1 (NXF)i3 Zg3 Yf4 De4 Ud4 (TX)b4 Gc3 ce12 (nxf)i10 zg10 yf9 de9 ud9 (tx)b9 gc10",
    )
}

/// Shots, aircraft shot down, loads seen and changes behind the fog in random games from `start`.
fn play_in_fog(variant: &Variant, start: &GameState, seeds: std::ops::Range<u64>) -> [usize; 4] {
    let tank = kind(variant, "tank");
    let (mut fired, mut shot, mut stacked, mut changes) = (0, 0, 0, 0);
    // What each side has taken with moves of its own, and what it has lost: all it knows of.
    let worth = |pieces: &[Piece]| -> u32 {
        let rules = variant.points.as_ref();
        rules.map_or(0, |rules| pieces.iter().map(|piece| rules.worth(*piece)).sum())
    };
    for seed in seeds {
        let mut taken = [0, 0];
        let mut lost = [0, 0];
        let mut rng = Rng::new(seed);
        let mut state = start.clone();
        while state.outcome.is_none() {
            for viewer in [WHITE, BLACK] {
                let view = view_for(variant, &state, viewer);
                let seen = visible_squares(variant, &state.board, viewer);
                assert_eq!(view.opponent_last_move, None);
                let known = if viewer == WHITE {
                    [taken[0], lost[0]]
                } else {
                    [lost[1], taken[1]]
                };
                if variant.points.is_some() {
                    assert_eq!(view.points, known, "seed {seed}, ply {}", state.ply);
                }
                for carried in &view.carried {
                    assert!(seen[state.board.index(carried.square)], "a load in the fog");
                }
                stacked += view.carried.len();
                // Another board behind the fog: the enemy pieces out of sight unload what they
                // carry, or become tanks where a tank may stand; one of them goes elsewhere.
                let mut other = state.clone();
                let dark = |board: &Board, square: Square| !seen[board.index(square)] && board.get(square).is_none();
                let stands = |square: Square| variant.kind(tank).enter[usize::from(state.board.tile(square))];
                let hidden: Vec<(Square, Piece)> = state
                    .board
                    .pieces()
                    .filter(|(square, piece)| {
                        piece.color != viewer && !seen[state.board.index(*square)] && !variant.holds_royal(*piece)
                    })
                    .collect();
                for &(square, piece) in &hidden {
                    let changed = Piece {
                        kind: if stands(square) { tank } else { piece.kind },
                        cargo: Cargo::EMPTY,
                        ..piece
                    };
                    other.board.set(square, Some(changed));
                    changes += usize::from(changed != piece);
                }
                // Where it goes it must stay out of sight: a gun sees what it could shoot there.
                if let Some(&(square, _)) = hidden.iter().find(|(square, _)| stands(*square)) {
                    let elsewhere = other.board.squares().find_map(|to| {
                        let mut board = other.board.clone();
                        board.set(to, board.get(square));
                        board.set(square, None);
                        (dark(&other.board, to) && stands(to) && visible_squares(variant, &board, viewer) == seen)
                            .then_some(board)
                    });
                    if let Some(board) = elsewhere {
                        other.board = board;
                        changes += 1;
                    }
                }
                assert_eq!(
                    view,
                    view_for(variant, &other, viewer),
                    "seed {seed}, ply {}",
                    state.ply
                );
            }
            let moves = state.legal_moves(variant);
            let choice = moves[rng.index(moves.len())].clone();
            let mover = state.to_move;
            let event = state
                .apply(variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
            fired += usize::from(choice.is_fire());
            let captured: Vec<Piece> = event.captured.into_iter().collect();
            let own: Vec<Piece> = event.destroyed.iter().map(|(_, piece)| *piece).collect();
            taken[mover.index()] += worth(&captured);
            lost[mover.opposite().index()] += worth(&captured);
            lost[mover.index()] += worth(&own);
            if let Some(square) = event.shot_down {
                shot += 1;
                assert_eq!(view_for(variant, &state, mover).shot_down, Some(square));
            }
        }
    }
    [fired, shot, stacked, changes]
}

/// No piece appears or vanishes but by dying, every offered move is accepted and listed once, and
/// nothing ever stands where it may not.
#[test]
fn random_games_account_for_every_piece() {
    let (mut pairs, mut scored, mut fallen) = (0, 0, 0);
    for (id, guests) in [
        ("commander-chess", false),
        ("commander-fog", false),
        ("commander-total", false),
        ("commander-total-fog", false),
        ("commander-chess", true),
        ("commander-fog", true),
    ] {
        let variant = if guests { with_guests(id) } else { variant(id) };
        let count = |board: &Board| board.pieces().map(|(_, piece)| piece.members().count()).sum::<usize>();
        for seed in 100..106 {
            let mut rng = Rng::new(seed);
            // Half of the games start with full ships.
            let mut state = if guests {
                guests_at_war(&variant)
            } else if seed % 2 == 0 {
                GameState::new(&variant)
            } else {
                with_reserves(&variant, "Ce1 (NFT)i3 (NTI)i5 Ff4 Ge4 ce12 (nft)i10 (nim)i8 ff9 ge9 ")
            };
            let mut left = count(&state.board);
            while state.outcome.is_none() {
                let moves = state.legal_moves(&variant);
                let distinct: std::collections::HashSet<&Move> = moves.iter().collect();
                assert_eq!(distinct.len(), moves.len(), "{id} {seed}, ply {}", state.ply);
                let choice = moves[rng.index(moves.len())].clone();
                let falls = is_shot_down(&variant, &state.board, &choice);
                let event = state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("{id} {seed}: {choice} was offered but refused: {error}"));
                assert_eq!(
                    falls,
                    event.shot_down.is_some() && event.captured.is_none(),
                    "{id} {seed}: {choice}"
                );
                fallen += usize::from(falls);
                left -= event.captured.map_or(0, |piece| piece.members().count());
                left -= event
                    .destroyed
                    .iter()
                    .map(|(_, piece)| piece.members().count())
                    .sum::<usize>();
                assert_eq!(count(&state.board), left, "{id} {seed}: {choice}");
                pairs += usize::from(choice.unit_ids().count() == 2);
                scored += usize::from(state.points != [0, 0]);
                for (square, piece) in state.board.pieces() {
                    let kind = variant.kind(piece.kind);
                    assert!(
                        kind.enter[usize::from(state.board.tile(square))],
                        "{id} {seed}: {choice} left {} on {square}",
                        kind.id
                    );
                }
            }
        }
    }
    assert!(
        pairs > 20 && scored > 100 && fallen > 0,
        "{pairs} pairs, {scored} positions with points, {fallen} aircraft shot down"
    );
}

// --- The board turned left to right (roadmap 38) --------------------------------------------

/// The four variants of Cờ Tư Lệnh as they were before roadmap 38, for the games saved then.
#[test]
fn the_sea_is_on_the_right_and_was_on_the_left() {
    const SETUP: [&str; 5] = ["2IE2M2EI", "2N1GT1TG2", "3A2S2A1", "1N2FH1HF2", "6C4"];
    for id in [
        "commander-chess",
        "commander-fog",
        "commander-total",
        "commander-total-fog",
    ] {
        let today = common::variant_def(id);
        let coast = |def: &chess_core::VariantDef| {
            let variant = common::build(def);
            let at = |square: &str| variant.tile_kind(variant.initial_board().tile(sq(square))).id.clone();
            ["a1", "b6", "c12", "d6", "e7", "f6", "g6", "h7", "i12", "j6", "k1"].map(at)
        };
        let [sea, land, shore] = ["sea", "ground", "plain"];
        assert_eq!(
            coast(&today),
            [land, land, land, land, land, land, shore, shore, shore, sea, sea],
            "{id}"
        );
        let old = chess_core::flipped(&today).expect("a board of squares for two");
        assert_eq!(
            coast(&old),
            [sea, sea, shore, shore, shore, land, land, land, land, land, land],
            "{id}"
        );
        assert_eq!(old.setup[7..], SETUP, "{id}");
        assert_eq!(old.map[0], "--.;;;;;;;;", "{id}");
        assert_eq!(old.map[5], "--...;;;;;;", "{id}");
        assert_eq!(old.zones[0].squares, ["a1:k6"], "{id}");
        assert_eq!(old.zones[2].squares, ["h1:h12", "f1:f12"], "{id}");
        assert_eq!(chess_core::flipped(&old).expect("turned again"), today, "{id}");
    }
}

#[test]
fn only_a_board_that_can_be_turned_whole_is_turned() {
    for id in ["rocks-fog", "quake-fog", "janggi", "three-kingdoms"] {
        let error = chess_core::flipped(&common::variant_def(id)).expect_err(id).to_string();
        assert!(error.contains(id) && error.contains("cannot be turned"), "{error}");
    }
}
