//! Roadmap 04: pieces with passive abilities (changing shape, promoting on a capture, immunity,
//! infection, moving again, several steps a turn, copying, teleporting) and bomb tiles. Also the
//! proofs that none of them lets the fog or an ambush leak.

mod common;

use chess_core::{
    AmbushRules, Collision, Color, Continuation, Copying, EventDef, GameState, Outcome, Pending, PieceDef, PlayerView,
    Rng, Square, TileDef, Variant, VariantDef, ViewCell, WinReason, view_for,
};
use common::{build, build_error, cell, mv, play, sq, variant};

const SKILL_PIECES: [&str; 18] = [
    "pawn",
    "knight",
    "bishop",
    "rook",
    "queen",
    "king",
    "shifter_rook",
    "shifter_bishop",
    "squire_errant",
    "undying",
    "plaguebearer",
    "reaver",
    "whirlwind",
    "raider",
    "marauder",
    "mimic",
    "doppel",
    "blinker",
];

/// An 8-file position with the chess pieces and every piece with an ability. Their letters: H
/// shifter rook, Y shifter bishop, E squire errant, U undying, L plaguebearer, A reaver, W
/// whirlwind, V raider, Z marauder, I mimic, D doppel, T blinker.
fn skills_def(fog: bool, setup: &[&str]) -> VariantDef {
    VariantDef {
        id: "skills".to_string(),
        name: "Skills".to_string(),
        description: "Test position".to_string(),
        width: 8,
        height: u8::try_from(setup.len()).expect("test setups are small"),
        pieces: SKILL_PIECES.iter().map(|id| id.to_string()).collect(),
        fog,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: setup.iter().map(|row| row.to_string()).collect(),
        ..VariantDef::default()
    }
}

fn skills(fog: bool, setup: &[&str]) -> Variant {
    build(&skills_def(fog, setup))
}

/// Like [`skills`], with one piece in ambush allowed per side.
fn skills_ambush(fog: bool, setup: &[&str]) -> Variant {
    let mut def = skills_def(fog, setup);
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    build(&def)
}

