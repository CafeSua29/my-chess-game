//! Roadmap 34 on the host: maps drawn anywhere on the board, the mirrored ones of the games saved and
//! copied before, and rules that do not go together.

use std::path::{Path, PathBuf};

use chess_core::{Color, VariantInfo};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Request, Response, Snapshot};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn new_game(variant: &str, mode: Option<&str>, board: Option<&str>, seed: u32) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: mode.map(str::to_string),
        board: board.map(str::to_string),
        human: Color::White,
        bot: "random".to_string(),
        seed,
        level: 1,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn import(text: &str) -> Request {
    Request::ImportGame {
        text: text.to_string(),
        human: None,
        bot: "random".to_string(),
        seed: 1,
        level: 1,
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

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("maps").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder for the saves");
    dir
}

/// Whether the map is the same for every side: its own mirror image, or on the cross the same after a
/// quarter turn.
fn is_mirrored(info: &VariantInfo, game: &Snapshot) -> bool {
    let (width, height) = (usize::from(info.width), usize::from(info.height));
    let tile = |file: usize, rank: usize| game.view.tiles[rank * width + file];
    let every = |same: &dyn Fn(usize, usize) -> bool| (0..height).all(|rank| (0..width).all(|file| same(file, rank)));
    every(&|file, rank| tile(file, rank) == tile(file, height - 1 - rank))
        || (width == height && every(&|file, rank| tile(file, rank) == tile(rank, width - 1 - file)))
}

#[test]
fn a_game_saved_before_keeps_the_map_it_was_played_on() {
    let dir = save_dir("before");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    for (at, game_of) in [
        r#""variant":"classic_objects-square-10","mode":"objects","board":"square-10""#,
        r#""variant":"classic_terrain_wander-square-12","mode":"terrain+wander","board":"square-12""#,
        r#""variant":"classic_terrain-cross-12","mode":"terrain","board":"cross-12""#,
        r#""variant":"scattered""#,
        r#""variant":"scattered-fog""#,
    ]
    .into_iter()
    .enumerate()
    {
        let mut tiles = Vec::new();
        for version in [4, 5, 6, 7] {
            let file = format!("{at}-{version}.json");
            let text = format!(
                r#"{{"format":"fog-chess-save","version":{version},"name":"x","saved_at":1,{game_of},"human":"White","bot":"random","level":1,"seed":11,"moves":[]}}"#
            );
            std::fs::write(dir.join(&file), text).expect("a save");
            let (info, loaded) = game(host.handle(Request::LoadGame { file }));
            assert_eq!(is_mirrored(&info, &loaded), version < 7, "{game_of}, version {version}");
            tiles.push(loaded.view.tiles);
        }
        assert_eq!(tiles[0], tiles[1], "{game_of}");
        assert_eq!(tiles[1], tiles[2], "{game_of}");
        assert_ne!(tiles[2], tiles[3], "{game_of}: a game of today has another map");
    }
    // An older game saved again is still the older one, on the same map.
    let (info, before) = game(host.handle(Request::LoadGame {
        file: "0-6.json".to_string(),
    }));
    let save = match host.handle(Request::SaveGame {
        name: "again".to_string(),
    }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    let (again, after) = game(host.handle(Request::LoadGame { file: save.file }));
    assert_eq!(again, info);
    assert_eq!(after.view.tiles, before.view.tiles);
}

#[test]
fn a_game_copied_before_has_no_edition_and_its_mirrored_map() {
    let mut host = Host::new(catalog());
    for head in [
        "[Mode \"terrain\"]\n[Board \"square-10\"]\n[Seed \"5\"]\n",
        "[VariantId \"scattered\"]\n[Seed \"5\"]\n",
    ] {
        let (info, before) = game(host.handle(import(&format!("{head}\n"))));
        assert!(is_mirrored(&info, &before), "{head}");
        let (info, today) = game(host.handle(import(&format!("{head}[Edition \"34\"]\n\n"))));
        assert!(!is_mirrored(&info, &today), "{head}");
        let (mode, board, variant) = if head.contains("Mode") {
            (Some("terrain"), Some("square-10"), "")
        } else {
            (None, None, "scattered")
        };
        let (_, played) = game(host.handle(new_game(variant, mode, board, 5)));
        assert_eq!(played.view.tiles, today.view.tiles, "{head}");
    }
}

#[test]
fn rules_that_do_not_go_together_are_refused_with_the_reason() {
    let mut host = Host::new(catalog());
    for (mode, words) in [
        ("custom+shuffle+uneven", "for everybody"),
        ("classic+atomic+andernach", "blows up"),
        ("legion+benedict", "no captures"),
        ("classic+ranks3+ranks4", "ranks"),
        ("classic+double+progressive", "moves a turn"),
    ] {
        let error = error_of(host.handle(new_game("", Some(mode), Some("square-16"), 1)));
        assert!(error.contains(words), "{mode}: {error}");
        let room = Request::OpenRoom {
            variant: String::new(),
            mode: Some(mode.to_string()),
            board: Some("square-16".to_string()),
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
        };
        let error = error_of(host.handle(room));
        assert!(error.contains(words), "{mode}: {error}");
    }
    // Both rules alone, and a game saved when they were still offered together.
    for mode in ["custom+shuffle", "custom+uneven", "classic+atomic", "classic+andernach"] {
        game(host.handle(new_game("", Some(mode), Some("square-8"), 1)));
    }
    let dir = save_dir("together");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let file = "old.json".to_string();
    let text = r#"{"format":"fog-chess-save","version":6,"name":"x","saved_at":1,"variant":"x","mode":"custom+shuffle+uneven","board":"square-8","human":"White","bot":"random","level":1,"seed":3,"moves":[]}"#;
    std::fs::write(dir.join(&file), text).expect("a save");
    let (info, _) = game(host.handle(Request::LoadGame { file }));
    assert_eq!(info.id, "custom_shuffle_uneven-square-8");
}

#[test]
fn the_rules_say_what_they_clash_with_and_bring_along() {
    let mut host = Host::new(catalog());
    let Response::Modes { modes, .. } = host.handle(Request::ListModes) else {
        panic!("expected Modes")
    };
    let find = |id: &str| modes.iter().find(|mode| mode.id == id).expect("a mode");
    for mode in &modes {
        for clash in &mode.clashes {
            assert!(!clash.reason.is_empty() && !clash.reason_en.is_empty(), "{}", mode.id);
            assert!(
                find(&clash.id).clashes.iter().any(|back| back.id == mode.id),
                "{} and {}",
                mode.id,
                clash.id
            );
        }
        assert!(mode.includes.iter().all(|id| find(id).id == *id), "{}", mode.id);
    }
    assert!(find("uneven").clashes.iter().any(|clash| clash.id == "shuffle"));
    assert_eq!(find("forest").includes, ["fog"]);
    assert_eq!((find("ranks4").ranks, find("classic").ranks), (4, 0));
    assert!(find("front").front && find("front").arranges);
    let tiles = |id: &str| -> Vec<String> { find(id).tiles.iter().map(|tile| tile.id.clone()).collect() };
    assert_eq!(tiles("traps"), ["trap", "thin_ice", "soft_ground"]);
    assert_eq!(find("terrain").tiles[0].name, "Đá");
    assert_eq!(find("objects").portals, 1);
    assert_eq!((find("wander").portals, find("terrain").portals), (1, 0));
    let schedule = |id: &str| (find(id).portal_stops, find(id).portal_every);
    assert_eq!((schedule("wander"), schedule("objects")), ((4, 10), (0, 0)));
    // An army of three ranks needs eight ranks, one of seven sixteen.
    assert!(find("ranks3").boards.iter().any(|board| board == "square-8"));
    assert!(!find("ranks4").boards.iter().any(|board| board == "square-8"));
    assert_eq!(find("ranks7").boards, ["square-16"]);
}
