//! The second set of rogue pieces: moves through empty squares (`path`), along the edge (`edge`),
//! changing places (`swap`), capture teleports, auras (`freezes`, `shields`, `grants`), deaths that
//! bring more deaths or comebacks (`kills_captor`, `explodes`, `respawns`), and the pieces that
//! change after a capture or leave something behind. Also the proofs that none of them lets the fog
//! or an ambush leak.

mod common;

use std::collections::BTreeMap;

use chess_core::{
    AmbushRules, Collision, Color, GameState, Outcome, PieceDef, Rng, TileDef, Variant, VariantDef, ViewCell,
    WinReason, view_for,
};
use common::{build, build_error, cell, mv, play, sq, variant};

/// Every piece of the tests with its letter.
const PIECES: [(&str, &str); 26] = [
    ("reaver", "A"),
    ("bishop", "B"),
    ("arquebusier", "C"),
    ("drake", "D"),
    ("ember", "E"),
    ("standard_bearer", "F"),
    ("mirage", "G"),
    ("heir", "H"),
    ("chimera", "I"),
    ("recruiter", "J"),
    ("king", "K"),
    ("lure", "L"),
    ("marcher", "M"),
    ("knight", "N"),
    ("raider", "O"),
    ("pawn", "P"),
    ("queen", "Q"),
    ("rook", "R"),
    ("basilisk", "S"),
    ("wraith", "T"),
    ("undying", "U"),
    ("skirmisher", "V"),
    ("firebird", "W"),
    ("prowler", "X"),
    ("egg", "Y"),
    ("zealot", "Z"),
];

fn rogue_def(fog: bool, setup: &[&str]) -> VariantDef {
    VariantDef {
        id: "rogue".to_string(),
        name: "Rogue".to_string(),
        description: "Test position".to_string(),
        width: 8,
        height: u8::try_from(setup.len()).expect("test setups are small"),
        pieces: PIECES.iter().map(|(id, _)| id.to_string()).collect(),
        symbols: PIECES
            .iter()
            .map(|(id, letter)| (id.to_string(), letter.to_string()))
            .collect::<BTreeMap<_, _>>(),
        fog,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: setup.iter().map(|row| row.to_string()).collect(),
        ..VariantDef::default()
    }
}

/// An 8-file position with the pieces of [`PIECES`].
fn rogue(fog: bool, setup: &[&str]) -> Variant {
    build(&rogue_def(fog, setup))
}

/// Like [`rogue`], with two pieces in ambush allowed per side.
fn rogue_ambush(fog: bool, setup: &[&str]) -> Variant {
    let mut def = rogue_def(fog, setup);
    def.ambush = Some(AmbushRules { max_hidden: 2 });
    build(&def)
}

/// Like [`rogue`] without fog, on a map of `tiles` (rows from rank 8 down).
fn rogue_map(setup: &[&str], tiles: &[&str], map: &[&str]) -> Variant {
    let mut def = rogue_def(false, setup);
    def.tiles = tiles.iter().map(|tile| tile.to_string()).collect();
    def.map = map.iter().map(|row| row.to_string()).collect();
    build(&def)
}

fn kind_at(variant: &Variant, state: &GameState, square: &str) -> Option<String> {
    state
        .board
        .get(sq(square))
        .map(|piece| variant.kind(piece.kind).id.clone())
}

/// The squares the piece on `from` may move to, sorted; actions left out.
fn moves_from(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut moves: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from) && mv.action.is_none())
        .map(|mv| mv.to.to_string())
        .collect();
    moves.sort();
    moves.dedup();
    moves
}

fn tile_at(variant: &Variant, state: &GameState, color: Color, square: &str) -> u8 {
    let view = view_for(variant, state, color);
    let square = sq(square);
    view.tiles[usize::from(square.rank) * usize::from(view.width) + usize::from(square.file)]
}

