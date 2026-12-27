//! Roadmap 44 on the host: games whose pieces lie face down. Nobody is told what lies there, a player
//! alone knows what they took like that, and a game goes on from its save and its record as dealt.

use std::path::{Path, PathBuf};

use chess_core::{Color, Move, PlayerView, Rng, Square};
use chess_data::Catalog;
use chess_host::protocol::{Event, MoveRecord, Request, Response, Snapshot};
use chess_host::{Client, Host};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn new_game(variant: &str, people: &[Color], bot: &str, seed: u32) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
        human: people[0],
        bot: bot.to_string(),
        seed,
        level: 1,
        clock: None,
        people: Some(people.to_vec()),
        bots: None,
        prepare: None,
        series: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } | Response::Joined { game: Some(game), .. } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn make_move(mv: &Move) -> Request {
    Request::MakeMove {
        mv: mv.clone(),
        hold_bots: false,
    }
}

/// How many pieces a view says may lie there, and were taken.
fn told(view: &PlayerView) -> (usize, u32, u32) {
    let known = view.facedown.as_ref().expect("pieces lie face down");
    let count = |pools: &[chess_core::FaceDownPool]| {
        pools
            .iter()
            .flat_map(|pool| &pool.pieces)
            .map(|piece| u32::from(piece.count))
            .sum()
    };
    (known.squares.len(), count(&known.pools), count(&known.taken))
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("facedown").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn kinds(view: &PlayerView) -> String {
    serde_json::to_string(&view.cells).expect("cells are JSON")
}

/// The moves of `game` as the interface writes them into a PGN text.
fn movetext(moves: &[MoveRecord]) -> String {
    let texts: Vec<String> = moves
        .iter()
        .map(|record| record.notation.clone().expect("every move is public"))
        .collect();
    texts.join(" ")
}

/// A random game of two people at this screen, and the moves made.
fn random_game(host: &mut Host, variant: &str, seed: u32, plies: u32) -> (Snapshot, Vec<Move>) {
    let mut game = snapshot(host.handle(new_game(variant, &[Color::White, Color::Black], "random", seed)));
    let mut rng = Rng::new(u64::from(seed));
    let mut played = Vec::new();
    while game.view.outcome.is_none() && game.view.ply < plies {
        let mv = game.view.legal_moves[rng.index(game.view.legal_moves.len())].clone();
        game = snapshot(host.handle(make_move(&mv)));
        played.push(mv);
        if game.view.outcome.is_none() {
            // What the last one took is theirs to know: the screen stays with them until the next sits down.
            assert_ne!(game.view.perspective, game.view.to_move);
            let next = game.view.to_move;
            game = snapshot(host.handle(Request::TakeSeat { color: next }));
        }
    }
    (game, played)
}

#[test]
fn the_seed_deals_the_pieces_and_nobody_is_told() {
    let mut host = host();
    let mut starts = Vec::new();
    for seed in [1, 1, 2] {
        let game = snapshot(host.handle(new_game("xiangqi-facedown", &[Color::White], "random", seed)));
        // Every piece but the two generals, and all of them still to be seen.
        assert_eq!(told(&game.view), (30, 30, 0));
        assert!(game.view.facedown.as_ref().is_some_and(|known| known.real.is_empty()));
        assert!(!game.analysis, "the analysis would tell what lies there");
        assert!(error_of(host.handle(Request::GetFen { turn: None })).contains("once the game is over"));
        starts.push(serde_json::to_string(&game.view).expect("a view is JSON"));
    }
    assert!(starts.iter().all(|start| *start == starts[0]), "the seed must not show");

    // The same seed turns the same pieces up, another one others.
    let mut turned = Vec::new();
    for seed in [1, 1, 2, 3, 4] {
        let start = snapshot(host.handle(new_game("xiangqi-facedown", &[Color::White], "random", seed)));
        let mut up = Vec::new();
        for text in ["b3c3", "h3g3"] {
            let to: Square = text[2..].parse().expect("a square");
            let game = snapshot(host.handle(make_move(&Move::parse(text).expect("a move"))));
            let index = usize::from(to.rank) * usize::from(game.view.width) + usize::from(to.file);
            up.push(serde_json::to_string(&game.view.cells[index]).expect("a cell is JSON"));
        }
        assert_ne!(kinds(&start.view), "");
        turned.push(up);
    }
    assert_eq!(turned[0], turned[1]);
    assert!(turned[2..].iter().any(|up| *up != turned[0]), "{turned:?}");
}

#[test]
fn two_people_at_one_screen_keep_what_they_took_to_themselves() {
    let mut host = host();
    for seed in 0..4 {
        let mut game = snapshot(host.handle(new_game(
            "standard-facedown",
            &[Color::White, Color::Black],
            "random",
            seed,
        )));
        let mut rng = Rng::new(u64::from(seed) + 90);
        let mut taken = [0; 2];
        while game.view.outcome.is_none() && game.view.ply < 80 {
            let me = game.view.perspective;
            assert_eq!(me, game.view.to_move);
            let mv = game.view.legal_moves[rng.index(game.view.legal_moves.len())].clone();
            game = snapshot(host.handle(make_move(&mv)));
            if game.view.outcome.is_some() {
                break;
            }
            // The one who moved still sits there, and sees what they took.
            assert_eq!(game.view.perspective, me);
            taken[me.index()] = told(&game.view).2;
            let error = error_of(host.handle(Request::Takeback));
            assert!(error.contains("no move is taken back"), "{error}");
            game = snapshot(host.handle(Request::TakeSeat { color: me.opposite() }));
            // Nothing in the view of the other says what it was, and their own booty is unchanged.
            assert_eq!(told(&game.view).2, taken[me.opposite().index()]);
            let error = error_of(host.handle(Request::TakeSeat { color: me }));
            assert!(error.contains("not"), "{error}");
        }
    }
}

/// `P2-5` has no way to say what was turned up, so a game face down is not written so (roadmap 47).
#[test]
fn the_list_says_what_was_turned_up() {
    let mut host = host();
    let (game, _) = random_game(&mut host, "xiangqi-facedown", 7, 12);
    assert_eq!(game.moves.len(), 12);
    assert!(
        game.moves.iter().all(|record| record.traditional.is_none()),
        "{:?}",
        game.moves
    );
    assert!(movetext(&game.moves).contains('('));
}

#[test]
fn a_game_is_saved_and_read_back_as_it_was_dealt() {
    let mut host = host().with_saves(save_dir("here"));
    let (game, _) = random_game(&mut host, "xiangqi-facedown", 7, 40);
    assert!(
        game.moves
            .iter()
            .any(|record| { record.notation.as_deref().is_some_and(|text| text.contains('(')) })
    );
    let save = match host.handle(Request::SaveGame { name: "up".into() }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    host.handle(new_game("open", &[Color::White], "random", 1));
    let loaded = snapshot(host.handle(Request::LoadGame { file: save.file }));
    assert_eq!(movetext(&loaded.moves), movetext(&game.moves));
    assert_eq!(kinds(&loaded.view), kinds(&game.view));

    // The record of the game with its seed is enough as well, also written without what turned up.
    let headers = "[Variant \"xiangqi-facedown\"]\n[Seed \"7\"]\n\n";
    let moves = movetext(&game.moves);
    let import = |text: String| Request::ImportGame {
        text,
        human: Some(game.view.perspective),
        bot: "random".into(),
        seed: 99,
        level: 1,
    };
    let bare: String = {
        let mut inside = false;
        moves
            .chars()
            .filter(|ch| {
                inside |= *ch == '(';
                let keep = !inside;
                inside &= *ch != ')';
                keep
            })
            .collect()
    };
    assert_ne!(bare, moves);
    for text in [&moves, &bare] {
        let imported = snapshot(host.handle(import(format!("{headers}{text}"))));
        let count = game.moves.len();
        assert_eq!(movetext(&imported.moves[..count]), moves);
    }
    // Without the seed nobody can say what the moves turned up.
    let error = error_of(host.handle(import(format!("[Variant \"xiangqi-facedown\"]\n\n{moves}"))));
    assert!(error.contains("Seed"), "{error}");
}

#[test]
fn such_a_game_starts_from_its_own_deal_only() {
    let mut host = host();
    let error = error_of(host.handle(Request::ImportGame {
        text: "[Variant \"standard-facedown\"]\n[FEN \"4k3/8/8/8/8/8/8/4K2R w - - 0 1\"]\n\n*".into(),
        human: None,
        bot: "random".into(),
        seed: 1,
        level: 1,
    }));
    assert!(error.contains("its own deal"), "{error}");
}

#[test]
fn a_room_deals_anew_and_tells_nobody() {
    let mut host = host().with_saves(save_dir("room"));
    let room = host.handle(Request::OpenRoom {
        variant: "standard-facedown".into(),
        mode: None,
        board: None,
        color: Some(Color::White),
        clock: None,
        name: "Ann".into(),
        bot: None,
        level: None,
        guests: None,
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    });
    assert!(matches!(room, Response::Room { .. }), "{room:?}");
    let guest = Client::Peer(1);
    let (joined, events) = host.handle_from(guest, Request::JoinRoom { name: "Bob".into() });
    // Neither the seed nor the deal goes out with anything a guest is sent.
    let sent = serde_json::to_string(&joined).expect("a response is JSON");
    assert!(!sent.contains("seed") && !sent.contains("\"deal\""), "{sent}");
    let mut ann = events
        .into_iter()
        .find_map(|(_, event)| match event {
            Event::Game { game, .. } => Some(game),
            _ => None,
        })
        .expect("the creator is told that the game started");
    let mut bob = snapshot(joined);
    let mut deals = Vec::new();
    for round in 0..3 {
        assert_eq!((told(&ann.view), told(&bob.view)), ((30, 30, 0), (30, 30, 0)));
        // Four moves that turn four pieces up, whatever they are.
        let mut up = Vec::new();
        for text in ["b1c3", "b8c6", "g1f3", "g8f6"] {
            let mover = [&ann, &bob]
                .into_iter()
                .find(|game| game.view.to_move == game.view.perspective)
                .expect("somebody is to move");
            let client = if mover.view.perspective == ann.view.perspective {
                Client::Local
            } else {
                guest
            };
            let mv = Move::parse(text).expect("a move");
            if !mover.view.legal_moves.contains(&mv) {
                // A check by what was turned up: enough was seen in this game.
                break;
            }
            let (response, _) = host.handle_from(client, make_move(&mv));
            up.push(
                snapshot(response)
                    .moves
                    .last()
                    .expect("a move was made")
                    .notation
                    .clone(),
            );
            ann = snapshot(host.handle(Request::GetView));
            bob = snapshot(host.handle_from(guest, Request::GetView).0);
            assert_eq!(ann.view.cells, bob.view.cells, "round {round}");
        }
        deals.push(up);
        host.handle(Request::Resign);
        ann = snapshot(host.handle(Request::GetView));
        let known = ann.view.facedown.as_ref().expect("a game face down");
        assert_eq!(known.real.len(), known.squares.len(), "everything is shown at the end");
        // The save of the game over goes back to the same deal.
        let save = match host.handle(Request::SaveGame {
            name: format!("round {round}"),
        }) {
            Response::Saved { save } => save,
            other => panic!("expected Saved, got {other:?}"),
        };
        let mut here = self::host().with_saves(Path::new(env!("CARGO_TARGET_TMPDIR")).join("facedown").join("room"));
        let loaded = snapshot(here.handle(Request::LoadGame { file: save.file }));
        assert_eq!(loaded.view.facedown, ann.view.facedown, "round {round}");
        assert_eq!(movetext(&loaded.moves), movetext(&ann.moves));

        host.handle_from(guest, Request::Rematch);
        host.handle(Request::Rematch);
        ann = snapshot(host.handle(Request::GetView));
        bob = snapshot(host.handle_from(guest, Request::GetView).0);
    }
    assert!(
        deals[1] != deals[0] || deals[2] != deals[0],
        "every game had the same deal"
    );
}

#[test]
fn a_preview_shows_which_pieces_start_face_down() {
    let mut host = host();
    let facedown = |response: Response| match response {
        Response::Preview { facedown, .. } => facedown.len(),
        other => panic!("expected Preview, got {other:?}"),
    };
    for (variant, down) in [("xiangqi-facedown", 30), ("standard-facedown", 30), ("standard", 0)] {
        let preview = host.handle(Request::PreviewVariant {
            variant: variant.into(),
        });
        assert_eq!(facedown(preview), down, "{variant}");
    }
}
