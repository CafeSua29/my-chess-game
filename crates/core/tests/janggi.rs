//! Janggi (roadmap 24): cannons that leave each other alone, the diagonals of the palace, passing
//! and the two generals facing each other; points for the pieces left and the ways to set the horses
//! and elephants out (roadmap 26).

mod common;

use chess_core::{
    ARRANGE_ACTION, Color, DrawReason, GameState, Move, Outcome, PASS_ACTION, PointsCount, Setup, Variant, VariantDef,
    WinReason, perft, view_for,
};
use common::{build_error, mv, play, sq, variant, variant_def};

/// Janggi from another position. With other pieces there is nothing to set out.
fn placed(setup: &[&str; 10]) -> Variant {
    common::build(&VariantDef {
        setup: setup.iter().map(|row| row.to_string()).collect(),
        lineups: Vec::new(),
        ..variant_def("janggi")
    })
}

/// Where the piece on `from` may go, sorted.
fn targets(state: &GameState, variant: &Variant, from: &str) -> Vec<String> {
    let mut out: Vec<String> = state
        .legal_moves(variant)
        .into_iter()
        .filter(|mv| mv.from == sq(from) && mv.action.is_none())
        .map(|mv| mv.to.to_string())
        .collect();
    out.sort();
    out
}

/// The numbers of Fairy-Stockfish 14 for its own `janggi`, the pass included.
#[test]
fn the_tree_of_janggi_matches_fairy_stockfish() {
    let janggi = variant("janggi");
    let start = GameState::lined_up(&janggi);
    let counts: Vec<u64> = (1..=3).map(|depth| perft(&janggi, &start, depth)).collect();
    assert_eq!(counts, [32, 1_024, 33_000]);
    // Two positions with pieces in the palaces, a check, and generals that may face each other.
    for (fen, expected) in [
        ("3k5/9/4a4/1c5r1/9/2P1H4/9/1C2C4/3AK4/9 w", 10_402),
        ("4k4/3aR4/5c3/9/4P4/9/9/4C4/3AK4/8r b", 227),
    ] {
        // The letters of this file: K is G, P is S.
        let ours = fen.replace('k', "g").replace('K', "G").replace('P', "S");
        let state = GameState::from_fen(&janggi, &ours).expect("a position");
        assert_eq!(perft(&janggi, &state, 3), expected, "{fen}");
    }
}

#[test]
fn a_cannon_neither_jumps_over_a_cannon_nor_takes_one() {
    // White's cannon on b1: a soldier on b3 is a screen, the cannon on b6 behind it is no prey, and
    // the line ends there. To the right the cannon on d1 is no screen.
    let janggi = placed(&["3g5", "9", "9", "9", "1c7", "9", "9", "1S7", "4G4", "1C1C4s"]);
    let state = GameState::new(&janggi);
    assert_eq!(targets(&state, &janggi, "b1"), ["b4", "b5"]);
    // With another piece there it may take it.
    let janggi = placed(&["3g5", "9", "9", "9", "1r7", "9", "9", "1S7", "4G4", "1C1C4s"]);
    let state = GameState::new(&janggi);
    assert_eq!(targets(&state, &janggi, "b1"), ["b4", "b5", "b6"]);
}

