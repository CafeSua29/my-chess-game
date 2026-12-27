//! Roadmap 23, Cờ Tư Lệnh: the bots know about stacks, shots, anti-air fire and the turn in which a
//! stack deploys. Roadmap 25: and about pieces that leave together, and points.

use std::path::Path;

use chess_brain::belief::{Belief, Ghost};
use chess_brain::position::{Position, position_key, view_board};
use chess_brain::search::{Eval, Limits, score_moves};
use chess_brain::{AlphaBetaBrain, Brain, GreedyBrain, create_level, draw, eval};
use chess_core::{
    Color, GameState, Move, Outcome, PlayerView, Rng, Setup, Square, Variant, WinReason, flak_covers, view_for,
};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn from_fen(variant: &Variant, fen: &str) -> GameState {
    GameState::from_fen(variant, &format!("{fen} w - - 0 1")).unwrap_or_else(|error| panic!("{fen}: {error}"))
}

fn view(variant: &Variant, state: &GameState) -> PlayerView {
    view_for(variant, state, state.to_move)
}

fn mv(text: &str) -> Move {
    Move::parse(text).expect("a move")
}

fn sq(text: &str) -> Square {
    mv(&format!("{text}{text}")).from
}

fn bot(seed: u64, nodes: u64) -> AlphaBetaBrain {
    AlphaBetaBrain::with_limits(seed, Limits::nodes(nodes))
}

#[test]
fn a_view_without_fog_rebuilds_stacks_and_the_turn_in_progress() {
    let catalog = catalog();
    let variant = catalog.variant("commander-chess").expect("shipped");
    let mut state = from_fen(variant, "fi2c5n/11/11/11/11/11/6t4/11/8(NTI)2/11/11/FIC7N");
    state.apply(variant, &mv("i4h4@tank")).expect("legal");
    let position = Position::from_view(variant, &view(variant, &state)).expect("nothing is hidden");
    assert_eq!(position.state.board, state.board);
    assert_eq!(position.state.pending, state.pending);
    assert_eq!(position.state.legal_moves(variant), state.legal_moves(variant));
    // Who has moved is part of the position: the aircraft that bombed may not go again.
    let start = from_fen(variant, "fi2c5n/11/11/11/11/11/6t4/11/8(NF)2/11/11/FIC7N");
    let mut fired = start.clone();
    fired.apply(variant, &mv("i4g6@air_force*fire")).expect("legal");
    let rebuilt = Position::from_view(variant, &view(variant, &fired)).expect("nothing is hidden");
    assert_eq!(rebuilt.state.pending, fired.pending);
    let mut fresh = fired.clone();
    if let Some(pending) = fresh.pending.as_mut() {
        pending.spent = Default::default();
    }
    assert_ne!(position_key(variant, &fired), position_key(variant, &fresh));
    // So is what a piece carries.
    let alone = from_fen(variant, "fi2c5n/11/11/11/11/11/6t4/11/8N2/11/11/FIC7N");
    assert_ne!(position_key(variant, &start), position_key(variant, &alone));
}

#[test]
fn a_piece_on_board_counts_like_one_on_the_board() {
    let catalog = catalog();
    let variant = catalog.variant("commander-chess").expect("shipped");
    // Enough of an army that a tank more is worth a tank and nothing else.
    let without = from_fen(variant, "fi2c5n/11/11/11/11/11/11/11/8N2/11/11/FICII5N");
    let with = from_fen(variant, "fi2c5n/11/11/11/11/11/11/11/8(NT)2/11/11/FICII5N");
    let gain = eval::evaluate_fog(variant, &with) - eval::evaluate_fog(variant, &without);
    assert_eq!(gain, 200, "a tank");
    assert!(eval::evaluate(variant, &with) - eval::evaluate(variant, &without) >= 200);
    // Nobody with a ship full of troops more is behind.
    let ahead = from_fen(variant, "fi2c5n/11/11/11/8n2/11/11/11/8(NTT)2/11/11/FIC7N");
    assert!(!draw::accepts_draw(variant, &view(variant, &ahead)));
    let behind = from_fen(variant, "fi2c5n/11/11/11/8(ntt)2/11/11/11/8N2/11/11/FIC7N");
    assert!(draw::accepts_draw(variant, &view(variant, &behind)));
}

