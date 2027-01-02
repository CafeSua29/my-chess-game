//! Roadmap 35 on the host: a game saved or copied before it goes on by the rules it was played with. A
//! hexagon for two was won by taking the king, and a game went on when nobody could mate any more.
//! Before roadmap 39 a drawn army could take a king with its first move, and before roadmap 40 only
//! pieces that leap and slide were drawn for the board of Cờ Tư Lệnh.

use std::path::{Path, PathBuf};

use chess_core::{Color, DrawReason, Outcome, VariantInfo, ViewCell, WinCondition};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Request, Response, Snapshot};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn game(response: Response) -> (VariantInfo, Snapshot) {
    match response {
        Response::Game { info, game } => (info, game),
        other => panic!("expected a game, got {other:?}"),
    }
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("old_rules").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder for the saves");
    dir
}

fn load(host: &mut Host, dir: &Path, version: u32, game_of: &str, moves: &str) -> Response {
    let file = format!("save-{version}.json");
    let text = format!(
        r#"{{"format":"fog-chess-save","version":{version},"name":"x","saved_at":1,{game_of},"human":"White","bot":"random","level":1,"seed":11,"moves":[{moves}]}}"#
    );
    std::fs::write(dir.join(&file), text).expect("a save");
    host.handle(Request::LoadGame { file })
}

fn import(text: &str) -> Request {
    Request::ImportGame {
        text: text.to_string(),
        human: Some(Color::White),
        bot: "random".to_string(),
        seed: 1,
        level: 1,
    }
}

const MATERIAL: Option<Outcome> = Some(Outcome::Draw {
    reason: DrawReason::Material,
});