#[test]
fn the_lines_of_the_palace_carry_most_pieces() {
    // White's pieces stand in Black's palace: a chariot on d8, a cannon on f8, a soldier on e9's
    // neighbour. The general of Black is on d10.
    let janggi = placed(&["3g5", "9", "5R3", "9", "9", "9", "9", "9", "9", "4G4"]);
    let state = GameState::new(&janggi);
    let chariot = targets(&state, &janggi, "f8");
    // Along the diagonal: the middle, and the general behind it is attacked.
    assert!(chariot.contains(&"e9".to_string()) && !chariot.contains(&"g9".to_string()));
    assert!(!chariot.contains(&"g7".to_string()) && !chariot.contains(&"e7".to_string()));

    // The cannon jumps from corner to corner over a piece in the middle.
    let janggi = placed(&["5g3", "9", "9", "9", "9", "9", "9", "5C3", "4A4", "3G5"]);
    let mut state = GameState::new(&janggi);
    assert!(
        !targets(&state, &janggi, "f3").contains(&"d1".to_string()),
        "its own general is there"
    );
    play(&janggi, &mut state, &["d1d2", "f10e10"]);
    assert!(targets(&state, &janggi, "f3").contains(&"d1".to_string()));

    // The guard and the general step along the lines from the corners and the middle only.
    let janggi = placed(&["4g4", "9", "9", "9", "9", "9", "4s4", "9", "4A4", "3G5"]);
    let state = GameState::new(&janggi);
    assert_eq!(
        targets(&state, &janggi, "e2"),
        ["d2", "d3", "e1", "e3", "f1", "f2", "f3"]
    );
    assert_eq!(targets(&state, &janggi, "d1"), ["d2", "e1"]);
    let janggi = placed(&["4g4", "9", "9", "9", "9", "9", "4s4", "9", "4G4", "4A4"]);
    let state = GameState::new(&janggi);
    assert_eq!(
        targets(&state, &janggi, "e1"),
        ["d1", "f1"],
        "no diagonal from the middle of a side"
    );

    // A soldier goes diagonally forward along the lines of the enemy palace, never outside.
    let janggi = placed(&["3g5", "9", "5S3", "1S7", "9", "9", "9", "9", "9", "4G4"]);
    let state = GameState::new(&janggi);
    assert_eq!(targets(&state, &janggi, "f8"), ["e8", "e9", "f9", "g8"]);
    assert_eq!(targets(&state, &janggi, "b7"), ["a7", "b8", "c7"]);
}

#[test]
fn a_side_that_is_not_in_check_may_pass() {
    let janggi = common::build(&VariantDef {
        points: None,
        ..variant_def("janggi")
    });
    let mut state = GameState::lined_up(&janggi);
    let pass = state.legal_moves(&janggi).pop().expect("moves");
    assert_eq!(pass, Move::action(sq("e2"), PASS_ACTION));
    let event = state.apply(&janggi, &pass).unwrap();
    assert!(!event.secret);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));
    // Naming another piece is refused.
    assert!(state.apply(&janggi, &mv("e8e8*pass")).is_err());
    // Two passes in a row end the game.
    play(&janggi, &mut state, &["e9e9*pass"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Passes
        })
    );

    // Not in check.
    let janggi = placed(&["4g4", "4R4", "9", "9", "9", "9", "9", "9", "9", "3G5"]);
    let mut state = GameState::new(&janggi);
    state.to_move = Color::Black;
    assert!(state.in_check(&janggi));
    assert!(state.legal_moves(&janggi).iter().all(|mv| mv.action.is_none()));
    assert!(state.apply(&janggi, &mv("e10e10*pass")).is_err());

    // A side with nothing else to do passes: there is no stalemate.
    let janggi = placed(&["3g5", "8R", "9", "9", "9", "9", "9", "9", "9", "4G3R"]);
    let mut state = GameState::new(&janggi);
    play(&janggi, &mut state, &["i1i2"]);
    assert_eq!(state.outcome, None);
    assert!(state.legal_moves(&janggi).contains(&mv("d10d10*pass")));

    // Elsewhere nobody passes.
    let xiangqi = variant("xiangqi");
    let mut state = GameState::new(&xiangqi);
    let error = state.apply(&xiangqi, &mv("e1e1*pass")).unwrap_err().to_string();
    assert!(error.contains("nobody passes"), "{error}");
}

#[test]
fn generals_left_facing_each_other_end_the_game() {
    let setup = ["3g5", "9", "9", "9", "9", "9", "9", "9", "9", "4G3R"];
    // White has a chariot more than Black's one and a half points.
    let bikjang = Some(Outcome::Win {
        winner: Color::White,
        reason: WinReason::Points,
    });
    // White opens the file; Black accepts the draw.
    let janggi = placed(&setup);
    let mut state = GameState::new(&janggi);
    play(&janggi, &mut state, &["e1d1"]);
    assert_eq!(state.outcome, None);
    let mut left = state.clone();
    play(&janggi, &mut left, &["d10d10*pass"]);
    assert_eq!(left.outcome, bikjang);
    // Black may not leave it as it is with another move: here the general steps down the file.
    let error = state.apply(&janggi, &mv("d10d9")).unwrap_err().to_string();
    assert!(error.contains("part them"), "{error}");
    // Black steps aside: the game goes on.
    play(&janggi, &mut state, &["d10e10"]);
    assert_eq!(state.outcome, None);
    // Without points it is a draw.
    let level = common::build(&VariantDef {
        setup: setup.iter().map(|row| row.to_string()).collect(),
        lineups: Vec::new(),
        points: None,
        ..variant_def("janggi")
    });
    let mut state = GameState::new(&level);
    play(&level, &mut state, &["e1d1", "d10d10*pass"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Bikjang
        })
    );
    // Without the rule it goes on.
    let plain = common::build(&VariantDef {
        setup: setup.iter().map(|row| row.to_string()).collect(),
        lineups: Vec::new(),
        bikjang: false,
        ..variant_def("janggi")
    });
    let mut state = GameState::new(&plain);
    play(&plain, &mut state, &["e1d1", "d10d10*pass"]);
    assert_eq!(state.outcome, None);
}

