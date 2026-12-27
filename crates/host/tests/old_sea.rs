//! Roadmap 38 on the host: the sea of Cờ Tư Lệnh is on White's right. A game saved or copied before
//! that goes on with the sea on the left, where its moves and its armies were written.

use std::path::{Path, PathBuf};

use chess_core::{ArmySlot, Color, PlacedPiece, PositionDef, Square, VariantInfo, ViewCell};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{BroughtArmy, Preparation, Request, Response, Snapshot};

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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("old_sea").join(name);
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

fn import(host: &mut Host, text: &str) -> Response {
    host.handle(Request::ImportGame {
        text: text.to_string(),
        human: Some(Color::White),
        bot: "random".to_string(),
        seed: 1,
        level: 1,
    })
}

/// The files of the sea, by the tiles of the view.
fn sea(info: &VariantInfo, game: &Snapshot) -> Vec<usize> {
    let sea = info.tiles.iter().position(|tile| tile.id == "sea").expect("a sea");
    let width = usize::from(game.view.width);
    let mut files: Vec<usize> = (0..game.view.tiles.len())
        .filter(|&index| usize::from(game.view.tiles[index]) == sea)
        .map(|index| index % width)
        .collect();
    files.sort_unstable();
    files.dedup();
    files
}

/// The cells with every rank from its other end.
fn turned(game: &Snapshot) -> Vec<ViewCell> {
    game.view
        .cells
        .chunks(usize::from(game.view.width))
        .flat_map(|rank| rank.iter().rev().cloned())
        .collect()
}

const LEFT: [usize; 2] = [0, 1];
const RIGHT: [usize; 2] = [9, 10];

