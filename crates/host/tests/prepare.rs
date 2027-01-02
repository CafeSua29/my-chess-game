//! Roadmap 28 on the host: armies built within a budget, bans, positions set up by hand, why a piece
//! cannot move, and what of it a player may be told.

use std::path::{Path, PathBuf};

use chess_core::{ArmySlot, Color, Move, ObstacleKind, PlacedPiece, PositionDef, Square, ViewCell};
use chess_data::Catalog;
use chess_host::protocol::{ArmyRules, ArmySource, BroughtArmy, Event, Preparation, Request, Response, Snapshot};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("saves").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn sq(text: &str) -> Square {
    Square::parse(text).expect("a square")
}

fn new_game(mode: &str, board: &str, human: Color, seed: u32, prepare: Option<Preparation>) -> Request {
    Request::NewGame {
        variant: String::new(),
        mode: Some(mode.to_string()),
        board: Some(board.to_string()),
        human,
        bot: "greedy".to_string(),
        seed,
        level: 1,
        clock: None,
        people: None,
        bots: None,
        prepare,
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

fn rules(host: &mut Host, mode: &str, board: &str, budget: u32) -> ArmyRules {
    match host.handle(Request::GetArmyRules {
        mode: mode.to_string(),
        board: board.to_string(),
        budget: Some(budget),
    }) {
        Response::ArmyRules { rules } => rules,
        other => panic!("expected the rules, got {other:?}"),
    }
}

fn draw(host: &mut Host, mode: &str, board: &str, budget: u32, bans: &[&str], seed: u32) -> Vec<ArmySlot> {
    match host.handle(Request::DrawArmy {
        mode: mode.to_string(),
        board: board.to_string(),
        budget: Some(budget),
        bans: bans.iter().map(ToString::to_string).collect(),
        seed,
    }) {
        Response::Army { army } => army,
        other => panic!("expected an army, got {other:?}"),
    }
}

/// The pieces of `color` in the start of the game going on, by square.
fn start_of(host: &mut Host, color: Color) -> Vec<(Square, String)> {
    match host.handle(Request::GameStart) {
        Response::Preview { info, cells, .. } => (0..info.height)
            .flat_map(|rank| (0..info.width).map(move |file| Square::new(file, rank)))
            .zip(cells)
            .filter_map(|(square, cell)| match cell {
                ViewCell::Piece { color: own, kind, .. } if own == color => Some((square, kind)),
                _ => None,
            })
            .collect(),
        other => panic!("expected the start, got {other:?}"),
    }
}

fn as_placed(army: &[ArmySlot]) -> Vec<(Square, String)> {
    let mut placed: Vec<(Square, String)> = army.iter().map(|slot| (slot.square, slot.piece.clone())).collect();
    placed.sort_by_key(|(square, _)| (square.rank, square.file));
    placed
}

fn across(army: &[ArmySlot], height: u8) -> Vec<(Square, String)> {
    let mut placed: Vec<(Square, String)> = army
        .iter()
        .map(|slot| {
            (
                Square::new(slot.square.file, height - 1 - slot.square.rank),
                slot.piece.clone(),
            )
        })
        .collect();
    placed.sort_by_key(|(square, _)| (square.rank, square.file));
    placed
}

fn brings(color: Color, army: &[ArmySlot], others: ArmySource) -> Preparation {
    Preparation {
        armies: vec![BroughtArmy {
            color,
            army: army.to_vec(),
        }],
        others: Some(others),
        ..Preparation::default()
    }
}

#[test]
fn the_player_brings_an_army_and_the_bot_plays_the_same_a_random_or_the_ordinary_one() {
    let mut host = Host::new(catalog());
    let told = rules(&mut host, "classic", "square-8", 100);
    assert_eq!((told.home.len(), told.max_pieces, told.squares.len()), (16, 16, 16));
    assert!(told.pool.len() > 80 && told.pool.iter().all(|piece| piece.cost > 0));
    assert_eq!(told.budgets, [70, 100, 130, 170]);
    let army = draw(&mut host, "classic", "square-8", 100, &[], 5);
    assert_ne!(as_placed(&army), as_placed(&told.home), "a drawn army is its own");

    for (others, seed) in [
        (ArmySource::Same, 1),
        (ArmySource::Random, 2),
        (ArmySource::Ordinary, 3),
    ] {
        let prepare = brings(Color::White, &army, others);
        let request = new_game("classic", "square-8", Color::White, seed, Some(prepare));
        let (info, start) = game(host.handle(request));
        assert_eq!((info.width, start.view.ply), (8, 0));
        assert_eq!(start_of(&mut host, Color::White), as_placed(&army));
        let black = start_of(&mut host, Color::Black);
        match others {
            ArmySource::Same => assert_eq!(black, across(&army, 8)),
            ArmySource::Ordinary => assert_eq!(black, across(&told.home, 8)),
            ArmySource::Random => {
                assert_ne!(black, across(&army, 8));
                assert_ne!(black, across(&told.home, 8));
            }
        }
    }
}

#[test]
fn an_army_that_breaks_a_rule_is_refused_and_the_old_game_goes_on() {
    let mut host = Host::new(catalog());
    let (_, before) = game(host.handle(new_game("classic", "square-8", Color::White, 1, None)));
    let home = rules(&mut host, "classic", "square-8", 100).home;
    let mut dear = home.clone();
    for slot in &mut dear {
        if slot.piece == "knight" {
            slot.piece = "queen".to_string();
        }
    }
    let mut refused = |prepare: Preparation| {
        let error = error_of(host.handle(new_game("classic", "square-8", Color::White, 2, Some(prepare))));
        assert_eq!(snapshot(host.handle(Request::GetView)).view, before.view);
        error
    };
    assert!(refused(brings(Color::White, &dear, ArmySource::Same)).contains("queen"));
    assert!(refused(brings(Color::Red, &home, ArmySource::Same)).contains("does not play"));
    let banned = Preparation {
        bans: vec!["queen".to_string()],
        ..brings(Color::White, &home, ArmySource::Same)
    };
    assert!(refused(banned).contains("banned"));
    let pawns = Preparation {
        bans: vec!["pawn".to_string()],
        ..Preparation::default()
    };
    assert!(refused(pawns).contains("cannot be banned"));
    let both = Preparation {
        position: Some(PositionDef {
            pieces: Vec::new(),
            to_move: Color::White,
            tiles: Vec::new(),
        }),
        ..brings(Color::White, &home, ArmySource::Same)
    };
    assert!(refused(both).contains("instead of"));
    // A ready-made variant has its own pieces.
    let mut request = new_game("classic", "square-8", Color::White, 2, Some(Preparation::default()));
    if let Request::NewGame {
        variant, mode, board, ..
    } = &mut request
    {
        *variant = "standard".to_string();
        *mode = None;
        *board = None;
    }
    assert!(error_of(host.handle(request)).contains("mode"));
}

#[test]
fn banned_pieces_are_nowhere_in_the_game() {
    let mut host = Host::new(catalog());
    // The bot bans one piece after another, never the same twice, and never one of the front rank.
    let mut bans: Vec<String> = Vec::new();
    for turn in 0..6 {
        let Response::Ban { piece: Some(piece) } = host.handle(Request::DraftBan {
            mode: "classic".to_string(),
            board: "square-8".to_string(),
            budget: None,
            bans: bans.clone(),
            seed: 9,
        }) else {
            panic!("the bot bans on turn {turn}")
        };
        assert!(!bans.contains(&piece) && piece != "pawn" && piece != "king");
        bans.push(piece);
    }
    bans.extend(
        ["queen", "knight"]
            .map(String::from)
            .into_iter()
            .filter(|id| !bans.contains(id))
            .collect::<Vec<_>>(),
    );
    for mode in ["classic", "classic+shuffle", "custom", "custom+uneven"] {
        let prepare = Preparation {
            bans: bans.clone(),
            ..Preparation::default()
        };
        game(host.handle(new_game(mode, "square-8", Color::White, 4, Some(prepare))));
        let mut pieces = start_of(&mut host, Color::White);
        pieces.extend(start_of(&mut host, Color::Black));
        assert_eq!(pieces.len(), 32, "{mode}: stand-ins take the places");
        assert!(
            pieces.iter().all(|(_, id)| !bans.contains(id)),
            "{mode}: {pieces:?} without {bans:?}"
        );
    }
}

fn two_rooks() -> PositionDef {
    let place = |color, piece: &str, square: &str| PlacedPiece {
        square: sq(square),
        color,
        piece: piece.to_string(),
    };
    PositionDef {
        pieces: vec![
            place(Color::White, "king", "e1"),
            place(Color::White, "rook", "a6"),
            place(Color::White, "rook", "b1"),
            place(Color::Black, "king", "h7"),
        ],
        to_move: Color::White,
        tiles: Vec::new(),
    }
}

#[test]
fn a_game_is_played_on_from_a_position_and_saved_with_it() {
    let dir = save_dir("prepared");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let prepare = Preparation {
        position: Some(two_rooks()),
        ..Preparation::default()
    };
    let (_, start) = game(host.handle(new_game("classic", "square-8", Color::White, 1, Some(prepare.clone()))));
    assert_eq!((start.view.ply, start.view.to_move), (0, Color::White));
    assert_eq!(start_of(&mut host, Color::White).len(), 3);
    let played = snapshot(host.handle(Request::MakeMove {
        mv: Move::parse("b1b7").unwrap(),
        hold_bots: false,
    }));
    assert_eq!(played.view.ply, 2);
    let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
        panic!("the game is saved")
    };
    let mut other = Host::new(catalog()).with_saves(dir);
    let (_, loaded) = game(other.handle(Request::LoadGame { file: save.file }));
    assert_eq!(loaded.view.cells, played.view.cells);
    assert_eq!(start_of(&mut other, Color::White).len(), 3);
    // Taking the move back leads to the position, not to the start of chess.
    let back = snapshot(other.handle(Request::Takeback));
    assert_eq!((back.view.ply, &back.view.cells), (0, &start.view.cells));

    // The same with the other side to move first: the bot has White and Black is to move.
    let mut black_first = two_rooks();
    black_first.to_move = Color::Black;
    let black_first = Preparation {
        position: Some(black_first),
        ..Preparation::default()
    };
    let (_, start) = game(host.handle(new_game("classic", "square-8", Color::White, 1, Some(black_first))));
    assert_eq!(
        (start.view.ply, start.view.to_move),
        (1, Color::White),
        "the bot moved first"
    );
}

/// Roadmap 39: a position is played on from on every board. It is shown before the game, saved, taken
/// back to, and written into the PGN.
#[test]
fn positions_are_played_on_from_on_every_board() {
    let dir = save_dir("every-board");
    type Pieces = &'static [(Color, &'static str, &'static str)];
    let boards: [(&str, Pieces); 3] = [
        (
            "cross-12",
            &[
                (Color::White, "king", "f1"),
                (Color::White, "rook", "f5"),
                (Color::Black, "king", "a6"),
                (Color::Red, "king", "g12"),
                (Color::Blue, "king", "l7"),
            ],
        ),
        (
            "hex-11",
            &[
                (Color::White, "hex_king", "f1"),
                (Color::White, "hex_queen", "f6"),
                (Color::Black, "hex_king", "e11"),
                (Color::Black, "hex_rook", "b10"),
            ],
        ),
        (
            "kingdoms",
            &[
                (Color::White, "kingdom_general", "e1"),
                (Color::White, "chariot", "a3"),
                (Color::Black, "kingdom_general", "e6"),
                (Color::Red, "kingdom_general", "d11"),
                (Color::Red, "soldier", "g4"),
            ],
        ),
    ];
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    for (board, pieces) in boards {
        let position = PositionDef {
            pieces: pieces
                .iter()
                .map(|&(color, piece, square)| PlacedPiece {
                    square: sq(square),
                    color,
                    piece: piece.to_string(),
                })
                .collect(),
            to_move: Color::White,
            tiles: Vec::new(),
        };
        let prepare = Preparation {
            position: Some(position),
            ..Preparation::default()
        };
        let shown = match host.handle(Request::PreviewGame {
            mode: "classic".to_string(),
            board: board.to_string(),
            seed: 3,
            prepare: Some(prepare.clone()),
        }) {
            Response::Preview { cells, .. } => cells,
            other => panic!("{board}: the position is shown, got {other:?}"),
        };
        let header = serde_json::to_string(&prepare).unwrap().replace('"', "\\\"");
        let (info, start) = game(host.handle(new_game("classic", board, Color::White, 3, Some(prepare))));
        assert_eq!(shown, start.view.cells, "{board}");
        let mut colors: Vec<Color> = pieces.iter().map(|&(color, _, _)| color).collect();
        colors.dedup();
        assert_eq!(usize::from(info.players), colors.len(), "{board}");
        let mut standing: Vec<(Color, String, Square)> = colors
            .into_iter()
            .flat_map(|color| {
                start_of(&mut host, color)
                    .into_iter()
                    .map(move |(square, piece)| (color, piece, square))
            })
            .collect();
        let mut written: Vec<(Color, String, Square)> = pieces
            .iter()
            .map(|&(color, piece, square)| (color, piece.to_string(), sq(square)))
            .collect();
        standing.sort_by_key(|(_, _, square)| (square.rank, square.file));
        written.sort_by_key(|(_, _, square)| (square.rank, square.file));
        assert_eq!(standing, written, "{board}");

        let mv = start.view.legal_moves[0].clone();
        let played = snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }));
        assert!(played.view.ply >= 2, "{board}: the bots answered");
        let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
            panic!("{board}: the game is saved")
        };
        let mut other = Host::new(catalog()).with_saves(dir.clone());
        let (_, loaded) = game(other.handle(Request::LoadGame { file: save.file }));
        assert_eq!(loaded.view.cells, played.view.cells, "{board}");
        let back = snapshot(other.handle(Request::Takeback));
        assert_eq!((back.view.ply, &back.view.cells), (0, &start.view.cells), "{board}");
        let first = played.moves[0].notation.as_deref().expect("nothing is hidden");
        let (_, again) = game(other.handle(Request::ImportGame {
            text: format!(
                "[Mode \"classic\"]\n[Board \"{board}\"]\n[Seed \"3\"]\n[Edition \"39\"]\n[Prepare \"{header}\"]\n\n1. {first} *\n"
            ),
            human: Some(Color::White),
            bot: "random".to_string(),
            seed: 5,
            level: 1,
        }));
        assert_eq!(start_of(&mut other, Color::White), start_of(&mut host, Color::White));
        assert!(again.view.ply >= 1, "{board}");
    }
}

