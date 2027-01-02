//! Roadmap 14 on the host: game modes on boards, the hidden level "Unfair", and saving a game of a
//! mode.

use std::path::{Path, PathBuf};

use chess_core::{Color, ModeLayer, Move, PlayerView, ViewCell};
use chess_data::Catalog;
use chess_host::protocol::{Request, Response, SaveInfo, Snapshot};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn mode_game(mode: &str, board: &str, human: Color, level: u32, seed: u32) -> Request {
    Request::NewGame {
        variant: String::new(),
        mode: Some(mode.to_string()),
        board: Some(board.to_string()),
        human,
        bot: "alphabeta".to_string(),
        seed,
        level,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn game(response: Response) -> (chess_core::VariantInfo, Snapshot) {
    match response {
        Response::Game { info, game } => (info, game),
        other => panic!("expected a game, got {other:?}"),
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

fn enemy_pieces_seen(view: &PlayerView) -> usize {
    view.cells
        .iter()
        .filter(|cell| matches!(cell, ViewCell::Piece { color, .. } if *color != view.perspective))
        .count()
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("saves").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_modes_and_boards_are_listed_in_order() {
    let mut host = Host::new(catalog());
    let Response::Modes { modes, boards } = host.handle(Request::ListModes) else {
        panic!("expected Modes")
    };
    // Roadmap 18: the armies first, then the rules a game may add.
    let ids: Vec<(&str, ModeLayer)> = modes.iter().map(|mode| (mode.id.as_str(), mode.layer)).collect();
    assert_eq!(
        ids,
        [
            ("classic", ModeLayer::Army),
            ("custom", ModeLayer::Army),
            ("arcane", ModeLayer::Army),
            ("legion", ModeLayer::Army),
            ("eastern", ModeLayer::Army),
            ("fog", ModeLayer::Rule),
            ("terrain", ModeLayer::Rule),
            ("forest", ModeLayer::Rule),
            ("objects", ModeLayer::Rule),
            ("ambush", ModeLayer::Rule),
            ("shuffle", ModeLayer::Rule),
            ("atomic", ModeLayer::Rule),
            ("forced", ModeLayer::Rule),
            ("extinction", ModeLayer::Rule),
            ("double", ModeLayer::Rule),
            ("rifle", ModeLayer::Rule),
            ("stalemate", ModeLayer::Rule),
            ("andernach", ModeLayer::Rule),
            ("circe", ModeLayer::Rule),
            ("progressive", ModeLayer::Rule),
            ("checks", ModeLayer::Rule),
            ("drops", ModeLayer::Rule),
            ("benedict", ModeLayer::Rule),
            ("traps", ModeLayer::Rule),
            ("wander", ModeLayer::Rule),
            ("uneven", ModeLayer::Rule),
            ("giveaway", ModeLayer::Rule),
            ("river", ModeLayer::Rule),
            ("gates", ModeLayer::Rule),
            // Roadmap 34: how many ranks an army fills, and a front rank that is drawn.
            ("ranks3", ModeLayer::Rule),
            ("ranks4", ModeLayer::Rule),
            ("ranks5", ModeLayer::Rule),
            ("ranks6", ModeLayer::Rule),
            ("ranks7", ModeLayer::Rule),
            ("front", ModeLayer::Rule),
            // Roadmap 44: cờ úp.
            ("facedown", ModeLayer::Rule),
            // Roadmap 45.
            ("duck", ModeLayer::Rule),
            // Roadmap 52: races and classes.
            ("synergy", ModeLayer::Rule),
        ]
    );
    let forest = &modes[7];
    assert!(
        forest.fog && forest.terrain && !forest.custom_pieces,
        "forests come with the fog"
    );
    let classic = &modes[0];
    assert!(!classic.fog && !classic.ambush && !classic.custom_pieces && !classic.terrain && !classic.objects);
    let sizes: Vec<(u8, u8)> = boards.iter().take(5).map(|board| (board.width, board.height)).collect();
    assert_eq!(sizes, [(8, 8), (10, 10), (12, 12), (14, 14), (16, 16)]);
    // Then the boards of roadmap 15, by number of players.
    let more: Vec<(&str, u8)> = boards
        .iter()
        .skip(5)
        .map(|board| (board.id.as_str(), board.players))
        .collect();
    assert_eq!(
        more,
        [
            ("hex-11", 2),
            ("hex-15", 2),
            // Roadmap 40: boards without corners or without a middle.
            ("octagon-10", 2),
            ("diamond-12", 2),
            ("ring-12", 2),
            // Roadmap 41: round boards.
            ("round-18", 2),
            ("round-22", 2),
            ("cross-14-3", 3),
            ("cross-16-3", 3),
            ("hex-11-3", 3),
            ("round-18-3", 3),
            ("cross-12", 4),
            ("cross-14", 4),
            ("cross-16", 4),
            ("octagon-14", 4),
            ("diamond-16", 4),
            ("ring-14", 4),
            ("round-20-4", 4),
            ("hex-13-5", 5),
            ("hex-13-6", 6),
            // Roadmap 28: the boards of other chess games, with their own army and laws.
            ("minishogi", 2),
            ("makruk", 2),
            ("shatranj", 2),
            ("capablanca", 2),
            ("shogi", 2),
            ("janggi", 2),
            ("xiangqi", 2),
            ("courier", 2),
            ("commander", 2),
            ("chu-shogi", 2),
            // Roadmap 33: the board of Cờ Tam Quốc, for three.
            ("kingdoms", 3)
        ]
    );
    assert!(boards.iter().skip(25).all(|board| board.base.is_some()));
    assert!(boards.iter().take(25).all(|board| board.base.is_none()));
    // Not for a room guest.
    let (response, _) = host.handle_from(Client::Peer(1), Request::ListModes);
    assert!(error_of(response).contains("not allowed"));
}

#[test]
fn a_game_of_a_mode_is_composed_from_the_seed() {
    let mut host = Host::new(catalog());
    let (info, first) = game(host.handle(mode_game("fog", "square-10", Color::White, 2, 9)));
    assert_eq!(
        info.id, "classic_fog-square-10",
        "a rule alone is played with the classic army"
    );
    assert_eq!((info.width, info.height, info.fog), (10, 10, true));
    assert_eq!(first.view.cells.len(), 100);
    assert_eq!(
        enemy_pieces_seen(&first.view),
        0,
        "the fog hides the enemy at the start"
    );

    // The same seed draws the same map and pieces; custom pieces with every rule vary with it.
    let everything = "custom+fog+terrain+forest+objects+ambush";
    let (chaos_a, _) = game(host.handle(mode_game(everything, "square-12", Color::White, 1, 4)));
    let (chaos_b, _) = game(host.handle(mode_game(everything, "square-12", Color::White, 1, 4)));
    assert_eq!(chaos_a, chaos_b);
    let (chaos_c, _) = game(host.handle(mode_game(everything, "square-12", Color::White, 1, 5)));
    assert_ne!(chaos_a, chaos_c);
    // Custom pieces in the fog: the combination the user asked for (roadmap 18).
    let (custom_fog, start) = game(host.handle(mode_game("custom+fog", "square-8", Color::White, 2, 4)));
    assert_eq!(custom_fog.id, "custom_fog-square-8");
    assert!(custom_fog.fog);
    assert!(
        start.view.cells.iter().any(|cell| matches!(cell, ViewCell::Fog)),
        "part of the board is in the fog"
    );

    let missing_board = Request::NewGame {
        variant: String::new(),
        mode: Some("fog".to_string()),
        board: None,
        human: Color::White,
        bot: "random".to_string(),
        seed: 1,
        level: 4,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    };
    assert!(error_of(host.handle(missing_board)).contains("mode and board go together"));
    assert!(
        error_of(host.handle(mode_game("nothing", "square-8", Color::White, 4, 1))).contains("unknown mode 'nothing'")
    );
    assert!(error_of(host.handle(mode_game("fog", "round", Color::White, 4, 1))).contains("unknown board 'round'"));
    // A failed request keeps the game that was running.
    let Response::View { game } = host.handle(Request::GetView) else {
        panic!("expected View")
    };
    assert_eq!(game.view.variant, custom_fog.id);
}

#[test]
fn the_unfair_level_plays_in_the_fog_without_telling_the_player() {
    let mut host = Host::new(catalog());
    // The bot moves first as White, then answers.
    let (info, start) = game(host.handle(mode_game("fog", "square-8", Color::Black, 6, 3)));
    assert!(info.fog);
    assert_eq!(start.view.ply, 1, "the bot made its first move");
    assert_eq!(enemy_pieces_seen(&start.view), 0, "still nothing of White in sight");
    assert_eq!(
        (
            start.player(Color::White).unwrap().bot.as_deref(),
            start.player(Color::White).unwrap().level
        ),
        (Some("alphabeta"), Some(6))
    );
    let json = serde_json::to_string(&start).unwrap().to_lowercase();
    assert!(!json.contains("seer") && !json.contains("seeing"), "{json}");
    let reply = snapshot(host.handle(Request::MakeMove {
        mv: Move::parse("e7e5").unwrap(),
        hold_bots: false,
    }));
    assert_eq!(reply.view.ply, 3);
    // Levels above "Unfair" do not exist.
    assert!(error_of(host.handle(mode_game("fog", "square-8", Color::Black, 7, 3))).contains("between 1 and 6"));
}

#[test]
fn the_unfair_level_without_fog_is_the_strongest_ordinary_bot() {
    let mut host = Host::new(catalog());
    let (_, start) = game(host.handle(mode_game("classic", "square-8", Color::Black, 6, 3)));
    // Without Fairy-Stockfish in the tests, the long alpha-beta search.
    assert_eq!(
        (
            start.player(Color::White).unwrap().bot.as_deref(),
            start.player(Color::White).unwrap().level
        ),
        (Some("alphabeta"), Some(6))
    );
    assert_eq!(start.view.ply, 1);
}

#[test]
fn a_saved_game_of_a_mode_loads_on_the_same_map() {
    let dir = save_dir("modes");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let (info, _) = game(host.handle(mode_game("objects", "square-10", Color::White, 1, 11)));
    let played = snapshot(host.handle(Request::MakeMove {
        mv: Move::parse("e2e3").unwrap(),
        hold_bots: false,
    }));
    let save: SaveInfo = match host.handle(Request::SaveGame { name: String::new() }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    assert_eq!(save.variant, "classic_objects-square-10");
    let text = std::fs::read_to_string(dir.join(&save.file)).unwrap();
    assert!(
        text.contains(r#""mode": "objects""#) && text.contains(r#""board": "square-10""#),
        "{text}"
    );

    let mut other = Host::new(catalog()).with_saves(dir);
    let (loaded_info, loaded) = game(other.handle(Request::LoadGame { file: save.file }));
    assert_eq!(loaded_info, info);
    assert_eq!(loaded.view.ply, 2);
    assert_eq!(loaded.view.tiles, played.view.tiles);
}

#[test]
fn a_room_can_be_opened_on_a_mode() {
    let mut host = Host::new(catalog());
    let opened = host.handle(Request::OpenRoom {
        variant: String::new(),
        mode: Some("terrain".to_string()),
        board: Some("square-12".to_string()),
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
    let Response::Room { room } = opened else {
        panic!("expected Room, got {opened:?}")
    };
    assert_eq!(
        (room.variant.id.as_str(), room.variant.width),
        ("classic_terrain-square-12", 12)
    );
}