#[test]
fn the_last_pieces_of_a_group_are_worth_more() {
    let catalog = catalog();
    let variant = catalog.variant("commander-chess").expect("shipped");
    let value = |id: &str| i32::try_from(variant.kind(variant.kind_by_id(id).expect("a piece")).value).expect("small");
    let with = |white: &str| from_fen(variant, &format!("fi2c4nn/11/11/11/11/11/11/11/11/11/11/{white}"));
    // One of four goes for its value; down to two, and to the last, a group costs more.
    for (more, less, id, scarce) in [
        ("FI1C4NNN", "FI1C5NN", "navy", 150),
        ("FI1C5NN", "FI1C6N", "navy", 150),
        ("FFIC6N", "FI1C6N", "air_force", 150),
        ("FIIIC5N", "F1IIC5N", "infantry", 150),
        ("FIIIIC4N", "FIIIC5N", "infantry", 0),
    ] {
        let (more, less) = (with(more), with(less));
        let fog = eval::evaluate_fog(variant, &more) - eval::evaluate_fog(variant, &less);
        assert_eq!(fog, value(id) + scarce, "{id}, {more:?}");
        let open = eval::evaluate(variant, &more) - eval::evaluate(variant, &less);
        assert!(open >= value(id) + scarce - 24, "{id}: {open}");
    }
}

#[test]
fn greedy_takes_the_fuller_stack_and_the_commander_on_board() {
    let catalog = catalog();
    let variant = catalog.variant("commander-chess").expect("shipped");
    // A tank between a tank and a tank with troops on board.
    let state = from_fen(variant, "fi2c5n/11/11/11/11/11/4(ti)1T1t2/11/11/11/11/FIC7N");
    for seed in 0..6 {
        let chosen = GreedyBrain::new(seed)
            .choose_move(variant, &view(variant, &state))
            .expect("a move");
        assert_eq!(
            (chosen.to, chosen.is_in_place()),
            (sq("e6"), false),
            "seed {seed}: {chosen}"
        );
    }
    let state = from_fen(variant, "fi8n/11/11/11/11/11/4(tc)1T1(ti)2/11/11/11/11/FIC7N");
    for seed in 0..4 {
        let view = view(variant, &state);
        let greedy = GreedyBrain::new(seed).choose_move(variant, &view).expect("a move");
        let deep = bot(seed, 2_000).choose_move(variant, &view).expect("a move");
        assert_eq!((greedy.to, deep.to), (sq("e6"), sq("e6")), "seed {seed}");
    }
}

#[test]
fn alphabeta_bombs_rather_than_lands_among_guns() {
    let catalog = catalog();
    let variant = catalog.variant("commander-chess").expect("shipped");
    // The artillery on g8 is guarded by tanks: bombing it costs nothing, taking its place costs
    // the aircraft.
    let state = from_fen(variant, "fi2c5n/11/11/6t4/5tat3/11/11/6F4/11/11/11/FIC7N");
    for seed in 0..4 {
        let chosen = bot(seed, 20_000)
            .choose_move(variant, &view(variant, &state))
            .expect("a move");
        assert_eq!(chosen.to_string(), "g5g8*fire", "seed {seed}");
    }
}