/// Roadmap 39: armies and bans on a hexagon.
#[test]
fn an_army_is_brought_to_a_hexagon() {
    let mut host = Host::new(catalog());
    let told = rules(&mut host, "classic", "hex-11", 100);
    let pawns = told.home.iter().filter(|slot| slot.piece == "hex_pawn").count();
    assert_eq!(told.front.len(), pawns);
    assert!(told.squares.len() > told.home.len() && told.pool.len() > 30);
    let bans = ["hex_rook"];
    let army = draw(&mut host, "classic", "hex-11", 100, &bans, 5);
    assert!(army.iter().all(|slot| slot.piece != "hex_rook"));
    let prepare = Preparation {
        bans: vec!["hex_rook".to_string()],
        ..brings(Color::White, &army, ArmySource::Same)
    };
    let (_, start) = game(host.handle(new_game("classic", "hex-11", Color::White, 1, Some(prepare))));
    assert_eq!(start_of(&mut host, Color::White), as_placed(&army));
    let kinds = |placed: Vec<(Square, String)>| {
        let mut kinds: Vec<String> = placed.into_iter().map(|(_, piece)| piece).collect();
        kinds.sort();
        kinds
    };
    assert_eq!(kinds(start_of(&mut host, Color::Black)), kinds(as_placed(&army)));
    let mv = start.view.legal_moves[0].clone();
    assert_eq!(
        snapshot(host.handle(Request::MakeMove { mv, hold_bots: false }))
            .view
            .ply,
        2
    );
    // The ordinary army with a banned piece in it is refused.
    let ordinary = Preparation {
        bans: vec!["hex_rook".to_string()],
        ..brings(Color::White, &told.home, ArmySource::Same)
    };
    assert!(error_of(host.handle(new_game("classic", "hex-11", Color::White, 1, Some(ordinary)))).contains("hex_rook"));
    // In the fog nobody sees where the bot's army stands.
    let foggy = brings(Color::White, &army, ArmySource::Random);
    let (_, start) = game(host.handle(new_game("classic+fog", "hex-11", Color::White, 1, Some(foggy))));
    let seen = |color: Color| {
        let own = |cell: &&ViewCell| matches!(cell, ViewCell::Piece { color: own, .. } if *own == color);
        start.view.cells.iter().filter(own).count()
    };
    assert_eq!((seen(Color::White), seen(Color::Black)), (army.len(), 0));
}

