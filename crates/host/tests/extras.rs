//! Roadmap 45 on the host: the unfinished game is kept, clocks of other kinds and a pause, pieces given
//! away before the game, bots that play each other, lessons, and how the duck is written down.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, Move, Outcome, Square, ViewCell, WinReason};
use chess_data::{Catalog, LessonGoal};
use chess_host::protocol::{
    ArmySource, BotSeat, LessonView, Preparation, PuzzleState, Request, Response, SaveInfo, Snapshot, TimeControl,
    TimeOdds,
};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn host() -> Host {
    Host::new(catalog())
}

/// A host whose clock is `time`, in milliseconds.
fn timed_host(time: &Arc<AtomicU64>) -> Host {
    let time = Arc::clone(time);
    host().with_time(move || time.load(Ordering::SeqCst))
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("extras").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// What the tests change in a `NewGame`.
#[derive(Default)]
struct Wish {
    mode: Option<(&'static str, &'static str)>,
    clock: Option<TimeControl>,
    prepare: Option<Preparation>,
    /// Only bots play.
    watch: bool,
}

fn new_game(variant: &str, seed: u32, wish: Wish) -> Request {
    let seat = |color| BotSeat {
        color,
        bot: "random".to_string(),
        level: 4,
    };
    Request::NewGame {
        variant: variant.to_string(),
        mode: wish.mode.map(|(mode, _)| mode.to_string()),
        board: wish.mode.map(|(_, board)| board.to_string()),
        human: Color::White,
        bot: "random".to_string(),
        seed,
        level: 4,
        clock: wish.clock,
        people: wish.watch.then(Vec::new),
        bots: wish.watch.then(|| vec![seat(Color::White), seat(Color::Black)]),
        prepare: wish.prepare,
        series: false,
    }
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

fn play(text: &str) -> Request {
    Request::MakeMove {
        mv: mv(text),
        hold_bots: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

/// The saved games, and the unfinished one.
fn saves(host: &mut Host) -> (Vec<SaveInfo>, Option<SaveInfo>) {
    match host.handle(Request::ListSaves) {
        Response::Saves { saves, current } => (saves, current),
        other => panic!("expected the saves, got {other:?}"),
    }
}

fn load(file: &str) -> Request {
    Request::LoadGame { file: file.to_string() }
}

// ---- The unfinished game ----

#[test]
fn the_unfinished_game_is_kept_until_it_ends() {
    let dir = save_dir("kept");
    let mut first = host().with_saves(dir.clone());
    assert_eq!(saves(&mut first), (Vec::new(), None));
    snapshot(first.handle(new_game("standard", 3, Wish::default())));
    assert_eq!(saves(&mut first).1, None, "nothing has happened yet");
    let played = snapshot(first.handle(play("e2e4")));
    let (list, current) = saves(&mut first);
    let current = current.expect("the game is kept from its first move");
    assert!(list.is_empty(), "it is not one of the saved games");
    assert_eq!((current.ply, current.finished), (2, false));

    // Another run of the app goes on with it, and keeps it on.
    let mut second = host().with_saves(dir.clone());
    let again = snapshot(second.handle(load(&current.file)));
    assert_eq!(again.view.cells, played.view.cells);
    assert_eq!(again.moves, played.moves);
    snapshot(second.handle(play("d2d3")));
    assert_eq!(saves(&mut second).1.expect("still kept").ply, 4);

    // A game that has not begun does not push the unfinished one out; its first move does.
    snapshot(second.handle(new_game("fog", 3, Wish::default())));
    assert_eq!(saves(&mut second).1.expect("still there").variant, "standard");
    snapshot(second.handle(play("e2e4")));
    assert_eq!(saves(&mut second).1.expect("the new one").variant, "fog");

    snapshot(second.handle(Request::Resign));
    assert_eq!(saves(&mut second).1, None, "a game that is over is not unfinished");
}

#[test]
fn only_the_end_of_the_kept_game_removes_it() {
    let dir = save_dir("others");
    let mut host = host().with_saves(dir);
    snapshot(host.handle(new_game("standard", 5, Wish::default())));
    snapshot(host.handle(play("e2e4")));
    snapshot(host.handle(Request::Resign));
    let Response::Saved { save } = host.handle(Request::SaveGame {
        name: "finished".to_string(),
    }) else {
        panic!("the finished game can be saved");
    };
    snapshot(host.handle(new_game("fog", 5, Wish::default())));
    snapshot(host.handle(play("e2e4")));
    // Going over the finished game is no reason to forget the unfinished one.
    assert!(snapshot(host.handle(load(&save.file))).view.outcome.is_some());
    snapshot(host.handle(Request::GetView));
    let current = saves(&mut host).1.expect("the unfinished game is still there");
    assert_eq!(current.variant, "fog");
    // And it can be thrown away like any other save.
    host.handle(Request::DeleteSave { file: current.file });
    assert_eq!(saves(&mut host).1, None);
}

#[test]
fn a_damaged_unfinished_game_stops_nothing() {
    let dir = save_dir("damaged");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("autosave.json"), "{ not a game").unwrap();
    let mut host = host().with_saves(dir);
    assert_eq!(saves(&mut host), (Vec::new(), None));
    snapshot(host.handle(new_game("standard", 1, Wish::default())));
    snapshot(host.handle(play("e2e4")));
    assert!(saves(&mut host).1.is_some());
}

// ---- Clocks ----

#[test]
fn byoyomi_goes_on_after_the_main_time() {
    let time = Arc::new(AtomicU64::new(0));
    let mut host = timed_host(&time);
    let control = TimeControl {
        byoyomi_ms: 5_000,
        periods: 2,
        ..TimeControl::plain(10_000, 0)
    };
    let wish = Wish {
        clock: Some(control),
        ..Wish::default()
    };
    snapshot(host.handle(new_game("standard", 1, wish)));
    let clock = snapshot(host.handle(play("e2e4"))).clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.periods), (10_000, vec![2, 2]));
    // 13 seconds: the main time is gone, and three seconds of the first period.
    time.store(13_000, Ordering::SeqCst);
    let clock = snapshot(host.handle(Request::GetView)).clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.periods[0]), (2_000, 1));
    // A move within the period gives the whole period back.
    let clock = snapshot(host.handle(play("d2d4"))).clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.periods[0]), (5_000, 1));
    // One used up whole is lost, and after the last one the game is.
    time.store(18_001, Ordering::SeqCst);
    let clock = snapshot(host.handle(Request::GetView)).clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.periods[0]), (4_999, 0));
    time.store(23_001, Ordering::SeqCst);
    let late = snapshot(host.handle(Request::GetView));
    assert!(matches!(
        late.view.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::Timeout
        })
    ));
}

