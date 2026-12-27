//! Repetition (roadmap 24): how often a position may occur, and who loses when one side forces it:
//! perpetual check (shogi, xiangqi) and perpetual chase (xiangqi). Roadmap 26: the same with more
//! than two players, and where something may be hidden, by what each player sees.

mod common;

use chess_core::{Color, DrawReason, GameState, Move, Outcome, Variant, VariantDef, WinReason, view_for};
use common::{build_error, variant, variant_def};

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

/// `variant` with another starting position.
fn placed(id: &str, setup: &[&str]) -> Variant {
    common::build(&VariantDef {
        setup: setup.iter().map(|row| row.to_string()).collect(),
        ..variant_def(id)
    })
}

/// Plays `moves` over and over; the outcome, and after how many moves the game ended.
fn go_round(variant: &Variant, before: &[&str], moves: &[&str]) -> (Option<Outcome>, usize) {
    let mut state = GameState::new(variant);
    let mut played = 0;
    for text in before.iter().chain(moves.iter().cycle().take(moves.len() * 5)) {
        state
            .apply(variant, &mv(text))
            .unwrap_or_else(|error| panic!("move {}: {error}", played + 1));
        played += 1;
        if state.outcome.is_some() {
            break;
        }
    }
    (state.outcome, played)
}

fn draw() -> Option<Outcome> {
    Some(Outcome::Draw {
        reason: DrawReason::Repetition,
    })
}

fn win(winner: Color, reason: WinReason) -> Option<Outcome> {
    Some(Outcome::Win { winner, reason })
}

#[test]
fn shogi_counts_to_four_and_chess_to_three() {
    let walk = ["g1f3", "g8f6", "f3g1", "f6g8"];
    assert_eq!(go_round(&variant("standard"), &[], &walk), (draw(), 8));
    let kings = ["e1e2", "e9e8", "e2e1", "e8e9"];
    let shogi = variant("shogi");
    assert_eq!(shogi.info().repetition, 4);
    assert_eq!(go_round(&shogi, &[], &kings), (draw(), 12));
}

#[test]
fn perpetual_check_loses_in_shogi() {
    // White's rook checks the bare king along the last ranks, over and over.
    let shogi = placed("shogi", &["8k", "9", "9", "9", "9", "9", "9", "4R4", "K8"]);
    let round = ["e2i2", "i9h9", "i2h2", "h9i9"];
    // The rook starts on e2: the position after "h9i9" comes back with the rook on h2.
    let (outcome, plies) = go_round(&shogi, &[], &round_from_h(&round));
    assert_eq!(outcome, win(Color::Black, WinReason::PerpetualCheck));
    assert!(plies > 8, "it takes four occurrences: {plies}");
}