/// Rules that draw or shuffle the pieces do not go with pieces chosen by hand; bans do.
#[test]
fn no_army_is_brought_where_the_pieces_are_drawn() {
    let mut host = Host::new(catalog());
    let home = rules(&mut host, "classic", "square-8", 100);
    assert!(home.builds && !home.placeable.is_empty());
    for mode in ["classic+shuffle", "custom+uneven"] {
        let told = rules(&mut host, mode, "square-8", 100);
        assert!(!told.builds && told.placeable.is_empty() && told.pool.iter().any(|piece| piece.may_ban));
        let army = brings(Color::White, &home.home, ArmySource::Same);
        let position = Preparation {
            position: Some(two_rooks()),
            ..Preparation::default()
        };
        for prepare in [army, position] {
            let error = error_of(host.handle(new_game(mode, "square-8", Color::White, 1, Some(prepare))));
            assert!(error.contains("by hand"), "{mode}: {error}");
        }
    }
}

/// A saved game keeps the exact armies, those the host drew too.
#[test]
fn a_saved_army_is_the_one_that_was_played() {
    let dir = save_dir("armies");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let army = draw(&mut host, "classic+fog", "square-8", 130, &["queen"], 7);
    let prepare = Preparation {
        bans: vec!["queen".to_string()],
        budget: Some(130),
        ..brings(Color::Black, &army, ArmySource::Random)
    };
    game(host.handle(new_game("classic+fog", "square-8", Color::Black, 11, Some(prepare))));
    let armies = [Color::White, Color::Black].map(|color| start_of(&mut host, color));
    let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
        panic!("the game is saved")
    };
    let text = std::fs::read_to_string(dir.join(&save.file)).unwrap();
    assert!(
        text.contains("\"prepared\"") && text.contains("\"version\": 15"),
        "{text}"
    );
    let mut other = Host::new(catalog()).with_saves(dir);
    let (_, loaded) = game(other.handle(Request::LoadGame { file: save.file }));
    assert_eq!(loaded.view, snapshot(host.handle(Request::GetView)).view);
    assert_eq!(
        [Color::White, Color::Black].map(|color| start_of(&mut other, color)),
        armies
    );
}