#[test]
fn a_saved_game_goes_on_where_its_sea_was() {
    let dir = save_dir("saves");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    for game_of in [
        r#""variant":"commander-chess""#,
        r#""variant":"classic-commander","mode":"classic","board":"commander""#,
    ] {
        // A tank of each side, then a ship along the coast.
        let old_moves = r#""f4f5","f9f8","b2b4","b11b9""#;
        let (info, old) = game(load(&mut host, &dir, 8, game_of, old_moves));
        assert_eq!(sea(&info, &old), LEFT, "{game_of}");
        let (info, today) = game(load(&mut host, &dir, 9, game_of, r#""f4f5","f9f8","j2j4","j11j9""#));
        assert_eq!(sea(&info, &today), RIGHT, "{game_of}");
        assert_eq!(turned(&old), today.view.cells, "the same game from the other end");
        assert_eq!(old.view.ply, today.view.ply);
        // The moves of the old board mean nothing on that of today.
        assert!(matches!(
            load(&mut host, &dir, 9, game_of, old_moves),
            Response::Error { .. }
        ));
        // Saved again, the older game stays on its board.
        load(&mut host, &dir, 8, game_of, old_moves);
        let Response::Saved { save } = host.handle(Request::SaveGame {
            name: "again".to_string(),
        }) else {
            panic!("expected a save")
        };
        let (info, again) = game(host.handle(Request::LoadGame { file: save.file }));
        assert_eq!(sea(&info, &again), LEFT, "{game_of}");
        assert_eq!(again.view.cells, old.view.cells);
    }
}

#[test]
fn a_new_game_has_its_sea_on_the_right() {
    let mut host = Host::new(catalog());
    let (info, start) = game(host.handle(Request::NewGame {
        variant: "commander-chess".to_string(),
        mode: None,
        board: None,
        human: Color::White,
        bot: "random".to_string(),
        seed: 3,
        level: 1,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }));
    assert_eq!(sea(&info, &start), RIGHT);
}

#[test]
fn a_copied_game_finds_its_sea() {
    let mut host = Host::new(catalog());
    let ready = "[VariantId \"commander-chess\"]\n[Seed \"5\"]\n";
    let mode = "[Mode \"classic\"]\n[Board \"commander\"]\n[Seed \"5\"]\n";
    for head in [ready, mode] {
        let mut sea_of = |edition: &str, moves: &str| {
            let (info, game) = game(import(&mut host, &format!("{head}{edition}\n{moves} *\n")));
            sea(&info, &game)
        };
        let (old, today) = ("1. Nb1 Nb12", "1. Nj1 Nj12");
        // The header tells, whatever the moves allow.
        assert_eq!(sea_of("[Edition \"35\"]\n", old), LEFT);
        assert_eq!(sea_of("[Edition \"35\"]\n", ""), LEFT);
        assert_eq!(sea_of("[Edition \"38\"]\n", today), RIGHT);
        assert_eq!(sea_of("[Edition \"38\"]\n", ""), RIGHT);
        // Without it the moves do, and today's board when they go on both.
        assert_eq!(sea_of("", old), LEFT);
        assert_eq!(sea_of("", today), RIGHT);
        assert_eq!(sea_of("", ""), RIGHT);
        let wrong = import(&mut host, &format!("{head}[Edition \"38\"]\n\n{old} *\n"));
        assert!(matches!(wrong, Response::Error { .. }), "{wrong:?}");
    }
}

/// The armies and the position of an older game name the squares of its board.
#[test]
fn what_was_chosen_for_an_older_game_keeps_its_squares() {
    let text = |edition: u32, prepare: &Preparation| {
        let header = serde_json::to_string(prepare).unwrap().replace('"', "\\\"");
        format!(
            "[Mode \"classic\"]\n[Board \"commander\"]\n[Seed \"5\"]\n[Edition \"{edition}\"]\n[Prepare \"{header}\"]\n\n*\n"
        )
    };
    let mut host = Host::new(catalog());
    // The ordinary army without one of its ships: b2 was at sea.
    let catalog = catalog();
    let older = chess_core::Choices {
        legacy_sea: true,
        ..chess_core::Choices::default()
    };
    let files = catalog.for_choices(&older);
    let muster = files.muster("classic", "commander", 100).expect("an army");
    let army: Vec<ArmySlot> = muster
        .ordinary(&[])
        .into_iter()
        .filter(|slot| slot.square != Square::new(2, 3))
        .collect();
    assert!(
        army.iter()
            .any(|slot| slot.square == Square::new(1, 1) && slot.piece == "navy")
    );
    let armed = Preparation {
        armies: vec![BroughtArmy {
            color: Color::White,
            army,
        }],
        ..Preparation::default()
    };
    let (info, old) = game(import(&mut host, &text(35, &armed)));
    assert_eq!(sea(&info, &old), LEFT);
    assert!(
        matches!(old.view.cells[11 + 1], ViewCell::Piece { .. }),
        "the ship on b2"
    );
    let refused = import(&mut host, &text(38, &armed));
    assert!(matches!(refused, Response::Error { .. }), "{refused:?}");

    let place = |file: u8, rank: u8, color: Color, piece: &str| PlacedPiece {
        square: Square::new(file, rank),
        color,
        piece: piece.to_string(),
    };
    let position = Preparation {
        position: Some(PositionDef {
            pieces: vec![
                place(6, 0, Color::White, "commander"),
                place(0, 2, Color::White, "navy"),
                place(5, 11, Color::Black, "commander"),
                place(0, 8, Color::Black, "navy"),
            ],
            to_move: Color::White,
            tiles: Vec::new(),
        }),
        ..Preparation::default()
    };
    let (info, old) = game(import(&mut host, &text(35, &position)));
    assert_eq!(sea(&info, &old), LEFT);
    assert!(
        matches!(old.view.cells[2 * 11], ViewCell::Piece { .. }),
        "the ship on a3"
    );
    let refused = import(&mut host, &text(38, &position));
    assert!(
        matches!(refused, Response::Error { .. }),
        "a ship on the mainland: {refused:?}"
    );
}
