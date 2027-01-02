//! Roadmap 63 on the host: a trial of a run ends with the move that meets its goal, and the puzzle
//! of a run is played with the requests of the puzzles, without help.

use std::path::{Path, PathBuf};

use chess_core::{Color, Move, Outcome};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{PuzzleState, PuzzleView, Request, Response, Snapshot};
use chess_quest::{Action, Placed, QuestView, Run, Stage, StageView, Trial, World, compose};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("quest_trials").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn run_of(response: Response) -> QuestView {
    match response {
        Response::Quest { quest: Some(quest) } => *quest,
        other => panic!("expected a run, got {other:?}"),
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::View { game } | Response::Game { game, .. } => game,
        other => panic!("expected a view, got {other:?}"),
    }
}

fn puzzle(response: Response) -> PuzzleView {
    match response {
        Response::Puzzle { puzzle, .. } | Response::PuzzleBoard { puzzle } => puzzle,
        other => panic!("expected a puzzle, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn state(host: &mut Host) -> QuestView {
    run_of(host.handle(Request::QuestState))
}

/// A host that finds `run` in the folder `dir`, as if the app had been closed on it.
fn host_in(dir: &Path, run: &Run) -> Host {
    std::fs::create_dir_all(dir).expect("the folder of the test");
    let kept = serde_json::json!({ "format": "fog-chess-quest", "version": 1, "run": run });
    std::fs::write(dir.join("quest.json"), kept.to_string()).expect("the file of the test");
    host_at(dir)
}

/// A host that reads what the folder `dir` keeps.
fn host_at(dir: &Path) -> Host {
    Host::new(catalog()).with_saves(dir.to_path_buf())
}

/// The move that takes the pawn in front of the player's rook.
fn rook_takes() -> Move {
    Move::parse("a2a7").expect("a move")
}

/// A run of the tower before the trial `trial` on the ground `arena`, lasting `turns` turns: a
/// rook of the player looks down an open file at a pawn of the patrol, and may take it at once.
fn before_trial(world: &World, trial: &str, arena: &str, turns: u32) -> Run {
    let mut run = Run::begin(world, "tower", "guard", 3).expect("a run begins");
    let node = u32::from(run.reachable()[0]);
    run.act(world, &Action::Go { node }).expect("the first step");
    let leader = run.leader(world).expect("a leader").id;
    let soldier = run.roster.iter().find(|unit| unit.id != leader).expect("a soldier").id;
    run.roster.retain(|unit| unit.id == leader || unit.id == soldier);
    for unit in &mut run.roster {
        if unit.id == soldier {
            unit.piece = "rook".to_string();
            unit.gear = None;
            unit.slot = 8;
        }
    }
    assert!(world.data.trial(trial).is_some(), "the trial '{trial}'");
    let foe = world.data.foe("patrol").expect("the patrol");
    let battle = run.battle_mut().expect("the first step is a battle");
    battle.foe = foe.id.clone();
    battle.arena = arena.to_string();
    battle.twist = String::new();
    battle.others.clear();
    let place = |slot: u8, piece: &str| Placed {
        slot,
        piece: piece.to_string(),
    };
    // A pawn on each wing: whichever way the enemy is turned, one of them faces the rook.
    battle.enemy = vec![
        place(4, &foe.leader),
        place(8, "pawn"),
        place(15, "pawn"),
        place(11, "pawn"),
        place(12, "pawn"),
    ];
    battle.survive = 0;
    battle.deadline = turns;
    battle.trial = Some(Trial {
        id: trial.to_string(),
        quarry: String::new(),
        met: false,
    });
    let battle = battle.clone();
    compose(world, &run, &battle).expect("the trial composes");
    run
}

#[test]
fn a_trial_ends_with_the_move_that_meets_its_goal() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let def = world.data.trial("first_blood").expect("the trial");
    let run = before_trial(&world, "first_blood", "field", def.turns);
    let mut host = host_in(&save_dir("met"), &run);
    let before = state(&mut host);
    assert!(
        matches!(&before.stage, StageView::Battle { trial: Some(id), deadline, .. } if *id == def.id && *deadline == def.turns),
        "{:?}",
        before.stage
    );

    let start = snapshot(host.handle(Request::QuestFight));
    assert!(start.view.outcome.is_none() && start.view.legal_moves.contains(&rook_takes()));
    // The enemy gives up with that very move: no bot answers first.
    let after = snapshot(host.handle(Request::MakeMove {
        mv: rook_takes(),
        hold_bots: true,
    }));
    assert!(
        matches!(
            after.view.outcome,
            Some(Outcome::Win {
                winner: Color::White,
                ..
            })
        ),
        "{:?}",
        after.view.outcome
    );
    assert_eq!(after.moves.len(), 1, "the enemy did not move");

    let run = state(&mut host);
    assert_eq!(run.stage, StageView::Path, "no loot with this trial: the way goes on");
    assert_eq!(run.gold, before.gold + def.gold);
    assert_eq!((run.stats.trials, run.stats.battles), (1, before.stats.battles));
    assert_eq!((run.lives, run.roster.len()), (before.lives, before.roster.len()));
    assert!(run.roster.iter().all(|unit| !unit.wounded));
    assert!(
        run.notes.iter().any(|note| note.text_en.contains(&def.name_en)),
        "{:?}",
        run.notes
    );
}

#[test]
fn a_trial_whose_turns_run_out_costs_nothing() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    // Nothing less than the leader, in two turns: it cannot be done.
    let run = before_trial(&world, "regicide", "field", 2);
    let mut host = host_in(&save_dir("unmet"), &run);
    let before = state(&mut host);
    let mut game = snapshot(host.handle(Request::QuestFight));
    for _ in 0..2 {
        assert!(game.view.outcome.is_none(), "{:?}", game.view.outcome);
        let mv = game
            .view
            .legal_moves
            .iter()
            .find(|mv| !mv.is_use())
            .cloned()
            .expect("a move");
        game = snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
    }
    assert!(
        matches!(game.view.outcome, Some(Outcome::Draw { .. })),
        "{:?}",
        game.view.outcome
    );
    let run = state(&mut host);
    assert_eq!(run.stage, StageView::Path, "a trial is not fought again");
    assert_eq!((run.gold, run.lives), (before.gold, before.lives));
    assert_eq!((run.stats.trials, run.roster.len()), (0, before.roster.len()));
    assert!(run.roster.iter().all(|unit| !unit.wounded), "nobody is hurt in a trial");
}