/// The artillery leaves the engineer that carries it to take the enemy engineer. The turn may go on, but
/// the tank behind takes the artillery all the same: the first step must not look like a free capture.
#[test]
fn a_step_of_a_turn_is_judged_with_the_answer_to_it() {
    let catalog = catalog();
    let variant = catalog.variant("commander-fog").expect("shipped");
    let state = from_fen(variant, "fi2c5n/11/11/11/11/6t4/6e4/11/11/6(EA)4/11/FIC7N");
    let moves = [mv("g3g6@artillery"), mv("g3g2")];
    let mut after = state.clone();
    after.apply(variant, &moves[0]).expect("legal");
    assert!(after.pending.is_some(), "the engineer may still move");
    let scores = score_moves(variant, &state, &moves, 1, Eval::Fog, Limits::nodes(50_000)).expect("enough nodes");
    let [takes, waits] = [scores[0].expect("legal"), scores[1].expect("legal")];
    assert_eq!(
        takes - waits,
        100 - 300 - 150,
        "an engineer for the artillery, and one piece of the army is left"
    );
}

#[test]
fn alphabeta_wins_by_sinking_the_last_ship() {
    let catalog = catalog();
    let variant = catalog.variant("commander-chess").expect("shipped");
    // The aircraft on g8 is there to be taken, but the ship is the last one.
    let state = from_fen(variant, "fi2c6/11/11/11/6f4/11/11/6T3n/8A2/11/11/FIC7N");
    for seed in 0..4 {
        let chosen = bot(seed, 5_000)
            .choose_move(variant, &view(variant, &state))
            .expect("a move");
        let mut after = state.clone();
        after.apply(variant, &chosen).expect("legal");
        assert!(after.outcome.is_some(), "seed {seed}: {chosen}");
    }
}

/// The enemy pieces the bot believes in, as `kind square`, sorted.
fn ghosts(variant: &Variant, belief: &Belief, keep: impl Fn(&Ghost) -> bool) -> Vec<String> {
    let mut out: Vec<String> = belief
        .ghosts()
        .iter()
        .filter(|ghost| keep(ghost))
        .map(|ghost| format!("{} {}", variant.kind(ghost.kind).id, ghost.square))
        .collect();
    out.sort();
    out
}

/// Random moves, White remembering what it sees: the ghosts in sight are what the view shows, stacks
/// piece by piece, there are never fewer of them than enemy pieces, and every guess is a board the
/// pieces of the variant may make. How many stacks it saw.
fn remembers_everything(variant: &Variant, seed: u64) -> usize {
    let mut stacks = 0;
    let mut belief = Belief::new();
    let mut rng = Rng::new(seed);
    let mut state = GameState::new(variant);
    // What a necromancer leaves behind in the fog, nobody can know of.
    let raised: Vec<_> = variant.kinds().iter().filter_map(|kind| kind.leaves).collect();
    while state.outcome.is_none() && state.ply < 160 {
        let moves = state.legal_moves(variant);
        let chosen = moves[rng.index(moves.len())].clone();
        if state.to_move == Color::White {
            let seen = view(variant, &state);
            belief.update(variant, &seen);
            let board = view_board(variant, &seen).expect("a view of this variant");
            let mut shown: Vec<String> = board
                .pieces()
                .filter(|(_, piece)| piece.color == Color::Black)
                .flat_map(|(square, piece)| {
                    stacks += usize::from(!piece.cargo.is_empty());
                    piece
                        .members()
                        .map(move |kind| format!("{} {square}", variant.kind(kind).id))
                        .collect::<Vec<_>>()
                })
                .collect();
            shown.sort();
            assert_eq!(
                ghosts(variant, &belief, |ghost| ghost.in_sight),
                shown,
                "{} {seed}, ply {}",
                variant.id,
                state.ply
            );
            let alive: usize = state
                .board
                .pieces()
                .filter(|(_, piece)| piece.color == Color::Black && !raised.contains(&piece.kind))
                .map(|(_, piece)| piece.members().count())
                .sum();
            assert!(
                belief.ghosts().len() >= alive,
                "{} {seed}, ply {}: a piece was forgotten",
                variant.id,
                state.ply
            );
            belief.chose(variant, &seen, &chosen);
            let sampler = belief.sampler(variant, &seen, &board);
            let guess = sampler.draw(variant, &mut rng);
            for (square, piece) in guess.pieces() {
                assert!(
                    variant.kind(piece.kind).enter[usize::from(guess.tile(square))],
                    "{} guessed on {square}",
                    variant.kind(piece.kind).id
                );
            }
        }
        state.apply(variant, &chosen).expect("legal");
    }
    stacks
}