#[test]
fn a_delay_and_time_odds_are_kept_by_the_host_and_in_a_save() {
    let time = Arc::new(AtomicU64::new(0));
    let mut host = timed_host(&time).with_saves(save_dir("odds"));
    let control = TimeControl {
        delay_ms: 3_000,
        odds: Some(TimeOdds {
            color: Color::Black,
            initial_ms: 10_000,
        }),
        ..TimeControl::plain(60_000, 0)
    };
    let wish = Wish {
        clock: Some(control),
        ..Wish::default()
    };
    let clock = snapshot(host.handle(new_game("standard", 1, wish))).clock.unwrap();
    assert_eq!(clock.left_ms, [60_000, 10_000]);
    snapshot(host.handle(play("e2e4")));
    time.store(2_000, Ordering::SeqCst);
    let clock = snapshot(host.handle(Request::GetView)).clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.delay_ms), (60_000, Some(1_000)));
    time.store(5_000, Ordering::SeqCst);
    let clock = snapshot(host.handle(Request::GetView)).clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.delay_ms), (58_000, None));

    let current = saves(&mut host).1.unwrap();
    let clock = snapshot(host.handle(load(&current.file))).clock.unwrap();
    assert_eq!(clock.control, control);
    assert_eq!(clock.left_ms, [58_000, 10_000]);
}

#[test]
fn a_paused_game_stands_still() {
    let time = Arc::new(AtomicU64::new(0));
    let mut host = timed_host(&time);
    let pause = |paused| Request::Pause { paused };
    assert!(error_of(host.handle(pause(true))).contains("no game"));
    snapshot(host.handle(new_game("standard", 1, Wish::default())));
    assert!(error_of(host.handle(pause(true))).contains("no clock"));

    let wish = Wish {
        clock: Some(TimeControl::plain(10_000, 0)),
        ..Wish::default()
    };
    snapshot(host.handle(new_game("standard", 1, wish)));
    snapshot(host.handle(play("e2e4")));
    time.store(1_000, Ordering::SeqCst);
    let clock = snapshot(host.handle(pause(true))).clock.unwrap();
    assert!(clock.paused);
    time.store(600_000, Ordering::SeqCst);
    let still = snapshot(host.handle(Request::GetView));
    assert_eq!(still.clock.unwrap().left_ms[0], 9_000);
    assert!(still.view.outcome.is_none());
    assert!(error_of(host.handle(play("d2d4"))).contains("paused"));
    assert!(error_of(host.handle(Request::PlayBots)).contains("paused"));

    snapshot(host.handle(pause(false)));
    time.store(601_000, Ordering::SeqCst);
    let clock = snapshot(host.handle(play("d2d4"))).clock.unwrap();
    assert_eq!((clock.left_ms[0], clock.paused), (8_000, false));
}