/// The trial `trial` on the ground `arena` after the rook took its pawn: the game goes on, and
/// the run shows what it showed before. How far a trial is, only the host knows.
fn nothing_told(world: &World, trial: &str, arena: &str) {
    let run = before_trial(world, trial, arena, 12);
    let mut host = host_in(&save_dir(&format!("told-{trial}")), &run);
    let start = snapshot(host.handle(Request::QuestFight));
    assert!(start.view.legal_moves.contains(&rook_takes()), "the rook sees the pawn");
    let before = state(&mut host);
    let after = snapshot(host.handle(Request::MakeMove {
        mv: rook_takes(),
        hold_bots: false,
    }));
    assert!(after.view.outcome.is_none(), "{trial}: one piece does not end it");
    assert_eq!(state(&mut host), before, "{trial}");
}

#[test]
fn the_run_tells_nothing_of_a_trial_that_is_still_fought() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    // Three pieces are asked for, and the first one falls.
    nothing_told(&world, "skirmish", "field");
    // Under fog, a trial that is judged when the game is over.
    nothing_told(&world, "hold_line", "mist");
}

/// A trial that counts what the enemy loses ends its game the moment enough has fallen, and a game
/// that ends, or does not, tells of the pieces that fell out of sight. The run never draws one on
/// a ground that hides pieces, and a file that says so is not gone on with.
#[test]
fn a_trial_that_counts_what_falls_is_not_fought_where_pieces_are_hidden() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = before_trial(&world, "skirmish", "mist", 12);
    let mut host = host_in(&save_dir("fog"), &run);
    assert!(matches!(
        host.handle(Request::QuestState),
        Response::Quest { quest: None }
    ));
    error_of(host.handle(Request::QuestFight));
}

