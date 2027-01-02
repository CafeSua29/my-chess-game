//! Roadmap 16 on the host: what every chess game has. Moves shown before the bot answers,
//! takebacks, draw offers, going over the game, hints.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use chess_core::{Color, DrawReason, Move, Outcome, PlayerView, ViewCell, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{Event, Request, RequestEnvelope, Response, Snapshot, TimeControl};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn host() -> Host {
    Host::new(catalog())
}

fn new_game(variant: &str, human: Color, bot: &str, seed: u32) -> Request {
    game_request(variant, None, human, bot, seed, chess_brain::DEFAULT_LEVEL, None)
}

/// `NewGame` with everything: `mode` is a mode and a board.
fn game_request(
    variant: &str,
    mode: Option<(&str, &str)>,
    human: Color,
    bot: &str,
    seed: u32,
    level: u32,
    clock: Option<TimeControl>,
) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: mode.map(|(mode, _)| mode.to_string()),
        board: mode.map(|(_, board)| board.to_string()),
        human,
        bot: bot.to_string(),
        seed,
        level,
        clock,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

fn make_move(mv: Move) -> Request {
    Request::MakeMove { mv, hold_bots: false }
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

fn position(response: Response) -> PlayerView {
    match response {
        Response::Position { view, .. } => view,
        other => panic!("expected a position, got {other:?}"),
    }
}

/// A host with a room on `variant`: the local player has White, guest 1 has Black.
fn room(variant: &str) -> Host {
    let mut host = host();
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
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    });
    assert!(matches!(opened, Response::Room { .. }), "{opened:?}");
    let (joined, _) = host.handle_from(
        Client::Peer(1),
        Request::JoinRoom {
            name: "Bob".to_string(),
        },
    );
    assert!(matches!(joined, Response::Joined { .. }), "{joined:?}");
    host
}

/// The material of `color` in a view, royal pieces left out.
fn material(catalog: &Catalog, view: &PlayerView, color: Color) -> u32 {
    view.cells
        .iter()
        .filter_map(|cell| match cell {
            ViewCell::Piece { color: owner, kind, .. } if *owner == color => {
                let piece = catalog.pieces().iter().find(|piece| piece.id == *kind)?;
                (!piece.royal).then_some(piece.value)
            }
            _ => None,
        })
        .sum()
}

#[test]
fn a_held_move_shows_at_once_and_the_bot_answers_on_request() {
    let mut host = host();
    snapshot(host.handle(new_game("open", Color::White, "random", 3)));
    let shown = snapshot(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: true,
    }));
    assert_eq!((shown.view.ply, shown.view.to_move), (1, Color::Black));
    assert_eq!(shown.moves.len(), 1);
    assert!(shown.view.legal_moves.is_empty());
    // While the bot has not moved, it is not the player's turn.
    assert!(error_of(host.handle(make_move(mv("d2d4")))).contains("not your turn"));
    let answered = snapshot(host.handle(Request::PlayBots));
    assert_eq!((answered.view.ply, answered.view.to_move), (2, Color::White));
    assert_eq!(answered.moves.len(), 2);
    // Asking again changes nothing.
    assert_eq!(snapshot(host.handle(Request::PlayBots)).view.ply, 2);

    // The field is left out of the JSON when false, and read when present.
    let line = r#"{"id":3,"req":{"type":"MakeMove","mv":{"from":{"file":4,"rank":1},"to":{"file":4,"rank":3}},"hold_bots":true}}"#;
    let envelope: RequestEnvelope = serde_json::from_str(line).unwrap();
    assert_eq!(
        envelope.req,
        Request::MakeMove {
            mv: mv("e2e4"),
            hold_bots: true
        }
    );
    assert_eq!(serde_json::to_string(&envelope).unwrap(), line);

    // In a room the bots answer at once; there is nothing to ask for.
    let mut host = room("open");
    assert!(error_of(host.handle(Request::PlayBots)).contains("at once"));
}

