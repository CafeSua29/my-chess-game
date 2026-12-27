use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chess_brain::arena::{play_game, play_match};
use chess_brain::belief::SURE;
use chess_brain::fog::{self, Judge};
use chess_brain::mate::MateSolver;
use chess_brain::position::{Position, PositionError, position_key, view_board};
use chess_brain::search::{Limits, MATE, search};
use chess_brain::{AlphaBetaBrain, Brain, GreedyBrain, RandomBrain};
use chess_core::{Board, Color, GameState, Move, Piece, PlayerView, Rng, Square, Variant, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

fn play(variant: &Variant, moves: &[&str]) -> GameState {
    let mut state = GameState::new(variant);
    for text in moves {
        state.apply(variant, &mv(text)).unwrap();
    }
    state
}

/// A node-limited bot: same position, same move, on any machine.
fn bot(seed: u64, nodes: u64) -> AlphaBetaBrain {
    AlphaBetaBrain::with_limits(seed, Limits::nodes(nodes))
}

/// What the bot plays for the side to move in `fen` on the standard variant, with its search.
fn best_on(fen: &str, nodes: u64) -> (Move, i32) {
    let catalog = catalog();
    let variant = catalog.variant("standard").unwrap();
    let state = GameState::from_fen(variant, fen).unwrap();
    let view = view_for(variant, &state, state.to_move);
    let mut brain = bot(1, nodes);
    let chosen = brain.choose_move(variant, &view).unwrap();
    assert!(view.legal_moves.contains(&chosen));
    let score = brain.last_search().expect("an open position is searched").score;
    (chosen, score)
}

#[test]
fn a_view_without_fog_rebuilds_the_whole_position() {
    let catalog = catalog();
    let variant = catalog.variant("standard").unwrap();
    // White may castle short and take en passant on d6.
    let state = play(
        variant,
        &["e2e4", "a7a6", "g1f3", "a6a5", "f1e2", "h7h6", "e4e5", "d7d5"],
    );
    let truth: HashSet<Move> = state.legal_moves(variant).into_iter().collect();
    assert!(truth.contains(&mv("e1g1")));
    assert!(truth.contains(&mv("e5d6")));
    for perspective in [Color::White, Color::Black] {
        let view = view_for(variant, &state, perspective);
        let position = Position::from_view(variant, &view).unwrap();
        let rebuilt: HashSet<Move> = position.state.legal_moves(variant).into_iter().collect();
        assert_eq!(rebuilt, truth, "{perspective:?}");
        assert_eq!(
            position_key(variant, &position.state),
            position_key(variant, &state),
            "{perspective:?}"
        );
        assert_eq!(position.state.halfmove_clock, state.halfmove_clock);
        assert_eq!(position.state.ply, state.ply);
    }
}

#[test]
fn a_view_with_the_enemy_royal_in_the_fog_cannot_be_searched() {
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let state = GameState::new(variant);
    let view = view_for(variant, &state, Color::White);
    assert_eq!(
        Position::from_view(variant, &view).unwrap_err(),
        PositionError::NoRoyalInSight(Color::Black)
    );
    // The bot still plays, from guesses of the hidden board, and says it did not search the real one.
    let mut brain = bot(1, 5_000);
    let chosen = brain.choose_move(variant, &view).unwrap();
    assert!(view.legal_moves.contains(&chosen));
    assert!(brain.last_search().is_none());
    let fog = brain.last_fog().expect("the bot plays the fog from guesses");
    assert_eq!(fog.best, chosen);
    assert!(fog.guesses >= 1);
    assert_eq!(fog.scores.len(), view.legal_moves.len());
}

#[test]
fn alphabeta_mates_in_one() {
    let (chosen, score) = best_on("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", 20_000);
    assert_eq!(chosen, mv("a1a8"));
    assert_eq!(score, MATE - 1);
}

#[test]
fn alphabeta_mates_in_two() {
    // Two rooks: one cuts the king off on the seventh rank, the other mates on the eighth.
    let (chosen, score) = best_on("7k/8/8/8/8/8/R7/1R4K1 w - - 0 1", 50_000);
    assert_eq!(score, MATE - 3, "played {chosen}");
}

#[test]
fn alphabeta_sees_that_a_defended_rook_is_poisoned() {
    // Qxd8 is answered by Kxd8: a queen for a rook.
    let (chosen, _) = best_on("3rk3/8/8/8/8/8/8/3QK3 w - - 0 1", 20_000);
    assert_ne!(chosen, mv("d1d8"));
    // Undefended, the rook is simply taken.
    let (chosen, _) = best_on("4k3/8/8/8/8/8/8/r2QK3 w - - 0 1", 20_000);
    assert_eq!(chosen, mv("d1a1"));
}

#[test]
fn alphabeta_takes_the_king_when_capture_wins() {
    let catalog = catalog();
    let variant = catalog.variant("open").unwrap();
    // On `open` the king is taken, not mated: the queen on d1 reaches it through the open file.
    let state = GameState::from_fen(variant, "3k4/8/8/8/8/8/8/q2QK3 w - - 0 1").unwrap();
    let view = view_for(variant, &state, Color::White);
    let mut brain = bot(1, 20_000);
    assert_eq!(brain.choose_move(variant, &view), Some(mv("d1d8")));
    assert_eq!(brain.last_search().unwrap().score, MATE - 1);
}

#[test]
fn alphabeta_with_a_node_limit_is_reproducible() {
    let catalog = catalog();
    let variant = catalog.variant("standard").unwrap();
    let game = |seed: u64| {
        let mut white = bot(seed, 2_000);
        let mut black = RandomBrain::new(seed + 1);
        play_game(variant, &mut white, &mut black)
    };
    let first = game(3);
    assert!(first.outcome.is_some());
    assert_eq!(first, game(3));
    assert_ne!(first.history, game(4).history);
}

#[test]
fn alphabeta_beats_greedy() {
    let catalog = catalog();
    for id in ["open", "standard"] {
        let variant = catalog.variant(id).unwrap();
        let alphabeta = |seed: u64| -> Box<dyn Brain> { Box::new(bot(seed, 2_000)) };
        let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
        let result = play_match(variant, 10, 1, &alphabeta, &greedy, &mut |_| {});
        assert!(
            result.score_rate() >= 0.9,
            "{id}: alphabeta scored only {:.3}: {result:?}",
            result.score_rate()
        );
    }
}

#[test]
fn alphabeta_plays_legal_moves_in_the_fog() {
    let catalog = catalog();
    for id in ["fog", "fantasy-fog", "mythic-fog"] {
        let variant = catalog.variant(id).unwrap();
        let mut white = bot(5, 2_000);
        let mut black = RandomBrain::new(6);
        let record = play_game(variant, &mut white, &mut black);
        // A brain that returns an illegal move resigns: the game must end some other way.
        assert!(
            !matches!(
                record.outcome,
                Some(chess_core::Outcome::Win {
                    reason: chess_core::WinReason::Resignation,
                    ..
                })
            ),
            "{id}: {:?}",
            record.outcome
        );
    }
}

/// A chess position on 8x8 under fog, with `setup` as the starting position.
fn fog_position(setup: [&str; 8]) -> Variant {
    let def = chess_core::VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        width: 8,
        height: 8,
        pieces: ["pawn", "knight", "bishop", "rook", "queen", "king"]
            .map(String::from)
            .to_vec(),
        fog: true,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: setup.map(String::from).to_vec(),
        ..chess_core::VariantDef::default()
    };
    Variant::build(&def, catalog().pieces(), catalog().tiles()).unwrap()
}

