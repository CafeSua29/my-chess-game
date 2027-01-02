//! Roadmap 47: Pikafish as a bot of its own, positions that belong to no game, named openings,
//! endings, puzzles that win something and game records.

use std::path::Path;

use chess_core::{Color, GameState, Move, PlayerView, view_for};
use chess_data::{Catalog, ENDGAME_THEMES};
use chess_host::protocol::{
    EndgameGoal, EndgameInfo, OpeningInfo, Preparation, PuzzleState, PuzzleView, Request, Response, StudyAt, StudyLine,
    StudyView, TriedMove, Verdict,
};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn host() -> Host {
    Host::new(catalog())
}

/// A host that offers Pikafish, or `None` when it is not installed: it is downloaded only by
/// `npm run setup:pikafish`. With `FOG_CHESS_PIKAFISH_REQUIRED` set a missing binary fails.
fn host_with_pikafish() -> Option<Host> {
    let Some(binary) = chess_pikafish::find_binary() else {
        assert!(
            std::env::var_os("FOG_CHESS_PIKAFISH_REQUIRED").is_none(),
            "FOG_CHESS_PIKAFISH_REQUIRED is set but Pikafish was not found"
        );
        eprintln!("skipped: Pikafish not found");
        return None;
    };
    Some(host().with_pikafish(vec![binary]))
}

fn mv(text: &str) -> Move {
    Move::parse(text).expect("a move")
}

fn at(variant: &str, moves: &str) -> StudyAt {
    StudyAt {
        variant: variant.to_string(),
        fen: None,
        moves: moves.split_whitespace().map(mv).collect(),
    }
}

fn at_fen(variant: &str, fen: &str) -> StudyAt {
    StudyAt {
        fen: Some(fen.to_string()),
        ..at(variant, "")
    }
}