/// Saves of games of a mode with portals, written before roadmap 28, replay on the map they were
/// played on.
#[test]
fn a_game_saved_before_keeps_its_portals() {
    let dir = save_dir("old-portals");
    std::fs::create_dir_all(&dir).unwrap();
    let save = |version: u32| {
        format!(
            r#"{{"format":"fog-chess-save","version":{version},"name":"x","saved_at":1,"variant":"classic_objects-square-10","mode":"objects","board":"square-10","human":"White","bot":"random","level":1,"seed":11,"moves":[]}}"#
        )
    };
    let mut different = 0;
    for (version, facing) in [(2, true), (4, false)] {
        let file = format!("v{version}.json");
        std::fs::write(dir.join(&file), save(version)).unwrap();
        let mut host = Host::new(catalog()).with_saves(dir.clone());
        let (info, _) = game(host.handle(Request::LoadGame { file }));
        let straight = info
            .portals
            .iter()
            .all(|portal| portal.a.file == portal.b.file && portal.a.rank + portal.b.rank == info.height - 1);
        if facing {
            assert!(straight, "{:?}", info.portals);
        }
        different += usize::from(!straight);
        // Saved again it stays the same.
        let Response::Saved { save } = host.handle(Request::SaveGame {
            name: "again".to_string(),
        }) else {
            panic!("saved again")
        };
        let (again, _) = game(host.handle(Request::LoadGame { file: save.file }));
        assert_eq!(again.portals, info.portals);
    }
    assert_eq!(different, 1, "a new game with this seed has its portals elsewhere");
}

