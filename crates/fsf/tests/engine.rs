//! Fairy-Stockfish against the core: the same legal moves in random positions, and whole games.
//!
//! These tests need the engine binary (`npm run setup` downloads it to `engines/`). Without it
//! they pass with a message, unless `FOG_CHESS_FSF_REQUIRED` is set, as `npm run check` does.

mod common;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use chess_brain::arena::play_game;
use chess_brain::{Brain, Call, GreedyBrain, RandomBrain};
use chess_core::movegen::is_attacked;
use chess_core::{Color, GameState, Move, Outcome, Piece, Rng, Square, Variant, view_for};
use chess_fsf::{
    Budget, Engine, FsfBrain, FsfSetup, Score, Session, before_the_pass, can_take_royal, find_move, fsf_variant,
    uci_move, view_fen,
};
use common::{SUPPORTED, catalog, coverage_variants};

/// Random positions compared in total; the roadmap asks for at least 1000.
const POSITIONS: usize = 1000;

fn binary() -> Option<PathBuf> {
    match chess_fsf::find_binary() {
        Some(path) => Some(path),
        None if env::var_os("FOG_CHESS_FSF_REQUIRED").is_some() => {
            panic!("FOG_CHESS_FSF_REQUIRED is set but Fairy-Stockfish was not found in engines/fairy-stockfish/")
        }
        None => {
            eprintln!("skipped: Fairy-Stockfish not found (npm run setup downloads it to engines/fairy-stockfish/)");
            None
        }
    }
}

fn work_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fsf");
    fs::create_dir_all(&dir).expect("create the test work directory");
    dir
}

/// Every variant the tests hand to the engine: the supported catalog ones and the coverage ones.
fn variants() -> Vec<Variant> {
    let catalog = catalog();
    let mut variants: Vec<Variant> = SUPPORTED
        .iter()
        .map(|id| catalog.variant(id).expect("catalog variant").clone())
        .collect();
    variants.extend(coverage_variants(&catalog));
    variants
}

/// Writes all sections into one file in the work directory and returns its name.
fn write_ini(variants: &[Variant], name: &str) -> String {
    let mut text = String::new();
    for variant in variants {
        let fsf = fsf_variant(variant).expect("translates");
        if !fsf.builtin {
            text.push_str(&fsf.ini);
            text.push('\n');
        }
    }
    fs::write(work_dir().join(name), text).expect("write the variant file");
    name.to_string()
}

