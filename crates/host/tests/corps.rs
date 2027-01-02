//! Roadmap 23 on the host: Cờ Tư Lệnh in the move list, in imported games, in saves and in a room.
//! Roadmap 25: with pieces that leave together, and points.

use std::path::Path;

use chess_core::{Color, Move, PlacedPiece, PositionDef, Rng, Square, ViewCell};
use chess_data::Catalog;
use chess_host::protocol::{MoveRecord, Preparation, Request, Response, Snapshot};
use chess_host::{Client, Host};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn make_move(text: &str) -> Request {
    Request::MakeMove {
        mv: Move::parse(text).expect("a move"),
        hold_bots: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn import(text: &str) -> Request {
    Request::ImportGame {
        text: text.to_string(),
        human: None,
        bot: "random".to_string(),
        seed: 3,
        level: 4,
    }
}

fn notations(records: &[MoveRecord]) -> Vec<String> {
    records
        .iter()
        .map(|record| record.notation.clone().unwrap_or_else(|| "?".to_string()))
        .collect()
}

/// Imports `moves` from the position `fen`, and returns the list the host writes for them.
fn written(fen: &str, moves: &str) -> Vec<String> {
    let text = format!("[VariantId \"commander-chess\"]\n[FEN \"{fen} w - - 0 1\"]\n\n{moves}");
    notations(&snapshot(host().handle(import(&text))).moves)
}

#[test]
fn the_move_list_tells_stacks_shots_and_heroes_apart() {
    // A tank boards a ship, they sail together, land one by one; then a shot at sea.
    assert_eq!(
        written(
            "fi2c5n/11/11/11/11/2t8/11/9n1/7TN2/11/11/FIC7N",
            "1. T&i4 Tc6 2. NTi5 Tc7 3. Th5→Ni6 Tc6"
        ),
        ["T&i4", "Tc6", "NTi5", "Tc7", "Th5 → Ni6", "Tc6"]
    );
    assert_eq!(
        written("fi2c5n/11/11/11/11/11/11/8T1n/11/11/11/FIC7N", "1. T_k5"),
        ["T_k5"]
    );
    // An aircraft takes the place of a tank, bombs it, or dies with the gun it attacks.
    let sky = "fi2c5n/11/11/6g4/11/11/11/3t2F4/11/11/11/FIC7N";
    assert_eq!(written(sky, "1. Fxd5"), ["Fxd5"]);
    assert_eq!(written(sky, "1. F_d5"), ["F_d5"]);
    assert_eq!(
        written("fi2c5n/11/11/11/6g4/11/11/3t2F4/11/11/11/FIC7N", "1. Fexg8"),
        ["Fxg8†"],
        "the square it started from is not needed"
    );
    // A piece that threatens the Commander becomes a hero, with its new letter from then on.
    assert_eq!(
        written(
            "fi8n/11/4c6/11/11/5T5/11/11/11/11/11/FIC7N",
            "1. Te7 Fa11 2. Te8 Fa12 3. Wxe10"
        ),
        ["Te7", "Fa11", "Te8^", "Fa12", "Wxe10#"]
    );
    // The aircraft leaves the ship with the tank, and the ship goes elsewhere in the same turn.
    assert_eq!(
        written("fi2c5n/11/11/11/11/11/11/11/8(NFT)2/11/11/FIC7N", "1. FTe4→Nj4"),
        ["FTe4 → Nj4"]
    );
    // The last ship sinks: the game is won.
    assert_eq!(
        written("fi2c6/11/11/11/11/11/11/8T1n/11/11/11/FIC7N", "1. T_k5"),
        ["T_k5#"]
    );
}

/// The shipped data with one more variant file, in a folder of the test called `name`.
fn catalog_with(name: &str, file: &str, text: &str) -> Catalog {
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    for entry in std::fs::read_dir(&shipped).expect("the shipped data").flatten() {
        let to = dir.join(entry.file_name());
        std::fs::create_dir_all(&to).expect("a folder of the test");
        // Only what the catalog reads: the games shipped with the app lie a folder deeper.
        for data in std::fs::read_dir(entry.path()).expect("a data folder").flatten() {
            if data.path().is_file() {
                std::fs::copy(data.path(), to.join(data.file_name())).expect("a copy of a data file");
            }
        }
    }
    std::fs::write(dir.join("variants").join(file), text).expect("the file of the test");
    Catalog::load(&dir).expect("the data with one more variant is valid")
}

#[test]
fn the_preview_shows_what_starts_on_board() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/variants/commander-chess.toml");
    let text = std::fs::read_to_string(path).expect("a shipped variant");
    // Both sides start with an aircraft and a tank on their first ship.
    let landing = text
        .replace("id = \"commander-chess\"", "id = \"landing\"")
        .replacen("    \"2fh1hf2n1\",", "    \"2fh1hf2(nft)1\",", 1)
        .replacen("    \"2FH1HF2N1\",", "    \"2FH1HF2(NFT)1\",", 1);
    let mut host = Host::new(catalog_with("preview", "landing.toml", &landing));
    let Response::Preview {
        info, cells, carried, ..
    } = host.handle(Request::PreviewVariant {
        variant: "landing".to_string(),
    })
    else {
        panic!("expected a preview")
    };
    let shown: Vec<String> = carried
        .iter()
        .map(|entry| format!("{} {}", entry.square, entry.pieces.join("+")))
        .collect();
    assert_eq!(shown, ["j2 tank+air_force", "j11 tank+air_force"]);
    // The same as the first view of a game.
    let game = snapshot(host.handle(import("[VariantId \"landing\"]\n")));
    assert_eq!(game.view.carried, carried);
    assert_eq!((game.view.cells, info.id.as_str()), (cells, "landing"));
}

#[test]
fn games_come_back_the_same_from_their_move_list() {
    // From the start, then with ships full of pieces that may leave them two by two.
    let full = "[FEN \"4c6/fi8n/8(nft)2/11/8(nim)2/11/11/8(NTI)2/11/8(NFT)2/FI8N/4C6 w - - 0 1\"]\n";
    let mut pairs = 0;
    for seed in 0..6 {
        let mut host = host();
        let head = format!(
            "[VariantId \"commander-total\"]\n{}\n",
            if seed < 3 { "" } else { full }
        );
        let mut game = snapshot(host.handle(import(&head)));
        let mut rng = Rng::new(seed);
        for _ in 0..60 {
            if game.view.outcome.is_some() {
                break;
            }
            let moves = &game.view.legal_moves;
            let chosen = moves[rng.index(moves.len())].clone();
            pairs += usize::from(chosen.unit_ids().count() == 2);
            game = snapshot(host.handle(Request::MakeMove {
                mv: chosen,
                hold_bots: false,
            }));
        }
        let mut text = head;
        for record in &game.moves {
            text.push_str(&record.notation.clone().expect("no fog").replace(" → ", "→"));
            text.push(' ');
        }
        let back = snapshot(host.handle(import(&text)));
        assert_eq!(notations(&back.moves), notations(&game.moves), "seed {seed}");
        assert_eq!(back.view.cells, game.view.cells, "seed {seed}");
        assert_eq!(back.view.carried, game.view.carried, "seed {seed}");
        assert_eq!(back.view.points, game.view.points, "seed {seed}");
    }
    assert!(pairs > 0, "nobody left a ship together with another");
}

/// Roadmap 40: pieces of other games that promote, swap, go on or blow up are written as in their own
/// game, and their moves find their way back too.
#[test]
fn games_with_pieces_of_other_games_come_back_the_same() {
    for (mode, seed) in ["custom", "arcane", "legion", "eastern", "custom+uneven"]
        .into_iter()
        .flat_map(|mode| (0..2).map(move |seed| (mode, seed)))
    {
        let label = format!("{mode} {seed}");
        let mut host = host();
        let head = format!("[Mode \"{mode}\"]\n[Board \"commander\"]\n[Seed \"{seed}\"]\n[Edition \"40\"]\n\n");
        let mut game = snapshot(host.handle(import(&head)));
        let mut rng = Rng::new(seed);
        for _ in 0..60 {
            if game.view.outcome.is_some() {
                break;
            }
            let moves = &game.view.legal_moves;
            let chosen = moves[rng.index(moves.len())].clone();
            game = snapshot(host.handle(Request::MakeMove {
                mv: chosen,
                hold_bots: false,
            }));
        }
        let mut text = head;
        for record in &game.moves {
            text.push_str(&record.notation.clone().expect("no fog").replace(" → ", "→"));
            text.push(' ');
        }
        let back = snapshot(host.handle(import(&text)));
        assert_eq!(notations(&back.moves), notations(&game.moves), "{label}");
        assert_eq!(back.view.cells, game.view.cells, "{label}");
        assert_eq!(back.view.points, game.view.points, "{label}");
    }
}

/// The same for a pawn on the last rank but one: what it becomes is written, and read again.
#[test]
fn a_promotion_among_troops_is_written_down() {
    let place = |file: u8, rank: u8, color: Color, piece: &str| PlacedPiece {
        square: Square::new(file, rank),
        color,
        piece: piece.to_string(),
    };
    let prepare = Preparation {
        position: Some(PositionDef {
            pieces: vec![
                place(6, 0, Color::White, "commander"),
                place(3, 10, Color::White, "pawn"),
                place(7, 11, Color::Black, "commander"),
            ],
            to_move: Color::White,
            tiles: Vec::new(),
        }),
        ..Preparation::default()
    };
    let header = serde_json::to_string(&prepare).unwrap().replace('"', "\\\"");
    let head = format!(
        "[Mode \"classic\"]\n[Board \"commander\"]\n[Seed \"5\"]\n[Edition \"40\"]\n[Prepare \"{header}\"]\n\n"
    );
    let mut host = host();
    let mut written = Vec::new();
    for piece in ["queen", "rook", "bishop", "knight"] {
        snapshot(host.handle(import(&head)));
        let game = snapshot(host.handle(make_move(&format!("d11d12={piece}"))));
        let text = notations(&game.moves).swap_remove(0);
        assert!(text.contains('='), "{piece}: {text}");
        let back = snapshot(host.handle(import(&format!("{head}1. {text}"))));
        let cell = &back.view.cells[11 * 11 + 3];
        assert!(
            matches!(cell, ViewCell::Piece { kind, .. } if kind == piece),
            "{piece}: {text} gave {cell:?}"
        );
        written.push(text);
    }
    written.dedup();
    assert_eq!(written.len(), 4, "{written:?}");
}

#[test]
fn a_game_saved_while_a_stack_deploys_goes_on_where_it_was() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("corps");
    let _ = std::fs::remove_dir_all(&dir);
    let mut host = host().with_saves(dir);
    let fen = "fi2c5n/11/11/11/11/11/11/11/8(NTI)2/11/11/FIC7N";
    let text = format!("[VariantId \"commander-chess\"]\n[FEN \"{fen} w - - 0 1\"]");
    let start = snapshot(host.handle(import(&text)));
    assert_eq!(start.view.carried.len(), 1);
    let half = snapshot(host.handle(make_move("i4h4@tank+infantry")));
    let turn = half.view.continuation.as_ref().expect("the turn goes on");
    assert!(turn.deploy && turn.may_stop && turn.spent.is_empty());
    let Response::Saved { save } = host.handle(Request::SaveGame {
        name: "dở lượt".to_string(),
    }) else {
        panic!("expected a save")
    };
    let loaded = snapshot(host.handle(Request::LoadGame { file: save.file }));
    assert_eq!(loaded.view, half.view);
    let done = snapshot(host.handle(make_move("i4i4*stop")));
    assert!(done.view.ply > half.view.ply, "the bot has answered");
    // Taking back takes back the whole turn.
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!(back.view.cells, start.view.cells);
    assert_eq!(back.view.carried, start.view.carried);
}