// ---- Handicap ----

fn without(squares: &[&str]) -> Option<Preparation> {
    Some(Preparation {
        handicap: squares.iter().map(|square| square.parse().unwrap()).collect(),
        ..Preparation::default()
    })
}

fn handicapped(variant: &str, squares: &[&str]) -> Request {
    new_game(
        variant,
        2,
        Wish {
            prepare: without(squares),
            ..Wish::default()
        },
    )
}

/// Whether anything stands on `square` in what the player sees.
fn stands(game: &Snapshot, square: &str) -> bool {
    let square: Square = square.parse().unwrap();
    let index = usize::from(square.rank) * usize::from(game.view.width) + usize::from(square.file);
    matches!(game.view.cells[index], ViewCell::Piece { .. })
}

#[test]
fn pieces_are_given_away_before_the_game() {
    let dir = save_dir("handicap");
    let mut host = host().with_saves(dir);
    let game = snapshot(host.handle(handicapped("standard", &["d8"])));
    assert!(!stands(&game, "d8") && stands(&game, "e8") && stands(&game, "d1"));
    snapshot(host.handle(play("e2e4")));
    // The save says so too, and the game comes back without the queen.
    let current = saves(&mut host).1.unwrap();
    assert!(!stands(&snapshot(host.handle(load(&current.file))), "d8"));
    let origin = current.origin.expect("a PGN can say how this game began");
    assert_eq!((origin.handicap, origin.mode), (vec!["d8".parse().unwrap()], None));

    // In xiangqi, in the fog and in a game of modes as well.
    assert!(!stands(
        &snapshot(host.handle(handicapped("xiangqi", &["b10", "h10"]))),
        "b10"
    ));
    let fog = snapshot(host.handle(handicapped("fog", &["a1", "h1"])));
    assert!(!stands(&fog, "a1") && !stands(&fog, "h1"));
    let wish = Wish {
        mode: Some(("classic+fog", "square-8")),
        prepare: without(&["b1"]),
        ..Wish::default()
    };
    assert!(!stands(&snapshot(host.handle(new_game("", 2, wish))), "b1"));
}

#[test]
fn a_handicap_game_comes_back_from_its_text() {
    let mut host = host();
    let mut read = |given: Option<Preparation>| {
        let header = given.map_or(String::new(), |prepare| {
            let json = serde_json::to_string(&prepare).unwrap().replace('"', "\\\"");
            format!("[Prepare \"{json}\"]\n")
        });
        host.handle(Request::ImportGame {
            text: format!("[Variant \"standard\"]\n{header}\n1. e4 e5 2. Nf3 *"),
            human: None,
            bot: "random".to_string(),
            level: 4,
            seed: 1,
        })
    };
    let game = snapshot(read(without(&["d8"])));
    assert_eq!(game.view.ply, 3);
    assert!(!stands(&game, "d8") && stands(&game, "f3"));
    assert!(stands(&snapshot(read(None)), "d8"));
    assert!(error_of(read(without(&["e8"]))).contains("royal"));
}

#[test]
fn what_cannot_be_given_away_is_refused() {
    let mut host = host();
    for (variant, squares, why) in [
        ("standard", &["e8"][..], "royal"),
        ("standard", &["e4"][..], "e4"),
        ("horde", &["e8"][..], "royal"),
    ] {
        let message = error_of(host.handle(handicapped(variant, squares)));
        assert!(message.contains(why), "{variant} {squares:?}: {message}");
    }
    let army = Preparation {
        others: Some(ArmySource::Random),
        ..without(&["a1"]).unwrap()
    };
    let wish = Wish {
        mode: Some(("classic", "square-8")),
        prepare: Some(army),
        ..Wish::default()
    };
    error_of(host.handle(new_game("", 2, wish)));
}

// ---- Bots among themselves ----