#[test]
fn the_engine_accepts_every_section() {
    let Some(binary) = binary() else { return };
    let file = write_ini(&variants(), "fsf-check.ini");
    let mut child = Command::new(&binary)
        .current_dir(work_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the engine");
    writeln!(child.stdin.take().expect("stdin"), "check {file}\nquit").expect("send commands");
    let output = child.wait_with_output().expect("engine output");
    let errors = String::from_utf8_lossy(&output.stderr);
    let complaints: Vec<&str> = errors
        .lines()
        .filter(|line| !line.starts_with("Parsing variant") && !line.trim().is_empty())
        .collect();
    assert!(complaints.is_empty(), "{complaints:#?}");
    let parsed = errors
        .lines()
        .filter(|line| line.starts_with("Parsing variant"))
        .count();
    let written = variants()
        .iter()
        .filter(|variant| !fsf_variant(variant).expect("translates").builtin)
        .count();
    assert_eq!(parsed, written, "{errors}");
}

/// Where two teams play: whether the opponent at the same table may take the king after `mv`, or could
/// have on its way when it castles.
fn gives_the_king(variant: &Variant, state: &GameState, mv: &Move) -> bool {
    let me = state.to_move;
    let mut after = state.clone();
    after.apply(variant, mv).expect("a legal move applies");
    let rival = variant.rival(me).expect("two teams");
    let mover = state.board.get(mv.from).filter(|_| !mv.is_drop());
    if mover.is_some_and(|piece| variant.kind(piece.kind).royal) && mv.from.file.abs_diff(mv.to.file) == 2 {
        let passed = Square::new((mv.from.file + mv.to.file) / 2, mv.from.rank);
        if [mv.from, passed]
            .into_iter()
            .any(|square| is_attacked(variant, &state.board, square, rival))
        {
            return true;
        }
    }
    let king = |(_, piece): &(Square, Piece)| piece.color == me && variant.kind(piece.kind).royal;
    let (square, _) = after.board.pieces().find(king).expect("a king");
    is_attacked(variant, &after.board, square, rival)
}

/// Plays random games in `variant` and compares the legal moves at every position. Returns how
/// many positions were compared.
fn compare_random_games(engine: &mut Engine, variant: &Variant, seed: u64, positions: usize) -> usize {
    let fsf = fsf_variant(variant).expect("translates");
    engine.select_variant(&fsf.name).expect("select the variant");
    let mut rng = Rng::new(seed);
    let mut compared = 0;
    let mut pawn_drop_mates = 0;
    while compared < positions {
        let mut state = GameState::new(variant);
        while state.outcome.is_none() && compared < positions {
            let view = view_for(variant, &state, state.to_move);
            // How the pieces stand before the game (janggi) is chosen, not played.
            if view.arranging {
                let mv = view.legal_moves[rng.index(view.legal_moves.len())].clone();
                state.apply(variant, &mv).expect("a lineup applies");
                continue;
            }
            let fen = view_fen(&fsf, variant, &view).expect("fen");
            let mut ours: BTreeSet<String> = view
                .legal_moves
                .iter()
                .map(|mv| uci_move(&fsf, variant, &view, mv).expect("uci"))
                .collect();
            assert_eq!(
                ours.len(),
                view.legal_moves.len(),
                "{}: two moves share a UCI name at {fen}",
                variant.id
            );
            let mut theirs: BTreeSet<String> = engine.legal_moves(&fen).expect("perft").into_iter().collect();
            // Mating with a dropped shogi pawn is a move for the engine, scored as a loss, and no
            // move at all for the core. Nothing else may differ.
            if variant
                .drops
                .as_ref()
                .is_some_and(|drops| drops.no_mate.contains(&true))
            {
                let extra: Vec<String> = theirs.difference(&ours).cloned().collect();
                for uci in extra {
                    if uci.starts_with("P@") && engine.legal_moves_after(&fen, &uci).expect("perft").is_empty() {
                        theirs.remove(&uci);
                        pawn_drop_mates += 1;
                    }
                }
            }
            // The core lets a king be taken, the engine goes by check: it leaves out the moves after which
            // the king may be taken, and knows no position where one can be at once.
            if variant.teams {
                if can_take_royal(variant, &state) {
                    ours.clone_from(&theirs);
                } else {
                    ours.retain(|uci| {
                        let mv = find_move(&fsf, variant, &view, uci).expect("one of ours");
                        !gives_the_king(variant, &state, &mv)
                    });
                }
            }
            if ours != theirs {
                let only_ours: Vec<&String> = ours.difference(&theirs).collect();
                let only_theirs: Vec<&String> = theirs.difference(&ours).collect();
                panic!(
                    "{} at {fen}:\n  only the core: {only_ours:?}\n  only Fairy-Stockfish: {only_theirs:?}",
                    variant.id
                );
            }
            compared += 1;
            let mv = view.legal_moves[rng.index(view.legal_moves.len())].clone();
            state.apply(variant, &mv).expect("a legal move applies");
        }
    }
    if pawn_drop_mates > 0 {
        eprintln!("{}: {pawn_drop_mates} mates by a dropped pawn left out", variant.id);
    }
    compared
}

#[test]
fn the_engine_and_the_core_agree_on_legal_moves() {
    let Some(binary) = binary() else { return };
    let variants = variants();
    let file = write_ini(&variants, "fsf-moves.ini");
    let mut engine = Engine::start(&binary, &work_dir()).expect("start the engine");
    engine.load_variants(&file).expect("load the variants");
    // The catalog variants get more positions: promotions, castling and checks happen there.
    let mut compared = 0;
    for (index, variant) in variants.iter().enumerate() {
        let share = if SUPPORTED.contains(&variant.id.as_str()) {
            300
        } else {
            120
        };
        compared += compare_random_games(&mut engine, variant, 0xF5F0 + index as u64, share);
    }
    eprintln!("compared {compared} positions in {} variants", variants.len());
    assert!(compared >= POSITIONS, "only {compared} positions");
}

/// Roadmap 32: the shuffled back rank castles as in Chess960, for the engine too.
#[test]
fn chess960_castling_is_the_same_for_the_engine() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let setup = FsfSetup {
        binary: binary.clone(),
        work_dir: work_dir(),
    };
    let mut castled = 0;
    for seed in 0..12 {
        let variant = catalog.compose("shuffle", "square-8", seed).expect("the mode composes");
        assert!(variant.fischer_castling);
        let file = write_ini(std::slice::from_ref(&variant), "fsf-960.ini");
        let mut engine = Engine::start(&binary, &work_dir()).expect("start the engine");
        engine.set_option("UCI_Chess960", "true").expect("the option");
        engine.load_variants(&file).expect("load the variant");
        compare_random_games(&mut engine, &variant, seed, 120);
    }
    // Published positions, in the variant an imported game is played in.
    let chess960 = catalog
        .variant("standard")
        .and_then(|variant| variant.clone().with_fischer_castling())
        .expect("chess castles");
    let mut session = Session::start(&setup, &chess960).expect("the engine starts");
    for fen in [
        "bqnb1rkr/pp3ppp/3ppn2/2p5/5P2/P2P4/NPP1P1PP/BQ1BNRKR w HFhf - 2 9",
        "4k3/8/8/8/8/8/8/1R4KR w HB - 0 1",
        "4k3/8/8/8/8/8/8/RK6 w A - 0 1",
        "rk5r/pppppppp/8/8/8/8/PPPPPPPP/RK5R b KQkq - 0 1",
        "4k3/8/8/8/8/8/8/rR1K4 w B - 0 1",
    ] {
        let state = GameState::from_fen(&chess960, fen).expect("valid");
        let view = view_for(&chess960, &state, state.to_move);
        let written = view_fen(session.variant(), &chess960, &view).expect("fen");
        let mut ours: Vec<String> = view
            .legal_moves
            .iter()
            .map(|mv| uci_move(session.variant(), &chess960, &view, mv).expect("uci"))
            .collect();
        let mut theirs = session.engine().legal_moves(&written).expect("perft");
        ours.sort();
        theirs.sort();
        assert_eq!(ours, theirs, "{fen}");
        castled += view
            .legal_moves
            .iter()
            .filter(|mv| state.board.get(mv.to).is_some_and(|piece| piece.color == state.to_move))
            .count();
    }
    assert!(castled >= 5, "only {castled} castling moves among them");
}