#[test]
fn a_room_in_the_fog_keeps_moves_loads_and_losses_to_their_owner() {
    let mut host = host();
    let opened = host.handle(Request::OpenRoom {
        variant: "commander-total-fog".to_string(),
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
    let name = "Bob".to_string();
    host.handle_from(Client::Peer(1), Request::JoinRoom { name });
    let mut rng = Rng::new(11);
    let mut shot_down = 0;
    let mut untold = 0;
    for _ in 0..500 {
        let white = snapshot(host.handle_from(Client::Local, Request::GetView).0);
        if white.view.outcome.is_some() {
            break;
        }
        let black = snapshot(host.handle_from(Client::Peer(1), Request::GetView).0);
        // Everybody knows what they lost, but not that a gun of theirs shot an aircraft down.
        for (index, own, other) in [(0, &white, &black), (1, &black, &white)] {
            let (known, truth) = (own.view.points[index], other.view.points[index]);
            assert!(known <= truth, "{known} points out of {truth}");
            untold += usize::from(known < truth);
        }
        for (mine, color) in [(&white, Color::White), (&black, Color::Black)] {
            for record in &mine.moves {
                assert_eq!(
                    record.notation.is_some(),
                    record.color == color,
                    "{color:?}: {record:?}"
                );
            }
            for carried in &mine.view.carried {
                let index =
                    usize::from(carried.square.rank) * usize::from(mine.view.width) + usize::from(carried.square.file);
                assert!(
                    matches!(mine.view.cells[index], chess_core::ViewCell::Piece { .. }),
                    "a load on a square without a piece"
                );
            }
            assert!(mine.view.continuation.is_none() || mine.view.to_move == color);
        }
        let (client, view) = if white.view.to_move == Color::White {
            (Client::Local, &white.view)
        } else {
            (Client::Peer(1), &black.view)
        };
        let chosen = view.legal_moves[rng.index(view.legal_moves.len())].clone();
        let (response, _) = host.handle_from(
            client,
            Request::MakeMove {
                mv: chosen,
                hold_bots: false,
            },
        );
        let after = snapshot(response);
        if let Some(square) = after.view.shot_down {
            shot_down += 1;
            let last = after.moves.last().and_then(|record| record.notation.clone());
            assert!(last.is_some_and(|text| text.contains('†')), "fell on {square}");
        }
    }
    assert!(shot_down > 0, "no aircraft was ever shot down");
    assert!(untold > 0, "the guns were always out of the fog");
}