/// The first round starts from e2, the next ones from h2.
fn round_from_h(first: &[&'static str; 4]) -> Vec<&'static str> {
    let mut moves = first.to_vec();
    for _ in 0..4 {
        moves.extend(["h2i2", "i9h9", "i2h2", "h9i9"]);
    }
    moves
}

#[test]
fn a_repetition_with_a_quiet_move_in_it_is_a_draw() {
    let shogi = placed("shogi", &["8k", "9", "9", "9", "9", "9", "9", "7R1", "K8"]);
    // Check on i2, then a quiet rook move off the king's file.
    let (outcome, _) = go_round(
        &shogi,
        &[],
        &[
            "h2i2", "i9h9", "i2a2", "h9i9", "a2h2", "i9i8", "h2a2", "i8i9", "a2h2", "i9i8", "h2h3", "i8i9", "h3h2",
            "i9i8", "h2h3", "i8i9", "h3h2", "i9i8", "h2h3", "i8i9", "h3h2", "i9i8",
        ],
    );
    assert_eq!(outcome, draw());
}

#[test]
fn perpetual_check_loses_in_xiangqi() {
    // White's chariot checks the general up and down the palace; White's general keeps the d-file
    // shut and a soldier keeps the two generals apart.
    let xiangqi = placed("xiangqi", &["4g4", "R8", "9", "9", "9", "4S4", "9", "9", "9", "3G5"]);
    let (outcome, plies) = go_round(&xiangqi, &[], &["a9a10", "e10e9", "a10a9", "e9e10"]);
    assert_eq!((outcome, plies), (win(Color::Black, WinReason::PerpetualCheck), 8));
}

#[test]
fn chasing_a_piece_for_ever_loses_in_xiangqi() {
    // White's chariot threatens the bare cannon with every move; Black only runs away.
    let xiangqi = placed("xiangqi", &["3g5", "9", "9", "1c7", "9", "R8", "9", "9", "9", "5G3"]);
    let round = ["a5b5", "b7a7", "b5a5", "a7b7"];
    let (outcome, plies) = go_round(&xiangqi, &[], &round);
    assert_eq!((outcome, plies), (win(Color::Black, WinReason::PerpetualChase), 8));

    // A protected cannon is no prey: the chariot would lose more than it takes.
    let guarded = placed("xiangqi", &["3g5", "9", "9", "1c6r", "9", "R8", "9", "9", "9", "5G3"]);
    assert_eq!(go_round(&guarded, &[], &round), (draw(), 8));

    // A horse may not chase a chariot, protected or not; a protected cannon it may.
    let round = ["b4c6", "a7a6", "c6b4", "a6a7"];
    for (prey, expected) in [("r8", win(Color::Black, WinReason::PerpetualChase)), ("c8", draw())] {
        let hunt = placed("xiangqi", &["r2g5", "9", "9", prey, "9", "9", "1H7", "9", "9", "5G3"]);
        assert_eq!(go_round(&hunt, &[], &round), (expected, 8), "{prey}");
    }
}

#[test]
fn a_chase_that_lets_go_once_is_a_draw() {
    // The chariot threatens the cannon with every other move only.
    let xiangqi = placed("xiangqi", &["3g5", "9", "9", "1c7", "9", "R8", "9", "9", "9", "5G3"]);
    let round = [
        "a5b5", "b7a7", "b5c5", "a7b7", "c5a5", "d10d9", "a5a4", "d9d10", "a4a5", "b7b8", "a5a6", "b8b7", "a6a5",
        "d10d9", "a5a6", "d9d10", "a6a5", "d10d9", "a5a6", "d9d10", "a6a5", "d10d9",
    ];
    assert_eq!(go_round(&xiangqi, &[], &round).0, draw());
}

#[test]
fn soldiers_may_chase_for_ever() {
    // A soldier across the river goes after a cannon from side to side.
    let round = ["a7b7", "b8a8", "b7a7", "a8b8"];
    let setup = ["3g5", "9", "1c7", "S8", "9", "9", "9", "9", "9", "5G3"];
    assert_eq!(go_round(&placed("xiangqi", &setup), &[], &round), (draw(), 8));
    // Without the exemption the same moves lose.
    let strict = common::build(&VariantDef {
        setup: setup.iter().map(|row| row.to_string()).collect(),
        perpetual: Some(chess_core::PerpetualDef {
            chase: true,
            ..Default::default()
        }),
        ..variant_def("xiangqi")
    });
    assert_eq!(
        go_round(&strict, &[], &round),
        (win(Color::Black, WinReason::PerpetualChase), 8)
    );
}

#[test]
fn an_offer_to_trade_is_no_chase() {
    // Chariot against chariot: each attacks the other.
    let xiangqi = placed("xiangqi", &["3g5", "9", "9", "1r7", "9", "R8", "9", "9", "9", "5G3"]);
    let round = ["a5b5", "b7a7", "b5a5", "a7b7"];
    assert_eq!(go_round(&xiangqi, &[], &round), (draw(), 8));
}

#[test]
fn the_rules_are_public_and_checked() {
    let info = variant("xiangqi").info();
    assert_eq!(info.repetition, 3);
    let perpetual = info.perpetual.expect("xiangqi has the rule");
    assert!(perpetual.chase);
    assert_eq!(perpetual.free, ["soldier"]);
    assert!(variant("shogi").info().perpetual.is_some_and(|rule| !rule.chase));
    assert_eq!((perpetual.times, perpetual.by_sight), (3, false));
    let fog = variant("xiangqi-fog").info();
    let by_sight = fog.perpetual.expect("xiangqi in the fog has the rule");
    assert_eq!((fog.repetition, by_sight.times, by_sight.by_sight), (0, 3, true));

    let broken = |change: fn(&mut VariantDef), id: &str| {
        let mut def = variant_def(id);
        change(&mut def);
        build_error(&def)
    };
    assert!(broken(|def| def.repetition = Some(1), "xiangqi").contains("outside 2..=9"));
    assert!(broken(|def| def.repetition = Some(3), "xiangqi-fog").contains("out of sight"));
    assert!(broken(|def| def.perpetual = Some(Default::default()), "draughts-10").contains("capture_all"));
    assert!(broken(|def| def.perpetual = Some(Default::default()), "open").contains("needs repetition"));
    assert!(broken(|def| def.perpetual.as_mut().unwrap().times = Some(4), "xiangqi").contains("fog and ambush"));
    assert!(broken(|def| def.perpetual.as_mut().unwrap().times = Some(1), "xiangqi-fog").contains("outside 2..=9"));
    assert!(
        broken(
            |def| def.perpetual.as_mut().unwrap().free = vec!["dragon".to_string()],
            "xiangqi"
        )
        .contains("dragon")
    );
    assert!(broken(|def| def.perpetual.as_mut().unwrap().chase = false, "xiangqi").contains("chase = true"));
}

/// Repetition is counted under `capture_royal` too when the variant asks for it.
#[test]
fn a_game_without_check_may_count_positions() {
    let mut def = variant_def("open");
    assert_eq!(common::build(&def).info().repetition, 0);
    def.repetition = Some(3);
    let open = common::build(&def);
    assert_eq!(go_round(&open, &[], &["g1f3", "g8f6", "f3g1", "f6g8"]), (draw(), 8));
    let state = GameState::new(&open);
    assert!(!view_for(&open, &state, Color::White).legal_moves.is_empty());
}

/// In the fog a player is judged by what it sees: the same scene for the third time, and nothing
/// but checks in between.
#[test]
fn perpetual_check_loses_in_the_fog() {
    // White's chariot checks the general up and down.
    let fog = placed("xiangqi-fog", &["3g5", "R8", "9", "9", "9", "9", "9", "9", "9", "5G3"]);
    let round = ["a9a10", "d10d9", "a10a9", "d9d10"];
    let (outcome, plies) = go_round(&fog, &[], &round);
    // The scene after the first check comes back with plies 5 and 9.
    assert_eq!((outcome, plies), (win(Color::Black, WinReason::PerpetualCheck), 9));
    // The rule may ask for more.
    let mut patient = variant_def("xiangqi-fog");
    patient.setup = ["3g5", "R8", "9", "9", "9", "9", "9", "9", "9", "5G3"]
        .map(str::to_string)
        .to_vec();
    patient.perpetual.as_mut().unwrap().times = Some(4);
    assert_eq!(go_round(&common::build(&patient), &[], &round).1, 13);
}

/// A chariot goes after a cannon for ever. Whether something out of its sight protects the cannon
/// changes nothing: neither the end of the game nor any view before it tells.
#[test]
fn perpetual_chase_in_the_fog_goes_by_what_the_hunter_sees() {
    let round = ["a5b5", "b8a8", "b5a5", "a8b8"];
    let bare = ["3g5", "9", "1c7", "9", "9", "R8", "9", "9", "9", "5G3"];
    // A chariot at the far end of the rank protects a8 and b8.
    let guarded = ["3g5", "9", "1c6r", "9", "9", "R8", "9", "9", "9", "5G3"];
    assert_eq!(go_round(&placed("xiangqi", &guarded), &[], &round).0, draw());
    let played: Vec<_> = [bare, guarded]
        .iter()
        .map(|setup| {
            let fog = placed("xiangqi-fog", setup);
            let mut state = GameState::new(&fog);
            let mut seen = Vec::new();
            for text in round.iter().cycle().take(20) {
                seen.push(view_for(&fog, &state, Color::White));
                state.apply(&fog, &mv(text)).unwrap();
                if state.outcome.is_some() {
                    break;
                }
            }
            (seen, state.outcome, state.ply)
        })
        .collect();
    assert_eq!(played[0], played[1]);
    assert_eq!(played[0].1, win(Color::Black, WinReason::PerpetualChase));
}

/// The end depends on nothing but what the loser saw: Black's moves out of White's sight neither
/// put it off nor bring it on.
#[test]
fn moves_out_of_sight_do_not_put_the_end_off() {
    // Black's cannon runs from the chariot. In the twin game a horse far away goes somewhere new
    // every time White looks elsewhere.
    let fog = placed(
        "xiangqi-fog",
        &["3g4h", "9", "9", "9", "9", "1R7", "9", "9", "9", "5G3"],
    );
    let mut ends = Vec::new();
    for walk in [
        ["d10d9", "d9d10", "d10d9", "d9d10", "d10d9", "d9d10"],
        ["i10h8", "h8i6", "i6g7", "g7i8", "i8h10", "h10g8"],
    ] {
        let mut state = GameState::new(&fog);
        let mut views = Vec::new();
        for (own, other) in ["b5b6", "b6b5"].iter().cycle().zip(walk) {
            views.push(view_for(&fog, &state, Color::White).cells);
            state.apply(&fog, &mv(own)).unwrap();
            state.apply(&fog, &mv(other)).unwrap();
        }
        ends.push((state.outcome, state.ply));
    }
    assert_eq!(ends[0], ends[1], "nothing is chased and nobody is told anything");
    assert_eq!(ends[0].0, None);
}

/// Walking to and fro is no fault, however often: a draw would tell what moved out of sight.
#[test]
fn a_repetition_nobody_forces_means_nothing_in_the_fog() {
    let fog = variant("xiangqi-fog");
    assert_eq!(go_round(&fog, &[], &["a1a2", "a10a9", "a2a1", "a9a10"]), (None, 20));
    // A check that lets go every other move is no perpetual check.
    let fog = placed("xiangqi-fog", &["3g5", "9", "9", "9", "9", "9", "9", "9", "R8", "5G3"]);
    let round = ["a2a10", "d10d9", "a10a2", "d9d10"];
    assert_eq!(go_round(&fog, &[], &round), (None, 20));
}

/// Each player is judged by its own moves; when both did the same nobody loses, and a perpetual
/// check loses against a perpetual chase.
#[test]
fn both_sides_at_fault_draw_in_the_fog() {
    // Both chariots stay on the rank of the other general, and nobody takes it.
    let fog = placed("xiangqi-fog", &["R2g5", "9", "9", "9", "9", "9", "9", "9", "9", "5G2r"]);
    let round = ["a10b10", "i1h1", "b10a10", "h1i1"];
    assert_eq!(go_round(&fog, &[], &round), (draw(), 9));
    // Here Black's chariot chases a cannon instead.
    let fog = placed(
        "xiangqi-fog",
        &["R2g5", "9", "9", "9", "r8", "9", "9", "1C7", "9", "5G3"],
    );
    let round = ["a10b10", "a6b6", "b10a10", "b6a6"];
    let (outcome, _) = go_round(&fog, &[], &round);
    assert_eq!(outcome, win(Color::Black, WinReason::PerpetualCheck));
}