#[test]
fn the_fsf_brain_plays_whole_games() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    // Janggi also has the lineups, which the fallback chooses, and the points; antichess and
    // extinction end on the pieces left.
    for id in [
        "standard",
        "xiangqi",
        "shogi-lite",
        "crazyhouse",
        "shogi",
        "hill",
        "janggi",
        "antichess",
        "extinction",
    ] {
        let variant = catalog.variant(id).expect("catalog variant");
        let mut fsf = FsfBrain::with_budget(setup.clone(), 1, Budget::Nodes(2_000));
        fsf.prepare(variant).expect("the engine starts");
        let mut random = RandomBrain::new(2);
        let state = play_game(variant, &mut fsf, &mut random);
        assert!(state.outcome.is_some(), "{id}: the game ended");
        assert_eq!(fsf.id(), "fsf");
        assert!(!fsf.fell_back(), "{id}: the engine played every move");
        match state.outcome {
            Some(Outcome::Win { winner, .. }) => assert_eq!(winner, Color::White, "{id}"),
            other => panic!("{id}: {other:?}"),
        }
    }
}

/// Roadmap 48: in bughouse the engine plays the table of whoever it sits for, on either side of either.
#[test]
fn the_engine_plays_both_tables_of_bughouse() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    let variant = catalog.variant("bughouse").expect("catalog variant");
    for team in [Color::White, Color::Black] {
        let engine = |seed: u64| FsfBrain::with_budget(setup.clone(), seed, Budget::Nodes(2_000));
        let mut engines = [engine(1), engine(2)];
        let mut others = [RandomBrain::new(3), RandomBrain::new(4)];
        let mut state = GameState::new(variant);
        while state.outcome.is_none() {
            let mover = state.to_move;
            let view = view_for(variant, &state, mover);
            let seat = usize::from(variant.table(mover));
            let mv = if variant.same_side(mover, team) {
                engines[seat].choose_move(variant, &view)
            } else {
                others[seat].choose_move(variant, &view)
            };
            state.apply(variant, &mv.expect("a move")).expect("legal");
        }
        let won = matches!(state.outcome, Some(Outcome::Win { winner, .. }) if variant.same_side(winner, team));
        assert!(won, "{team}: {:?}", state.outcome);
        assert!(engines.iter().all(|engine| !engine.fell_back()), "{team}");
    }

    let position = |fen: &str| GameState::from_fen(variant, fen).unwrap_or_else(|error| panic!("{fen}: {error}"));
    let mut fsf = FsfBrain::with_budget(setup, 1, Budget::Nodes(20_000));
    let mut choose = |fen: &str, wants: &[&str], keep: &[&str]| {
        let state = position(fen);
        let ids = |list: &[&str]| list.iter().map(|id| id.to_string()).collect();
        fsf.hear(&Call {
            wants: ids(wants),
            keep: ids(keep),
        });
        let mv = fsf.choose_move(variant, &view_for(variant, &state, state.to_move));
        assert!(!fsf.fell_back(), "{fen}");
        mv.expect("a move").to_string()
    };
    let elsewhere = "7k/8/8/8/8/8/8/7K[]";
    // It takes a king, which it knows no move for; at the other table that is the king of Black.
    let open = "4k3/8/8/8/8/8/8/K3R3[]";
    assert_eq!(choose(&format!("{open}|{elsewhere} w -|- -|- 0 1"), &[], &[]), "e1e8");
    assert_eq!(choose(&format!("{elsewhere}|{open} r -|- -|- 0 1"), &[], &[]), "o1o8");
    // Mated, it still plays on: only a king that is taken loses.
    let mated = "R5k1/5ppp/8/8/8/8/8/6K1[]";
    choose(&format!("{mated}|{elsewhere} u -|- -|- 0 1"), &[], &[]);
    // It hears its partner, who needs a knight or a bishop, or needs its knight not to be lost.
    let two = "kr6/pp1n1ppp/2p5/8/3R3b/2P5/PP3PPP/1KR5[]";
    for (wanted, mv) in [("knight", "d4d7"), ("bishop", "d4h4")] {
        assert_eq!(choose(&format!("{two}|{elsewhere} w -|- -|- 0 1"), &[wanted], &[]), mv);
    }
    let trade = "6k1/5r2/8/4N3/8/8/5PPP/6K1[]";
    let trade = format!("{trade}|{elsewhere} w -|- -|- 0 1");
    assert_eq!(choose(&trade, &[], &[]), "e5f7");
    assert_ne!(choose(&trade, &[], &["knight"]), "e5f7");
}