#[test]
fn a_takeback_undoes_the_last_turn_and_the_bot_reply() {
    let mut host = host();
    assert!(error_of(host.handle(Request::Takeback)).contains("no game"));
    snapshot(host.handle(new_game("open", Color::White, "random", 5)));
    assert!(error_of(host.handle(Request::Takeback)).contains("no move of yours"));
    let first = snapshot(host.handle(make_move(mv("e2e4"))));
    snapshot(host.handle(make_move(mv("d2d4"))));
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!(
        back.view, first.view,
        "back to the position after the bot's first reply"
    );
    assert_eq!(back.moves, first.moves);
    let start = snapshot(host.handle(Request::Takeback));
    assert_eq!((start.view.ply, start.moves.len()), (0, 0));
    assert!(error_of(host.handle(Request::Takeback)).contains("no move of yours"));
    // The game goes on from there.
    assert_eq!(snapshot(host.handle(make_move(mv("g1f3")))).view.ply, 2);

    // Playing Black, the bot's first move stays.
    let mut host = self::host();
    let opening = snapshot(host.handle(new_game("open", Color::Black, "random", 8)));
    assert_eq!(opening.moves.len(), 1);
    let reply = opening.view.legal_moves[0].clone();
    snapshot(host.handle(make_move(reply)));
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!(
        (back.view.ply, back.view.to_move, back.moves.len()),
        (1, Color::Black, 1)
    );
    assert_eq!(back.view, opening.view);

    // A resigned game comes back to life. In a room a takeback is a request (roadmap 17).
    let mut host = self::host();
    snapshot(host.handle(new_game("open", Color::White, "random", 9)));
    snapshot(host.handle(make_move(mv("e2e4"))));
    assert!(snapshot(host.handle(Request::Resign)).view.outcome.is_some());
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!((back.view.outcome, back.view.ply), (None, 0));
    let mut host = room("open");
    assert!(error_of(host.handle(Request::Takeback)).contains("no move of yours"));
}

#[test]
fn a_takeback_in_the_fog_replays_what_the_bot_remembers() {
    let mut host = host();
    let mut view = snapshot(host.handle(new_game("fog", Color::White, "alphabeta", 12))).view;
    for _ in 0..4 {
        view = snapshot(host.handle(make_move(view.legal_moves[0].clone()))).view;
        if view.outcome.is_some() {
            break;
        }
    }
    let ply = view.ply;
    let back = snapshot(host.handle(Request::Takeback)).view;
    assert_eq!(back.ply, ply - 2);
    assert!(
        back.cells.iter().any(|cell| matches!(cell, ViewCell::Fog)),
        "still in the fog"
    );
    // The bot answers the next move as usual.
    let next = snapshot(host.handle(make_move(back.legal_moves[0].clone()))).view;
    assert_eq!(next.ply, ply);
}

#[test]
fn a_takeback_keeps_the_time_on_the_clocks_but_not_after_a_flag() {
    let time = Arc::new(AtomicU64::new(0));
    let clock_time = Arc::clone(&time);
    let mut host = host().with_time(move || clock_time.load(Ordering::SeqCst));
    let control = TimeControl::plain(10_000, 0);
    snapshot(host.handle(game_request("open", None, Color::White, "random", 4, 4, Some(control))));
    snapshot(host.handle(make_move(mv("e2e4"))));
    time.store(3_000, Ordering::SeqCst);
    snapshot(host.handle(make_move(mv("d2d4"))));
    time.store(5_000, Ordering::SeqCst);
    let back = snapshot(host.handle(Request::Takeback));
    let clock = back.clock.expect("a clock");
    assert_eq!(
        (clock.left_ms[0], clock.running),
        (5_000, Some(Color::White)),
        "3 s, then 2 s more"
    );
    // Out of time: no way back.
    time.store(20_000, Ordering::SeqCst);
    let flagged = snapshot(host.handle(Request::GetView));
    assert!(matches!(
        flagged.view.outcome,
        Some(Outcome::Win {
            reason: WinReason::Timeout,
            ..
        })
    ));
    assert!(error_of(host.handle(Request::Takeback)).contains("on time"));
}