#[test]
fn a_trial_left_in_the_middle_is_gone_on_with() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = before_trial(&world, "skirmish", "field", 12);
    let dir = save_dir("resume");
    let mut host = host_in(&dir, &run);
    snapshot(host.handle(Request::QuestFight));
    let left = snapshot(host.handle(Request::MakeMove {
        mv: rook_takes(),
        hold_bots: false,
    }));
    assert!(left.view.outcome.is_none());
    drop(host);

    let mut host = host_at(&dir);
    let run = state(&mut host);
    assert!(
        matches!(&run.stage, StageView::Battle { trial: Some(id), started: true, .. } if id == "skirmish"),
        "{:?}",
        run.stage
    );
    let again = snapshot(host.handle(Request::QuestFight));
    assert_eq!(again.moves.len(), left.moves.len());
    assert_eq!(again.view.cells, left.view.cells);
}

/// A run of the tower that stands at a puzzle of `variant`.
fn at_puzzle(world: &World, variant: &str, seed: u32) -> Run {
    let mut run = Run::begin(world, "tower", "guard", 3).expect("a run begins");
    let node = u32::from(run.reachable()[0]);
    run.act(world, &Action::Go { node }).expect("the first step");
    let rules = world.data.puzzles.as_ref().expect("the puzzles of the way");
    run.stage = Stage::Puzzle {
        variant: variant.to_string(),
        rating: rules.rating,
        seed,
        wrong: 0,
    };
    run
}

/// The moves of the solver in the solution of the puzzle `id`.
fn solution(catalog: &Catalog, id: &str) -> Vec<Move> {
    let puzzle = catalog
        .puzzles()
        .iter()
        .find(|puzzle| puzzle.id == id)
        .expect("the puzzle");
    puzzle.moves.iter().step_by(2).cloned().collect()
}

/// A move of the board that is not the first of the solution.
fn wrong_move(board: &PuzzleView, right: &Move) -> Move {
    board
        .board
        .view
        .legal_moves
        .iter()
        .find(|mv| *mv != right)
        .cloned()
        .expect("another move")
}

#[test]
fn the_puzzle_of_a_run_pays_when_it_is_solved() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.puzzles.as_ref().expect("the puzzles of the way");
    for variant in &rules.variants {
        let run = at_puzzle(&world, variant, 11);
        let dir = save_dir(&format!("solved-{variant}"));
        let mut host = host_in(&dir, &run);
        let before = state(&mut host);
        assert!(
            matches!(&before.stage, StageView::Puzzle { variant: shown, wrong: 0, tries, gold, .. }
                if shown == variant && *tries == rules.tries && *gold == rules.gold),
            "{:?}",
            before.stage
        );
        assert!(error_of(host.handle(Request::QuestFight)).contains("not at a battle"));

        let board = puzzle(host.handle(Request::QuestPuzzle));
        assert_eq!(&board.variant, variant);
        assert_eq!(board.state, PuzzleState::Solving);
        assert!(board.rating.abs_diff(rules.rating) < 300, "{}", board.rating);
        assert_eq!(
            puzzle(host.handle(Request::QuestPuzzle)).id,
            board.id,
            "the same puzzle each time"
        );
        // A run is played without help.
        assert!(error_of(host.handle(Request::PuzzleHint)).contains("without help"));
        let moves = solution(&catalog, &board.id);
        assert!(error_of(host.handle(Request::PuzzleTry { mv: moves[0].clone() })).contains("without help"));

        let mut last = board;
        for mv in &moves {
            assert_eq!(state(&mut host).stage, before.stage, "the run waits for the last move");
            last = puzzle(host.handle(Request::PuzzleMove { mv: mv.clone() }));
        }
        assert_eq!(last.state, PuzzleState::Solved);
        let after = state(&mut host);
        assert_eq!(after.gold, before.gold + rules.gold);
        assert_eq!(after.stats.puzzles, 1);
        assert!(
            matches!(&after.stage, StageView::Reward { groups, .. } if groups.len() == 1),
            "{:?}",
            after.stage
        );
        assert!(error_of(host.handle(Request::QuestPuzzle)).contains("not at a puzzle"));

        // The run is kept as it stands.
        let mut later = host_at(&dir);
        assert_eq!(state(&mut later), after);
    }
}