/// Like [`skills`] without fog, with a bomb on d4.
fn bombs(setup: &[&str]) -> Variant {
    let mut def = skills_def(false, setup);
    def.tiles = vec!["bomb".to_string()];
    def.map = ["8", "8", "8", "8", "3*4", "8", "8", "8"].map(String::from).to_vec();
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

fn tile_at(view: &PlayerView, square: &str) -> u8 {
    let square = sq(square);
    view.tiles[usize::from(square.rank) * usize::from(view.width) + usize::from(square.file)]
}

fn piece_error(extra: &str, moves: &str) -> String {
    let text = format!("id = \"probe\"\nname = \"Probe\"\nsymbol = \"X\"\nvalue = 100\n{extra}\n{moves}");
    match PieceDef::from_toml(&text) {
        Ok(_) => panic!("the piece should have been rejected: {extra}"),
        Err(error) => error.to_string(),
    }
}

const KING_MOVES: &str = "[[moves]]\nkind = \"leap\"\nvectors = [[1, 0], [1, 1]]\nsymmetry = \"rotate4\"\n";

#[test]
fn the_shifter_changes_shape_after_each_move() {
    let variant = skills(false, &["4k3", "8", "8", "8", "8", "8", "8", "H3K3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1a5")).unwrap();
    assert_eq!(kind_at(&variant, &state, "a5").as_deref(), Some("shifter_bishop"));
    assert_eq!(event.transformed, variant.kind_by_id("shifter_bishop"));
    play(&variant, &mut state, &["e8d8"]);
    let reach = moves_from(&variant, &state, "a5");
    assert!(reach.contains(&"c7".to_string()) && !reach.contains(&"a8".to_string()));
    play(&variant, &mut state, &["a5c7"]);
    assert_eq!(kind_at(&variant, &state, "c7").as_deref(), Some("shifter_rook"));
}

#[test]
fn the_squire_errant_becomes_a_queen_when_it_captures() {
    let variant = skills(false, &["4k3", "8", "8", "4n3", "3E4", "8", "8", "E3K3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1b2")).unwrap();
    assert_eq!(event.transformed, None);
    assert_eq!(kind_at(&variant, &state, "b2").as_deref(), Some("squire_errant"));
    play(&variant, &mut state, &["e8f8"]);
    let event = state.apply(&variant, &mv("d4e5")).unwrap();
    assert_eq!(event.transformed, variant.kind_by_id("queen"));
    assert_eq!(kind_at(&variant, &state, "e5").as_deref(), Some("queen"));
}

#[test]
fn only_a_royal_piece_can_capture_the_undying() {
    let variant = skills(false, &["4k3", "8", "8", "u7", "1K6", "8", "8", "R7"]);
    let mut state = GameState::new(&variant);
    // The rook can neither take it nor pass it.
    assert_eq!(
        moves_from(&variant, &state, "a1"),
        ["a2", "a3", "a4", "b1", "c1", "d1", "e1", "f1", "g1", "h1"]
    );
    assert!(moves_from(&variant, &state, "b4").contains(&"a5".to_string()));
    let event = state.apply(&variant, &mv("b4a5")).unwrap();
    assert_eq!(
        event
            .captured
            .map(|piece| variant.kind(piece.kind).id.clone())
            .as_deref(),
        Some("undying")
    );
}

#[test]
fn an_undying_piece_is_seen_by_the_ray_it_stops() {
    let variant = skills(true, &["4k3", "8", "8", "u7", "8", "8", "8", "R3K3"]);
    let view = view_for(&variant, &GameState::new(&variant), Color::White);
    assert!(matches!(cell(&view, "a5"), ViewCell::Piece { kind, .. } if kind == "undying"));
    assert_eq!(cell(&view, "a6"), &ViewCell::Fog);
    assert!(!view.legal_moves.contains(&mv("a1a5")));
}

#[test]
fn running_into_a_hidden_undying_piece_stops_the_move_and_shows_it() {
    let variant = skills_ambush(false, &["4k3", "8", "8", "u7", "8", "8", "8", "R3K3"]);
    for target in ["a5", "a8"] {
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["e1f1", "a5a5*ambush"]);
        // White believes the file is open.
        assert!(moves_from(&variant, &state, "a1").contains(&target.to_string()));
        let event = state.apply(&variant, &mv(&format!("a1{target}"))).unwrap();
        assert_eq!(
            (event.landed, event.revealed, event.captured),
            (sq("a4"), Some(sq("a5")), None),
            "a1{target}"
        );
        let undying = state.board.get(sq("a5")).unwrap();
        assert!(!undying.hidden, "a1{target}: the undying piece is shown");
    }
}

