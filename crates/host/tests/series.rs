//! Roadmap 27: a match of two games for points, the colours swapped in between.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, Outcome, Rng, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{Event, Request, Response, SeriesView, Snapshot, TimeControl};
use chess_host::{Client, Host};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn new_game(variant: &str, human: Color) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
        human,
        bot: "random".to_string(),
        seed: 5,
        level: 4,
        clock: None,
        people: None,
        bots: None,
        series: true,
        prepare: None,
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

fn series(game: &Snapshot) -> &SeriesView {
    game.series.as_ref().expect("a game of a match")
}

/// Plays random moves for whoever is at this computer until the game is over.
fn play_out(host: &mut Host, mut game: Snapshot, rng: &mut Rng) -> Snapshot {
    while game.view.outcome.is_none() {
        let moves = &game.view.legal_moves;
        let mv = moves[rng.index(moves.len())].clone();
        game = snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
    }
    game
}

#[test]
fn both_games_of_a_match_count_and_the_colours_are_swapped() {
    let mut rng = Rng::new(8);
    let mut host = host();
    let start = snapshot(host.handle(new_game("commander-total", Color::White)));
    assert_eq!(start.view.perspective, Color::White);
    let first = series(&start);
    assert_eq!((first.game, first.games, first.decided), (1, 2, false));
    assert_eq!((&first.earlier[..], &first.total[..]), (&[0, 0][..], &[0, 0][..]));
    assert!(
        start.view.earlier_points.is_empty(),
        "the first game does not decide the match"
    );
    assert!(
        error_of(host.handle(Request::Rematch)).contains("not over"),
        "the second game waits for the first"
    );

    let over = play_out(&mut host, start, &mut rng);
    let scored = over.view.points.clone();
    assert_eq!(series(&over).total, scored);
    assert!(!series(&over).decided && series(&over).winner.is_none());

    let second = snapshot(host.handle(Request::Rematch));
    assert_eq!(second.view.perspective, Color::Black, "the player has the other side");
    assert!(second.player(Color::White).is_some_and(|player| player.bot.is_some()));
    assert_eq!(second.view.to_move, Color::Black, "the bot has opened the game");
    assert_eq!(series(&second).game, 2);
    assert_eq!(series(&second).earlier, [scored[1], scored[0]]);
    // The players and the bot of the last game know what is at stake (roadmap 30).
    assert_eq!(second.view.earlier_points, [scored[1], scored[0]]);

    let over = play_out(&mut host, second, &mut rng);
    let last = series(&over);
    assert!(last.decided);
    assert_eq!(
        last.total,
        [scored[1] + over.view.points[0], scored[0] + over.view.points[1]]
    );
    let winner = match last.total[0].cmp(&last.total[1]) {
        std::cmp::Ordering::Greater => Some(Color::White),
        std::cmp::Ordering::Less => Some(Color::Black),
        std::cmp::Ordering::Equal => None,
    };
    assert_eq!(last.winner, winner);
    assert!(
        error_of(host.handle(Request::Rematch)).contains("the match is over"),
        "there is no third game"
    );
}

#[test]
fn giving_up_a_game_of_a_match_costs_the_commander() {
    let mut host = host();
    host.handle(new_game("commander-total", Color::White));
    let over = snapshot(host.handle(Request::Resign));
    assert_eq!(series(&over).total, [0, 200], "the Commander and the bonus");
    // The player gives up both games: the bot has it twice.
    snapshot(host.handle(Request::Rematch));
    let over = snapshot(host.handle(Request::Resign));
    let last = series(&over);
    assert!(last.decided);
    assert_eq!(last.winner, Some(Color::White), "the bot had White in the second game");
    assert_eq!(last.total[0] - over.view.points[0], 400);
}