#[test]
fn the_rules_are_public_and_checked() {
    let info = variant("janggi").info();
    assert!(info.pass && info.bikjang && info.perpetual.is_some());
    let cannon = info.pieces.iter().find(|piece| piece.id == "palace_cannon").unwrap();
    assert!(cannon.moves.iter().all(|rule| rule.shuns == ["cannon"]));

    let broken = |change: fn(&mut VariantDef), id: &str| {
        let mut def = variant_def(id);
        change(&mut def);
        build_error(&def)
    };
    assert!(broken(|def| def.pass = true, "marseillais").contains("moves_per_turn"));
    assert!(broken(|def| def.pass = true, "xiangqi").contains("stalemate_loses"));
    assert!(broken(|def| def.pass = true, "three-kingdoms").contains("two players"));
    assert!(broken(|def| def.bikjang = true, "xiangqi").contains("needs pass"));
    let wrong = "id = \"x\"\nname = \"X\"\nsymbol = \"X\"\nvalue = 1\n[[moves]]\nkind = \"slide\"\nvectors = [[1, 0]]\nshuns = [\"cannon\"]";
    let error = chess_core::PieceDef::from_toml(wrong).unwrap_err().to_string();
    assert!(error.contains("only hops"), "{error}");
}

fn points(winner: Color) -> Option<Outcome> {
    Some(Outcome::Win {
        winner,
        reason: WinReason::Points,
    })
}

/// Both players know that a turn was passed, so that they know that another pass ends the game. In
/// the fog nobody is told: "nothing moved" is something the player cannot see.
#[test]
fn a_pass_is_public_only_where_nothing_is_hidden() {
    let told = |variant: &Variant, state: &GameState| {
        [Color::White, Color::Black].map(|color| view_for(variant, state, color).passed)
    };
    let janggi = variant("janggi");
    let mut state = GameState::lined_up(&janggi);
    assert_eq!(told(&janggi, &state), [false, false]);
    play(&janggi, &mut state, &["e2e2*pass"]);
    assert_eq!(told(&janggi, &state), [true, true]);
    play(&janggi, &mut state, &["a7a6"]);
    assert_eq!(told(&janggi, &state), [false, false]);

    // The same position again, given as a setup: the next pass ends the game.
    let board = GameState::lined_up(&janggi).board;
    let mut setup = Setup::new(board, Color::Black);
    setup.passed = true;
    let mut state = GameState::from_setup(&janggi, setup).expect("a position");
    play(&janggi, &mut state, &["e9e9*pass"]);
    assert_eq!(state.outcome, points(Color::Black));

    let fog = common::build(&VariantDef {
        fog: true,
        win: "capture_royal".to_string(),
        bikjang: false,
        points: None,
        lineups: Vec::new(),
        perpetual: None,
        repetition: None,
        ..variant_def("janggi")
    });
    let mut state = GameState::lined_up(&fog);
    play(&fog, &mut state, &["e2e2*pass"]);
    assert!(state.after_pass());
    assert_eq!(told(&fog, &state), [false, false]);
}