#[test]
fn the_bot_remembers_every_piece_of_a_stack() {
    let catalog = catalog();
    let variant = catalog.variant("commander-fog").expect("shipped");
    let stacks: usize = (0..6).map(|seed| remembers_everything(variant, seed)).sum();
    assert!(stacks > 0, "no stack was ever seen");
}

/// Roadmap 40: among them pieces of other games that promote, swap, come back or turn into others.
#[test]
fn the_bot_remembers_guests_with_skills() {
    let catalog = catalog();
    let mut skilled = 0;
    for mode in ["custom+fog", "arcane+fog", "legion+fog", "eastern+fog"] {
        for seed in 0..4 {
            let variant = catalog
                .compose(mode, "commander", seed)
                .unwrap_or_else(|error| panic!("{mode} {seed}: {error}"));
            let board = variant.initial_board();
            skilled += board
                .pieces()
                .filter(|(_, piece)| variant.kind(piece.kind).own_ways)
                .count();
            remembers_everything(&variant, seed);
        }
    }
    assert!(skilled > 40, "only {skilled} pieces with skills");
}

#[test]
fn the_bot_looks_for_the_gun_that_shot_its_aircraft() {
    let catalog = catalog();
    let variant = catalog.variant("commander-fog").expect("shipped");
    // No black gun starts within reach of g7, where one on e7, out of sight, shoots it down.
    let mut state = from_fen(variant, "fi2c5n/11/11/11/11/4s6/11/11/6F4/11/11/FIC7N");
    let mut belief = Belief::new();
    belief.update(variant, &view(variant, &state));
    let chosen = mv("g4g8");
    belief.chose(variant, &view(variant, &state), &chosen);
    let event = state.apply(variant, &chosen).expect("legal");
    let fell = event.shot_down.expect("shot down");
    assert_eq!(fell, sq("g7"));
    state.apply(variant, &mv("e12d12")).expect("legal");
    belief.update(variant, &view(variant, &state));
    let guns: Vec<&Ghost> = belief
        .ghosts()
        .iter()
        .filter(|ghost| flak_covers(variant.kind(ghost.kind).flak, ghost.square, fell))
        .collect();
    assert!(
        !guns.is_empty(),
        "nothing explains it: {:?}",
        ghosts(variant, &belief, |_| true)
    );
}

#[test]
fn alphabeta_plays_for_points_on_the_last_turn() {
    let catalog = catalog();
    let variant = catalog.variant("commander-total").expect("shipped");
    // A tank to take on f7 and an infantry on d5: 10 points behind, only the tank wins the game.
    let board = from_fen(variant, "fi2c5n/11/11/11/11/5t5/11/3i1T5/11/11/11/FIC7N").board;
    let state = GameState::from_setup(
        variant,
        Setup {
            ply: variant.max_plies - 1,
            points: [10, 20],
            ..Setup::new(board, Color::White)
        },
    )
    .expect("a position");
    let seen = view(variant, &state);
    let rebuilt = Position::from_view(variant, &seen).expect("nothing is hidden").state;
    assert_eq!(rebuilt.points, [10, 20]);
    let mut even = state.clone();
    even.points = [0, 0];
    assert_ne!(position_key(variant, &state), position_key(variant, &even));
    for seed in 0..4 {
        let chosen = bot(seed, 2_000).choose_move(variant, &seen).expect("a move");
        let mut after = state.clone();
        after.apply(variant, &chosen).expect("legal");
        assert_eq!(
            after.outcome,
            Some(Outcome::Win {
                winner: Color::White,
                reason: WinReason::Points
            }),
            "seed {seed}: {chosen}"
        );
    }
}