#[test]
fn wrong_moves_close_the_puzzle_of_a_run() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let rules = world.data.puzzles.as_ref().expect("the puzzles of the way");
    let run = at_puzzle(&world, "standard", 5);
    let dir = save_dir("wrong");
    let mut host = host_in(&dir, &run);
    let before = state(&mut host);
    let board = puzzle(host.handle(Request::QuestPuzzle));
    let right = solution(&catalog, &board.id)[0].clone();
    let wrong = wrong_move(&board, &right);

    for count in 1..=rules.tries {
        let tried = puzzle(host.handle(Request::PuzzleMove { mv: wrong.clone() }));
        assert_eq!(tried.state, PuzzleState::Wrong);
        assert!(
            matches!(state(&mut host).stage, StageView::Puzzle { wrong, .. } if wrong == count),
            "{count} wrong moves are forgiven"
        );
    }
    // Closing the app does not give the tries back.
    let mut host = host_at(&dir);
    assert!(matches!(state(&mut host).stage, StageView::Puzzle { wrong, .. } if wrong == rules.tries));
    assert_eq!(puzzle(host.handle(Request::QuestPuzzle)).id, board.id);

    let tried = puzzle(host.handle(Request::PuzzleMove { mv: wrong.clone() }));
    assert_eq!(tried.state, PuzzleState::Wrong);
    let after = state(&mut host);
    assert_eq!(after.stage, StageView::Path, "the puzzle is closed");
    assert_eq!((after.gold, after.lives), (before.gold, before.lives));
    assert_eq!(after.stats.puzzles, 0);

    // The board is still there, now as any other puzzle: the answer may be looked at.
    assert!(matches!(
        host.handle(Request::PuzzleHint),
        Response::Best { mv: Some(mv), .. } if mv == right
    ));
    puzzle(host.handle(Request::PuzzleMove { mv: right }));
    assert_eq!(state(&mut host), after, "and playing it on changes nothing in the run");
}

#[test]
fn a_puzzle_beside_the_run_is_not_the_puzzle_of_the_run() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_puzzle(&world, "standard", 5);
    let mut host = host_in(&save_dir("beside"), &run);
    let before = state(&mut host);
    // Nothing was put on the board for the run yet: a move of another puzzle is not its answer.
    let other = puzzle(host.handle(Request::GetPuzzle {
        variant: Some("standard".to_string()),
        rating: Some(900),
        gain: None,
        theme: None,
        skip: Vec::new(),
        seed: 1,
    }));
    let right = solution(&catalog, &other.id)[0].clone();
    let wrong = wrong_move(&other, &right);
    assert_eq!(
        puzzle(host.handle(Request::PuzzleMove { mv: wrong.clone() })).state,
        PuzzleState::Wrong
    );
    assert_eq!(state(&mut host), before);
    assert!(matches!(host.handle(Request::PuzzleHint), Response::Best { .. }));

    // Nor after the puzzle of the run was on the board and another took its place.
    puzzle(host.handle(Request::QuestPuzzle));
    puzzle(host.handle(Request::GetPuzzle {
        variant: Some("standard".to_string()),
        rating: Some(900),
        gain: None,
        theme: None,
        skip: Vec::new(),
        seed: 1,
    }));
    puzzle(host.handle(Request::PuzzleMove { mv: wrong }));
    assert_eq!(state(&mut host), before);

    // A run that is not at a puzzle has none to put on the board.
    let mut plain = Host::new(catalog.clone());
    assert!(error_of(plain.handle(Request::QuestPuzzle)).contains("no run is in progress"));
}