fn destroyed(variant: &Variant, event: &chess_core::MoveEvent) -> Vec<String> {
    let mut out: Vec<String> = event
        .destroyed
        .iter()
        .map(|(square, piece)| format!("{square} {}", variant.kind(piece.kind).id))
        .collect();
    out.sort();
    out
}

#[test]
fn the_drake_fans_out_from_its_first_step_through_empty_squares() {
    // Its own knight on d5 bars the way up; it takes the black knight on e4 but goes no further.
    let variant = rogue(false, &["k7", "8", "8", "3N4", "3Dn3", "8", "8", "K7"]);
    let state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d4");
    // The knight, and nine squares each to the left and down.
    assert_eq!(reach.len(), 19, "{reach:?}");
    for square in ["e4", "c4", "b5", "a6", "a2", "d3", "d1", "b1", "f1"] {
        assert!(reach.contains(&square.to_string()), "{square}");
    }
    // Nothing up, nothing beyond the knight, and never the diagonal neighbours.
    for square in ["d5", "d6", "c6", "f4", "f5", "c5", "e3", "a1"] {
        assert!(!reach.contains(&square.to_string()), "{square}");
    }
}

#[test]
fn a_path_that_meets_a_hidden_piece_stops_before_it() {
    let variant = rogue_ambush(false, &["k7", "8", "8", "8", "8", "3n4", "8", "K2O4"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a2", "d3d3*ambush"]);
    // The raider believes d3 is empty and goes for d4.
    assert!(moves_from(&variant, &state, "d1").contains(&"d4".to_string()));
    let event = state.apply(&variant, &mv("d1d4")).unwrap();
    assert_eq!(
        (event.landed, event.revealed, event.captured),
        (sq("d2"), Some(sq("d3")), None)
    );
    assert_eq!(kind_at(&variant, &state, "d2").as_deref(), Some("raider"));
    assert_eq!(
        view_for(&variant, &state, Color::White).collision,
        Some(Collision {
            landed: sq("d2"),
            blocker: sq("d3")
        })
    );
    assert_eq!(state.to_move, Color::Black);
}

#[test]
fn the_prowler_runs_along_the_edge_and_breaks_a_rock() {
    let variant = rogue_map(
        &["4k3", "8", "r7", "8", "3K4", "8", "8", "X7"],
        &["rock"],
        &["8", "8", "8", "8", "8", "8", "8", "5#2"],
    );
    let mut state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "a1");
    // Along the first rank up to the rock, up the a-file up to the rook, and b2.
    assert_eq!(
        reach,
        ["a2", "a3", "a4", "a5", "a6", "b1", "b2", "c1", "d1", "e1", "f1"]
    );
    // Away from the edge it moves like a king.
    let mut inner = GameState::new(&variant);
    play(&variant, &mut inner, &["a1b2", "e8e7"]);
    assert_eq!(moves_from(&variant, &inner, "b2").len(), 8);

    assert_eq!(tile_at(&variant, &state, Color::Black, "f1"), 1);
    play(&variant, &mut state, &["a1f1"]);
    // The rock is gone, for both sides: it is a plain square now.
    for color in [Color::White, Color::Black] {
        assert_eq!(tile_at(&variant, &state, color, "f1"), 0);
    }
    assert_eq!(kind_at(&variant, &state, "f1").as_deref(), Some("prowler"));
    // Other pieces still cannot stand on a rock.
    let variant = rogue_map(
        &["4k3", "8", "8", "8", "8", "8", "8", "4K3"],
        &["rock"],
        &["8", "8", "8", "8", "8", "8", "8", "5#2"],
    );
    assert!(!moves_from(&variant, &GameState::new(&variant), "e1").contains(&"f1".to_string()));
}

#[test]
fn the_lure_changes_places_with_its_own_pieces_and_captures_diagonally() {
    let variant = rogue(false, &["4k3", "8", "8", "4n3", "3L4", "8", "8", "4K2R"]);
    let mut state = GameState::new(&variant);
    // The king and the rook, and the knight; no empty square.
    assert_eq!(moves_from(&variant, &state, "d4"), ["e1", "e5", "h1"]);
    play(&variant, &mut state, &["d4h1"]);
    assert_eq!(kind_at(&variant, &state, "h1").as_deref(), Some("lure"));
    assert_eq!(kind_at(&variant, &state, "d4").as_deref(), Some("rook"));
    assert!(state.board.get(sq("d4")).unwrap().moved);
}

#[test]
fn whoever_takes_the_lure_dies_with_it() {
    let variant = rogue(false, &["7k", "6b1", "8", "8", "3L4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a2"]);
    let event = state.apply(&variant, &mv("g7d4")).unwrap();
    assert_eq!(
        event
            .captured
            .map(|piece| variant.kind(piece.kind).id.clone())
            .as_deref(),
        Some("lure")
    );
    assert_eq!(destroyed(&variant, &event), ["d4 bishop"]);
    assert!(state.board.get(sq("d4")).is_none());

    // A king that takes it loses the game.
    let variant = rogue(false, &["4k3", "4L3", "8", "8", "8", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a2", "e8e7"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured
        })
    );
}