#[test]
fn in_the_fog_alphabeta_sees_the_defenders_in_sight() {
    // The black king on h8 is out of sight, walled in by the knight on g8 and the pawns on g7 and
    // h7: no move reaches it. The queen may take the pawn on d6, but the pawn on c7, which the
    // bishop on a5 sees, would take her back; the bishop takes c7 for free.
    let variant = fog_position(["6nk", "2p3pp", "3p4", "B7", "8", "8", "8", "K2Q4"]);
    let state = GameState::new(&variant);
    let view = view_for(&variant, &state, Color::White);
    assert!(Position::from_view(&variant, &view).is_err());
    let mut greedy_took_d6 = false;
    for seed in 0..20 {
        let mut brain = bot(seed, 5_000);
        assert_eq!(brain.choose_move(&variant, &view), Some(mv("a5c7")), "seed {seed}");
        greedy_took_d6 |= GreedyBrain::new(seed).choose_move(&variant, &view) == Some(mv("d1d6"));
    }
    // Greedy sees two equal pawns and sometimes loses its queen.
    assert!(greedy_took_d6);
}

#[test]
fn in_the_fog_alphabeta_attacks_where_the_enemy_royal_must_be() {
    // The black king has not moved since the start, so it is still on h8, out of sight. Four moves
    // attack h8 from squares Black cannot see, which is worth more than the free pawn on c7.
    let variant = fog_position(["7k", "2p5", "3p4", "B7", "8", "8", "8", "K2Q4"]);
    let state = GameState::new(&variant);
    let view = view_for(&variant, &state, Color::White);
    assert!(Position::from_view(&variant, &view).is_err());
    let attacks = ["a5c3", "d1d4", "d1h1", "d1h5"].map(mv);
    for seed in 0..10 {
        let chosen = bot(seed, 5_000).choose_move(&variant, &view).unwrap();
        assert!(attacks.contains(&chosen), "seed {seed}: {chosen}");
    }
}

#[test]
fn alphabeta_in_the_fog_with_a_node_limit_is_reproducible() {
    // The guesses are searched on several threads and merged in the order they were drawn.
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let game = |seed: u64| {
        let mut white = bot(seed, 4_000);
        let mut black = GreedyBrain::new(seed + 1);
        play_game(variant, &mut white, &mut black)
    };
    let first = game(3);
    assert!(first.outcome.is_some());
    assert_eq!(first, game(3));
    assert_ne!(first.history, game(4).history);
}