#[test]
fn a_piece_that_takes_the_plaguebearer_catches_it() {
    let variant = skills(false, &["4k3", "8", "8", "l1l5", "1E6", "8", "8", "R3K3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("a1a5")).unwrap();
    assert_eq!(event.transformed, variant.kind_by_id("plaguebearer"));
    assert_eq!(kind_at(&variant, &state, "a5").as_deref(), Some("plaguebearer"));
    assert_eq!(state.board.get(sq("a5")).unwrap().color, Color::White);
    play(&variant, &mut state, &["e8d8"]);
    // The infection wins over promoting on a capture.
    play(&variant, &mut state, &["b4c5"]);
    assert_eq!(kind_at(&variant, &state, "c5").as_deref(), Some("plaguebearer"));

    // A royal piece is not infected.
    let variant = skills(false, &["4k3", "8", "8", "8", "8", "8", "4l3", "4K3"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("e1e2")).unwrap();
    assert_eq!(event.transformed, None);
    assert_eq!(kind_at(&variant, &state, "e2").as_deref(), Some("king"));
}

#[test]
fn the_reaver_must_move_once_more_after_its_first_capture() {
    let variant = skills(false, &["7k", "8", "3p4", "3p4", "3A4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d4d5")).unwrap();
    assert!(event.captured.is_some());
    assert_eq!(
        state.pending,
        Some(Pending {
            square: sq("d5"),
            moves_left: 1,
            may_stop: false,
            chain: false,
            any_piece: false,
            ..Pending::default()
        })
    );
    assert_eq!((state.to_move, state.ply), (Color::White, 0));
    // Only the reaver goes on, and it may not stop.
    let moves = state.legal_moves(&variant);
    assert!(!moves.is_empty());
    assert!(moves.iter().all(|mv| mv.from == sq("d5") && mv.action.is_none()));
    assert!(state.apply(&variant, &mv("a1a2")).is_err());
    assert!(state.apply(&variant, &mv("d5d5*ambush")).is_err());
    assert!(state.apply(&variant, &mv("d5d5*stop")).is_err());
    let white = view_for(&variant, &state, Color::White);
    assert_eq!(
        white.continuation,
        Some(Continuation {
            square: sq("d5"),
            moves_left: 1,
            may_stop: false,
            chain: false,
            any_piece: false,
            struck: Vec::new(),
            deploy: false,
            again: None,
            duck: false,
            spares_royals: false,
            spent: Vec::new(),
        })
    );
    assert_eq!(white.legal_moves, moves);
    assert_eq!(view_for(&variant, &state, Color::Black).continuation, None);

    // The second capture ends the turn: once a turn.
    play(&variant, &mut state, &["d5d6"]);
    assert_eq!((state.to_move, state.ply, state.pending), (Color::Black, 1, None));
    assert_eq!(view_for(&variant, &state, Color::White).my_last_move, Some(mv("d5d6")));
    assert_eq!(
        view_for(&variant, &state, Color::Black).opponent_last_move,
        Some(mv("d5d6"))
    );
    // Nothing to stop now.
    assert!(state.apply(&variant, &mv("h8h8*stop")).is_err());
    // A quiet move ends the turn at once.
    play(&variant, &mut state, &["h8g8", "d6c6"]);
    assert_eq!((state.to_move, state.pending), (Color::Black, None));
}

#[test]
fn the_marauder_takes_three_steps_and_captures_on_the_way() {
    let variant = skills(false, &["7k", "8", "8", "3nn3", "3Z4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d5"]);
    assert_eq!(
        state.pending,
        Some(Pending {
            square: sq("d5"),
            moves_left: 2,
            may_stop: true,
            chain: false,
            any_piece: false,
            ..Pending::default()
        })
    );
    play(&variant, &mut state, &["d5e5"]);
    assert_eq!(state.pending.map(|pending| pending.moves_left), Some(1));
    play(&variant, &mut state, &["e5e6"]);
    assert_eq!((state.to_move, state.ply, state.pending), (Color::Black, 1, None));
    assert_eq!(
        state
            .board
            .pieces()
            .filter(|(_, piece)| piece.color == Color::Black)
            .count(),
        1
    );

    // It may stop after any step.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4c4", "c4c4*stop"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));
}

#[test]
fn the_raider_runs_up_to_three_orthogonal_steps_through_empty_squares() {
    // Black pieces on d5 and c4 bar two ways; the raider still goes round them.
    let variant = skills(false, &["7k", "8", "8", "3n4", "2nV4", "8", "8", "K7"]);
    let state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d4");
    // It takes what stands in its way but cannot pass it, nor go round it within three steps.
    for (square, reached) in [
        ("d5", true),
        ("c4", true),
        ("d6", false),
        ("b4", false),
        ("c5", false),
        ("c6", false),
        ("e6", true),
        ("e5", true),
        ("f5", true),
        ("c3", true),
        ("b3", true),
        ("d1", true),
        ("g4", true),
        ("h4", false),
    ] {
        assert_eq!(reach.contains(&square.to_string()), reached, "{square}");
    }
    // One move a turn: the turn is over after it.
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4e6"]);
    assert_eq!((state.to_move, state.pending), (Color::Black, None));
}

#[test]
fn a_turn_ends_as_soon_as_a_royal_piece_falls() {
    let variant = skills(false, &["8", "3k4", "8", "8", "3Z4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d5", "d5d6", "d6d7"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured
        })
    );
    assert_eq!(state.pending, None);
}

#[test]
fn the_mimic_moves_like_the_enemy_piece_that_moved_last() {
    let variant = skills(false, &["1n5k", "8", "8", "8", "3I4", "8", "8", "K6b"]);
    let mut state = GameState::new(&variant);
    // Nothing to copy yet: it moves like a king.
    assert_eq!(moves_from(&variant, &state, "d4").len(), 8);
    let copying = |state: &GameState| view_for(&variant, state, Color::White).copying;
    assert_eq!(
        copying(&state),
        Some(Copying {
            last_enemy: None,
            enemy_kinds: ["knight", "bishop", "king"].map(String::from).to_vec(),
        })
    );
    play(&variant, &mut state, &["a1a2", "b8c6"]);
    assert_eq!(
        moves_from(&variant, &state, "d4"),
        ["b3", "b5", "c2", "c6", "e2", "e6", "f3", "f5"]
    );
    assert_eq!(copying(&state).unwrap().last_enemy.as_deref(), Some("knight"));
    play(&variant, &mut state, &["d4c6", "h1g2"]);
    assert_eq!(
        moves_from(&variant, &state, "c6"),
        ["a4", "a8", "b5", "b7", "d5", "d7", "e4", "e8", "f3", "g2"]
    );

    // A copying piece is not copied: the mimic falls back on its own moves.
    let variant = skills(false, &["7k", "8", "8", "8", "3I4", "8", "8", "K6i"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["a1a2", "h1g1"]);
    assert_eq!(
        view_for(&variant, &state, Color::White)
            .copying
            .unwrap()
            .last_enemy
            .as_deref(),
        Some("mimic")
    );
    assert_eq!(moves_from(&variant, &state, "d4").len(), 8);
}

#[test]
fn the_mimic_does_not_tell_which_piece_moved_in_the_fog() {
    let variant = skills(true, &["k7", "8", "8", "8", "8", "6n1", "8", "K2I4"]);
    // Both replies happen in the fog: White's view must not tell them apart.
    let after = |reply: &str| {
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["a1b1", reply]);
        state
    };
    let (knight, king) = (after("g3h1"), after("a8b8"));
    let view = view_for(&variant, &knight, Color::White);
    assert_eq!(view, view_for(&variant, &king, Color::White));
    assert_eq!(view.copying.unwrap().last_enemy, None);
    assert_eq!(moves_from(&variant, &knight, "d1"), ["c1", "c2", "d2", "e1", "e2"]);

    // A move into sight is copied.
    let state = after("g3e2");
    assert_eq!(
        view_for(&variant, &state, Color::White)
            .copying
            .unwrap()
            .last_enemy
            .as_deref(),
        Some("knight")
    );
    assert_eq!(moves_from(&variant, &state, "d1"), ["b2", "c3", "e3", "f2"]);
}

#[test]
fn the_doppel_moves_like_every_enemy_kind_in_sight() {
    let variant = skills(false, &["7k", "8", "8", "8", "3D4", "8", "8", "K6r"]);
    let state = GameState::new(&variant);
    // King steps and rook lines: the enemy has a king and a rook.
    let reach = moves_from(&variant, &state, "d4");
    assert_eq!(reach.len(), 18);
    assert!(reach.contains(&"d8".to_string()) && reach.contains(&"e5".to_string()));
    assert!(!reach.contains(&"f5".to_string()));
}

#[test]
fn the_doppel_only_copies_the_enemy_pieces_it_sees() {
    let views: Vec<PlayerView> = ["k6n", "k6b", "k6r"]
        .iter()
        .map(|top| {
            let variant = skills(true, &[top, "8", "8", "8", "8", "8", "8", "K2D4"]);
            let state = GameState::new(&variant);
            assert_eq!(moves_from(&variant, &state, "d1"), ["c1", "c2", "d2", "e1", "e2"]);
            view_for(&variant, &state, Color::White)
        })
        .collect();
    assert_eq!(views[0], views[1]);
    assert_eq!(views[0], views[2]);
    assert_eq!(views[0].copying.as_ref().unwrap().enemy_kinds, Vec::<String>::new());

    // A rook in sight is copied.
    let variant = skills(true, &["k7", "8", "8", "8", "8", "8", "4r3", "K2D4"]);
    let state = GameState::new(&variant);
    assert!(moves_from(&variant, &state, "d1").contains(&"d8".to_string()));
    assert_eq!(
        view_for(&variant, &state, Color::White).copying.unwrap().enemy_kinds,
        ["rook"]
    );
}

#[test]
fn the_blinker_teleports_to_any_empty_square_and_takes_like_a_king() {
    let variant = skills(false, &["4k2b", "8", "8", "3n4", "3T4", "8", "8", "K7"]);
    let state = GameState::new(&variant);
    let reach = moves_from(&variant, &state, "d4");
    // 59 empty squares and the knight next to it.
    assert_eq!(reach.len(), 60);
    assert!(reach.contains(&"d5".to_string()) && reach.contains(&"h1".to_string()));
    assert!(!reach.contains(&"h8".to_string()) && !reach.contains(&"e8".to_string()));
}

#[test]
fn a_teleport_into_the_fog_takes_what_it_finds() {
    let with_knight_on = |square: &str| {
        let row = if square == "e5" { "4n3" } else { "5n2" };
        skills(true, &["7k", "8", "8", row, "8", "8", "8", "KT6"])
    };
    let (on_e5, on_f5) = (with_knight_on("e5"), with_knight_on("f5"));
    let view = view_for(&on_e5, &GameState::new(&on_e5), Color::White);
    // Where the knight stands in the fog changes nothing White can see or do.
    assert_eq!(view, view_for(&on_f5, &GameState::new(&on_f5), Color::White));
    assert_eq!(view.legal_moves.iter().filter(|mv| mv.from == sq("b1")).count(), 62);
    // The blinker sees around itself, beyond its capturing steps.
    assert!(!matches!(cell(&view, "c2"), ViewCell::Fog));
    assert_eq!(cell(&view, "d3"), &ViewCell::Fog);

    let mut state = GameState::new(&on_e5);
    let event = state.apply(&on_e5, &mv("b1e5")).unwrap();
    assert_eq!(
        event.captured.map(|piece| on_e5.kind(piece.kind).id.clone()).as_deref(),
        Some("knight")
    );
    assert_eq!(kind_at(&on_e5, &state, "e5").as_deref(), Some("blinker"));
}

#[test]
fn a_teleport_onto_a_piece_it_may_not_take_does_not_happen() {
    // The enemy king, an undying piece and a warded one (the doppel), in the fog.
    for (row, target) in [("7k", "h8"), ("4u3", "e5"), ("4d3", "e5")] {
        let top = if target == "h8" { row } else { "k7" };
        let middle = if target == "e5" { row } else { "8" };
        let variant = skills(true, &[top, "8", "8", middle, "8", "8", "8", "KT6"]);
        let mut state = GameState::new(&variant);
        let event = state.apply(&variant, &mv(&format!("b1{target}"))).unwrap();
        assert_eq!(
            (event.landed, event.revealed, event.captured),
            (sq("b1"), Some(sq(target)), None)
        );
        assert_eq!((state.to_move, state.outcome), (Color::Black, None));
        assert_eq!(
            view_for(&variant, &state, Color::White).collision,
            Some(Collision {
                landed: sq("b1"),
                blocker: sq(target)
            })
        );
    }
}

#[test]
fn a_bomb_destroys_every_piece_around_it() {
    let variant = bombs(&["7k", "8", "8", "2p5", "4n3", "2B1u3", "8", "K2R4"]);
    let mut state = GameState::new(&variant);
    assert_eq!(tile_at(&view_for(&variant, &state, Color::Black), "d4"), 1);
    let event = state.apply(&variant, &mv("d1d4")).unwrap();
    let mut destroyed: Vec<String> = event
        .destroyed
        .iter()
        .map(|(square, piece)| format!("{square} {}", variant.kind(piece.kind).id))
        .collect();
    destroyed.sort();
    // Only royal pieces may capture the undying piece, but a blast kills it like any other.
    assert_eq!(
        destroyed,
        ["c3 bishop", "c5 pawn", "d4 rook", "e3 undying", "e4 knight"]
    );
    // The map is public: both sides see that the bomb is gone.
    for color in [Color::White, Color::Black] {
        assert_eq!(tile_at(&view_for(&variant, &state, color), "d4"), 0);
    }
    assert_eq!(state.halfmove_clock, 0);

    // A slider passing over a bomb does not set it off.
    let variant = bombs(&["7k", "8", "8", "8", "8", "8", "8", "K2R4"]);
    let mut state = GameState::new(&variant);
    let event = state.apply(&variant, &mv("d1d8")).unwrap();
    assert!(event.destroyed.is_empty());
    assert_eq!(tile_at(&view_for(&variant, &state, Color::White), "d4"), 1);
}

#[test]
fn a_bomb_can_end_the_game() {
    // The enemy king next to the bomb, the mover's own king, and both: the mover wins when the
    // enemy king falls, even if its own falls too.
    for (setup, winner) in [
        (["8", "8", "8", "4k3", "8", "8", "8", "K2R4"], Color::White),
        (["7k", "8", "8", "8", "2K5", "8", "8", "3R4"], Color::Black),
        (["8", "8", "8", "4k3", "2K5", "8", "8", "3R4"], Color::White),
    ] {
        let variant = bombs(&setup);
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["d1d4"]);
        assert_eq!(
            state.outcome,
            Some(Outcome::Win {
                winner,
                reason: WinReason::RoyalCaptured
            }),
            "{setup:?}"
        );
    }
}

#[test]
fn the_chaos_variants_start_as_counted() {
    // chaos-10: the blinker reaches the 60 empty squares, the doppel copies the whole enemy army
    // (5 jumps), the whirlwind has 3 jumps, the four marchers 2 pushes each and 6 diagonal steps
    // between them, the two squires errant 5 each, the two reavers, the plaguebearer and the
    // marauder 3 each. The raider, boxed in, has none.
    let open = variant("chaos-10");
    assert_eq!(GameState::new(&open).legal_moves(&open).len(), 104);
    // chaos-fog: no enemy piece in sight, so the blinker may go to all 80 squares not its own and
    // the doppel has nothing to copy; 19 pieces may go into ambush.
    let fog = variant("chaos-fog");
    assert_eq!(
        GameState::new(&fog).legal_moves(&fog).len(),
        80 + 3 + 14 + 10 + 6 + 3 + 3 + 19
    );
}

#[test]
fn only_the_side_to_move_sees_a_turn_in_progress() {
    let variant = skills(true, &["7k", "8", "8", "3p4", "3A4", "8", "8", "K7"]);
    let mut state = GameState::new(&variant);
    play(&variant, &mut state, &["d4d5"]);
    assert!(state.pending.is_some());
    let black = view_for(&variant, &state, Color::Black);
    assert_eq!((black.continuation, black.legal_moves.len()), (None, 0));
    assert_eq!(black.opponent_last_move, None);
}

#[test]
fn abilities_are_checked_when_a_piece_is_read() {
    for (extra, expected) in [
        ("becomes = \"probe\"", "names the piece itself"),
        (
            "royal = true\nonly_royal_captures = true",
            "royal piece cannot set only_royal_captures",
        ),
        ("steps = 0", "outside 1..=8"),
        ("steps = 9", "outside 1..=8"),
        ("steps = 2\nmoves_again = true", "cannot be combined"),
        ("copies = \"enemy_kinds\"\nsteps = 2", "copying piece cannot also"),
        (
            "copies = \"last_enemy_mover\"\nmoves_again = true",
            "copying piece cannot also",
        ),
        ("sight = 17", "larger than the largest board"),
    ] {
        let error = piece_error(extra, KING_MOVES);
        assert!(error.contains(expected), "{extra}: unexpected message: {error}");
    }
    for moves in [
        "[[moves]]\nkind = \"teleport\"\nvectors = [[1, 0]]\nmode = \"move\"\n",
        "[[moves]]\nkind = \"teleport\"\n",
        "[[moves]]\nkind = \"teleport\"\nmode = \"capture\"\nroyal_only = true\n",
        "[[moves]]\nkind = \"teleport\"\nmode = \"move\"\nmax = 3\n",
    ] {
        let error = piece_error("", moves);
        assert!(error.contains("is a teleport"), "{moves}: unexpected message: {error}");
    }
    assert!(
        PieceDef::from_toml(&format!(
            "id = \"probe\"\nname = \"Probe\"\nsymbol = \"X\"\nvalue = 100\ncopies = \"everything\"\n{KING_MOVES}"
        ))
        .is_err()
    );
}

#[test]
fn abilities_are_checked_when_a_variant_is_built() {
    // What a piece turns into must be in the variant.
    let mut def = skills_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.pieces.retain(|id| id != "shifter_bishop");
    let error = build_error(&def);
    assert!(
        error.contains("'shifter_bishop', which is not in this variant"),
        "{error}"
    );

    // Several moves a turn, copying and bombs need capture_royal.
    for piece in ["marauder", "reaver", "mimic"] {
        let mut def = skills_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
        def.win = "checkmate".to_string();
        def.pieces = vec!["king".to_string(), piece.to_string()];
        let error = build_error(&def);
        assert!(
            error.contains("only works with win = \"capture_royal\""),
            "{piece}: {error}"
        );
    }
    let mut def = skills_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.pieces = ["king", "queen", "rook", "bishop", "knight", "pawn"]
        .map(String::from)
        .to_vec();
    def.win = "checkmate".to_string();
    def.tiles = vec!["bomb".to_string()];
    def.map = ["8", "8", "8", "8", "3*4", "8", "8", "8"].map(String::from).to_vec();
    assert!(build_error(&def).contains("tile 'bomb' explodes"));

    // No piece may start on a bomb, and the terrain events may not lay one.
    let mut def = skills_def(false, &["4k3", "8", "8", "8", "3R4", "8", "8", "4K3"]);
    def.tiles = vec!["bomb".to_string()];
    def.map = ["8", "8", "8", "8", "3*4", "8", "8", "8"].map(String::from).to_vec();
    assert!(build_error(&def).contains("a bomb"));
    let mut def = skills_def(false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.tiles = vec!["bomb".to_string()];
    def.events = vec![EventDef {
        at_ply: None,
        every: Some(10),
        first: None,
        set: vec![["d4".to_string(), "bomb".to_string()]],
    }];
    assert!(build_error(&def).contains("bombs and traps are only placed by the map"));
}

#[test]
fn bomb_tiles_are_checked() {
    let bomb = common::TILE_FILES[1];
    let tile = TileDef::from_toml(bomb).unwrap();
    assert_eq!((tile.id.as_str(), tile.explodes), ("bomb", 1));
    let error = TileDef::from_toml(&bomb.replace("explodes = 1", "explodes = 17"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("larger than the largest board"), "{error}");
    let error = TileDef::from_toml(&bomb.replace("enter = \"all\"", "enter = \"none\""))
        .unwrap_err()
        .to_string();
    assert!(error.contains("can never go off"), "{error}");
}

fn detected(variant: &Variant, state: &GameState, target: Square, viewer: Color) -> bool {
    state.board.pieces().any(|(square, piece)| {
        let range = variant.kind(piece.kind).detect;
        piece.color == viewer
            && range > 0
            && square.file.abs_diff(target.file) <= range
            && square.rank.abs_diff(target.rank) <= range
    })
}

#[test]
fn random_chaos_games_keep_the_secrets() {
    let variant = variant("chaos-fog");
    let mut turns_in_progress = 0;
    for seed in 0..6 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        let mut steps = 0;
        while state.outcome.is_none() && steps < 600 {
            steps += 1;
            for viewer in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, viewer);
                assert_eq!(view.tiles, state.board.tiles(), "the map, bombs included, is public");
                assert_eq!(
                    view.opponent_last_move, None,
                    "seed {seed}: chaos-fog is played in the fog"
                );
                let mine = viewer == state.to_move;
                assert_eq!(
                    view.continuation.is_some(),
                    mine && state.pending.is_some(),
                    "seed {seed}"
                );
                assert_eq!(view.legal_moves.is_empty(), !mine, "seed {seed}");
                for (square, piece) in state.board.pieces() {
                    if piece.hidden && piece.color != viewer && !detected(&variant, &state, square, viewer) {
                        assert!(
                            !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                            "seed {seed}: {viewer} sees the concealed piece on {square}"
                        );
                    }
                }
                // What the copying pieces borrow is only ever an enemy kind this side can see. The
                // last enemy mover is seen when the turn starts; later in the turn it may be gone.
                let copying = view.copying.expect("chaos-fog has copying pieces");
                if let Some(kind) = copying.last_enemy.as_ref().filter(|_| mine && state.pending.is_none()) {
                    assert!(
                        view.cells.iter().any(|cell| matches!(
                            cell,
                            ViewCell::Piece { color, kind: seen, .. } if *color != viewer && seen == kind
                        )),
                        "seed {seed}: {viewer} copies the move of a {kind} it does not see"
                    );
                }
                for kind in &copying.enemy_kinds {
                    assert!(
                        view.cells.iter().any(|cell| matches!(
                            cell,
                            ViewCell::Piece { color, kind: seen, .. } if *color != viewer && seen == kind
                        )),
                        "seed {seed}: {viewer} copies a {kind} it does not see"
                    );
                }
            }
            if state.pending.is_some() {
                turns_in_progress += 1;
            }
            let moves = view_for(&variant, &state, state.to_move).legal_moves;
            assert_eq!(moves, state.legal_moves(&variant));
            let choice = moves[rng.index(moves.len())].clone();
            state
                .apply(&variant, &choice)
                .unwrap_or_else(|error| panic!("seed {seed}: {choice} was offered but refused: {error}"));
        }
    }
    assert!(
        turns_in_progress > 0,
        "the random games should have had turns of several moves"
    );
}