fn new_game(variant: &str, human: Color, bot: &str, level: u32) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
        human,
        bot: bot.to_string(),
        seed: 5,
        level,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn view_of(response: Response) -> PlayerView {
    match response {
        Response::Game { game, .. } | Response::View { game } => game.view,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn study(host: &mut Host, at: StudyAt) -> StudyView {
    match host.handle(Request::Study { at }) {
        Response::Study { study, .. } => study,
        other => panic!("expected a study, got {other:?}"),
    }
}

fn lines(host: &mut Host, at: StudyAt, count: u32) -> (Vec<StudyLine>, String) {
    match host.handle(Request::StudyLines { at, count }) {
        Response::Lines { lines, by } => (lines, by),
        other => panic!("expected lines, got {other:?}"),
    }
}

fn tried(host: &mut Host, at: StudyAt, text: &str) -> TriedMove {
    match host.handle(Request::StudyTry { at, mv: mv(text) }) {
        Response::Tried { tried, .. } => tried,
        other => panic!("expected a judgement, got {other:?}"),
    }
}

fn openings(host: &mut Host) -> Vec<OpeningInfo> {
    match host.handle(Request::ListOpenings) {
        Response::Openings { openings } => openings,
        other => panic!("expected the openings, got {other:?}"),
    }
}

fn endgames(host: &mut Host) -> Vec<EndgameInfo> {
    match host.handle(Request::ListEndgames) {
        Response::Endgames { endgames } => endgames,
        other => panic!("expected the endings, got {other:?}"),
    }
}

#[test]
fn pikafish_is_listed_beside_fairy_stockfish_not_instead_of_it() {
    let Some(mut host) = host_with_pikafish() else { return };
    if let Some(binary) = chess_fsf::find_binary() {
        let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("study-fsf");
        std::fs::create_dir_all(&work_dir).unwrap();
        host = host.with_fsf(chess_fsf::FsfSetup { binary, work_dir });
    }
    let Response::Brains { brains } = host.handle(Request::ListBrains) else {
        panic!("expected the bots")
    };
    assert_eq!(brains[0].id, "alphabeta", "the default bot stays first");
    let pikafish = brains.iter().find(|brain| brain.id == "pikafish").expect("listed");
    assert_eq!(pikafish.variants.as_deref().unwrap(), ["xiangqi"]);
    if let Some(fsf) = brains.iter().find(|brain| brain.id == "fsf") {
        assert!(fsf.variants.as_deref().unwrap().contains(&"xiangqi".to_string()));
    }
    for variant in ["standard", "xiangqi-fog", "janggi"] {
        let message = error_of(host.handle(new_game(variant, Color::White, "pikafish", 1)));
        assert!(
            message.contains(&format!("pikafish cannot play '{variant}'")),
            "{message}"
        );
    }
}

/// Without the engine nothing changes: the bot is not offered.
#[test]
fn a_host_without_pikafish_does_not_offer_it() {
    let mut host = host().with_pikafish(vec![Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-such-engine")]);
    let Response::Brains { brains } = host.handle(Request::ListBrains) else {
        panic!("expected the bots")
    };
    assert!(brains.iter().all(|brain| brain.id != "pikafish"));
    error_of(host.handle(new_game("xiangqi", Color::White, "pikafish", 1)));
}

#[test]
fn pikafish_plays_a_game_and_one_at_odds() {
    let Some(mut host) = host_with_pikafish() else { return };
    let view = view_of(host.handle(new_game("xiangqi", Color::Black, "pikafish", 2)));
    assert_eq!((view.ply, view.to_move), (1, Color::Black));
    let reply = view_of(host.handle(Request::MakeMove {
        mv: view.legal_moves[3].clone(),
        hold_bots: false,
    }));
    assert_eq!((reply.ply, reply.to_move), (3, Color::Black));
    // The bot gives a chariot, a cannon and a horse.
    let mut odds = new_game("xiangqi", Color::White, "pikafish", 3);
    if let Request::NewGame { prepare, .. } = &mut odds {
        *prepare = Some(Preparation {
            handicap: ["a10", "b8", "b10"]
                .iter()
                .map(|square| square.parse().unwrap())
                .collect(),
            ..Preparation::default()
        });
    }
    let view = view_of(host.handle(odds));
    let reply = view_of(host.handle(Request::MakeMove {
        mv: view.legal_moves[0].clone(),
        hold_bots: false,
    }));
    assert_eq!((reply.ply, reply.to_move), (2, Color::White));
}

/// It judges xiangqi, and nothing else.
#[test]
fn pikafish_judges_a_game_of_xiangqi() {
    let Some(mut host) = host_with_pikafish() else { return };
    let mut analysis = |variant: &str, moves: &str| {
        view_of(host.handle(Request::ImportGame {
            text: format!("[VariantId \"{variant}\"]\n\n{moves} *\n"),
            human: None,
            bot: "random".to_string(),
            seed: 1,
            level: 1,
        }));
        match host.handle(Request::AnalyzeGame { from: 1, count: 50 }) {
            Response::Analysis { turns, by, .. } => (turns, by),
            other => panic!("expected an analysis, got {other:?}"),
        }
    };
    // Black takes the soldier with the cannon and loses it to the horse... after a sound start.
    let (turns, by) = analysis("xiangqi", "1. h3e3 h10g8 2. h1g3 b8b1 3. a1b1");
    assert_eq!((turns.len(), by.as_str()), (5, "pikafish"));
    assert_eq!(turns[3].verdict, Verdict::Mistake, "{:?}", turns[3]);
    assert!(turns[3].best_traditional.is_some());
    assert_eq!(turns[4].verdict, Verdict::Best);
    assert_eq!(analysis("standard", "1. e4 e5").1, "alphabeta");
}

#[test]
fn a_studied_position_is_played_out_and_nothing_else_changes() {
    let mut host = host();
    view_of(host.handle(new_game("standard", Color::White, "random", 1)));
    let study_view = study(&mut host, at("xiangqi", "h3e3 h10g8 h1g3"));
    let written: Vec<(&str, Option<&str>)> = study_view
        .moves
        .iter()
        .map(|written| (written.notation.as_str(), written.traditional.as_deref()))
        .collect();
    assert_eq!(
        written,
        [("Che3", Some("P2-5")), ("Hg8", Some("M8.7")), ("Hg3", Some("M2.3"))]
    );
    assert!(study_view.fen.starts_with("rheagae1r/"), "{}", study_view.fen);
    assert_eq!(study_view.view.to_move, Color::Black);
    assert!(study_view.view.legal_moves.contains(&mv("b10c8")));
    // Two ways to the same position are one position.
    let place = |fen: &str| fen.split(' ').take(2).collect::<Vec<_>>().join(" ");
    let [one, other] = ["a4a5 a7a6 g4g5", "g4g5 a7a6 a4a5"].map(|moves| study(&mut host, at("xiangqi", moves)).fen);
    assert_eq!(place(&one), place(&other));
    // The game going on is where it was.
    assert_eq!(view_of(host.handle(Request::GetView)).variant, "standard");

    for (wrong, why) in [
        (at("xiangqi", "h3e3 h3e3"), "move 2"),
        (at("fog", ""), "hides something"),
        (at("xiangqi-facedown", ""), "hides something"),
        (at("nothing", ""), "unknown variant"),
        (at_fen("xiangqi", "4g4/9/9/9/9/9/9/9/9/4G4 w - - 0 1"), "could take"),
        (at_fen("standard", "nonsense"), ""),
    ] {
        let message = error_of(host.handle(Request::Study { at: wrong }));
        assert!(message.contains(why), "{message}");
    }
}

/// Without an engine our own search answers, and in the same words.
/// A studied line is no game: that a position came back does not end it.
#[test]
fn a_position_that_came_back_can_still_be_studied() {
    let mut host = host();
    let shuffled = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
    let view = study(&mut host, at("standard", shuffled)).view;
    assert_eq!(view.outcome, None);
    assert_eq!(view.legal_moves.len(), 20);
    assert!(!lines(&mut host, at("standard", shuffled), 1).0.is_empty());
    let on = study(&mut host, at("standard", &format!("{shuffled} e2e4")));
    assert_eq!(on.moves.len(), 9);
    // A mate is still the end.
    let mated = study(&mut host, at("standard", "f2f3 e7e5 g2g4 d8h4")).view;
    assert!(mated.outcome.is_some() && mated.legal_moves.is_empty());
}

#[test]
fn moves_are_weighed_with_and_without_an_engine() {
    let mut hosts = vec![(host(), "alphabeta")];
    hosts.extend(host_with_pikafish().map(|host| (host, "pikafish")));
    for (mut host, by) in hosts {
        let (best, judge) = lines(&mut host, at("xiangqi", "h3e3"), 5);
        assert_eq!((best.len(), judge.as_str()), (5, by));
        assert!(best.windows(2).all(|pair| pair[0].score >= pair[1].score), "{by}");
        assert!(
            best.iter()
                .all(|line| !line.moves.is_empty() && line.moves[0].traditional.is_some())
        );
        // The best move gets all the points, a cannon thrown away next to none.
        let first = best[0].moves[0].mv.to_string();
        let good = tried(&mut host, at("xiangqi", "h3e3"), &first);
        assert_eq!((good.verdict, good.points), (Verdict::Best, 100), "{by}");
        assert!(good.reply.is_none(), "nothing is wrong with it: {good:?}");
        let bad = tried(&mut host, at("xiangqi", "h3e3"), "b8b1");
        assert!(bad.points < 40 && bad.score < bad.best.score - 200, "{by}: {bad:?}");
        assert!(matches!(bad.verdict, Verdict::Mistake | Verdict::Blunder));
        // What is wrong with it: the chariot takes the cannon, at once or after a check.
        let reply = bad.reply.expect("an answer");
        let answers = [mv("a1b1"), mv("e3e7")];
        assert!(answers.contains(&reply.moves[0].mv), "{by}: {reply:?}");
        // A win at once is one, and a position without moves has no lines.
        let mate = at_fen("xiangqi", "3g5/9/9/9/9/9/9/8R/8s/4G4 w - - 0 1");
        let (best, _) = lines(&mut host, mate.clone(), 2);
        assert_eq!(best[0].score, 10_000, "{by}: {best:?}");
        // Our own search does not count the moves to a win.
        assert_eq!(best[0].mate, (by == "pikafish").then_some(1));
        let mut over = mate;
        over.moves = vec![best[0].moves[0].mv.clone()];
        assert!(study(&mut host, over.clone()).view.outcome.is_some(), "{by}");
        assert_eq!(lines(&mut host, over, 3).0, []);
        assert!(
            error_of(host.handle(Request::StudyLines {
                at: at("fog", ""),
                count: 1
            }))
            .contains("hides")
        );
        error_of(host.handle(Request::StudyTry {
            at: at("xiangqi", ""),
            mv: mv("a1a9"),
        }));
    }
}

#[test]
fn the_files_are_counted_where_every_move_is_written_by_them() {
    let mut host = host();
    for (variant, counted) in [
        ("xiangqi", true),
        ("janggi", true),
        // Where something is hidden no move is written by its file.
        ("xiangqi-fog", false),
        ("xiangqi-facedown", false),
        ("standard", false),
    ] {
        let Response::Game { info, mut game } = host.handle(new_game(variant, Color::White, "random", 1)) else {
            panic!("expected a game of {variant}")
        };
        assert_eq!(info.counted_files, counted, "{variant}");
        let mut play = |mv: &Move, hold_bots: bool| match host.handle(Request::MakeMove {
            mv: mv.clone(),
            hold_bots,
        }) {
            Response::View { game } => game,
            other => panic!("expected the game of {variant}, got {other:?}"),
        };
        // Janggi has its horses and elephants set out first.
        while game.view.legal_moves.iter().all(|mv| mv.action.is_some()) {
            game = play(&game.view.legal_moves[0], false);
        }
        let step = game.view.legal_moves.iter().find(|mv| mv.action.is_none()).unwrap();
        let written = play(step, true).moves.pop().unwrap();
        assert_eq!(written.traditional.is_some(), counted, "{variant}");
    }
    // A position of no game and a puzzle are told as a game is.
    let Response::Study { info, .. } = host.handle(Request::Study { at: at("xiangqi", "") }) else {
        panic!("expected a study")
    };
    assert!(info.counted_files);
    let Response::Puzzle { info, .. } = host.handle(gain(None, 1)) else {
        panic!("expected a puzzle")
    };
    assert!(info.counted_files);
}

#[test]
fn every_named_opening_is_legal_and_told_on_both_wings() {
    let mut host = host();
    let openings = openings(&mut host);
    for (variant, least) in [("xiangqi", 25), ("standard", 120)] {
        let count = openings.iter().filter(|opening| opening.variant == variant).count();
        assert!(count >= least, "{variant}: {count}");
    }
    let mut seen = std::collections::BTreeSet::new();
    for opening in &openings {
        assert!(
            !opening.name.is_empty() && !opening.name_en.is_empty(),
            "{}",
            opening.id
        );
        assert!(
            !opening.about.is_empty() && !opening.about_en.is_empty(),
            "{}",
            opening.id
        );
        let discs = opening.variant == "xiangqi";
        assert!(
            opening
                .moves
                .iter()
                .all(|written| written.traditional.is_some() == discs),
            "{}",
            opening.id
        );
        // The two sides of a chess board are not alike.
        let other_wing = if discs { opening.moves.len() } else { 0 };
        assert_eq!(opening.mirrored.len(), other_wing, "{}", opening.id);
        let ends: Vec<StudyView> = [&opening.moves, &opening.mirrored]
            .into_iter()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let moves: Vec<String> = line.iter().map(|written| written.mv.to_string()).collect();
                study(&mut host, at(&opening.variant, &moves.join(" ")))
            })
            .collect();
        for end in &ends {
            if discs {
                seen.insert(end.fen.split(' ').take(2).collect::<Vec<_>>().join(" "));
            }
            assert!(end.view.outcome.is_none());
        }
    }
    // No two of xiangqi are one position, or the game would have two names. In chess lines do meet:
    // there the order of the moves tells them apart (`study.test.ts`).
    let discs = openings.iter().filter(|opening| opening.variant == "xiangqi").count();
    assert!(seen.len() >= discs, "two openings are the same position");
}

/// No line of xiangqi gives anything away: the engine never sees one side clearly ahead. The openings
/// of chess are those people play, gambits and traps among them, and their texts say so.
#[test]
fn no_named_opening_loses_at_once() {
    let Some(binary) = chess_pikafish::find_binary() else {
        return;
    };
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").unwrap();
    let setup = chess_pikafish::PikafishSetup { binary };
    let mut session = chess_pikafish::Session::start(&setup, variant).unwrap();
    for opening in catalog.openings().iter().filter(|opening| opening.variant == "xiangqi") {
        let mut state = GameState::new(variant);
        for mv in &opening.moves {
            state.apply(variant, mv).unwrap();
        }
        let lines = session
            .judge(&view_for(variant, &state, state.to_move), 60_000, 1)
            .unwrap();
        assert!(
            matches!(lines[0].score, chess_fsf::Score::Centipawns(score) if score.abs() < 200),
            "{}: {:?}",
            opening.id,
            lines[0].score
        );
    }
}

#[test]
fn every_ending_can_be_played_out() {
    let catalog = catalog();
    let mut host = host();
    let endgames = endgames(&mut host);
    for theme in ENDGAME_THEMES {
        for goal in [EndgameGoal::Win, EndgameGoal::Draw] {
            assert!(
                endgames
                    .iter()
                    .any(|ending| ending.theme == theme && ending.goal == goal),
                "no ending of {theme} to {goal:?}"
            );
        }
    }
    let ids: std::collections::BTreeSet<&str> = endgames.iter().map(|ending| ending.id.as_str()).collect();
    assert_eq!(ids.len(), endgames.len());
    for ending in &catalog.endgames().to_vec() {
        let variant = catalog.variant(&ending.variant).unwrap();
        let state = GameState::from_fen(variant, &ending.fen).unwrap();
        assert_eq!(
            state.to_fen(variant).as_deref(),
            Some(ending.fen.as_str()),
            "{}",
            ending.id
        );
        assert!(state.outcome.is_none() && !state.in_check(variant), "{}", ending.id);
        assert!(!chess_fsf::can_take_royal(variant, &state), "{}", ending.id);
        assert!(view_for(variant, &state, state.to_move).legal_moves.len() >= 4);
        assert!((300..=3000).contains(&ending.rating), "{}", ending.id);
    }
    // They start as games of the app do.
    for ending in endgames.iter().step_by(7) {
        let view = view_of(host.handle(ending_game(ending, "random")));
        assert_eq!((view.to_move, view.ply), (ending.color, 0), "{}", ending.id);
    }
}

/// The game an ending starts, as the practice page asks for it.
fn ending_game(ending: &EndgameInfo, bot: &str) -> Request {
    let mut request = new_game("", ending.color, bot, 1);
    if let Request::NewGame {
        prepare, mode, board, ..
    } = &mut request
    {
        *mode = Some("classic".to_string());
        *board = Some(ending.variant.clone());
        *prepare = Some(Preparation {
            position: Some(ending.position.clone()),
            ..Preparation::default()
        });
    }
    request
}

/// Such a game knows only the kinds of piece that stand on its board, which is still xiangqi.
#[test]
fn pikafish_defends_every_ending() {
    let Some(mut host) = host_with_pikafish() else { return };
    for (index, ending) in endgames(&mut host).iter().enumerate() {
        let view = view_of(host.handle(ending_game(ending, "pikafish")));
        assert_eq!((view.to_move, view.ply), (ending.color, 0), "{}", ending.id);
        if index % 7 == 0 {
            let reply = view_of(host.handle(Request::MakeMove {
                mv: view.legal_moves[0].clone(),
                hold_bots: false,
            }));
            assert!(reply.ply == 2 || reply.outcome.is_some(), "{}", ending.id);
        }
    }
}

fn gain(theme: Option<&str>, seed: u32) -> Request {
    Request::GetPuzzle {
        variant: Some("xiangqi".to_string()),
        rating: None,
        skip: Vec::new(),
        seed,
        gain: Some(true),
        theme: theme.map(ToString::to_string),
    }
}

/// A sample of the puzzles that win something, weighed again: the engine finds the move of the
/// puzzle, is clearly ahead with it, and any other move gives most of that away.
#[test]
fn only_one_move_wins_what_a_puzzle_is_about() {
    let Some(binary) = chess_pikafish::find_binary() else {
        return;
    };
    let catalog = catalog();
    let variant = catalog.variant("xiangqi").unwrap();
    let setup = chess_pikafish::PikafishSetup { binary };
    let mut session = chess_pikafish::Session::start(&setup, variant).unwrap();
    let worth = |score: chess_fsf::Score| match score {
        chess_fsf::Score::Centipawns(score) => score,
        chess_fsf::Score::Mate(moves) => 10_000 * moves.signum(),
    };
    let mut checked = 0;
    for puzzle in catalog.puzzles().iter().filter(|puzzle| puzzle.gain).step_by(6) {
        let mut state = GameState::from_fen(variant, &puzzle.fen).unwrap();
        for (index, mv) in puzzle.moves.iter().enumerate() {
            if index % 2 == 0 {
                let lines = session
                    .judge(&view_for(variant, &state, state.to_move), 900_000, 2)
                    .unwrap();
                let (best, other) = (worth(lines[0].score), worth(lines[1].score));
                let story = format!("{}, {mv}: {lines:?}", puzzle.id);
                assert_eq!(lines[0].moves[0], chess_pikafish::uci_move(mv).unwrap(), "{story}");
                assert!(best >= 250 && best - other >= 250, "{story}");
            }
            state.apply(variant, mv).unwrap();
        }
        checked += 1;
    }
    assert!(checked >= 15, "only {checked} puzzles were checked");
}

/// A puzzle that wins something is solved when its line is, though the game goes on.
#[test]
fn puzzles_that_win_something_are_asked_for_by_theme() {
    let mut host = host();
    let Response::Puzzles { sets } = host.handle(Request::ListPuzzles) else {
        panic!("expected the sets")
    };
    let set = sets.iter().find(|set| set.variant == "xiangqi").unwrap();
    assert!(set.gains >= 60, "{set:?}");
    assert!(
        sets.iter()
            .filter(|set| set.variant != "xiangqi")
            .all(|set| set.gains == 0)
    );
    let puzzle = |response: Response| -> PuzzleView {
        match response {
            Response::Puzzle { puzzle, .. } | Response::PuzzleBoard { puzzle } => puzzle,
            other => panic!("expected a puzzle, got {other:?}"),
        }
    };
    for theme in ["check", "quiet", "capture", "sacrifice"] {
        for seed in 0..6 {
            let mut now = puzzle(host.handle(gain(Some(theme), seed)));
            assert!(now.gain && now.themes.iter().any(|other| other == theme), "{now:?}");
            let mut moves = 0;
            while now.state == PuzzleState::Solving {
                let Response::Best { mv: Some(mv), .. } = host.handle(Request::PuzzleHint) else {
                    panic!("expected a hint")
                };
                now = puzzle(host.handle(Request::PuzzleMove { mv }));
                moves += 1;
                assert!(moves <= 3);
            }
            assert_eq!(now.state, PuzzleState::Solved);
        }
    }
    // Any other move is wrong, even a good one.
    let now = puzzle(host.handle(gain(None, 3)));
    let Response::Best { mv: Some(best), .. } = host.handle(Request::PuzzleHint) else {
        panic!("expected a hint")
    };
    let other = now
        .board
        .view
        .legal_moves
        .iter()
        .find(|mv| **mv != best)
        .unwrap()
        .clone();
    assert_eq!(
        puzzle(host.handle(Request::PuzzleMove { mv: other })).state,
        PuzzleState::Wrong
    );
    // The puzzles to win are not among them, and the other way round.
    for seed in 0..10 {
        let mut mates = gain(None, seed);
        if let Request::GetPuzzle { gain, .. } = &mut mates {
            *gain = Some(false);
        }
        assert!(!puzzle(host.handle(mates)).gain);
    }
    assert!(error_of(host.handle(gain(Some("drop"), 1))).contains("no such puzzles"));
}

/// What the app writes down of a game, the reader of records reads back.
#[test]
fn records_go_through_the_protocol() {
    let mut host = host();
    let read = |host: &mut Host, text: &str| match host.handle(Request::ReadRecords {
        text: text.to_string(),
        variant: "xiangqi".to_string(),
    }) {
        Response::Records { records } => records,
        other => panic!("expected records, got {other:?}"),
    };
    let records = read(
        &mut host,
        "[Event \"A\"]\n\n1. P2-5 M8.7 {steady} (1... P8-5 $5) 2. M2.3 X9-8 *\n\n[Event \"B\"]\n\n1. h3e3 b10c8 *\n",
    );
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].problem, None);
    assert_eq!(records[0].nodes.len(), 5);
    assert_eq!(records[0].nodes[1].comment.as_deref(), Some("steady"));
    assert_eq!(records[1].nodes[0].mv.traditional.as_deref(), Some("P2-5"));
    error_of(host.handle(Request::ReadRecords {
        text: String::new(),
        variant: "xiangqi".to_string(),
    }));
    // Whatever is sent, the host answers.
    for text in ["(((((", "1. ) ) ( {", "[A", "$ $$ 1.", "\u{0}\u{1}", "{{}}}} 1... ..."] {
        let _ = host.handle(Request::ReadRecords {
            text: text.to_string(),
            variant: "xiangqi".to_string(),
        });
    }
}

/// A guest does not make the machine of the host think, or read what it has.
#[test]
fn guests_of_a_room_are_refused() {
    let mut host = host();
    for request in [
        Request::ListOpenings,
        Request::ListEndgames,
        Request::Study { at: at("xiangqi", "") },
        Request::StudyLines {
            at: at("xiangqi", ""),
            count: 1,
        },
        Request::StudyTry {
            at: at("xiangqi", ""),
            mv: mv("h3e3"),
        },
        Request::ReadRecords {
            text: "1. h3e3 *".to_string(),
            variant: "xiangqi".to_string(),
        },
    ] {
        let (response, events) = host.handle_from(Client::Peer(1), request);
        assert!(error_of(response).contains("not allowed"));
        assert!(events.is_empty());
    }
}