#[test]
fn alphabeta_in_the_fog_only_knows_what_its_views_tell() {
    // Black answers 1. any with b6 or with g6: White sees neither square, so its views are the
    // same and the bot, fed the same views, plays the same moves.
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    for seed in 0..3 {
        let mut games = [GameState::new(variant), GameState::new(variant)];
        let mut bots = [bot(seed, 4_000), bot(seed, 4_000)];
        let mut played = Vec::new();
        for black in [["b7b6", "g7g6"], ["a7a6", "h7h6"]] {
            let views = games.each_ref().map(|game| view_for(variant, game, Color::White));
            assert_eq!(views[0], views[1], "seed {seed}");
            let first = bots[0].choose_move(variant, &views[0]).unwrap();
            let second = bots[1].choose_move(variant, &views[1]).unwrap();
            assert_eq!(first, second, "seed {seed} after {played:?}");
            assert_eq!(bots[0].last_fog(), bots[1].last_fog(), "seed {seed}");
            played.push(first.to_string());
            for (game, reply) in games.iter_mut().zip(black) {
                game.apply(variant, &first).unwrap();
                if game.outcome.is_none() {
                    game.apply(variant, &mv(reply)).unwrap();
                }
            }
        }
    }
}

/// A judge from outside that likes one move above all others, and keeps what it was shown. Without a
/// favourite it has failed.
struct Partial {
    favourite: Option<Move>,
    shown: Arc<Mutex<Vec<GameState>>>,
}

impl Judge for Partial {
    fn judge(&mut self, _variant: &Variant, guess: &GameState, moves: &[Move]) -> Option<Vec<Option<i32>>> {
        self.shown.lock().unwrap().push(guess.clone());
        let favourite = self.favourite.as_ref()?;
        // About the last move it has nothing to say.
        let last = moves.last()?;
        Some(
            moves
                .iter()
                .map(|mv| (mv != last).then_some(if mv == favourite { 1_500 } else { -1_500 }))
                .collect(),
        )
    }
}

/// A bot with such a judge for each guess it searches at a time.
fn judged_bot(seed: u64, favourite: Option<&str>) -> (AlphaBetaBrain, Arc<Mutex<Vec<GameState>>>) {
    let shown = Arc::new(Mutex::new(Vec::new()));
    let judges = (0..fog::threads())
        .map(|_| {
            Box::new(Partial {
                favourite: favourite.map(mv),
                shown: Arc::clone(&shown),
            }) as Box<dyn Judge>
        })
        .collect();
    (bot(seed, 20_000).with_judges(judges), shown)
}

/// Roadmap 41: an engine that knows nothing of fog may judge the guesses.
#[test]
fn a_judge_from_outside_has_its_say_on_every_guess() {
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let view = view_for(variant, &GameState::new(variant), Color::White);
    let mut alone = bot(5, 20_000);
    let own = alone.choose_move(variant, &view).unwrap();
    assert_ne!(own, mv("h2h3"));
    assert_eq!(alone.last_fog().unwrap().judged, 0);

    let (mut judged, shown) = judged_bot(5, Some("h2h3"));
    assert_eq!(judged.choose_move(variant, &view), Some(mv("h2h3")));
    let choice = judged.last_fog().unwrap();
    assert!(choice.guesses > 1 && choice.judged == choice.guesses, "{choice:?}");
    assert_eq!(shown.lock().unwrap().len(), choice.guesses);
    // The move it said nothing about keeps the score of the bot's own search.
    let slot = view.legal_moves.len() - 1;
    let of = |brain: &AlphaBetaBrain| {
        let last = &view.legal_moves[slot];
        let scores = &brain.last_fog().unwrap().scores;
        scores.iter().find(|(mv, _)| mv == last).unwrap().1
    };
    assert!(of(&alone).is_some());

    // A judge that has failed changes nothing.
    let (mut deserted, _) = judged_bot(5, None);
    assert_eq!(deserted.choose_move(variant, &view), Some(own));
    assert_eq!(deserted.last_fog(), alone.last_fog());
}

#[test]
fn a_judge_is_shown_guesses_and_never_the_game() {
    // As above, White cannot tell the two games apart: what its judges are shown is the same in both,
    // and agrees with what it sees.
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let boards = [["d2d4", "b7b6"], ["d2d4", "g7g6"]].map(|moves| {
        let state = play(variant, &moves);
        let view = view_for(variant, &state, Color::White);
        let (mut brain, shown) = judged_bot(8, Some("a2a3"));
        brain.choose_move(variant, &view).unwrap();
        let mut boards: Vec<String> = shown
            .lock()
            .unwrap()
            .iter()
            .map(|guess| {
                assert_eq!(view_for(variant, guess, Color::White).cells, view.cells);
                format!("{:?}", guess.board)
            })
            .collect();
        // The threads ask in any order.
        boards.sort();
        boards
    });
    assert!(boards[0].len() > 1);
    assert_eq!(boards[0], boards[1]);
}