/// Janggi counts the pieces kept, not the ones taken.
#[test]
fn only_points_for_the_pieces_taken_make_a_match() {
    let mut host = host();
    for variant in ["open", "commander-chess", "janggi"] {
        let error = error_of(host.handle(new_game(variant, Color::White)));
        assert!(error.contains("points"), "{variant}: {error}");
    }
    let single = Request::NewGame {
        variant: "commander-total".to_string(),
        mode: None,
        board: None,
        human: Color::White,
        bot: "random".to_string(),
        seed: 5,
        level: 4,
        clock: None,
        people: None,
        bots: None,
        series: false,
        prepare: None,
    };
    assert!(snapshot(host.handle(single)).series.is_none());
    host.handle(Request::Resign);
    assert!(error_of(host.handle(Request::Rematch)).contains("not part of a match"));
}

#[test]
fn two_people_at_one_computer_change_sides_with_fresh_clocks() {
    let time = Arc::new(AtomicU64::new(0));
    let clock = Arc::clone(&time);
    let mut host = host().with_time(move || clock.load(Ordering::SeqCst));
    let control = TimeControl::plain(60_000, 0);
    let start = snapshot(host.handle(Request::NewGame {
        variant: "commander-total-fog".to_string(),
        mode: None,
        board: None,
        human: Color::Black,
        bot: String::new(),
        seed: 5,
        level: 4,
        clock: Some(control),
        people: Some(vec![Color::Black, Color::White]),
        bots: None,
        series: true,
        prepare: None,
    }));
    assert_eq!(start.view.perspective, Color::White, "White moves first");
    let mv = start.view.legal_moves[0].clone();
    snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
    // Black runs out of time: White has what taking the Commander brings.
    time.store(61_000, Ordering::SeqCst);
    let over = snapshot(host.handle(Request::GetView));
    assert!(matches!(
        over.view.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Timeout
        })
    ));
    assert_eq!(series(&over).total, [200, 0]);
    let second = snapshot(host.handle(Request::Rematch));
    assert_eq!(second.view.perspective, Color::White);
    assert!(second.players.iter().all(|player| player.bot.is_none()));
    assert_eq!(
        second.clock.as_ref().expect("the same time control").left_ms,
        [60_000, 60_000]
    );
    assert_eq!(series(&second).earlier, [0, 200], "White now is the one who had Black");
}

#[test]
fn a_match_is_saved_and_taken_back_like_any_game() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("series");
    let _ = std::fs::remove_dir_all(&dir);
    let mut host = host().with_saves(dir.clone());
    host.handle(new_game("commander-total", Color::White));
    host.handle(Request::Resign);
    let second = snapshot(host.handle(Request::Rematch));
    let mv = second.view.legal_moves[0].clone();
    let played = snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
    let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
        panic!("expected a save")
    };
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!(back.series, second.series);

    host.handle(new_game("commander-total", Color::White));
    let loaded = snapshot(host.handle(Request::LoadGame {
        file: save.file.clone(),
    }));
    assert_eq!(loaded.series, played.series);
    assert_eq!(series(&loaded).earlier, [200, 0]);
    assert_eq!(loaded.view, played.view);
    // The match goes on to its end from there.
    let over = snapshot(host.handle(Request::Resign));
    assert!(series(&over).decided);

    // A file that asks for a game no match has is refused.
    let path = dir.join(&save.file);
    let text = std::fs::read_to_string(&path).expect("the save is there");
    let (head, tail) = text.split_once("\"game\": 2").expect("the match is in the file");
    std::fs::write(&path, format!("{head}\"game\": 7{tail}")).expect("the save folder is ours");
    let error = error_of(host.handle(Request::LoadGame { file: save.file }));
    assert!(error.contains("no game 7"), "{error}");
}

fn open_room(host: &mut Host, variant: &str) {
    let opened = host.handle(Request::OpenRoom {
        variant: variant.to_string(),
        mode: None,
        board: None,
        color: Some(Color::White),
        clock: None,
        name: "Ann".to_string(),
        bot: None,
        level: None,
        guests: None,
        series: true,
        prepare: None,
        own_armies: false,
        ban_turns: None,
        odds: None,
    });
    match opened {
        Response::Room { room } => assert!(room.series),
        other => panic!("expected a room, got {other:?}"),
    }
}