/// The engine plays to the rules beside checkmate: it walks to the hill, gives the last check, and
/// mates by a drop.
#[test]
fn the_engine_wins_by_the_goal_the_last_check_and_a_drop() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    for (id, fen, checks) in [
        // The king steps onto the hill.
        ("hill", "7k/6pp/8/8/8/3K4/8/8 w - - 0 1", [0, 0]),
        // Two checks given: any further check wins.
        ("three-check", "7k/8/8/8/8/8/8/K2Q4 w - - 0 1", [2, 0]),
        // Back rank: only a drop mates at once.
        ("crazyhouse", "6k1/5ppp/8/8/8/8/5PPP/6K1[R] w - - 0 1", [0, 0]),
    ] {
        let variant = catalog.variant(id).expect("catalog variant");
        let mut state = GameState::from_fen(variant, fen).unwrap_or_else(|error| panic!("{id}: {error}"));
        state.checks = checks;
        let mut fsf = FsfBrain::with_budget(setup.clone(), 1, Budget::Nodes(5_000));
        fsf.prepare(variant).unwrap_or_else(|error| panic!("{id}: {error}"));
        let view = view_for(variant, &state, state.to_move);
        let mv = fsf.choose_move(variant, &view).expect("a move");
        assert!(!fsf.fell_back(), "{id}: the engine chose the move");
        state.apply(variant, &mv).expect("legal");
        assert!(
            matches!(
                state.outcome,
                Some(Outcome::Win {
                    winner: Color::White,
                    ..
                })
            ),
            "{id}: {mv} does not win: {:?}",
            state.outcome
        );
    }
}