#[test]
fn the_bot_believes_an_enemy_piece_stands_where_it_lost_a_piece() {
    // The knight on b5 is taken by the pawn from a6, out of White's sight: the view only says
    // that a white piece was lost on b5. The bot then believes a black pawn stands there.
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let mut state = GameState::new(variant);
    let mut brain = bot(1, 2_000);
    for black in ["a7a6", "a6b5"] {
        let view = view_for(variant, &state, Color::White);
        let wanted = if black == "a7a6" { mv("b1a3") } else { mv("a3b5") };
        assert!(view.legal_moves.contains(&wanted));
        // The bot's own choice is ignored: the moves are forced to reach the position.
        brain.choose_move(variant, &view);
        state.apply(variant, &wanted).unwrap();
        state.apply(variant, &mv(black)).unwrap();
    }
    let view = view_for(variant, &state, Color::White);
    assert_eq!(view.lost, vec![chess_core::Square::parse("b5").unwrap()]);
    assert!(matches!(view.cells[4 * 8 + 1], chess_core::ViewCell::Fog));
    brain.choose_move(variant, &view);
    let ghost = brain
        .belief()
        .ghosts()
        .iter()
        .find(|ghost| ghost.square == chess_core::Square::parse("b5").unwrap())
        .expect("an enemy piece is believed to stand on b5");
    assert_eq!(variant.kind(ghost.kind).id, "pawn");
    assert!(!ghost.in_sight);
}