#[test]
fn a_prepared_game_comes_back_from_its_pgn() {
    let mut host = Host::new(catalog());
    let prepare = Preparation {
        position: Some(two_rooks()),
        ..Preparation::default()
    };
    let header = serde_json::to_string(&prepare).unwrap().replace('"', "\\\"");
    let text = format!(
        "[Event \"x\"]\n[Mode \"classic\"]\n[Board \"square-8\"]\n[Seed \"1\"]\n[Prepare \"{header}\"]\n\n1. Rb7+ Kg8 2. Ra8# 1-0\n"
    );
    let (_, end) = game(host.handle(Request::ImportGame {
        text,
        human: Some(Color::White),
        bot: "random".to_string(),
        seed: 5,
        level: 1,
    }));
    assert_eq!(end.view.ply, 3);
    assert!(end.view.outcome.is_some(), "the rooks mate");
    assert_eq!(start_of(&mut host, Color::White).len(), 3);
}

/// Why the player's piece cannot take the piece beside a guard; the bug report of roadmap 28 ("my wolf
/// cannot take theirs, theirs takes mine") was this rule, unexplained.
#[test]
fn the_host_says_why_a_piece_cannot_be_taken() {
    let mut host = Host::new(catalog());
    let place = |color, piece: &str, square: &str| PlacedPiece {
        square: sq(square),
        color,
        piece: piece.to_string(),
    };
    let mut position = PositionDef {
        pieces: vec![
            place(Color::White, "king", "a1"),
            place(Color::Black, "king", "h8"),
            place(Color::White, "wolf", "d4"),
            place(Color::Black, "wolf", "d5"),
        ],
        to_move: Color::White,
        tiles: Vec::new(),
    };
    let explain = |host: &mut Host, position: &PositionDef| {
        let prepare = Preparation {
            position: Some(position.clone()),
            ..Preparation::default()
        };
        let (_, start) = game(host.handle(new_game("classic", "square-8", Color::White, 1, Some(prepare))));
        let takes = start
            .view
            .legal_moves
            .iter()
            .any(|mv| mv.from == sq("d4") && mv.to == sq("d5"));
        let answer = host.handle(Request::Explain {
            from: sq("d4"),
            to: Some(sq("d5")),
        });
        let Response::Explained { obstacle } = answer else {
            panic!("expected an explanation, got {answer:?}")
        };
        (takes, obstacle)
    };
    let (takes, obstacle) = explain(&mut host, &position);
    assert!(takes && obstacle.is_none(), "wolves take wolves: {obstacle:?}");
    position.pieces.push(place(Color::Black, "guardian", "e6"));
    let (takes, obstacle) = explain(&mut host, &position);
    let obstacle = obstacle.expect("a reason");
    assert!(!takes);
    assert_eq!((obstacle.kind, obstacle.by), (ObstacleKind::Guarded, Some(sq("e6"))));
}