#[test]
fn bots_play_each_other_one_turn_at_a_time() {
    let dir = save_dir("bots");
    let mut host = host().with_saves(dir);
    let wish = || Wish {
        watch: true,
        ..Wish::default()
    };
    let start = snapshot(host.handle(new_game("standard", 9, wish())));
    assert_eq!(start.view.ply, 0, "nothing moves until it is asked to");
    assert!(start.players.iter().all(|player| player.bot.is_some() && !player.you));
    assert!(start.view.legal_moves.is_empty(), "whoever watches has nothing to play");
    for turn in 1..=4 {
        assert_eq!(snapshot(host.handle(Request::PlayBots)).view.ply, turn);
    }
    for request in [play("e2e4"), Request::Resign, Request::OfferDraw] {
        assert!(error_of(host.handle(request)).contains("only bots"));
    }
    // The board can be watched from the other side.
    let turned = snapshot(host.handle(Request::TakeSeat { color: Color::Black }));
    assert_eq!((turned.view.perspective, turned.view.ply), (Color::Black, 4));

    let current = saves(&mut host).1.expect("such a game is kept too");
    assert!(current.people.is_empty());
    let again = snapshot(host.handle(load(&current.file)));
    assert_eq!(again.view.ply, 4, "loading it moves nothing");
    let mut game = again;
    for _ in 0..1_200 {
        if game.view.outcome.is_some() {
            break;
        }
        game = snapshot(host.handle(Request::PlayBots));
    }
    assert!(game.view.outcome.is_some(), "the game comes to an end");
}

#[test]
fn watching_bots_in_the_fog_shows_one_side_only() {
    // What is sent is the view of the side it is watched from, as a player of that colour gets it.
    let mut host = host();
    let wish = Wish {
        watch: true,
        ..Wish::default()
    };
    snapshot(host.handle(new_game("fog", 4, wish)));
    for _ in 0..12 {
        // Also from the side that is not to move.
        for color in [Color::White, Color::Black] {
            let game = snapshot(host.handle(Request::TakeSeat { color }));
            assert_eq!(game.view.perspective, color);
            assert!(game.view.legal_moves.is_empty());
            for record in game.moves.iter().filter(|record| record.color != color) {
                assert!(
                    record.notation.is_none() || record.notation.as_deref() == Some("--"),
                    "a move of the other side is written down: {record:?}"
                );
            }
        }
        snapshot(host.handle(Request::PlayBots));
    }
}

// ---- Rooms ----

fn open_room(clock: Option<TimeControl>, prepare: Option<Preparation>) -> Request {
    Request::OpenRoom {
        variant: "standard".to_string(),
        mode: None,
        board: None,
        color: Some(Color::White),
        clock,
        name: "Ann".to_string(),
        bot: None,
        level: None,
        guests: None,
        prepare,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    }
}

#[test]
fn guests_cannot_send_what_is_for_the_computer_of_the_host() {
    let mut host = host();
    let odds = TimeControl {
        odds: Some(TimeOdds {
            color: Color::Black,
            initial_ms: 10_000,
        }),
        ..TimeControl::plain(60_000, 0)
    };
    // What the people of a room give each other goes with them, not with a colour (roadmap 46).
    assert!(error_of(host.handle(open_room(Some(odds), None))).contains("'odds'"));
    assert!(error_of(host.handle(open_room(None, without(&["d8"])))).contains("'odds'"));
    assert!(matches!(host.handle(open_room(None, None)), Response::Room { .. }));
    let (joined, _) = host.handle_from(
        Client::Peer(1),
        Request::JoinRoom {
            name: "Bob".to_string(),
        },
    );
    assert!(matches!(joined, Response::Joined { .. }), "{joined:?}");
    for request in [
        Request::Pause { paused: true },
        Request::ListLessons,
        Request::StartLesson {
            id: "rook".to_string(),
            step: 1,
        },
        Request::LessonMove { mv: mv("a1a7") },
        Request::LessonHint,
        Request::ListSaves,
    ] {
        let (response, _) = host.handle_from(Client::Peer(1), request.clone());
        let message = error_of(response);
        assert!(message.contains("remote player"), "{request:?}: {message}");
    }
    // Nor does the clock of a room stop because the host wants it to.
    assert!(error_of(host.handle(Request::Pause { paused: true })).contains("only available"));
}

// ---- Lessons ----

fn lesson(response: Response) -> LessonView {
    match response {
        Response::Lesson { lesson, .. } | Response::LessonBoard { lesson } => lesson,
        other => panic!("expected a lesson, got {other:?}"),
    }
}

fn start(id: &str, step: usize) -> Request {
    Request::StartLesson {
        id: id.to_string(),
        step: u32::try_from(step).unwrap(),
    }
}

