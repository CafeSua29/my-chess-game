//! Roadmap 33 on the host: the terrain of a variant written by hand drawn from the seed of the game
//! (`[scatter]`), kept by saved games; janggi under fog with its lineups and points.

use std::path::{Path, PathBuf};

use chess_core::{Color, Move};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Request, Response, Snapshot};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn new_game(variant: &str, mode: Option<&str>, board: Option<&str>, seed: u32) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: mode.map(str::to_string),
        board: board.map(str::to_string),
        human: Color::White,
        bot: "greedy".to_string(),
        seed,
        level: chess_brain::DEFAULT_LEVEL,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn saves(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("scatter").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_seed_of_the_game_draws_its_map_and_a_save_keeps_it() {
    let mut host = host().with_saves(saves("round_trip"));
    let mut maps = Vec::new();
    for seed in [5, 6, 7, 5] {
        let game = snapshot(host.handle(new_game("scattered", None, None, seed)));
        assert_eq!(
            game.view.tiles.iter().filter(|&&tile| tile != 0).count(),
            8,
            "seed {seed}"
        );
        maps.push(game.view.tiles);
    }
    assert_eq!(maps[0], maps[3], "the same seed, the same map");
    assert!(maps[0] != maps[1] || maps[1] != maps[2], "other seeds, other maps");

    let started = snapshot(host.handle(new_game("scattered", None, None, 9)));
    let save = match host.handle(Request::SaveGame { name: "S".to_string() }) {
        Response::Saved { save } => save,
        other => panic!("expected Saved, got {other:?}"),
    };
    snapshot(host.handle(new_game("scattered", None, None, 10)));
    let loaded = snapshot(host.handle(Request::LoadGame { file: save.file }));
    assert_eq!(loaded.view.tiles, started.view.tiles);
}

#[test]
fn janggi_in_the_fog_starts_with_the_lineups_and_tells_them() {
    let mut host = host();
    let game = snapshot(host.handle(new_game("", Some("fog"), Some("janggi"), 3)));
    // The bot plays Black and sets out first; then the person at the screen chooses.
    assert!(game.view.arranging, "White chooses how its pieces stand");
    assert_eq!(game.view.lineups.len(), 1, "what Black chose is known");
    assert_eq!(game.lineups, game.view.lineups);
    assert!(game.view.points.is_empty(), "the points are told when the game is over");
    let choice = game
        .view
        .legal_moves
        .iter()
        .find(|mv| mv.promotion.as_deref() == Some("outer"))
        .cloned()
        .expect("the lineup 'outer'");
    let game = snapshot(host.handle(Request::MakeMove {
        mv: choice,
        hold_bots: false,
    }));
    assert!(!game.view.arranging);
    assert_eq!(game.view.lineups.get(1).map(String::as_str), Some("outer"));
    assert!(
        game.view
            .legal_moves
            .iter()
            .all(|mv: &Move| mv.promotion.as_deref() != Some("outer"))
    );
}