fn open_room(host: &mut Host, mode: &str, prepare: Option<Preparation>) -> Result<(), String> {
    match host.handle(Request::OpenRoom {
        variant: String::new(),
        mode: Some(mode.to_string()),
        board: Some("square-8".to_string()),
        color: Some(Color::White),
        clock: None,
        name: "Ann".to_string(),
        bot: None,
        level: None,
        guests: None,
        prepare,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    }) {
        Response::Room { .. } => Ok(()),
        other => Err(error_of(other)),
    }
}

/// In a room everybody plays the army that is brought, everybody may look at the start again, and
/// nobody is told what the fog hides from them.
#[test]
fn a_room_plays_the_army_it_was_opened_with() {
    let mut host = Host::new(catalog());
    let army = draw(&mut host, "classic+fog", "square-8", 100, &[], 3);
    assert!(
        open_room(
            &mut host,
            "classic+fog",
            Some(brings(Color::White, &army, ArmySource::Random))
        )
        .is_err_and(|error| error.contains("everybody"))
    );
    open_room(
        &mut host,
        "classic+fog",
        Some(brings(Color::White, &army, ArmySource::Same)),
    )
    .expect("the room opens");
    let (joined, _) = host.handle_from(Client::Peer(1), Request::JoinRoom { name: "Bob".into() });
    let Response::Joined { game: Some(guest), .. } = joined else {
        panic!("the guest plays, got {joined:?}")
    };
    assert_eq!(guest.view.perspective, Color::Black);
    assert_eq!(start_of(&mut host, Color::White), as_placed(&army));
    assert_eq!(start_of(&mut host, Color::Black), across(&army, 8));

    // White moves; the start both may ask for stays the start, and says nothing about the move.
    let before = host.handle_from(Client::Peer(1), Request::GameStart).0;
    let mine = snapshot(host.handle(Request::GetView));
    let mv = mine.view.legal_moves[0].clone();
    let (_, events) = host.handle_from(
        Client::Local,
        Request::MakeMove {
            mv: mv.clone(),
            hold_bots: false,
        },
    );
    assert!(
        events
            .iter()
            .any(|(client, event)| *client == Client::Peer(1) && matches!(event, Event::View { .. }))
    );
    let after = host.handle_from(Client::Peer(1), Request::GameStart).0;
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
    // Asking about a square out of sight answers nothing.
    let guest = snapshot(host.handle_from(Client::Peer(1), Request::GetView).0);
    let own = guest
        .view
        .legal_moves
        .first()
        .map(|mv| mv.from)
        .expect("the guest has a move");
    for rank in 0..8 {
        for file in 0..8 {
            let square = Square::new(file, rank);
            let seen = !matches!(
                guest.view.cells[usize::from(rank) * 8 + usize::from(file)],
                ViewCell::Fog
            );
            let (answer, _) = host.handle_from(
                Client::Peer(1),
                Request::Explain {
                    from: own,
                    to: Some(square),
                },
            );
            let Response::Explained { obstacle } = answer else {
                panic!("expected an explanation, got {answer:?}")
            };
            assert!(
                seen || obstacle.is_none_or(|obstacle| obstacle.by.is_none()),
                "{square} is in the fog"
            );
        }
    }
}