#[test]
fn every_lesson_is_solved_by_its_solution() {
    let catalog = catalog();
    let mut host = Host::new(catalog.clone());
    assert!(catalog.lessons().len() >= 25);
    for one in catalog.lessons() {
        for (index, step) in one.steps.iter().enumerate() {
            let name = format!("{} {}", one.id, index + 1);
            let shown = lesson(host.handle(start(&one.id, index + 1)));
            assert_eq!(shown.state, PuzzleState::Solving, "{name}");
            for (done, planned) in step.solution.iter().enumerate() {
                let hint = match host.handle(Request::LessonHint) {
                    Response::Best { mv: Some(mv), .. } => mv,
                    other => panic!("{name}: expected a hint, got {other:?}"),
                };
                assert_eq!(hint, *planned, "{name}: the hint follows the solution");
                let board = lesson(host.handle(Request::LessonMove { mv: planned.clone() }));
                let last = done + 1 == step.solution.len();
                let expected = if last {
                    PuzzleState::Solved
                } else {
                    PuzzleState::Solving
                };
                assert_eq!(board.state, expected, "{name}: after {planned}");
            }
        }
    }
}

#[test]
fn no_first_move_of_a_reach_step_gives_a_lesson_away() {
    // A step of several moves cannot be done in fewer: it would teach nothing.
    let catalog = catalog();
    for one in catalog.lessons() {
        for step in &one.steps {
            if let LessonGoal::Reach { targets, moves } = &step.goal {
                assert!(usize::try_from(*moves).unwrap() >= targets.len(), "{}", one.id);
            }
        }
    }
}

#[test]
fn a_wrong_move_of_a_lesson_is_taken_back() {
    let mut host = host();
    assert!(error_of(host.handle(Request::LessonMove { mv: mv("a1a8") })).contains("no lesson"));
    for (id, step) in [("rook", 9), ("rook", 0), ("nothing", 1)] {
        error_of(host.handle(start(id, step)));
    }
    let first = lesson(host.handle(start("mate", 1)));
    let wrong = lesson(host.handle(Request::LessonMove { mv: mv("a1a7") }));
    assert_eq!(wrong.state, PuzzleState::Wrong);
    assert_eq!(wrong.board.view.cells, first.board.view.cells);
    assert!(error_of(host.handle(Request::LessonMove { mv: mv("a1b7") })).contains("illegal"));
    let right = lesson(host.handle(Request::LessonMove { mv: mv("a1a8") }));
    assert_eq!(right.state, PuzzleState::Solved);
    error_of(host.handle(Request::LessonMove { mv: mv("a8a1") }));

    // Squares to reach: both, within the moves the step gives.
    let both = lesson(host.handle(start("rook", 2)));
    assert_eq!((both.targets.len(), both.moves_left), (2, Some(2)));
    let one = lesson(host.handle(Request::LessonMove { mv: mv("d4d7") }));
    assert_eq!((one.targets.len(), one.moves_left), (1, Some(1)));
    let again = lesson(host.handle(Request::LessonMove { mv: mv("d7d6") }));
    assert_eq!((again.state, again.targets.len()), (PuzzleState::Wrong, 2));
    assert_eq!(again.moves_left, Some(2));
}

#[test]
fn a_lesson_leaves_the_game_alone() {
    let mut host = host();
    snapshot(host.handle(new_game("standard", 1, Wish::default())));
    let before = snapshot(host.handle(play("e2e4")));
    lesson(host.handle(start("rook", 1)));
    lesson(host.handle(Request::LessonMove { mv: mv("a1a7") }));
    let after = snapshot(host.handle(Request::GetView));
    assert_eq!(after.view, before.view);
}

// ---- The duck ----

#[test]
fn the_duck_is_written_down_and_read_back() {
    let mut host = host();
    let game = |response| snapshot(response);
    game(host.handle(new_game("duck", 6, Wish::default())));
    let half = game(host.handle(play("e2e4")));
    let turn = half.view.continuation.expect("the duck is still to be placed");
    assert!(turn.duck);
    assert_eq!(half.view.to_move, Color::White);
    let done = game(host.handle(play("e5e5*duck")));
    assert_eq!(done.moves[0].notation.as_deref(), Some("e4 → &e5"));

    let text = "[Variant \"Duck Chess\"]\n\n1. e4→&e5 d5→&d3 2. exd5→&d6 *";
    let read = game(host.handle(Request::ImportGame {
        text: text.to_string(),
        human: None,
        bot: "random".to_string(),
        level: 4,
        seed: 1,
    }));
    assert_eq!(read.view.ply, 3);
    assert_eq!(read.moves[2].notation.as_deref(), Some("exd5 → &d6"));
}