/// A game that would be drawn goes to the side whose pieces left are worth more, and Black has one
/// and a half points more to start with.
#[test]
fn the_pieces_left_decide_a_drawn_game() {
    let janggi = variant("janggi");
    let info = janggi.info().points.expect("janggi has points");
    assert_eq!(
        (info.counts, info.second_tenths, info.bonus),
        (PointsCount::Kept, 15, 0)
    );
    let mut state = GameState::lined_up(&janggi);
    assert_eq!(view_for(&janggi, &state, Color::White).points, [72, 72]);
    assert_eq!(state.points_lead(&janggi), Some(-15));
    // Two passes in a row: Black is ahead by its one and a half points.
    play(&janggi, &mut state, &["e2e2*pass", "e9e9*pass"]);
    assert_eq!(state.outcome, points(Color::Black));

    // A soldier taken is two points: White is ahead by half a point.
    let mut state = GameState::from_fen(&janggi, "3g5/9/9/9/s8/S8/9/9/5G3/9 w").expect("a position");
    assert_eq!(view_for(&janggi, &state, Color::Black).points, [2, 2]);
    play(&janggi, &mut state, &["a5a6"]);
    assert_eq!(view_for(&janggi, &state, Color::Black).points, [2, 0]);
    play(&janggi, &mut state, &["d10d10*pass", "f2f2*pass"]);
    assert_eq!(state.outcome, points(Color::White));

    // The same position three times, and nobody forced it.
    let mut state = GameState::from_fen(&janggi, "3g5/9/9/9/s8/9/S8/9/5G3/9 w").expect("a position");
    let round = ["f2f1", "d10d9", "f1f2", "d9d10"];
    play(&janggi, &mut state, &round);
    assert_eq!(state.outcome, None);
    play(&janggi, &mut state, &round);
    assert_eq!(state.outcome, points(Color::Black));

    // Players who agree on a draw have a draw.
    let mut state = GameState::lined_up(&janggi);
    state.agree_draw(&janggi).expect("a draw may be agreed on");
    assert_eq!(
        state.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Agreement
        })
    );
}

#[test]
fn the_points_decide_a_game_that_gets_too_long() {
    let short = common::build(&VariantDef {
        max_plies: 2,
        ..variant_def("janggi")
    });
    let mut state = GameState::from_fen(&short, "3g5/9/9/9/9/9/S8/9/5G3/9 w").expect("a position");
    play(&short, &mut state, &["f2f1", "d10d9"]);
    assert_eq!(state.outcome, points(Color::White));
    // Taking the last points on the way does not matter: checkmate comes first.
    let error = build_error(&VariantDef {
        max_plies: 0,
        ..variant_def("janggi")
    });
    assert!(error.contains("max_plies"), "{error}");
}

fn choices(state: &GameState, variant: &Variant) -> Vec<String> {
    state.legal_moves(variant).iter().map(Move::to_string).collect()
}

/// Black sets its horses and elephants out first, then White; the game starts after that.
#[test]
fn both_sides_set_their_horses_and_elephants_out() {
    let janggi = variant("janggi");
    let mut state = GameState::new(&janggi);
    assert!(state.is_arranging());
    assert_eq!((state.to_move, state.ply), (Color::Black, 0));
    assert_eq!(
        choices(&state, &janggi),
        [
            "e9e9=inner*arrange",
            "e9e9=outer*arrange",
            "e9e9=left*arrange",
            "e9e9=right*arrange"
        ]
    );
    for color in [Color::White, Color::Black] {
        let view = view_for(&janggi, &state, color);
        assert!(view.arranging);
        assert_eq!(view.legal_moves.is_empty(), color == Color::White);
    }
    // Nothing else can be done yet.
    for text in ["e2e2=inner*arrange", "e9e9=middle*arrange", "e9e9*pass", "a7a6", "e9e8"] {
        let error = state.apply(&janggi, &mv(text)).unwrap_err().to_string();
        assert!(error.contains("first chooses"), "{text}: {error}");
    }
    let event = state.apply(&janggi, &mv("e9e9=left*arrange")).unwrap();
    assert_eq!(
        (event.color, event.mv.action.as_deref()),
        (Color::Black, Some(ARRANGE_ACTION))
    );
    assert_eq!(
        (state.to_move, state.ply, state.is_arranging()),
        (Color::White, 0, true)
    );
    assert_eq!(choices(&state, &janggi).len(), 4);
    let error = state.apply(&janggi, &mv("e2e2*pass")).unwrap_err().to_string();
    assert!(error.contains("first chooses"), "{error}");
    play(&janggi, &mut state, &["e2e2=right*arrange"]);
    assert!(!state.is_arranging() && state.history.is_empty());
    assert_eq!((state.to_move, state.ply, state.outcome), (Color::White, 0, None));
    // Black's elephants stand left of its horses as Black sees them: on h10 and c10.
    let row = |rank: u8| -> String {
        (b'a'..=b'i')
            .filter_map(|file| state.board.get(sq(&format!("{}{rank}", char::from(file)))))
            .map(|piece| janggi.kind(piece.kind).symbol)
            .collect()
    };
    assert_eq!(row(10), "RHEAAHER");
    assert_eq!(row(1), "RHEAAHER");
    // The game is an ordinary one from here on.
    assert!(!view_for(&janggi, &state, Color::White).arranging);
    assert!(state.apply(&janggi, &mv("e2e2=left*arrange")).is_err());
    play(&janggi, &mut state, &["a4a5"]);
    assert_eq!((state.ply, state.history.len()), (1, 1));
    // The start counts once for the repetition rule: two more visits end the game, as from the
    // position of the file. The state also knows what the sides chose (roadmap 33).
    let mut state = GameState::new(&janggi);
    play(&janggi, &mut state, &["e9e9=inner*arrange", "e2e2=inner*arrange"]);
    let chosen: Vec<&str> = state.lineups(&janggi).iter().map(|lineup| lineup.id.as_str()).collect();
    assert_eq!(chosen, ["inner", "inner"]);
    let mut fresh = GameState::lined_up(&janggi);
    assert_eq!(state.board, fresh.board);
    assert!(fresh.lineups(&janggi).is_empty());
    for round in 1..=2 {
        for state in [&mut state, &mut fresh] {
            play(&janggi, state, &["b1c3", "b10c8", "c3b1", "c8b10"]);
        }
        assert_eq!(state.outcome, fresh.outcome, "round {round}");
        assert_eq!(state.outcome.is_some(), round == 2, "round {round}");
    }
}

