//! Roadmap 36 on the host: how much of each tile a game has travels with it, into its preview, its
//! save, its PGN and an online room.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chess_core::{Color, MapChoices, VariantInfo};
use chess_data::Catalog;
use chess_host::protocol::{Preparation, Request, Response, Snapshot};
use chess_host::{Client, Host};

const MODE: &str = "classic+terrain+objects";

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("saves").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn chosen() -> Preparation {
    Preparation {
        map: MapChoices {
            terrain: BTreeMap::from([
                ("rock".to_string(), 0),
                ("water".to_string(), 200),
                ("mud".to_string(), 100),
            ]),
            objects: BTreeMap::from([("bomb".to_string(), 3), ("treasure".to_string(), 0)]),
            portals: Some(2),
            ..MapChoices::default()
        },
        ..Preparation::default()
    }
}

fn new_game(prepare: Option<Preparation>) -> Request {
    Request::NewGame {
        variant: String::new(),
        mode: Some(MODE.to_string()),
        board: Some("square-10".to_string()),
        human: Color::White,
        bot: "greedy".to_string(),
        seed: 5,
        level: 1,
        clock: None,
        people: None,
        bots: None,
        prepare,
        series: false,
    }
}

fn game(response: Response) -> (VariantInfo, Snapshot) {
    match response {
        Response::Game { info, game } => (info, game),
        other => panic!("expected a game, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

/// How often `id` lies on the board.
fn count(game: &Snapshot, info: &VariantInfo, id: &str) -> usize {
    let Some(kind) = info.tiles.iter().position(|tile| tile.id == id) else {
        return 0;
    };
    game.view
        .tiles
        .iter()
        .filter(|&&tile| usize::from(tile) == kind)
        .count()
}

fn is_as_chosen(info: &VariantInfo, game: &Snapshot) {
    assert_eq!(count(game, info, "rock"), 0);
    assert!(count(game, info, "water") > count(game, info, "mud"));
    assert_eq!(count(game, info, "bomb"), 6);
    assert_eq!(count(game, info, "treasure"), 0);
    assert_eq!(info.portals.len(), 4);
}

#[test]
fn a_game_has_the_map_that_was_chosen_and_keeps_it() {
    let dir = save_dir("map-choices");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let preview = host.handle(Request::PreviewGame {
        mode: MODE.to_string(),
        board: "square-10".to_string(),
        seed: 5,
        prepare: Some(chosen()),
    });
    let Response::Preview { info: shown, .. } = preview else {
        panic!("expected a preview, got {preview:?}")
    };
    let (info, start) = game(host.handle(new_game(Some(chosen()))));
    is_as_chosen(&info, &start);
    assert_eq!(shown.portals, info.portals, "the preview shows the game");

    let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
        panic!("the game is saved")
    };
    let text = std::fs::read_to_string(dir.join(&save.file)).unwrap();
    assert!(text.contains("\"map\"") && text.contains("\"water\": 200"), "{text}");
    assert!(!text.contains("\"mud\": 100"), "the usual amount is not written down");
    let mut other = Host::new(catalog()).with_saves(dir);
    let (again, loaded) = game(other.handle(Request::LoadGame { file: save.file }));
    assert_eq!((again.portals, loaded.view), (info.portals, start.view));
}

#[test]
fn a_game_comes_back_from_its_pgn_with_its_map() {
    let mut host = Host::new(catalog());
    let (info, start) = game(host.handle(new_game(Some(chosen()))));
    let header = serde_json::to_string(&chosen()).unwrap().replace('"', "\\\"");
    let text = format!(
        "[Event \"x\"]\n[Mode \"{MODE}\"]\n[Board \"square-10\"]\n[Seed \"5\"]\n[Edition \"35\"]\n[Prepare \"{header}\"]\n\n*\n"
    );
    let (again, back) = game(host.handle(Request::ImportGame {
        text,
        human: Some(Color::White),
        bot: "greedy".to_string(),
        seed: 9,
        level: 1,
    }));
    is_as_chosen(&again, &back);
    assert_eq!(back.view.tiles, start.view.tiles);
    assert_eq!(again.portals, info.portals);
}

#[test]
fn amounts_that_make_no_sense_are_refused() {
    let mut host = Host::new(catalog());
    let mut wrong = |change: &dyn Fn(&mut MapChoices)| {
        let mut prepare = chosen();
        change(&mut prepare.map);
        error_of(host.handle(new_game(Some(prepare))))
    };
    let set = |map: &mut MapChoices, id: &str, share: u32| {
        map.terrain.insert(id.to_string(), share);
    };
    assert!(wrong(&|map| set(map, "forest", 50)).contains("no terrain 'forest'"));
    assert!(wrong(&|map| set(map, "mud", 33)).contains("percent"));
    assert!(wrong(&|map| map.portals = Some(9)).contains("at most 3 pairs"));
    let nothing = wrong(&|map| {
        for id in ["rock", "water", "mud"] {
            set(map, id, 0);
        }
    });
    assert!(nothing.contains("nothing of 'terrain' is left"), "{nothing}");
    // Nor in a game that is no mode on a board.
    let ready_made = Request::NewGame {
        variant: "standard".to_string(),
        mode: None,
        board: None,
        human: Color::White,
        bot: "random".to_string(),
        seed: 1,
        level: 1,
        clock: None,
        people: None,
        bots: None,
        prepare: Some(chosen()),
        series: false,
    };
    assert!(error_of(host.handle(ready_made)).contains("a mode on a board"));
}

/// In a room, whether the players bring armies or not.
#[test]
fn a_room_plays_on_the_map_its_creator_chose() {
    for own_armies in [false, true] {
        let mut host = Host::new(catalog());
        let room = host.handle(Request::OpenRoom {
            variant: String::new(),
            mode: Some(MODE.to_string()),
            board: Some("square-10".to_string()),
            color: Some(Color::White),
            clock: None,
            name: "Ann".to_string(),
            bot: None,
            level: None,
            guests: Some(1),
            prepare: Some(chosen()),
            series: false,
            own_armies,
            ban_turns: None,
            odds: None,
        });
        assert!(matches!(room, Response::Room { .. }), "{room:?}");
        let guest = Client::Peer(1);
        let joined = host.handle_from(guest, Request::JoinRoom { name: "Bob".into() }).0;
        assert!(matches!(joined, Response::Joined { .. }), "{joined:?}");
        if own_armies {
            for client in [guest, Client::Local] {
                let ready = host.handle_from(client, Request::BringArmy { army: Vec::new() }).0;
                assert!(!matches!(ready, Response::Error { .. }), "{ready:?}");
            }
        }
        let shown = host.handle_from(guest, Request::GameStart).0;
        let Response::Preview { info, .. } = shown else {
            panic!("expected the start, got {shown:?}")
        };
        assert_eq!(info.portals.len(), 4, "own armies: {own_armies}");
        assert!(info.tiles.iter().all(|tile| tile.id != "rock" && tile.id != "treasure"));
    }
}