/// Against the `random` bot on an 8x8 board: takes the most valuable piece in reach each turn
/// until White leads by what makes the bot take a draw. Returns the view then.
fn drive_until_ahead(host: &mut Host, catalog: &Catalog) -> PlayerView {
    let mut view = snapshot(host.handle(Request::GetView)).view;
    for _ in 0..120 {
        if view.outcome.is_some() {
            break;
        }
        let lead =
            i64::from(material(catalog, &view, Color::White)) - i64::from(material(catalog, &view, Color::Black));
        if lead >= chess_brain::draw::ACCEPT_WHEN_BEHIND {
            break;
        }
        let value_taken =
            |candidate: &Move| match &view.cells[usize::from(candidate.to.rank) * 8 + usize::from(candidate.to.file)] {
                // Taking the king would end the game: keep it for last.
                ViewCell::Piece {
                    color: Color::Black,
                    kind,
                    ..
                } => catalog
                    .pieces()
                    .iter()
                    .find(|piece| piece.id == *kind)
                    .map_or(0, |piece| if piece.royal { 0 } else { piece.value + 1 }),
                _ => 0,
            };
        let best = view
            .legal_moves
            .iter()
            .max_by_key(|candidate| value_taken(candidate))
            .cloned()
            .expect("a move");
        view = snapshot(host.handle(make_move(best))).view;
    }
    view
}

#[test]
fn a_bot_refuses_a_draw_when_even_and_takes_it_when_behind() {
    let catalog = catalog();
    let mut host = host();
    snapshot(host.handle(new_game("open", Color::White, "random", 21)));
    let refused = snapshot(host.handle(Request::OfferDraw));
    assert_eq!((refused.view.outcome, refused.draw_offer), (None, None));
    // One offer per turn.
    assert!(error_of(host.handle(Request::OfferDraw)).contains("play a move"));
    // A bot has no offer to decline.
    assert!(error_of(host.handle(Request::DeclineDraw)).contains("none to decline"));

    // Take whatever is worth most until the random bot is well behind, then offer again.
    snapshot(host.handle(make_move(mv("e2e4"))));
    let view = drive_until_ahead(&mut host, &catalog);
    assert!(
        view.outcome.is_none(),
        "the game ended before the bot fell behind: {:?}",
        view.outcome
    );
    let agreed = snapshot(host.handle(Request::OfferDraw));
    assert_eq!(
        agreed.view.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::Agreement
        })
    );
    assert!(error_of(host.handle(Request::OfferDraw)).contains("over"));
}

#[test]
fn the_unfair_level_never_takes_a_draw_and_bots_answer_for_more_players() {
    let mut host = host();
    snapshot(host.handle(game_request(
        "fog",
        None,
        Color::White,
        "alphabeta",
        2,
        chess_brain::UNFAIR_LEVEL,
        None,
    )));
    assert_eq!(snapshot(host.handle(Request::OfferDraw)).view.outcome, None);

    let mut host = self::host();
    snapshot(host.handle(game_request(
        "",
        Some(("classic", "cross-12")),
        Color::White,
        "random",
        2,
        4,
        None,
    )));
    // Roadmap 17: with more players every bot answers at once; at the start none takes it.
    let refused = snapshot(host.handle(Request::OfferDraw));
    assert_eq!((refused.view.outcome, refused.draw_offer), (None, None));
    assert!(error_of(host.handle(Request::OfferDraw)).contains("already offered"));
}

#[test]
fn in_a_room_a_draw_is_offered_then_accepted_declined_or_dropped_by_a_move() {
    let mut host = room("open");
    let (offered, events) = host.handle_from(Client::Local, Request::OfferDraw);
    assert_eq!(snapshot(offered).draw_offer.map(|offer| offer.by), Some(Color::White));
    match &events[..] {
        [(Client::Peer(1), Event::View { game })] => {
            assert_eq!(game.draw_offer.as_ref().map(|offer| offer.by), Some(Color::White))
        }
        other => panic!("the guest must hear of the offer: {other:?}"),
    }
    assert!(error_of(host.handle(Request::OfferDraw)).contains("still waiting"));
    assert!(error_of(host.handle(Request::DeclineDraw)).contains("no draw offer"));
    // The guest declines.
    let (declined, events) = host.handle_from(Client::Peer(1), Request::DeclineDraw);
    assert_eq!(snapshot(declined).draw_offer, None);
    assert!(matches!(&events[..], [(Client::Local, Event::View { game })] if game.draw_offer.is_none()));
    // Not again before a move of one's own.
    assert!(error_of(host.handle(Request::OfferDraw)).contains("play a move"));

    // The guest offers; a move of the other player drops the offer.
    let (_, _) = host.handle_from(Client::Peer(1), Request::OfferDraw);
    let (moved, _) = host.handle_from(Client::Local, make_move(mv("e2e4")));
    assert_eq!(snapshot(moved).draw_offer, None);

    // White offers again after its move; Black accepts by offering too.
    let (_, _) = host.handle_from(Client::Peer(1), make_move(mv("e7e5")));
    let (_, _) = host.handle_from(Client::Local, Request::OfferDraw);
    let (accepted, events) = host.handle_from(Client::Peer(1), Request::OfferDraw);
    let draw = Some(Outcome::Draw {
        reason: DrawReason::Agreement,
    });
    let accepted = snapshot(accepted);
    assert_eq!((accepted.view.outcome, accepted.draw_offer), (draw, None));
    assert!(matches!(&events[..], [(Client::Local, Event::View { game })] if game.view.outcome == draw));
}

