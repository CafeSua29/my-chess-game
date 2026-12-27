//! Chu shogi (roadmap 24): the two steps of the lion, lions that may not be traded off, promotion
//! on entering the zone, and more kinds of pieces than the alphabet has letters.

mod common;

use chess_core::{
    Color, GameState, Move, Outcome, PromotionsDef, TradeDef, Variant, VariantDef, ViewCell, WinReason, view_for,
};
use common::{build_error, mv, play, sq, variant, variant_def};

/// Chu shogi with other starting pieces.
fn placed(rows: [&str; 12]) -> Variant {
    placed_in("chu-shogi", rows)
}

fn placed_in(id: &str, rows: [&str; 12]) -> Variant {
    common::build(&VariantDef {
        setup: rows.map(String::from).to_vec(),
        ..variant_def(id)
    })
}

/// Where the piece on `from` may go in the turn under way, sorted.
fn targets(state: &GameState, variant: &Variant, from: &str) -> Vec<String> {
    let mut out: Vec<String> = state
        .legal_moves(variant)
        .into_iter()
        .filter(|mv| mv.from == sq(from) && mv.action.is_none())
        .map(|mv| mv.to.to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

fn at(state: &GameState, variant: &Variant, square: &str) -> Option<String> {
    state
        .board
        .get(sq(square))
        .map(|piece| variant.kind(piece.kind).id.clone())
}

#[test]
fn the_lion_steps_twice_and_takes_with_both_steps() {
    let chu = placed([
        "k11", "12", "12", "12", "12", "5p6", "5g6", "5N6", "12", "12", "12", "11K",
    ]);
    let start = GameState::new(&chu);
    // Every square within two steps, by a step or by a jump.
    assert_eq!(targets(&start, &chu, "f5").len(), 24);

    // Two pieces in one turn.
    let mut state = start.clone();
    play(&chu, &mut state, &["f5f6"]);
    assert_eq!((state.to_move, state.ply), (Color::White, 0), "the turn is not over");
    let view = view_for(&chu, &state, Color::White);
    let continuation = view.continuation.expect("one more step");
    assert_eq!((continuation.square, continuation.again), (sq("f6"), Some(sq("f5"))));
    assert!(continuation.may_stop);
    assert_eq!(view_for(&chu, &state, Color::Black).continuation, None);
    assert_eq!(targets(&state, &chu, "f6").len(), 8, "the second step is a single one");
    play(&chu, &mut state, &["f6f7"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1));
    assert_eq!(state.board.pieces().count(), 3);

    // Taking a piece without moving: out and back.
    let mut state = start.clone();
    play(&chu, &mut state, &["f5f6", "f6f5"]);
    assert_eq!(state.to_move, Color::Black);
    assert_eq!(at(&state, &chu, "f5").as_deref(), Some("lion"));
    assert_eq!(at(&state, &chu, "f6"), None);

    // Stopping after the first step, and a jump over the piece in between.
    let mut state = start.clone();
    play(&chu, &mut state, &["f5f6", "f6f6*stop"]);
    assert_eq!(state.to_move, Color::Black);
    let mut state = start.clone();
    play(&chu, &mut state, &["f5f7"]);
    assert_eq!(state.to_move, Color::Black, "a jump is the whole turn");
    assert_eq!(at(&state, &chu, "f6").as_deref(), Some("gold"));
}

#[test]
fn the_falcon_and_the_eagle_step_twice_along_their_line_only() {
    let chu = placed([
        "k11", "12", "12", "12", "12", "5p6", "5g6", "5Â1É4", "12", "12", "12", "11K",
    ]);
    let start = GameState::new(&chu);
    let mut state = start.clone();
    play(&chu, &mut state, &["f5f6"]);
    assert_eq!(targets(&state, &chu, "f6"), ["f5", "f7"]);
    play(&chu, &mut state, &["f6f7"]);
    assert_eq!(state.board.pieces().count(), 4, "the falcon took both");
    // Sideways and back it slides like a queen, and that ends the turn.
    let mut state = start.clone();
    play(&chu, &mut state, &["f5e5"]);
    assert_eq!(state.to_move, Color::Black);
    // The eagle has the two forward diagonals.
    let mut state = start.clone();
    play(&chu, &mut state, &["h5i6"]);
    assert_eq!(targets(&state, &chu, "i6"), ["h5", "j7"]);
    let refused = state.clone().apply(&chu, &mv("i6i7")).unwrap_err().to_string();
    assert!(refused.contains("one more step"), "{refused}");
}

#[test]
fn lions_are_not_traded_off() {
    // Next to each other: always. White's lion on f5, Black's on f6, a rook behind it.
    let next_to = placed([
        "k4r6", "12", "12", "12", "12", "12", "5n6", "5N6", "12", "12", "12", "11K",
    ]);
    let state = GameState::new(&next_to);
    assert!(targets(&state, &next_to, "f5").contains(&"f6".to_string()));

    // Two squares away and protected: only when something worth it falls on the way.
    let rows = |between: &str, rook: &str| {
        let mut rows = [
            "k11", "12", "12", "12", "12", "5n6", "12", "5N6", "12", "12", "12", "11K",
        ];
        rows[0] = match rook {
            "protected" => "k4r6",
            _ => "k5r5",
        };
        rows[6] = match between {
            "gold" => "5g6",
            "pawn" => "5p6",
            _ => "12",
        };
        placed(rows)
    };
    let open = rows("", "free");
    assert!(targets(&GameState::new(&open), &open, "f5").contains(&"f7".to_string()));
    let guarded = rows("", "protected");
    let state = GameState::new(&guarded);
    assert!(!targets(&state, &guarded, "f5").contains(&"f7".to_string()));
    assert!(state.clone().apply(&guarded, &mv("f5f7")).is_err());
    for (between, allowed) in [("gold", true), ("pawn", false)] {
        let variant = rows(between, "protected");
        let mut state = GameState::new(&variant);
        play(&variant, &mut state, &["f5f6"]);
        assert_eq!(
            targets(&state, &variant, "f6").contains(&"f7".to_string()),
            allowed,
            "{between} on the way"
        );
    }
}

#[test]
fn a_lion_taken_by_another_piece_is_not_answered_elsewhere() {
    // Black's rook on a5 takes the lion on f5. White's rook on l8 may not take the lion on f8 at
    // once; it may take the rook, and a move later the lion.
    let chu = placed([
        "k11", "12", "12", "12", "5n5R", "12", "12", "r4N6", "12", "12", "12", "5R5K",
    ]);
    let mut state = GameState::new(&chu);
    assert!(targets(&state, &chu, "l8").contains(&"f8".to_string()));
    play(&chu, &mut state, &["l1k1", "a5f5"]);
    assert!(!targets(&state, &chu, "l8").contains(&"f8".to_string()));
    assert!(targets(&state, &chu, "f1").contains(&"f5".to_string()));
    play(&chu, &mut state, &["k1l1", "a12a11"]);
    assert!(targets(&state, &chu, "l8").contains(&"f8".to_string()));
}

#[test]
fn pieces_promote_when_they_enter_the_zone_or_capture_there_and_once() {
    let chu = placed([
        "k11", "12", "2g9", "1p10", "P1P9", "12", "12", "12", "12", "12", "12", "11K",
    ]);
    let promotions = |state: &GameState, text: &str| -> Vec<Option<String>> {
        let wanted = mv(text);
        let mut found: Vec<Option<String>> = state
            .legal_moves(&chu)
            .into_iter()
            .filter(|mv| (mv.from, mv.to) == (wanted.from, wanted.to))
            .map(|mv| mv.promotion)
            .collect();
        found.sort();
        found
    };
    let gold = || Some("gold".to_string());
    let start = GameState::new(&chu);
    // Entering: the player chooses.
    assert_eq!(promotions(&start, "a8a9"), [None, gold()]);
    // Declined, the next quiet step inside the zone gives no second chance; a capture does.
    let mut state = start.clone();
    play(&chu, &mut state, &["c8c9", "a12b12"]);
    assert_eq!(promotions(&state, "c9c10"), [None, gold()], "a capture in the zone");
    let mut state = start.clone();
    play(&chu, &mut state, &["a8a9", "a12b12"]);
    assert_eq!(promotions(&state, "a9a10"), [None], "a quiet step in the zone");

    // A gold that was a pawn stays a gold: a real one becomes a rook.
    let mut state = start.clone();
    play(&chu, &mut state, &["c8c9=gold", "a12b12"]);
    assert_eq!(promotions(&state, "c9c10"), [None], "it has promoted already");
    let real = placed([
        "k11", "12", "2g9", "2G9", "12", "12", "12", "12", "12", "12", "12", "11K",
    ]);
    let options: Vec<Option<String>> = GameState::new(&real)
        .legal_moves(&real)
        .into_iter()
        .filter(|mv| mv.to == sq("c10"))
        .map(|mv| mv.promotion)
        .collect();
    assert_eq!(options.len(), 2);
    assert!(options.contains(&Some("shogi_rook".to_string())));

    // Both players see which one it is: nothing is hidden in this game.
    for color in [Color::White, Color::Black] {
        let promoted = view_for(&chu, &state, color).promoted;
        assert_eq!(promoted.len(), 1);
        assert_eq!(
            (promoted[0].square, promoted[0].from.as_str()),
            (sq("c9"), "shogi_pawn")
        );
    }
    // A position marks it with `~`.
    for (row, expected) in [
        ("2G~9", vec![None]),
        ("2G9", vec![None, Some("shogi_rook".to_string())]),
    ] {
        let fen = format!("k11/12/2g9/{row}/12/12/12/12/12/12/12/11K w - - 0 1");
        let state = GameState::from_fen(&chu, &fen).expect("a position");
        assert_eq!(promotions(&state, "c9c10"), expected, "{fen}");
    }
}

#[test]
fn a_crown_prince_is_a_second_king() {
    let chu = placed([
        "k10j", "12", "12", "12", "12", "12", "12", "12", "12", "12", "12", "R10K",
    ]);
    let mut state = GameState::new(&chu);
    play(&chu, &mut state, &["a1a12"]);
    assert_eq!(state.outcome, None, "the prince is left");
    play(&chu, &mut state, &["l12l11", "a12a11", "l11k11", "a11k11"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured
        })
    );
}

#[test]
fn the_army_of_chu_shogi() {
    let chu = variant("chu-shogi");
    let state = GameState::new(&chu);
    for color in [Color::White, Color::Black] {
        let mine = state.board.pieces().filter(|(_, piece)| piece.color == color).count();
        assert_eq!(mine, 46);
    }
    // The two sides face each other point for point.
    for (square, piece) in state.board.pieces() {
        let across = chess_core::Square::new(11 - square.file, 11 - square.rank);
        let other = state.board.get(across).expect("the board turns onto itself");
        assert_eq!(
            (other.kind, other.color),
            (piece.kind, piece.color.opposite()),
            "{square}"
        );
    }
    // Every kind has a letter of its own, and an accented one has both cases.
    let odd = "k11/12/12/12/12/12/12/3É1â1Ŵ1é2/12/12/12/11K w - - 0 1";
    let state = GameState::from_fen(&chu, odd).expect("accented letters");
    for (square, id, color) in [
        ("d5", "soaring_eagle", Color::White),
        ("f5", "horned_falcon", Color::Black),
        ("h5", "white_horse", Color::White),
        ("j5", "soaring_eagle", Color::Black),
    ] {
        assert_eq!(at(&state, &chu, square).as_deref(), Some(id));
        assert_eq!(state.board.get(sq(square)).unwrap().color, color, "{square}");
    }
}

#[test]
fn random_games_of_chu_shogi_hold_together() {
    let chu = variant("chu-shogi");
    let (mut twice, mut promoted) = (0, 0);
    for seed in 0..6u64 {
        let mut state = GameState::new(&chu);
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        for _ in 0..500 {
            if state.outcome.is_some() {
                break;
            }
            let moves = state.legal_moves(&chu);
            assert!(!moves.is_empty());
            // The moves of the view are the moves of the game.
            assert_eq!(view_for(&chu, &state, state.to_move).legal_moves, moves);
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            let mv: Move = moves[usize::try_from(rng % moves.len() as u64).unwrap()].clone();
            promoted += u32::from(mv.promotion.is_some());
            state.apply(&chu, &mv).unwrap_or_else(|error| panic!("{mv}: {error}"));
            twice += u32::from(state.pending.is_some());
        }
    }
    assert!(
        twice > 20 && promoted > 5,
        "{twice} second steps, {promoted} promotions"
    );
}

#[test]
fn bad_trade_and_promotion_tables_say_why() {
    let base = || variant_def("chu-shogi");
    let trade = |piece: &str, small: &[&str]| {
        Some(TradeDef {
            piece: piece.to_string(),
            small: small.iter().map(|id| id.to_string()).collect(),
        })
    };
    let error = build_error(&VariantDef {
        trade: trade("dragon", &[]),
        ..base()
    });
    assert!(error.contains("[trade]") && error.contains("dragon"), "{error}");
    let error = build_error(&VariantDef {
        trade: trade("lion", &["mage"]),
        ..base()
    });
    assert!(error.contains("[trade]") && error.contains("mage"), "{error}");

    let promotions = |zone: &str, from: &str, to: &str| {
        Some(PromotionsDef {
            zone: zone.to_string(),
            on_entry: true,
            pieces: [(from.to_string(), to.to_string())].into(),
        })
    };
    for (table, word) in [
        (promotions("nowhere", "shogi_pawn", "gold"), "nowhere"),
        (promotions("promotion_zone", "mage", "gold"), "mage"),
        (promotions("promotion_zone", "shogi_pawn", "mage"), "mage"),
    ] {
        let error = build_error(&VariantDef {
            promotions: table,
            ..base()
        });
        assert!(error.contains(word), "{error}");
    }
}

/// In the fog the rule about lions goes by what the player sees (roadmap 26): a protector it does
/// not see forbids nothing, and the list of moves does not tell of it.
#[test]
fn in_the_fog_a_lion_is_protected_by_what_its_hunter_sees() {
    let rows = |protector: &str, watcher: &str| -> [String; 12] {
        let mut rows = [
            "k11", "12", "12", "12", "12", "5n6", "12", "5N6", "12", "12", "12", "11K",
        ]
        .map(str::to_string);
        rows[0] = protector.to_string();
        rows[1] = watcher.to_string();
        rows
    };
    let game = |protector: &str, watcher: &str| {
        let rows = rows(protector, watcher);
        placed_in("chu-shogi-fog", rows.each_ref().map(String::as_str))
    };
    // Black's rook on f12 protects the lion on f7; White does not see that far up.
    let (free, guarded) = (game("k5r5", "12"), game("k4r6", "12"));
    let states = [&free, &guarded].map(GameState::new);
    let views = [
        view_for(&free, &states[0], Color::White),
        view_for(&guarded, &states[1], Color::White),
    ];
    assert_eq!(views[0].cells, views[1].cells);
    assert_eq!(views[0].legal_moves, views[1].legal_moves);
    assert!(views[1].legal_moves.contains(&mv("f5f7")));
    let mut state = states[1].clone();
    play(&guarded, &mut state, &["f5f7", "f12f7"]);
    assert_eq!(state.board.pieces().count(), 3, "both lions are gone");

    // White's own rook on l12 sees it: now the lions may not be traded.
    let watched = game("k4r5R", "12");
    let state = GameState::new(&watched);
    assert!(
        !view_for(&watched, &state, Color::White)
            .legal_moves
            .contains(&mv("f5f7"))
    );
    assert!(state.clone().apply(&watched, &mv("f5f7")).is_err());
}

/// A lion taken elsewhere holds the answer back only when the player sees what took it.
#[test]
fn in_the_fog_a_lion_lost_out_of_sight_holds_nothing_back() {
    let rows = |rook: &'static str| {
        [
            "k11", "12", "12", "12", "5n5R", "12", "12", "r4N6", "12", "12", "12", rook,
        ]
    };
    for (rook, allowed) in [("5R5K", false), ("6R4K", true)] {
        let fog = placed_in("chu-shogi-fog", rows(rook));
        let mut state = GameState::new(&fog);
        play(&fog, &mut state, &["l1k1", "a5f5"]);
        let view = view_for(&fog, &state, Color::White);
        let seen = view.cells[4 * 12 + 5] != ViewCell::Fog;
        assert_eq!(seen, !allowed, "{rook}");
        assert_eq!(view.legal_moves.contains(&mv("l8f8")), allowed, "{rook}");
        assert_eq!(state.clone().apply(&fog, &mv("l8f8")).is_ok(), allowed, "{rook}");
    }
}

/// In the fog a capture in the zone promotes when the player sees what it takes.
#[test]
fn in_the_fog_a_capture_in_the_zone_promotes() {
    let fog = placed_in(
        "chu-shogi-fog",
        [
            "k11", "2p9", "12", "2S9", "12", "12", "12", "12", "12", "12", "12", "11K",
        ],
    );
    let promotions = |state: &GameState, text: &str| -> Vec<Option<String>> {
        let wanted = mv(text);
        let mut found: Vec<Option<String>> = view_for(&fog, state, Color::White)
            .legal_moves
            .into_iter()
            .filter(|mv| (mv.from, mv.to) == (wanted.from, wanted.to))
            .map(|mv| mv.promotion)
            .collect();
        found.sort();
        found
    };
    let mut state = GameState::new(&fog);
    assert_eq!(promotions(&state, "c9c10"), [None], "a quiet step in the zone");
    assert!(state.clone().apply(&fog, &mv("c9c10=vertical_mover")).is_err());
    play(&fog, &mut state, &["c9c10", "a12b12"]);
    assert_eq!(promotions(&state, "c10c11"), [None, Some("vertical_mover".to_string())]);
    play(&fog, &mut state, &["c10c11=vertical_mover"]);
}