#[test]
fn a_saved_game_goes_on_with_the_kings_alone() {
    let dir = save_dir("kings");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let game_of = r#""variant":"standard","fen":"4k3/8/8/8/8/8/3pK3/8 w - - 0 1""#;
    // The kings went on for three moves after the last capture.
    let moves = r#""e2d2","e8d8","d2d3","d8d7""#;
    let (_, before) = game(load(&mut host, &dir, 7, game_of, moves));
    assert_eq!(before.view.outcome, None);
    assert!(!before.view.legal_moves.is_empty());
    match load(&mut host, &dir, 8, game_of, moves) {
        Response::Error { message } => assert!(message.contains("move 2"), "{message}"),
        other => panic!("today the game was over after one move: {other:?}"),
    }
    let (_, today) = game(load(&mut host, &dir, 8, game_of, r#""e2d2""#));
    assert_eq!(today.view.outcome, MATERIAL);
    // The older game is still the older one when it is saved again.
    load(&mut host, &dir, 7, game_of, moves);
    let save = match host.handle(Request::SaveGame {
        name: "again".to_string(),
    }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    let (_, again) = game(host.handle(Request::LoadGame { file: save.file }));
    assert_eq!(again.view.outcome, None);
    assert_eq!(again.view.ply, before.view.ply);
}

#[test]
fn a_hexagon_for_two_is_won_as_it_was() {
    let dir = save_dir("hexagon");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let game_of = r#""variant":"classic-hex-11","mode":"classic","board":"hex-11""#;
    for (version, win) in [(7, WinCondition::CaptureRoyal), (8, WinCondition::Checkmate)] {
        let (info, _) = game(load(&mut host, &dir, version, game_of, ""));
        assert_eq!(info.win, win, "version {version}");
    }
    let head = "[Mode \"classic\"]\n[Board \"hex-11\"]\n[Seed \"5\"]\n";
    for (edition, win) in [
        ("", WinCondition::CaptureRoyal),
        ("[Edition \"34\"]\n", WinCondition::CaptureRoyal),
        ("[Edition \"35\"]\n", WinCondition::Checkmate),
    ] {
        let (info, _) = game(host.handle(import(&format!("{head}{edition}\n"))));
        assert_eq!(info.win, win, "{edition}");
    }
}

/// A text of another program has no edition: today's rules, unless its moves need the old ones.
#[test]
fn a_copied_game_ends_as_its_moves_allow() {
    let mut host = Host::new(catalog());
    let head = "[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/3pK3/8 w - - 0 1\"]\n\n";
    let (_, short) = game(host.handle(import(&format!("{head}1. Kxd2 1/2-1/2\n"))));
    assert_eq!(short.view.outcome, MATERIAL);
    let (_, long) = game(host.handle(import(&format!("{head}1. Kxd2 Kd8 2. Kd3 Kd7 *\n"))));
    assert_eq!((long.view.outcome, long.view.ply), (None, 4));
}

/// Seed 4 of the custom army on the hexagon for five gave Yellow a nightrider that looked at White's
/// king. A game of it saved or copied before has it still; today's armies are others.
#[test]
fn an_older_game_keeps_the_army_it_was_drawn() {
    let dir = save_dir("starts");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let kinds = |answer: Response| {
        let (_, start) = game(answer);
        let mut kinds: Vec<String> = Vec::new();
        for cell in start.view.cells {
            match cell {
                ViewCell::Piece { kind, .. } if !kinds.contains(&kind) => kinds.push(kind),
                _ => {}
            }
        }
        kinds.sort();
        kinds
    };
    let saved = |version: u32| {
        format!(
            r#"{{"format":"fog-chess-save","version":{version},"name":"x","saved_at":1,"variant":"x","mode":"custom","board":"hex-13-5","human":"White","bot":"random","level":1,"seed":4,"moves":[]}}"#
        )
    };
    let copied =
        |edition: u32| format!("[Mode \"custom\"]\n[Board \"hex-13-5\"]\n[Seed \"4\"]\n[Edition \"{edition}\"]\n\n*\n");
    let mut load = |version: u32| {
        let file = format!("starts-{version}.json");
        std::fs::write(dir.join(&file), saved(version)).expect("a save");
        kinds(host.handle(Request::LoadGame { file }))
    };
    let (old, today) = (load(9), load(10));
    assert!(old.iter().any(|kind| kind == "hex_nightrider"), "{old:?}");
    assert_ne!(old, today);
    assert_eq!(kinds(host.handle(import(&copied(38)))), old);
    assert_eq!(kinds(host.handle(import(&copied(39)))), today);
}

/// Seed 11 of the custom army on the board of Cờ Tư Lệnh, as roadmap 39 drew it. A game of it saved
/// or copied before roadmap 40 has it still; today pieces with skills are drawn too.
#[test]
fn an_older_game_keeps_its_guests_on_the_board_of_commander_chess() {
    const DRAWN: [&str; 4] = ["commoner", "crab", "ferz", "skeleton"];
    let dir = save_dir("guests");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let guests = |answer: Response| {
        let (_, start) = game(answer);
        let own = catalog();
        let own = own.variant("commander-chess").expect("Cờ Tư Lệnh");
        let mut kinds: Vec<String> = Vec::new();
        for cell in start.view.cells {
            match cell {
                ViewCell::Piece { kind, .. } if own.kind_by_id(&kind).is_none() && !kinds.contains(&kind) => {
                    kinds.push(kind);
                }
                _ => {}
            }
        }
        kinds.sort();
        kinds
    };
    let game_of = r#""variant":"x","mode":"custom","board":"commander""#;
    let copied = |edition: &str| format!("[Mode \"custom\"]\n[Board \"commander\"]\n[Seed \"11\"]\n{edition}\n*\n");
    assert_eq!(guests(load(&mut host, &dir, 10, game_of, "")), DRAWN);
    // Saved again, it is still the older one.
    let save = match host.handle(Request::SaveGame {
        name: "again".to_string(),
    }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    assert_eq!(guests(host.handle(Request::LoadGame { file: save.file })), DRAWN);
    let today = guests(load(&mut host, &dir, 11, game_of, ""));
    assert_ne!(today, DRAWN);
    assert_eq!(guests(host.handle(import(&copied("[Edition \"39\"]\n")))), DRAWN);
    assert_eq!(guests(host.handle(import(&copied("[Edition \"40\"]\n")))), today);
}

/// The game of `mode` on the usual board, in the headers of a copied game of `edition` (0: none).
fn copied_ambush(mode: &str, edition: u32, moves: &str) -> Request {
    let edition = if edition == 0 {
        String::new()
    } else {
        format!("[Edition \"{edition}\"]\n")
    };
    import(&format!(
        "[Mode \"{mode}\"]\n[Board \"square-8\"]\n[Seed \"4\"]\n{edition}\n{moves} *\n"
    ))
}

/// Before roadmap 50 a game with ambush was won by taking the king, and nobody had to answer a check.
#[test]
fn a_game_with_ambush_keeps_the_way_it_is_won() {
    let dir = save_dir("ambush");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    for mode in ["ambush", "classic+ambush", "classic+ambush+terrain"] {
        let game_of = format!(r#""variant":"","mode":"{mode}","board":"square-8""#);
        let (before, _) = game(load(&mut host, &dir, 14, &game_of, ""));
        assert_eq!(before.win, WinCondition::CaptureRoyal, "{mode}");
        let (today, _) = game(load(&mut host, &dir, 15, &game_of, ""));
        assert_eq!(today.win, WinCondition::Checkmate, "{mode}");
        assert_eq!(before.tiles, today.tiles, "{mode}: the same map");
    }
    let game_of = r#""variant":"","mode":"classic+ambush","board":"square-8""#;
    // White gives a check with the bishop, and Black does something else.
    let moves = r#""e2e4","d7d6","f1b5","a7a6""#;
    let (_, unanswered) = game(load(&mut host, &dir, 14, game_of, moves));
    assert!(unanswered.view.legal_moves.iter().any(|mv| mv.to_string() == "b5e8"));
    match load(&mut host, &dir, 15, game_of, moves) {
        Response::Error { message } => assert!(message.contains("move 4"), "{message}"),
        other => panic!("today the check has to be answered: {other:?}"),
    }

    let won = |response: Response| game(response).0.win;
    for edition in [40, 43] {
        assert_eq!(
            won(host.handle(copied_ambush("classic+ambush", edition, "1. e4 d6"))),
            WinCondition::CaptureRoyal
        );
    }
    assert_eq!(
        won(host.handle(copied_ambush("classic+ambush", 50, "1. e4 d6"))),
        WinCondition::Checkmate
    );
    // Without a header the moves decide, as far as they can.
    assert_eq!(
        won(host.handle(copied_ambush("classic+ambush", 0, "1. e4 d6 2. Bb5+ c6"))),
        WinCondition::Checkmate
    );
    assert_eq!(
        won(host.handle(copied_ambush("classic+ambush", 0, "1. e4 d6 2. Bb5 a6"))),
        WinCondition::CaptureRoyal
    );
}