fn join(host: &mut Host, peer: u32) -> Snapshot {
    let name = "Bob".to_string();
    match host.handle_from(Client::Peer(peer), Request::JoinRoom { name }).0 {
        Response::Joined {
            game: Some(game), room, ..
        } => {
            assert!(room.series);
            game
        }
        other => panic!("expected a seat, got {other:?}"),
    }
}

/// Both people of the room ask for the next game; the guest `peer` last. Returns its snapshots.
fn rematch(host: &mut Host, peer: u32) -> (Snapshot, Snapshot) {
    assert!(matches!(host.handle(Request::Rematch), Response::Room { .. }));
    let (response, events) = host.handle_from(Client::Peer(peer), Request::Rematch);
    let told = events
        .into_iter()
        .find_map(|(client, event)| match event {
            Event::Game { game, .. } if client == Client::Local => Some(game),
            _ => None,
        })
        .expect("the creator is told of the new game");
    (told, snapshot(response))
}

#[test]
fn a_room_plays_match_after_match() {
    let mut host = host();
    open_room(&mut host, "commander-total");
    assert_eq!(series(&join(&mut host, 1)).game, 1);
    // The guest gives up the first game, the creator the second one.
    host.handle_from(Client::Peer(1), Request::Resign);
    let (creator, guest) = rematch(&mut host, 1);
    assert_eq!(creator.view.perspective, Color::Black);
    assert_eq!(guest.view.perspective, Color::White);
    assert_eq!(creator.series, guest.series, "the points are the same for both");
    assert_eq!(series(&creator).earlier, [0, 200], "the creator won the first game");
    let over = snapshot(host.handle(Request::Resign));
    assert!(series(&over).decided);
    assert_eq!(series(&over).winner, None, "200 all");
    // Asking again starts another match.
    let (creator, _) = rematch(&mut host, 1);
    assert_eq!((series(&creator).game, &series(&creator).earlier[..]), (1, &[0, 0][..]));

    // The guest leaves between the games; whoever comes next starts from nothing.
    host.handle_from(Client::Peer(1), Request::Resign);
    host.handle_from(Client::Peer(1), Request::LeaveRoom);
    let game = join(&mut host, 2);
    assert_eq!((series(&game).game, &series(&game).earlier[..]), (1, &[0, 0][..]));
}

#[test]
fn the_points_of_a_match_tell_nothing_the_fog_hides() {
    let mut rng = Rng::new(11);
    let mut host = host();
    open_room(&mut host, "commander-total-fog");
    join(&mut host, 1);
    let mut untold = 0;
    for round in 1..=2 {
        loop {
            let white = if round == 1 { Client::Local } else { Client::Peer(1) };
            let black = if round == 1 { Client::Peer(1) } else { Client::Local };
            let views = [white, black].map(|client| snapshot(host.handle_from(client, Request::GetView).0));
            if views[0].view.outcome.is_some() {
                assert_eq!(views[0].series, views[1].series, "nothing is hidden any more");
                break;
            }
            for view in &views {
                let known = series(view);
                for side in 0..2 {
                    assert_eq!(known.total[side], known.earlier[side] + view.view.points[side]);
                }
                assert!(!known.decided && known.winner.is_none());
            }
            untold += usize::from(views[0].series != views[1].series);
            let side = usize::from(views[1].view.to_move == Color::Black);
            let moves = &views[side].view.legal_moves;
            let mv = moves[rng.index(moves.len())].clone();
            host.handle_from([white, black][side], Request::MakeMove { mv, hold_bots: false });
        }
        if round == 1 {
            rematch(&mut host, 1);
        }
    }
    assert!(untold > 0, "both sides always knew the same: the test shows nothing");
}