/// In the last game of a match for points only the total counts (roadmap 30): taking the enemy
/// Commander is worth 200 points, and loses the match when the other side brought more than that.
#[test]
fn the_last_game_of_a_match_is_played_for_the_total() {
    let catalog = catalog();
    let variant = catalog.variant("commander-total").expect("shipped");
    let state = from_fen(variant, "fi8n/11/11/11/11/11/5c5/11/5T5/11/11/FIC7N");
    let take = mv("f4f6");
    assert!(state.legal_moves(variant).contains(&take));
    for (earlier, takes) in [(None, true), (Some([0, 100]), true), (Some([0, 500]), false)] {
        let mut seen = view(variant, &state);
        seen.earlier_points = earlier.map(|points: [u32; 2]| points.to_vec()).unwrap_or_default();
        for seed in 0..3 {
            let chosen = bot(seed, 4_000).choose_move(variant, &seen).expect("a move");
            assert_eq!(chosen == take, takes, "{earlier:?}, seed {seed}: {chosen}");
        }
    }
}

#[test]
fn every_bot_finishes_games_of_every_form() {
    let catalog = catalog();
    for id in [
        "commander-chess",
        "commander-fog",
        "commander-total",
        "commander-total-fog",
    ] {
        let variant = catalog.variant(id).expect("shipped");
        for (white, black) in [("alphabeta", "greedy"), ("random", "alphabeta")] {
            let mut brains = [
                create_level(white, 5, 1).expect("a bot"),
                create_level(black, 6, 1).expect("a bot"),
            ];
            let mut state = GameState::new(variant);
            while state.outcome.is_none() {
                let seen = view(variant, &state);
                let chosen = brains[state.to_move.index()]
                    .choose_move(variant, &seen)
                    .expect("a move");
                assert!(seen.legal_moves.contains(&chosen), "{id}: {chosen}");
                state
                    .apply(variant, &chosen)
                    .unwrap_or_else(|error| panic!("{id}: {chosen} was refused: {error}"));
            }
        }
    }
}

/// Roadmap 40: the same with skilled pieces of other games among the troops, in the light and in the
/// fog. The games are cut short: they are here for the moves the bots see and choose.
#[test]
fn bots_play_with_and_against_guests_with_skills() {
    let catalog = catalog();
    for (seed, mode) in [
        "custom",
        "arcane+uneven",
        "legion",
        "eastern",
        "custom+fog",
        "legion+fog",
    ]
    .into_iter()
    .enumerate()
    {
        let seed = seed as u64;
        let variant = catalog
            .compose(mode, "commander", seed)
            .unwrap_or_else(|error| panic!("{mode}: {error}"));
        let mut brains = [
            create_level("alphabeta", seed, 1).expect("a bot"),
            create_level("greedy", seed, 1).expect("a bot"),
        ];
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() && state.ply < 80 {
            let seen = view(&variant, &state);
            if !variant.fog {
                let rebuilt = Position::from_view(&variant, &seen).expect("nothing is hidden").state;
                assert_eq!(rebuilt.board, state.board, "{mode}, ply {}", state.ply);
                assert_eq!(
                    rebuilt.legal_moves(&variant),
                    seen.legal_moves,
                    "{mode}, ply {}",
                    state.ply
                );
            }
            let chosen = brains[state.to_move.index()]
                .choose_move(&variant, &seen)
                .expect("a move");
            assert!(seen.legal_moves.contains(&chosen), "{mode}: {chosen}");
            state
                .apply(&variant, &chosen)
                .unwrap_or_else(|error| panic!("{mode}: {chosen} was refused: {error}"));
        }
    }
}