#[test]
fn a_swap_never_involves_a_piece_in_ambush() {
    let variant = rogue_ambush(false, &["4k3", "8", "8", "8", "3L4", "8", "8", "1N2K3"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["b1b1*ambush", "e8d8"]);
    assert_eq!(moves_from(&variant, &state, "d4"), ["e1"]);
    // A lure in ambush does not swap at all.
    play(&variant, &mut state, &["d4d4*ambush", "d8e8"]);
    assert!(moves_from(&variant, &state, "d4").is_empty());
}

#[test]
fn the_wraith_takes_on_its_own_colour_anywhere() {
    // d4 is dark: the knight on a7, the undying piece on b2 and the chimera on f2 stand on dark
    // squares, the rook on h7 on a light one, and the king on h8 is dark.
    let variant = rogue(false, &["7k", "n6r", "8", "8", "3T4", "8", "1u3i2", "K7"]);
    let mut state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d4");
    // Eight king steps, which never capture, and the knight. Royal, undying and warded pieces are
    // out of reach.
    assert_eq!(reach, ["a7", "c3", "c4", "c5", "d3", "d5", "e3", "e4", "e5"]);
    let event = state.apply(&variant, &mv("d4a7")).unwrap();
    assert_eq!(
        event
            .captured
            .map(|piece| variant.kind(piece.kind).id.clone())
            .as_deref(),
        Some("knight")
    );
    assert_eq!(kind_at(&variant, &state, "a7").as_deref(), Some("wraith"));
    // A piece next to it is not taken by a king step either.
    let variant = rogue(false, &["7k", "8", "8", "8", "3Tn3", "8", "8", "K7"]);
    assert!(!moves_from(&variant, &GameState::new(&variant), "d4").contains(&"e4".to_string()));
}

#[test]
fn the_wraith_only_takes_what_its_side_sees() {
    let on = |row: &str| rogue(true, &["7k", row, "8", "8", "3T4", "8", "8", "K7"]);
    let (a7, c7) = (on("n7"), on("2n5"));
    let view = view_for(&a7, &GameState::new(&a7), Color::White);
    // Where the knight stands in the fog changes nothing White can see or do.
    assert_eq!(view, view_for(&c7, &GameState::new(&c7), Color::White));
    assert_eq!(moves_from(&a7, &GameState::new(&a7), "d4").len(), 8);
    assert_eq!(cell(&view, "a7"), &ViewCell::Fog);
}

#[test]
fn the_basilisk_freezes_the_pieces_next_to_it() {
    // White basilisk d4 with its own rook on d3; Black basilisk c5 and bishop e5 next to it.
    let variant = rogue(false, &["4k3", "8", "8", "2s1b3", "3S4", "3R4", "8", "1N2K3"]);
    let mut state = GameState::new(&variant);
    // Its own rook cannot move; the knight further away can.
    assert!(moves_from(&variant, &state, "d3").is_empty());
    assert!(!moves_from(&variant, &state, "b1").is_empty());
    // It moves like a queen but takes nothing.
    let basilisk = moves_from(&variant, &state, "d4");
    assert!(basilisk.contains(&"d8".to_string()) && basilisk.contains(&"a4".to_string()));
    assert!(!basilisk.contains(&"e5".to_string()) && !basilisk.contains(&"c5".to_string()));
    play(&variant, &mut state, &["b1c3"]);
    // The bishop next to it is frozen; the other basilisk is not.
    assert!(moves_from(&variant, &state, "e5").is_empty());
    assert!(!moves_from(&variant, &state, "c5").is_empty());
    // A frozen piece still sees: the rook keeps the squares it could move to in sight.
    let fog = rogue(true, &["4k3", "8", "8", "8", "3S4", "3R4", "8", "4K3"]);
    let view = view_for(&fog, &GameState::new(&fog), Color::White);
    assert_ne!(cell(&view, "a3"), &ViewCell::Fog);
}

#[test]
fn a_basilisk_in_the_fog_freezes_without_warning() {
    // The black basilisk on e5 or h5: a knight on d4 does not see either square.
    let on = |row: &str| rogue(true, &["7k", "8", "8", row, "3N4", "8", "8", "K7"]);
    let (near, far) = (on("4s3"), on("7s"));
    let view = view_for(&near, &GameState::new(&near), Color::White);
    assert_eq!(view, view_for(&far, &GameState::new(&far), Color::White));
    assert_eq!(cell(&view, "e5"), &ViewCell::Fog);
    // The knight is offered its moves, and next to the basilisk it does not move: the move shows
    // what stopped it.
    let mut state = GameState::new(&near);
    let event = state.apply(&near, &mv("d4f3")).unwrap();
    assert_eq!(
        (event.landed, event.revealed, event.captured),
        (sq("d4"), Some(sq("e5")), None)
    );
    assert_eq!(
        view_for(&near, &state, Color::White).collision,
        Some(Collision {
            landed: sq("d4"),
            blocker: sq("e5")
        })
    );
    assert_eq!(state.to_move, Color::Black);
    let mut state = GameState::new(&far);
    play(&far, &mut state, &["d4f3"]);
    assert_eq!(kind_at(&far, &state, "f3").as_deref(), Some("knight"));
}

#[test]
fn the_heir_shields_its_king() {
    // The heir on e5 is three ranks from its king: the queen on a4 cannot take it.
    let shielded = rogue(false, &["4k3", "8", "8", "4h3", "Q7", "8", "8", "K7"]);
    let reach = moves_from(&shielded, &GameState::new(&shielded), "a4");
    assert!(reach.contains(&"d7".to_string()) && !reach.contains(&"e8".to_string()));
    // Four ranks away it shields nothing.
    let open = rogue(false, &["4k3", "8", "8", "8", "Q3h3", "8", "8", "K7"]);
    assert!(moves_from(&open, &GameState::new(&open), "a4").contains(&"e8".to_string()));
}

#[test]
fn an_heir_in_the_fog_stops_the_capture_and_shows_itself() {
    // The heir on h6 shields the king; on h3 it does not. White sees neither square.
    let on = |rank6: &str, rank3: &str| rogue(true, &["4k3", "8", rank6, "8", "Q7", rank3, "8", "K7"]);
    let (near, far) = (on("7h", "8"), on("8", "7h"));
    let view = view_for(&near, &GameState::new(&near), Color::White);
    assert_eq!(view, view_for(&far, &GameState::new(&far), Color::White));
    assert!(view.legal_moves.contains(&mv("a4e8")));
    let mut state = GameState::new(&near);
    let event = state.apply(&near, &mv("a4e8")).unwrap();
    assert_eq!(
        (event.landed, event.revealed, event.captured),
        (sq("a4"), Some(sq("h6")), None)
    );
    assert_eq!(state.outcome, None);
    let mut state = GameState::new(&far);
    play(&far, &mut state, &["a4e8"]);
    assert!(matches!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
}

#[test]
fn the_standard_bearer_lends_queen_moves_to_its_neighbours() {
    let variant = rogue(false, &["4k3", "8", "2p5", "8", "3F4", "2N1A2p", "8", "K7"]);
    let state = GameState::new(&variant);
    let knight = moves_from(&variant, &state, "c3");
    // Up the c-file to the pawn it may take, besides its jumps.
    for square in ["c4", "c5", "c6", "a5", "b1", "e2"] {
        assert!(knight.contains(&square.to_string()), "{square}");
    }
    // The reaver may use them, but not to capture.
    let reaver = moves_from(&variant, &state, "e3");
    assert!(reaver.contains(&"g3".to_string()) && !reaver.contains(&"h3".to_string()));
    // A piece that is not next to it only has its own moves.
    let far = rogue(false, &["4k3", "8", "2p5", "8", "8", "2N2F1p", "8", "K7"]);
    assert!(!moves_from(&far, &GameState::new(&far), "c3").contains(&"c4".to_string()));
}

#[test]
fn the_ember_and_the_firebird_come_back_in_their_corner() {
    // a1 holds White's rook: the ember comes back on b1, which the king has just left.
    let variant = rogue(false, &["7k", "7b", "8", "8", "4E3", "8", "8", "RK6"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["b1b2"]);
    let event = state.apply(&variant, &mv("h7e4")).unwrap();
    assert!(event.captured.is_some() && event.destroyed.is_empty());
    assert_eq!(kind_at(&variant, &state, "b1").as_deref(), Some("ember"));
    assert_eq!(kind_at(&variant, &state, "e4").as_deref(), Some("bishop"));
    // Black scans from h8 leftwards: g8, next to its king.
    let variant = rogue(false, &["7k", "8", "8", "3w4", "8", "8", "8", "K2R4"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d1d5"]);
    assert_eq!(kind_at(&variant, &state, "g8").as_deref(), Some("firebird"));
    assert_eq!(state.board.get(sq("g8")).map(|piece| piece.color), Some(Color::Black));
}

#[test]
fn a_piece_coming_back_crushes_what_its_side_cannot_see() {
    // A black knight on a1 or a3, out of White's sight; the bishop takes the ember on e4.
    let on = |rank3: &str, rank1: &str| rogue(true, &["k7", "7b", "8", "8", "4E3", rank3, "8", rank1]);
    let (corner, beside) = (on("8", "n6K"), on("n7", "7K"));
    let mut views = Vec::new();
    for variant in [&corner, &beside] {
        let mut state = GameState::new(variant);
        play(variant, &mut state, &["h1g1", "h7e4"]);
        assert_eq!(kind_at(variant, &state, "a1").as_deref(), Some("ember"));
        views.push(view_for(variant, &state, Color::White));
    }
    // White's view is the same either way: its ember is back on a1.
    assert_eq!(views[0], views[1]);
    let mut state = GameState::new(&corner);
    play(&corner, &mut state, &["h1g1"]);
    let event = state.apply(&corner, &mv("h7e4")).unwrap();
    assert_eq!(destroyed(&corner, &event), ["a1 knight"]);
}

#[test]
fn the_zealot_blows_up_and_takes_its_captor_and_its_neighbours() {
    let variant = rogue(false, &["3r3k", "8", "5n2", "4Z3", "3Z4", "2P5", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a2"]);
    let event = state.apply(&variant, &mv("d8d4")).unwrap();
    assert_eq!(
        event
            .captured
            .map(|piece| variant.kind(piece.kind).id.clone())
            .as_deref(),
        Some("zealot")
    );
    // The rook dies, and the blast spreads through the zealot on e5 to the knight on f6.
    assert_eq!(
        destroyed(&variant, &event),
        ["c3 pawn", "d4 rook", "e5 zealot", "f6 knight"]
    );
    assert_eq!(state.board.pieces().count(), 2);
}

#[test]
fn a_zealot_walks_on_a_bomb_unharmed() {
    let variant = rogue_map(
        &["7k", "8", "8", "4n3", "8", "3Z4", "8", "K7"],
        &["bomb"],
        &["8", "8", "8", "8", "3*4", "8", "8", "8"],
    );
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d3d4")).unwrap();
    assert_eq!(destroyed(&variant, &event), ["e5 knight"]);
    assert_eq!(kind_at(&variant, &state, "d4").as_deref(), Some("zealot"));
    assert_eq!(tile_at(&variant, &state, Color::White, "d4"), 0);
}

#[test]
fn the_mirage_turns_into_what_it_takes() {
    let variant = rogue(false, &["7k", "8", "3n4", "8", "8", "8", "8", "K2G4"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d1d6")).unwrap();
    assert_eq!(
        event.transformed.map(|kind| variant.kind(kind).id.clone()).as_deref(),
        Some("knight")
    );
    assert_eq!(kind_at(&variant, &state, "d6").as_deref(), Some("knight"));
    // Never into a royal piece: taking the king just wins.
    let variant = rogue(false, &["3k4", "8", "8", "8", "8", "8", "8", "K2G4"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d1d8")).unwrap();
    assert_eq!(event.transformed, None);
    assert!(matches!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
}

#[test]
fn the_arquebusier_goes_back_after_a_capture() {
    let variant = rogue(false, &["7k", "8", "3n4", "8", "8", "8", "8", "K2C4"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d1d6")).unwrap();
    assert!(event.captured.is_some());
    assert_eq!(event.landed, sq("d1"));
    assert_eq!(kind_at(&variant, &state, "d1").as_deref(), Some("arquebusier"));
    assert!(state.board.get(sq("d6")).is_none());
    // A quiet move is an ordinary one.
    play(&variant, &mut state, &["h8g8", "d1d3"]);
    assert_eq!(kind_at(&variant, &state, "d3").as_deref(), Some("arquebusier"));
}

#[test]
fn the_recruiter_turns_into_a_marcher_and_leaves_one_behind() {
    let variant = rogue(false, &["7k", "8", "8", "8", "8", "8", "3J4", "K7"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d2d3")).unwrap();
    assert_eq!(
        event.transformed.map(|kind| variant.kind(kind).id.clone()).as_deref(),
        Some("marcher")
    );
    assert_eq!(kind_at(&variant, &state, "d3").as_deref(), Some("marcher"));
    assert_eq!(kind_at(&variant, &state, "d2").as_deref(), Some("marcher"));
}

#[test]
fn a_recruiter_in_ambush_leaves_a_hidden_marcher() {
    let variant = rogue_ambush(false, &["7k", "8", "8", "8", "8", "8", "3J4", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d2d2*ambush", "h8g8", "d2d3"]);
    for square in ["d2", "d3"] {
        assert!(state.board.get(sq(square)).unwrap().hidden, "{square}");
    }
    // Black sees no piece appear.
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!(cell(&black, "d2"), &ViewCell::Empty);
    assert_eq!(cell(&black, "d3"), &ViewCell::Empty);
}

#[test]
fn the_undying_piece_never_takes_a_king() {
    let variant = rogue(false, &["4k3", "4U3", "8", "8", "8", "8", "8", "K7"]);
    let reach = moves_from(&variant, &GameState::new(&variant), "e7");
    assert!(!reach.contains(&"e8".to_string()) && reach.contains(&"d8".to_string()));
}

#[test]
fn the_egg_never_moves() {
    let variant = rogue(false, &["4k3", "8", "8", "8", "3Y4", "8", "8", "K7"]);
    assert!(moves_from(&variant, &GameState::new(&variant), "d4").is_empty());
}

#[test]
fn the_dungeon_variants_start_as_counted() {
    // dungeon-12, counted by hand (docs/dev/testing.md): the wraith on c2 may take the 18 enemy
    // pieces on its colour, the brutes have 6 jumps each, the conjurer 2, the marchers 48 (the two
    // next to the standard bearer move like queens), the basilisk 11. The basilisk freezes the
    // lure, the ember, the zealot and two marchers.
    let open = common::variant("dungeon-12");
    assert_eq!(GameState::new(&open).legal_moves(&open).len(), 18 + 6 + 6 + 2 + 48 + 11);
    // dungeon-fog: 24 marcher moves, 7 for the basilisk, 29 swaps for each lure and 29 ambushes.
    let fog = variant("dungeon-fog");
    assert_eq!(GameState::new(&fog).legal_moves(&fog).len(), 24 + 7 + 29 + 29 + 29);
}

#[test]
fn random_dungeon_games_keep_the_secrets() {
    let fog = variant("dungeon-fog");
    let variant = &fog;
    for seed in 0..6 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(variant);
        let mut steps = 0;
        while state.outcome.is_none() && steps < 500 {
            steps += 1;
            for viewer in [Color::White, Color::Black] {
                let view = view_for(variant, &state, viewer);
                assert_eq!(
                    view.tiles,
                    state.board.tiles(),
                    "the map, broken rocks included, is public"
                );
                assert_eq!(view.legal_moves.is_empty(), viewer != state.to_move, "seed {seed}");
                for (square, piece) in state.board.pieces() {
                    let near = state.board.pieces().any(|(other_square, other)| {
                        other.color == viewer
                            && square.file.abs_diff(other_square.file) <= variant.kind(other.kind).detect
                            && square.rank.abs_diff(other_square.rank) <= variant.kind(other.kind).detect
                    });
                    if piece.hidden && piece.color != viewer && !near {
                        assert!(
                            !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                            "seed {seed}: {viewer} sees the concealed piece on {square}"
                        );
                    }
                }
            }
            let moves = state.legal_moves(variant);
            assert_eq!(moves, view_for(variant, &state, state.to_move).legal_moves);
            let choice = moves[rng.index(moves.len())].clone();
            state
                .apply(variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered: {error}"));
        }
    }
    // The open variant plays to the end as well.
    let open = common::variant("dungeon-12");
    for seed in 0..4 {
        let state = common::random_game(&open, seed);
        assert!(state.outcome.is_some());
    }
}

fn piece_error(extra: &str, moves: &str) -> String {
    let text = format!("id = \"probe\"\nname = \"Probe\"\nsymbol = \"X\"\nvalue = 100\n{extra}\n{moves}");
    match PieceDef::from_toml(&text) {
        Ok(_) => panic!("the piece should have been rejected: {extra}\n{moves}"),
        Err(error) => error.to_string(),
    }
}

const KING_MOVES: &str = "[[moves]]\nkind = \"leap\"\nvectors = [[1, 0], [1, 1]]\nsymmetry = \"rotate4\"\n";

#[test]
fn the_new_abilities_are_checked_when_a_piece_is_read() {
    for (extra, moves, expected) in [
        (
            "royal = true\nrespawns = true",
            KING_MOVES,
            "royal piece cannot respawn",
        ),
        (
            "returns = true\nmoves_again = true",
            KING_MOVES,
            "returns after capturing cannot also",
        ),
        (
            "mirrors = true\npromotes_on_capture = \"queen\"",
            KING_MOVES,
            "both say what",
        ),
        ("explodes = 17", KING_MOVES, "larger than the largest board"),
        ("shields = 17", KING_MOVES, "larger than the largest board"),
        ("leaves = \"Not An Id\"", KING_MOVES, "is not a valid piece id"),
        ("grants = \"Not An Id\"", KING_MOVES, "is not a valid piece id"),
        ("immobile = true", KING_MOVES, "immobile piece cannot have [[moves]]"),
        (
            "immobile = true\nbecomes = \"queen\"",
            "",
            "immobile piece cannot have becomes",
        ),
        ("", "", "needs at least one [[moves]] rule, or immobile"),
        (
            "spares_royal = true",
            "[[moves]]\nkind = \"leap\"\nvectors = [[1, 0]]\nmode = \"capture\"\nroyal_only = true\n",
            "cannot have a royal_only rule",
        ),
        (
            "",
            "[[moves]]\nkind = \"path\"\nvectors = [[1, 0]]\n",
            "needs max between 1 and 8",
        ),
        (
            "",
            "[[moves]]\nkind = \"path\"\nvectors = [[1, 0]]\nmax = 9\n",
            "needs max between 1 and 8",
        ),
        (
            "",
            "[[moves]]\nkind = \"path\"\nvectors = [[2, 1]]\nmax = 2\n",
            "single king steps",
        ),
        (
            "",
            "[[moves]]\nkind = \"path\"\nvectors = [[1, 1]]\nmax = 2\nturn = \"fan\"\n",
            "fans out",
        ),
        (
            "",
            "[[moves]]\nkind = \"path\"\nvectors = [[1, 0]]\nmax = 2\nturn = \"orthogonal\"\n",
            "its only turn is",
        ),
        (
            "",
            "[[moves]]\nkind = \"bent\"\nvectors = [[1, 0]]\nturn = \"fan\"\n",
            "needs turn",
        ),
        (
            "",
            "[[moves]]\nkind = \"edge\"\nvectors = [[1, 0]]\n",
            "is an edge rule",
        ),
        ("", "[[moves]]\nkind = \"swap\"\n", "is a swap rule"),
        ("", "[[moves]]\nkind = \"swap\"\nmode = \"capture\"\n", "is a swap rule"),
        (
            "",
            "[[moves]]\nkind = \"teleport\"\nmode = \"move\"\nsame_color = true\n",
            "only applies to teleport captures",
        ),
        (
            "",
            "[[moves]]\nkind = \"slide\"\nvectors = [[1, 0]]\nsame_color = true\n",
            "only teleport rules use it",
        ),
    ] {
        let error = piece_error(extra, moves);
        assert!(error.contains(expected), "{extra} {moves}: unexpected message: {error}");
    }
}

#[test]
fn the_new_abilities_are_checked_when_a_variant_is_built() {
    // What a piece leaves behind or lends must be in the variant.
    for (piece, missing) in [("recruiter", "marcher"), ("standard_bearer", "queen")] {
        let mut def = rogue_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
        def.pieces = vec!["king".to_string(), piece.to_string()];
        def.symbols = BTreeMap::new();
        let error = build_error(&def);
        assert!(
            error.contains(&format!("piece '{piece}'"))
                && error.contains(&format!("'{missing}', which is not in this variant")),
            "{error}"
        );
    }
    // Deaths that bring more deaths or comebacks need capture_royal.
    for piece in ["ember", "lure", "zealot"] {
        let mut def = rogue_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
        def.win = "checkmate".to_string();
        def.pieces = vec!["king".to_string(), piece.to_string()];
        def.symbols = BTreeMap::new();
        let error = build_error(&def);
        assert!(
            error.contains("only works with win = \"capture_royal\""),
            "{piece}: {error}"
        );
    }
}

#[test]
fn breakable_tiles_are_checked() {
    let rock = common::TILE_FILES[0];
    let tile = TileDef::from_toml(rock).unwrap();
    assert_eq!(
        (tile.id.as_str(), tile.broken_by.as_slice()),
        ("rock", ["breaker".to_string()].as_slice())
    );
    for (replacement, expected) in [
        ("broken_by = [\"Not A Tag\"]", "must use only a-z"),
        ("broken_by = [\"breaker\", \"breaker\"]", "more than once"),
        ("broken_by = [\"breaker\"]\nexplodes = 1", "cannot"),
    ] {
        let text = rock.replace("broken_by = [\"breaker\"]", replacement);
        let error = TileDef::from_toml(&text).unwrap_err().to_string();
        assert!(error.contains(expected), "{replacement}: {error}");
    }
}