#[test]
fn bad_points_and_lineups_say_why() {
    let broken = |change: &dyn Fn(&mut VariantDef), id: &str| {
        let mut def = variant_def(id);
        change(&mut def);
        build_error(&def)
    };
    let janggi = variant_def("janggi");
    let points = janggi.points.clone();
    let lineups = janggi.lineups.clone();
    type Change<'a> = &'a dyn Fn(&mut VariantDef);
    let cases: Vec<(Change, &str)> = vec![
        (&|def| def.points.as_mut().unwrap().bonus = 1, "counts = \"taken\""),
        (
            &|def| def.points.as_mut().unwrap().counts = PointsCount::Taken,
            "counts = \"kept\"",
        ),
        (
            &|def| def.points.as_mut().unwrap().pieces.retain(|id, _| id != "horse"),
            "what 'horse' is worth",
        ),
        (&|def| def.lineups.truncate(1), "at least two"),
        (&|def| def.lineups[1].id = "inner".to_string(), "more than once"),
        (&|def| def.lineups[1].id = "in-ner".to_string(), "a-z"),
        (&|def| def.lineups[1].name = String::new(), "name"),
        (
            &|def| drop(def.lineups[1].squares.insert("b1".to_string(), "dragon".to_string())),
            "dragon",
        ),
        (
            &|def| drop(def.lineups[1].squares.insert("b1".to_string(), "horse".to_string())),
            "other pieces",
        ),
        (
            &|def| {
                drop(
                    def.lineups[1]
                        .squares
                        .insert("a1".to_string(), "palace_chariot".to_string()),
                )
            },
            "other squares",
        ),
        (
            &|def| {
                drop(
                    def.lineups[0]
                        .squares
                        .insert("e2".to_string(), "palace_general".to_string()),
                )
            },
            "cannot be set out",
        ),
        (
            &|def| drop(def.lineups[0].squares.insert("p9".to_string(), "horse".to_string())),
            "outside",
        ),
        (&|def| def.circe = true, "circe"),
    ];
    for (change, word) in cases {
        let error = broken(change, "janggi");
        assert!(error.contains(word), "{word}: {error}");
    }
    // Both go with fog (roadmap 33): both sides know the lineups, and the points are told once the
    // game is over.
    let foggy = common::build(&VariantDef {
        fog: true,
        win: "capture_royal".to_string(),
        bikjang: false,
        perpetual: None,
        ..janggi.clone()
    });
    assert_eq!((foggy.lineups().len(), foggy.points.is_some()), (4, true));
    assert_eq!((lineups.len(), points.is_some()), (4, true));
    // Fog still takes a game won by taking the general, so bikjang and checkmate go.
    let error = broken(
        &|def| {
            def.fog = true;
            def.perpetual = None;
        },
        "janggi",
    );
    assert!(error.contains("fog"), "{error}");
}