/// What is only for the setup of a game on this computer is not for a guest.
#[test]
fn a_guest_does_not_prepare_games() {
    let mut host = Host::new(catalog());
    open_room(&mut host, "classic", None).expect("the room opens");
    host.handle_from(Client::Peer(1), Request::JoinRoom { name: "Bob".into() });
    let (mode, board) = ("classic".to_string(), "square-8".to_string());
    for request in [
        Request::GetArmyRules {
            mode: mode.clone(),
            board: board.clone(),
            budget: None,
        },
        Request::DrawArmy {
            mode: mode.clone(),
            board: board.clone(),
            budget: None,
            bans: Vec::new(),
            seed: 1,
        },
        Request::PreviewGame {
            mode,
            board,
            seed: 1,
            prepare: None,
        },
    ] {
        let (response, _) = host.handle_from(Client::Peer(1), request);
        assert!(error_of(response).contains("not allowed"));
    }
}

/// The preview is the game `NewGame` starts.
#[test]
fn a_preview_shows_the_game_that_would_start() {
    let mut host = Host::new(catalog());
    for (mode, board, seed) in [
        ("custom+uneven", "square-10", 3),
        ("classic+wander", "xiangqi", 8),
        ("classic", "shogi", 1),
        ("classic", "cross-14", 1),
    ] {
        let preview = host.handle(Request::PreviewGame {
            mode: mode.to_string(),
            board: board.to_string(),
            seed,
            prepare: None,
        });
        let Response::Preview { info, cells, tiles, .. } = preview else {
            panic!("{mode} on {board}: {preview:?}")
        };
        let (played, _) = game(host.handle(new_game(mode, board, Color::White, seed, None)));
        assert_eq!(info, played, "{mode} on {board}");
        let Response::Preview {
            cells: start,
            tiles: ground,
            ..
        } = host.handle(Request::GameStart)
        else {
            panic!("the start of the game")
        };
        assert_eq!((cells, tiles), (start, ground), "{mode} on {board}");
    }
    let nonsense = Preparation {
        position: Some(PositionDef {
            pieces: Vec::new(),
            to_move: Color::White,
            tiles: Vec::new(),
        }),
        ..Preparation::default()
    };
    error_of(host.handle(Request::PreviewGame {
        mode: "classic".to_string(),
        board: "square-8".to_string(),
        seed: 1,
        prepare: Some(nonsense),
    }));
}