/// While the game runs, a position of the move list is the view that player was sent when that
/// turn ended, no more: checked on fog games in a room, where each player is sent a view at the end
/// of every turn (the reply to its move, the event of the opponent's).
fn check_sent_view(host: &mut Host, variant: &str, client: Client, turns: usize, view: &PlayerView) {
    if view.outcome.is_some() {
        return;
    }
    let mut expected = view.clone();
    expected.legal_moves.clear();
    expected.continuation = None;
    let turn = u32::try_from(turns).unwrap();
    let (shown, _) = host.handle_from(client, Request::GetPosition { turn, eyes: None });
    assert_eq!(position(shown), expected, "{variant}: {client:?} after {turns} turns");
}

#[test]
fn going_over_a_game_shows_nothing_the_player_was_not_shown() {
    for variant in ["fog", "ambush-fog", "forest-fog"] {
        let mut host = room(variant);
        for client in [Client::Local, Client::Peer(1)] {
            let start = snapshot(host.handle_from(client, Request::GetView).0);
            check_sent_view(&mut host, variant, client, start.moves.len(), &start.view);
        }
        let mut seed = 7usize;
        for _ in 0..60 {
            let white = snapshot(host.handle_from(Client::Local, Request::GetView).0);
            if white.view.outcome.is_some() {
                break;
            }
            let client = if white.view.to_move == Color::White {
                Client::Local
            } else {
                Client::Peer(1)
            };
            let view = snapshot(host.handle_from(client, Request::GetView).0).view;
            seed = seed.wrapping_mul(31).wrapping_add(17);
            let choice = view.legal_moves[seed % view.legal_moves.len()].clone();
            let (response, events) = host.handle_from(client, make_move(choice));
            let mut sent = vec![(client, snapshot(response))];
            for (to, event) in events {
                if let Event::View { game } = event {
                    sent.push((to, game));
                }
            }
            for (to, game) in sent {
                check_sent_view(&mut host, variant, to, game.moves.len(), &game.view);
            }
        }
        let shown = snapshot(host.handle_from(Client::Local, Request::GetView).0)
            .moves
            .len();
        let too_far = u32::try_from(shown + 1).unwrap();
        assert!(
            error_of(host.handle(Request::GetPosition {
                turn: too_far,
                eyes: None
            }))
            .contains("no turn")
        );

        // Once the game is over, nothing is hidden any more.
        if snapshot(host.handle(Request::GetView)).view.outcome.is_none() {
            host.handle(Request::Resign);
        }
        for turn in [0, 1, u32::try_from(shown).unwrap()] {
            let view = position(host.handle(Request::GetPosition { turn, eyes: None }));
            assert!(
                !view.cells.iter().any(|cell| matches!(cell, ViewCell::Fog)),
                "{variant}: turn {turn}"
            );
            assert!(view.legal_moves.is_empty());
        }
    }
}

#[test]
fn positions_of_a_game_against_a_bot_follow_the_move_list() {
    let mut host = host();
    let start = snapshot(host.handle(new_game("open", Color::White, "random", 31)));
    let mut seen = vec![start.view];
    for text in ["e2e4", "d2d4", "g1f3"] {
        let reply = snapshot(host.handle(Request::MakeMove {
            mv: mv(text),
            hold_bots: true,
        }));
        seen.push(reply.view);
        let reply = snapshot(host.handle(Request::PlayBots));
        if reply.view.outcome.is_some() {
            break;
        }
        seen.push(reply.view);
    }
    for (turn, view) in seen.iter().enumerate() {
        let mut expected = view.clone();
        expected.legal_moves.clear();
        let shown = position(host.handle(Request::GetPosition {
            turn: u32::try_from(turn).unwrap(),
            eyes: None,
        }));
        assert_eq!(shown, expected, "turn {turn}");
    }
}