/// Roadmap 24: a side that forces the repetition by giving check or chasing a piece loses. The engine
/// never sees the game, only the position, so the brain keeps from playing the same move for ever.
#[test]
fn the_brain_does_not_repeat_itself_into_a_perpetual_loss() {
    let Some(binary) = binary() else { return };
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    let catalog = catalog();
    for (id, times) in [("xiangqi", 1), ("shogi", 2)] {
        let variant = catalog.variant(id).expect("catalog variant");
        let mut session = Session::start(&setup, variant).expect("the engine starts");
        let state = GameState::new(variant);
        let view = view_for(variant, &state, state.to_move);
        // The same position again and again: a fixed number of nodes gives the same answer.
        let mut choose = || session.choose(variant, &view, Budget::Nodes(2_000)).unwrap().unwrap();
        let first = choose();
        for _ in 1..times {
            choose();
        }
        let next = choose();
        assert_ne!(first, next, "{id}: the move that would repeat the position is left out");
    }
    // Without the rule nothing is left out.
    let chess = catalog.variant("standard").expect("catalog variant");
    let mut session = Session::start(&setup, chess).expect("the engine starts");
    let view = view_for(chess, &GameState::new(chess), Color::White);
    for _ in 0..4 {
        assert!(session.choose(chess, &view, Budget::Nodes(500)).unwrap().is_some());
    }
}