#[test]
fn alphabeta_plays_a_turn_of_several_moves() {
    // The marauder reaches the king in three steps of one turn; the first step takes nothing.
    let catalog = catalog();
    let variant = catalog.variant("chaos-10").unwrap();
    let mut state = GameState::from_fen(variant, "10/10/10/10/10/10/k9/10/10/Z3K5 w - - 0 1").unwrap();
    let mut brain = bot(1, 20_000);
    let mut played = Vec::new();
    while state.outcome.is_none() && state.to_move == Color::White && played.len() < 3 {
        let view = view_for(variant, &state, Color::White);
        let chosen = brain.choose_move(variant, &view).unwrap();
        state.apply(variant, &chosen).unwrap();
        played.push(chosen.to_string());
    }
    // Three king steps from a1 to a4, each from where the last one ended (any way there will do).
    assert_eq!(played.len(), 3, "{played:?}");
    assert!(played[0].starts_with("a1") && played[2].ends_with("a4"), "{played:?}");
    assert!(played.windows(2).all(|pair| pair[0][2..] == pair[1][..2]), "{played:?}");
    assert!(matches!(
        state.outcome,
        Some(chess_core::Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
}

#[test]
fn a_turn_in_progress_is_part_of_the_position() {
    let catalog = catalog();
    let variant = catalog.variant("chaos-10").unwrap();
    let mut stepped = GameState::from_fen(variant, "9k/10/10/10/10/10/10/10/10/Z3K5 w - - 0 1").unwrap();
    stepped.apply(variant, &mv("a1a2")).unwrap();
    assert!(stepped.pending.is_some());
    // The same pieces with White to move, but at the start of a turn.
    let fresh = GameState::from_fen(variant, "9k/10/10/10/10/10/10/10/Z9/4K5 w - - 0 1").unwrap();
    assert_eq!(fresh.board, stepped.board);
    assert_ne!(position_key(variant, &fresh), position_key(variant, &stepped));
    // The rebuilt position keeps the turn in progress.
    let rebuilt = Position::from_view(variant, &view_for(variant, &stepped, Color::White)).unwrap();
    assert_eq!(rebuilt.state.pending, stepped.pending);
    assert_eq!(rebuilt.state.legal_moves(variant), stepped.legal_moves(variant));
}

#[test]
fn a_broken_rock_is_part_of_the_position() {
    let catalog = catalog();
    let variant = catalog.variant("dungeon-12").unwrap();
    let state = GameState::new(variant);
    let rock = state
        .board
        .squares()
        .find(|&square| state.board.tile(square) != 0)
        .expect("dungeon-12 has rocks");
    let mut broken = state.clone();
    broken.board.set_tile(rock, 0);
    assert_ne!(position_key(variant, &state), position_key(variant, &broken));
}

#[test]
fn a_move_stopped_by_a_basilisk_in_the_fog_is_not_tried_again() {
    // The basilisk slides from h8 to e5 out of White's sight and freezes the knight on d4. The
    // knight's capture of the queen on f3 is offered but does not happen; the view only says what
    // square stopped it. The bot then believes the basilisk stands there and plays something else.
    let catalog = catalog();
    let def = chess_core::VariantDef {
        id: "test".to_string(),
        name: "Test".to_string(),
        description: String::new(),
        width: 8,
        height: 8,
        pieces: ["king", "knight", "queen", "basilisk"].map(String::from).to_vec(),
        fog: true,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: ["k6s", "8", "8", "8", "3N4", "5q2", "8", "K7"]
            .map(String::from)
            .to_vec(),
        ..chess_core::VariantDef::default()
    };
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).unwrap();
    let square = |text: &str| chess_core::Square::parse(text).unwrap();
    let mut state = GameState::new(&variant);
    let mut brain = bot(1, 4_000);
    // The moves are forced to reach the position; the bot is told what it played.
    for (white, black) in [("a1b1", "h8e5"), ("d4f3", "a8b8")] {
        let view = view_for(&variant, &state, Color::White);
        assert!(view.legal_moves.contains(&mv(white)));
        brain.observe(&variant, &view, &mv(white));
        state.apply(&variant, &mv(white)).unwrap();
        state.apply(&variant, &mv(black)).unwrap();
    }
    let view = view_for(&variant, &state, Color::White);
    assert_eq!(
        view.collision,
        Some(chess_core::Collision {
            landed: square("d4"),
            blocker: square("e5")
        })
    );
    assert!(matches!(view.cells[4 * 8 + 4], chess_core::ViewCell::Fog));
    assert!(view.legal_moves.contains(&mv("d4f3")));
    let chosen = brain.choose_move(&variant, &view).unwrap();
    let ghost = brain
        .belief()
        .ghosts()
        .iter()
        .find(|ghost| ghost.square == square("e5"))
        .expect("an enemy piece is believed to stand on e5");
    assert_eq!(variant.kind(ghost.kind).id, "basilisk");
    assert_ne!(chosen, mv("d4f3"));
}

#[test]
fn a_move_stopped_by_a_warden_or_a_guardian_in_the_fog_is_not_tried_again() {
    // Roadmap 20. A warden walks next to the knight on d4 out of White's sight and paralyzes it;
    // a guardian walks next to the rook the queen goes for and guards it. Each time the bot
    // believes the piece that explains the stop stands there, and plays something else.
    let catalog = catalog();
    let cases = [
        (
            "warden",
            ["k7", "8", "5w2", "8", "3N4", "5q2", "8", "K7"],
            [("a1b1", "f6e5"), ("d4f3", "a8b8")],
            ("d4", "e5", "d4f3"),
        ),
        (
            "guardian",
            ["k7", "5w2", "8", "3r4", "8", "8", "8", "K2Q4"],
            [("a1b1", "f7e6"), ("d1d5", "a8b8")],
            ("d1", "e6", "d1d5"),
        ),
    ];
    for (id, setup, moves, (landed, blocker, stopped)) in cases {
        let def = chess_core::VariantDef {
            id: "test".to_string(),
            name: "Test".to_string(),
            description: String::new(),
            width: 8,
            height: 8,
            pieces: ["king", "knight", "queen", "rook", id].map(String::from).to_vec(),
            symbols: [(id.to_string(), "W".to_string())].into_iter().collect(),
            fog: true,
            win: "capture_royal".to_string(),
            max_plies: 300,
            setup: setup.map(String::from).to_vec(),
            ..chess_core::VariantDef::default()
        };
        let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).unwrap();
        let square = |text: &str| chess_core::Square::parse(text).unwrap();
        let mut state = GameState::new(&variant);
        let mut brain = bot(1, 4_000);
        for (white, black) in moves {
            let view = view_for(&variant, &state, Color::White);
            assert!(view.legal_moves.contains(&mv(white)), "{id}: {white}");
            brain.observe(&variant, &view, &mv(white));
            state.apply(&variant, &mv(white)).unwrap();
            state.apply(&variant, &mv(black)).unwrap();
        }
        let view = view_for(&variant, &state, Color::White);
        assert_eq!(
            view.collision,
            Some(chess_core::Collision {
                landed: square(landed),
                blocker: square(blocker)
            }),
            "{id}"
        );
        assert!(view.legal_moves.contains(&mv(stopped)), "{id}");
        let chosen = brain.choose_move(&variant, &view).unwrap();
        let ghost = brain
            .belief()
            .ghosts()
            .iter()
            .find(|ghost| ghost.square == square(blocker))
            .unwrap_or_else(|| panic!("{id}: an enemy piece is believed to stand on {blocker}"));
        assert_eq!(variant.kind(ghost.kind).id, id);
        assert_ne!(chosen, mv(stopped), "{id}");
    }
}

#[test]
fn in_the_fog_alphabeta_does_not_go_round_in_circles() {
    // A bot that already played a move from the same view many times (the game came back to what
    // it sees, as with pieces that come back after dying) plays something else; its other moves
    // score as they would for a bot that never saw this view.
    let catalog = catalog();
    let variant = catalog.variant("fog").unwrap();
    let view = view_for(variant, &GameState::new(variant), Color::White);
    let mut fresh = bot(5, 4_000);
    let first = fresh.choose_move(variant, &view).unwrap();
    let mut circling = bot(5, 4_000);
    for _ in 0..60 {
        circling.observe(variant, &view, &first);
    }
    let other = circling.choose_move(variant, &view).unwrap();
    assert_ne!(other, first);
    let scores = |brain: &AlphaBetaBrain| {
        brain
            .last_fog()
            .expect("the bot plays the fog from guesses")
            .scores
            .clone()
    };
    let (before, after) = (scores(&fresh), scores(&circling));
    assert_eq!(before.len(), after.len());
    for ((mv, score), (same, again)) in before.iter().zip(&after) {
        assert_eq!(mv, same);
        if *mv == first {
            assert!(again < score, "{mv}: {again:?} after {score:?}");
        } else {
            assert_eq!(again, score, "{mv}");
        }
    }
}

/// Roadmap 24: behind on material, a side is glad to repeat the position; but not by checking for
/// ever where that loses.
#[test]
fn the_search_does_not_save_itself_by_perpetual_check_in_shogi() {
    let catalog = catalog();
    let shogi = catalog.variant("shogi").unwrap();
    let mut lenient = shogi.clone();
    lenient.perpetual = None;
    let root = GameState::from_fen(shogi, "8k/9/9/2r6/3g5/9/9/7R1/K8[] w - - 0 1").unwrap();
    let mut checked = root.clone();
    checked.apply(shogi, &mv("h2i2")).unwrap();
    assert!(checked.in_check(shogi));
    // The position after the check has been there before.
    let seen = [position_key(shogi, &checked)];
    let moves = [mv("h2i2"), mv("a1b1")];
    let best = |variant: &Variant| search(variant, &root, &moves, &seen, Limits::nodes(3_000)).best;
    assert_eq!(best(&lenient), Some(mv("h2i2")), "a draw is better than being behind");
    assert_eq!(best(shogi), Some(mv("a1b1")));
}

/// Roadmap 32: with three players in the fog the bot counts what each move leaves to be taken.
#[test]
fn among_three_in_the_fog_alphabeta_does_not_give_its_chariot_away() {
    let catalog = catalog();
    let variant = catalog.variant("three-kingdoms-fog").unwrap();
    let mut board = Board::empty(variant.width, variant.height);
    board.set_tiles(variant.tiles_at(0));
    // The soldier on c4, which the horse sees, guards the one on c3; those on a1 and c4 are free.
    for (square, color, kind) in [
        ("e1", Color::White, "kingdom_general"),
        ("e2", Color::White, "soldier"),
        ("a3", Color::White, "chariot"),
        ("c3", Color::Black, "soldier"),
        ("a1", Color::Black, "soldier"),
        ("c4", Color::Black, "soldier"),
        ("d2", Color::White, "horse"),
        ("e6", Color::Black, "kingdom_general"),
        ("e11", Color::Red, "kingdom_general"),
    ] {
        let kind = variant.kind_by_id(kind).expect("a piece of the variant");
        let piece = Piece {
            moved: true,
            ..Piece::new(color, kind)
        };
        board.set(square.parse().unwrap(), Some(piece));
    }
    let state = GameState::from_board(variant, board, Color::White, None, 0, 0, None).unwrap();
    let view = view_for(variant, &state, Color::White);
    let mut greedy_gave_it = false;
    for seed in 0..20 {
        let chosen = bot(seed, 5_000).choose_move(variant, &view);
        assert!(
            chosen == Some(mv("a3a1")) || chosen == Some(mv("d2c4")),
            "seed {seed}: {chosen:?}"
        );
        greedy_gave_it |= GreedyBrain::new(seed).choose_move(variant, &view) == Some(mv("a3c3"));
    }
    assert!(greedy_gave_it);
}

/// Roadmap 35: where pieces are dropped, a bot that thinks by the clock first looks for a win by
/// checks alone, deeper than its search gets.
#[test]
fn by_the_clock_alphabeta_finds_a_mate_by_checks_and_drops() {
    let catalog = catalog();
    let variant = catalog.variant("shogi").unwrap();
    let mut mates = 0;
    for puzzle in catalog.puzzles().iter().filter(|puzzle| puzzle.variant == "shogi") {
        let turns = puzzle.mate;
        let state = GameState::from_fen(variant, &puzzle.fen).expect("a position");
        let by_checks = MateSolver::new(variant, 20_000).checks_only().distance(&state, turns);
        if turns < 2 || by_checks != Ok(Some(turns)) {
            continue;
        }
        // The time is generous so that a busy machine does not matter: the mate is found long before.
        let mut brain = AlphaBetaBrain::with_limits(1, Limits::time(Duration::from_secs(60)));
        let view = view_for(variant, &state, state.to_move);
        assert_eq!(
            brain.choose_move(variant, &view).as_ref(),
            puzzle.moves.first(),
            "{}",
            puzzle.id
        );
        let search = brain.last_search().expect("the position is in full view");
        assert_eq!(
            search.score,
            MATE - i32::try_from(2 * turns - 1).unwrap(),
            "{}",
            puzzle.id
        );
        assert_eq!(brain.chance(), Some(100));
        mates += 1;
        if mates == 6 {
            break;
        }
    }
    assert!(mates >= 3, "only {mates} puzzles are won by checks alone");
}

/// Roadmap 35: how likely the bot thinks it wins, which goes with a hint. Nobody is winning when the
/// game begins; a queen up without fog, the bot is.
/// The chance that the enemy piece last seen on `square` lies in ambush there, as the bot judges it.
fn lurks(brain: &AlphaBetaBrain, square: &str) -> u32 {
    let square = Square::parse(square).unwrap();
    let ghost = brain.belief().ghosts().iter().find(|ghost| ghost.square == square);
    ghost.map_or(0, |ghost| ghost.lurks)
}

/// Roadmap 39: in a game without fog a piece that vanishes on the enemy's turn went into ambush. The
/// bot keeps it on its square, thinks ahead with it there, and does not walk into it.
#[test]
fn a_piece_that_vanishes_in_the_open_lies_in_ambush() {
    let catalog = catalog();
    let variant = catalog.compose("classic+ambush", "square-8", 1).unwrap();
    assert!(!variant.fog && variant.ambush.is_some());
    // Black's bishop on b4 covers the pawn on d6; then it hides.
    let mut state = GameState::from_fen(&variant, "4k3/8/3p4/8/1b6/8/8/3Q1K2 w - - 0 1").unwrap();
    let mut brain = bot(1, 20_000);
    let watch = |state: &GameState| view_for(&variant, state, Color::White);
    let quiet = mv("f1g1");
    let before = state.clone();
    brain.observe(&variant, &watch(&state), &quiet);
    state.apply(&variant, &quiet).unwrap();
    state.apply(&variant, &mv("b4b4*ambush")).unwrap();
    let view = watch(&state);
    assert!(view.opponent_last_move.is_none());
    let free = brain_without_memory(&variant, &view);
    assert_eq!(free, mv("d1d6"), "without a memory the pawn looks free");
    let chosen = brain.choose_move(&variant, &view).unwrap();
    assert_eq!(lurks(&brain, "b4"), SURE, "{:?}", brain.belief().ghosts());
    assert_ne!(chosen, mv("d1d6"), "the bishop would take the queen");
    // Nor does a hint name that capture beside the best move.
    let mut adviser = bot(1, 20_000);
    adviser.observe(&variant, &watch(&before), &quiet);
    let ranked = adviser.ranked(&variant, &view, 2);
    assert!(ranked.iter().all(|(named, _)| *named != mv("d1d6")), "{ranked:?}");

    // The bishop moves on in ambush, which nobody sees: it is no longer sure to be there, and it is the
    // only one that can have moved.
    let quiet = mv("g1h1");
    let mut brain = bot(1, 20_000);
    let mut state = GameState::from_fen(&variant, "4k3/8/3p4/8/1b6/8/8/3Q1K2 w - - 0 1").unwrap();
    for (ours, theirs) in [("f1g1", "b4b4*ambush"), ("g1h1", "b4a5")] {
        brain.observe(&variant, &watch(&state), &mv(ours));
        state.apply(&variant, &mv(ours)).unwrap();
        state.apply(&variant, &mv(theirs)).unwrap();
    }
    assert!(state.legal_moves(&variant).iter().any(|legal| legal.from == quiet.to));
    let view = watch(&state);
    brain.observe(&variant, &view, &mv("h1g1"));
    let ghost = brain
        .belief()
        .ghosts()
        .iter()
        .find(|ghost| ghost.square == Square::parse("b4").unwrap())
        .unwrap();
    assert_eq!((ghost.lurks, ghost.stirs), (SURE, 1));
    let empty = brain
        .belief()
        .with_lurkers(&variant, &view, view_board(&variant, &view).unwrap());
    assert!(
        empty.get(Square::parse("b4").unwrap()).is_none(),
        "it has gone somewhere else"
    );
}

/// What a bot that saw nothing before plays in `view`.
fn brain_without_memory(variant: &Variant, view: &PlayerView) -> Move {
    let position = Position::from_view(variant, view).unwrap();
    search(variant, &position.state, &view.legal_moves, &[], Limits::nodes(20_000))
        .best
        .unwrap()
}

/// In the fog a piece that vanishes may have gone out of sight as well: the bot keeps both in mind, and
/// some of its guesses leave the piece where it was, in ambush. A square the bot's own pieces watch
/// closely, or walk over, holds nobody.
#[test]
fn a_piece_that_vanishes_in_the_fog_may_lie_in_ambush() {
    let catalog = catalog();
    let variant = catalog.variant("ambush-fog").unwrap();
    // White's rook sees Black's knight on e5, five squares up the file.
    let mut state = GameState::from_fen(variant, "7k/pp6/8/4n3/8/8/8/K3R3 w - - 0 1").unwrap();
    let watch = |state: &GameState| view_for(variant, state, Color::White);
    let mut brain = bot(1, 20_000);
    let quiet = mv("a1a2");
    brain.observe(variant, &watch(&state), &quiet);
    state.apply(variant, &quiet).unwrap();
    state.apply(variant, &mv("e5e5*ambush")).unwrap();
    let view = watch(&state);
    let quiet = mv("a2a1");
    brain.observe(variant, &view, &quiet);
    let chance = lurks(&brain, "e5");
    assert!((50..SURE).contains(&chance), "{chance}");
    let board = view_board(variant, &view).unwrap();
    let sampler = brain.belief().sampler(variant, &view, &board);
    let mut rng = Rng::new(5);
    let e5 = Square::parse("e5").unwrap();
    let guesses: Vec<Board> = (0..400).map(|_| sampler.draw(variant, &mut rng)).collect();
    let there = guesses.iter().filter_map(|guess| guess.get(e5)).collect::<Vec<_>>();
    assert!(there.iter().all(|piece| piece.hidden && piece.color == Color::Black));
    let expected = usize::try_from(chance).unwrap() * 400 / 1_000;
    assert!(
        there.len().abs_diff(expected) < 60,
        "{} of 400 at {chance}",
        there.len()
    );
    // Every guess still has the knight once.
    let knight = variant.kind_by_id("knight").unwrap();
    for guess in &guesses {
        let knights = guess.pieces().filter(|(_, piece)| piece.kind == knight).count();
        assert_eq!(knights, 1);
    }
    // The rook goes up to e4, next to it, and would see it there: it is seen, not guessed at.
    state.apply(variant, &quiet).unwrap();
    state.apply(variant, &mv("h8h7")).unwrap();
    let up = mv("e1e4");
    brain.observe(variant, &watch(&state), &up);
    state.apply(variant, &up).unwrap();
    state.apply(variant, &mv("h7h8")).unwrap();
    brain.observe(variant, &watch(&state), &mv("a1a2"));
    let seen = brain.belief().ghosts().iter().find(|ghost| ghost.square == e5).unwrap();
    assert!(seen.in_sight && seen.lurks == 0, "{seen:?}");
}

/// Roadmap 39: a hint names a few moves, the best first, each with its chance; what it says comes
/// from the view alone, so what the fog hides changes nothing.
#[test]
fn a_few_moves_are_ranked_from_the_view_alone() {
    let catalog = catalog();
    for id in ["open", "fog", "ambush-fog", "standard"] {
        let variant = catalog.variant(id).unwrap();
        let view = view_for(variant, &GameState::new(variant), Color::White);
        let ranked = bot(3, 20_000).ranked(variant, &view, 2);
        assert_eq!(ranked.len(), 3, "{id}: {ranked:?}");
        let best = bot(3, 20_000).choose_move(variant, &view);
        assert_eq!(
            Some(&ranked[0].0),
            best.as_ref(),
            "{id}: the move the bot plays comes first"
        );
        for (index, (mv, chance)) in ranked.iter().enumerate() {
            assert!(view.legal_moves.contains(mv), "{id}: {mv}");
            assert!(ranked[..index].iter().all(|(other, _)| other != mv), "{id}: {mv} twice");
            let (chance, top) = (chance.expect("a chance"), ranked[0].1.expect("a chance"));
            assert!(chance + 20 >= top, "{id}: {mv} at {chance}% beside {top}%");
        }
        // The best of the guesses comes first; on an open board the others are searched for less time.
        if variant.fog {
            assert!(ranked.windows(2).all(|pair| pair[0].1 >= pair[1].1), "{id}: {ranked:?}");
        }
    }
    // The enemy army hides behind the fog in another order: White is told the same.
    let fog = catalog.variant("fog").unwrap();
    let told = |fen: &str| {
        let state = GameState::from_fen(fog, fen).unwrap();
        bot(5, 20_000).ranked(fog, &view_for(fog, &state, Color::White), 2)
    };
    assert_eq!(
        told("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
        told("bbrnnqkr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQ - 0 1")
    );
    // A single good move stands alone: the others lose a queen for nothing.
    let standard = catalog.variant("standard").unwrap();
    let state = GameState::from_fen(standard, "4k3/8/8/3q4/8/8/8/3QK3 w - - 0 1").unwrap();
    let ranked = bot(3, 20_000).ranked(standard, &view_for(standard, &state, Color::White), 2);
    assert_eq!(ranked[0].0.to_string(), "d1d5");
    assert_eq!(ranked.len(), 1, "{ranked:?}");
}

#[test]
fn the_chance_to_win_starts_out_even() {
    let catalog = catalog();
    for id in ["open", "fog", "chaos-10", "standard"] {
        let variant = catalog.variant(id).unwrap();
        let state = GameState::new(variant);
        let mut brain = bot(3, 20_000);
        assert_eq!(brain.chance(), None, "{id}: nothing was thought about yet");
        brain.choose_move(variant, &view_for(variant, &state, Color::White));
        let chance = brain.chance().expect("the bot thought ahead");
        assert!((25..=75).contains(&chance), "{id}: {chance}%");
    }
    let standard = catalog.variant("standard").unwrap();
    for (fen, winning) in [
        ("4k3/pppp4/8/8/8/8/PPPP4/3QK3 w - - 0 1", true),
        ("3qk3/pppp4/8/8/8/8/PPPP4/4K3 w - - 0 1", false),
    ] {
        let state = GameState::from_fen(standard, fen).unwrap();
        let mut brain = bot(3, 20_000);
        brain.choose_move(standard, &view_for(standard, &state, Color::White));
        let chance = brain.chance().expect("the bot thought ahead");
        assert!(if winning { chance > 80 } else { chance < 20 }, "{fen}: {chance}%");
    }
}