#[test]
fn a_long_game_is_gone_over_quickly() {
    let mut host = host();
    let mut view = snapshot(host.handle(new_game("mega-16", Color::White, "random", 5))).view;
    let mut seed = 3usize;
    while view.outcome.is_none() && view.ply < 400 {
        seed = seed.wrapping_mul(29).wrapping_add(11);
        view = snapshot(host.handle(make_move(view.legal_moves[seed % view.legal_moves.len()].clone()))).view;
    }
    let turns = u32::try_from(snapshot(host.handle(Request::GetView)).moves.len()).unwrap();
    let started = std::time::Instant::now();
    for turn in (0..=turns).rev() {
        position(host.handle(Request::GetPosition { turn, eyes: None }));
    }
    let elapsed = started.elapsed();
    assert!(
        elapsed.as_secs() < 30,
        "{turns} positions took {elapsed:?} (debug build)"
    );
}

#[test]
fn a_hint_is_a_legal_move_from_the_players_view() {
    let mut host = host();
    assert!(error_of(host.handle(Request::Hint)).contains("no game"));
    for variant in ["open", "fog", "chaos-10"] {
        let view = snapshot(host.handle(new_game(variant, Color::White, "random", 6))).view;
        let (hint, chance, others) = match host.handle(Request::Hint) {
            Response::Hint { mv, chance, others } => (mv, chance, others),
            other => panic!("expected a hint, got {other:?}"),
        };
        // Roadmap 39: a few more that do nearly as well, each once, the better first.
        assert!(others.len() <= 2, "{variant}: {others:?}");
        let mut named = vec![&hint];
        for line in &others {
            assert!(view.legal_moves.contains(&line.mv), "{variant}: {}", line.mv);
            assert!(!named.contains(&&line.mv), "{variant}: {} twice", line.mv);
            assert!(line.chance.is_some(), "{variant}: {} without its chance", line.mv);
            named.push(&line.mv);
        }
        if variant == "open" {
            assert_eq!(others.len(), 2, "twenty even moves to choose from");
        }
        assert!(view.legal_moves.contains(&hint), "{variant}: {hint}");
        // How likely that move is to win comes along (roadmap 35), unless the second was over before
        // the bot had searched a single guess of the fog. With a node limit:
        // `the_chance_to_win_starts_out_even` of chess-brain.
        assert!(chance.is_some() || variant != "open", "the bot thought ahead");
        assert!(chance.is_none_or(|chance| chance <= 100), "{variant}: {chance:?}%");
    }
    // Only on the player's turn, and never online.
    snapshot(host.handle(new_game("open", Color::White, "random", 6)));
    snapshot(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: true,
    }));
    assert!(error_of(host.handle(Request::Hint)).contains("not your turn"));
    let mut host = room("open");
    assert!(error_of(host.handle(Request::Hint)).contains("only available in a game against a bot"));
    let (refused, _) = host.handle_from(Client::Peer(1), Request::Hint);
    assert!(error_of(refused).contains("not allowed"));
    // A guest may ask to take back (roadmap 17), once it has a move to take back.
    let (refused, _) = host.handle_from(Client::Peer(1), Request::Takeback);
    assert!(error_of(refused).contains("no move of yours"));
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("basics").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_drawn_game_is_saved_and_loaded_as_drawn() {
    let catalog = catalog();
    let mut host = Host::new(catalog.clone()).with_saves(save_dir("agreement"));
    snapshot(host.handle(new_game("open", Color::White, "random", 21)));
    let view = drive_until_ahead(&mut host, &catalog);
    assert!(
        view.outcome.is_none(),
        "the game ended before the bot fell behind: {:?}",
        view.outcome
    );
    let draw = Some(Outcome::Draw {
        reason: DrawReason::Agreement,
    });
    assert_eq!(snapshot(host.handle(Request::OfferDraw)).view.outcome, draw);
    let save = match host.handle(Request::SaveGame { name: String::new() }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    let loaded = snapshot(host.handle(Request::LoadGame { file: save.file }));
    assert_eq!(loaded.view.outcome, draw);
}