/// Janggi is the engine's own: a pass, the generals facing each other and a pass by the opponent
/// reach it as the core has them.
#[test]
fn janggi_passes_and_facing_generals_reach_the_engine() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let janggi = catalog.variant("janggi").expect("janggi");
    let fsf = fsf_variant(janggi).expect("janggi translates");
    assert!(fsf.builtin && fsf.ini.is_empty() && fsf.name == "janggi");
    let mut engine = Engine::start(&binary, &work_dir()).expect("start the engine");
    engine.select_variant(&fsf.name).expect("select janggi");
    let ours = |state: &GameState| -> BTreeSet<String> {
        let view = view_for(janggi, state, state.to_move);
        view.legal_moves
            .iter()
            .map(|mv| uci_move(&fsf, janggi, &view, mv).expect("uci"))
            .collect()
    };
    let play = |state: &mut GameState, text: &str| {
        let mv: Move = text.parse().expect("a move");
        state.apply(janggi, &mv).expect("a legal move");
    };

    // White opens the d-file: the generals face each other. Black may only part them (the chariot
    // cannot) or pass, which ends the game; random games hardly ever get there.
    let mut state = GameState::from_fen(janggi, "r2g5/9/9/9/9/9/9/9/9/4G3R w - - 0 1").expect("fen");
    play(&mut state, "e1d1");
    let view = view_for(janggi, &state, state.to_move);
    assert!(view.facing);
    let fen = view_fen(&fsf, janggi, &view).expect("fen");
    let theirs: BTreeSet<String> = engine.legal_moves(&fen).expect("perft").into_iter().collect();
    assert_eq!(ours(&state), theirs);
    assert_eq!(theirs, BTreeSet::from(["d10d10", "d10e10", "d10e9"].map(String::from)));

    // After a pass the engine gets the position before it and the pass: the same moves follow.
    let mut state = GameState::lined_up(janggi);
    play(&mut state, "e2e2*pass");
    let view = view_for(janggi, &state, state.to_move);
    assert!(view.passed);
    let (before, pass) = before_the_pass(&fsf, janggi, &view).expect("fen").expect("a pass");
    assert_eq!(pass, "e2e2");
    let theirs: BTreeSet<String> = engine
        .legal_moves_after(&before, &pass)
        .expect("perft")
        .into_iter()
        .collect();
    assert_eq!(ours(&state), theirs);

    // A soldier ahead, after Black's pass: passing again ends the game on the points at once, and
    // nothing else wins.
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    let mut fsf_brain = FsfBrain::with_budget(setup, 1, Budget::Nodes(5_000));
    fsf_brain.prepare(janggi).expect("the engine starts");
    let mut state = GameState::from_fen(janggi, "3g5/9/9/9/9/9/4S4/9/9/4G4 b - - 0 1").expect("fen");
    play(&mut state, "d10d10*pass");
    let view = view_for(janggi, &state, state.to_move);
    let choice = fsf_brain.choose_move(janggi, &view).expect("a move");
    assert_eq!(choice.to_string(), "e1e1*pass");
    assert!(!fsf_brain.fell_back());
}

#[test]
fn a_variant_the_engine_cannot_play_is_refused_before_it_starts() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    let mut fsf = FsfBrain::new(setup, 1);
    let error = fsf
        .prepare(catalog.variant("ambush-fog").expect("ambush-fog"))
        .expect_err("ambush is refused");
    assert!(error.contains("ai phục"), "{error}");
    assert!(fsf.guesser().is_none());
}

/// Roadmap 41: in the fog `alphabeta` guesses the board and the engine judges every guess. A second bot
/// that is only told what was seen and played, as when a saved game is opened, believes the same.
#[test]
fn in_the_fog_the_engine_judges_what_the_bot_guesses() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    let mut guessed = 0;
    for id in [
        "fog",
        "fantasy-fog",
        "xiangqi-fog",
        "crazyhouse-fog",
        "hill-fog",
        "race-fog",
    ] {
        let variant = catalog.variant(id).expect("catalog variant");
        let mut bots = [21, 22].map(|seed| {
            let mut bot = FsfBrain::with_budget(setup.clone(), seed, Budget::Nodes(12_000));
            bot.prepare(variant).unwrap_or_else(|error| panic!("{id}: {error}"));
            bot
        });
        let mut greedy = GreedyBrain::new(3);
        let mut state = GameState::new(variant);
        let mut turns = 0;
        while state.outcome.is_none() && turns < 40 {
            let view = view_for(variant, &state, state.to_move);
            let choice = if state.to_move == Color::White {
                let choice = bots[0].choose_move(variant, &view).expect("a move");
                bots[1].observe(variant, &view, &choice);
                let guesser = bots[0].guesser().expect("the bot guesses");
                // So few nodes do not always see a guess through; every one that counts was judged.
                if let Some(fog) = guesser.last_fog() {
                    assert_eq!(fog.judged, fog.guesses, "{id}, turn {turns}: {fog:?}");
                    guessed += 1;
                }
                let other = bots[1].guesser().expect("the bot guesses");
                assert_eq!(guesser.belief().ghosts(), other.belief().ghosts(), "{id}, turn {turns}");
                choice
            } else {
                greedy.choose_move(variant, &view).expect("a move")
            };
            assert!(view.legal_moves.contains(&choice), "{id}: {choice}");
            state.apply(variant, &choice).expect("a legal move");
            turns += 1;
        }
        assert!(!bots[0].fell_back(), "{id}");
    }
    assert!(guessed > 40, "only {guessed} moves in all");
    // The engine cannot be held to a rating there: it is not the one that plays.
    let mut rated = FsfBrain::with_rating(setup, 1, 1_500, std::time::Duration::from_millis(50));
    assert!(rated.prepare(catalog.variant("fog").expect("fog")).is_err());
}

/// Roadmap 40: the engine judges positions of every variant it plays, the same way each time whatever it
/// judged before.
#[test]
fn a_position_is_always_judged_the_same() {
    let Some(binary) = binary() else { return };
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    let catalog = catalog();
    let mut rng = Rng::new(40);
    for id in SUPPORTED {
        let variant = catalog.variant(id).expect("catalog variant");
        let mut session = Session::start(&setup, variant).unwrap_or_else(|error| panic!("{id}: {error}"));
        let mut state = GameState::lined_up(variant);
        let mut judged = Vec::new();
        while state.outcome.is_none() && judged.len() < 5 {
            let view = view_for(variant, &state, state.to_move);
            let answer = session
                .judge(variant, &view, 4_000)
                .unwrap_or_else(|error| panic!("{id}, ply {}: {error}", state.ply));
            assert!(view.legal_moves.contains(&answer.0), "{id}: {}", answer.0);
            judged.push((view, answer));
            for _ in 0..7 {
                let moves = state.legal_moves(variant);
                if state.outcome.is_some() || moves.is_empty() {
                    break;
                }
                let mv = moves[rng.index(moves.len())].clone();
                state.apply(variant, &mv).expect("a legal move");
            }
        }
        for (view, answer) in judged.iter().rev() {
            let again = session.judge(variant, view, 4_000).expect("judged before");
            assert_eq!(again, *answer, "{id}, ply {}", view.ply);
        }
    }
    // Black mates with the queen: seen from Black it is won, and White is lost once it has to let it.
    let variant = catalog.variant("standard").expect("standard");
    let mut session = Session::start(&setup, variant).expect("standard is played");
    let mut state = GameState::new(variant);
    for (text, expected) in [("f2f3", None), ("e7e5", None), ("g2g4", Some(Score::Mate(1)))] {
        state
            .apply(variant, &Move::parse(text).expect("a move"))
            .expect("legal");
        let (best, score) = session
            .judge(variant, &view_for(variant, &state, state.to_move), 20_000)
            .expect("judged");
        if let Some(expected) = expected {
            assert_eq!((best.to_string().as_str(), score), ("d8h4", expected));
        } else {
            assert!(
                matches!(score, Score::Centipawns(points) if points.abs() < 400),
                "{score:?}"
            );
        }
    }
}

#[test]
fn a_view_with_fog_never_reaches_the_engine() {
    let catalog = catalog();
    let variant = catalog.variant("fog").expect("fog");
    let state = GameState::new(variant);
    let view = view_for(variant, &state, state.to_move);
    let standard = fsf_variant(catalog.variant("open").expect("open")).expect("open translates");
    assert!(view_fen(&standard, variant, &view).is_err());
}

#[test]
fn the_weakest_level_still_plays_legal_moves() {
    let Some(binary) = binary() else { return };
    let catalog = catalog();
    let setup = FsfSetup {
        binary,
        work_dir: work_dir(),
    };
    assert_eq!(chess_fsf::fsf_level(1), (std::time::Duration::from_millis(100), 0));
    assert_eq!(chess_fsf::fsf_level(4).1, 20, "level 4 is full strength");
    let variant = catalog.variant("standard").expect("standard");
    // Skill Level 0 is set on the engine; a game against random still ends without a fallback.
    let mut fsf = FsfBrain::with_level(setup, 3, 1);
    fsf.prepare(variant).expect("the engine starts and takes the option");
    let mut random = RandomBrain::new(4);
    let state = play_game(variant, &mut random, &mut fsf);
    assert!(state.outcome.is_some());
    assert!(!fsf.fell_back(), "the engine played every move");
}
