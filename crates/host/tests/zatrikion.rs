//! Roadmap 43 on the host: Byzantine chess with its two rules (two pawns that block each other are
//! lifted, a bare king loses). The lift is written, copied, saved and taken back like a move; a game
//! from before goes on without the rules.

use std::path::{Path, PathBuf};

use chess_core::{Color, LIFT_ACTION, Move, Square, VariantInfo};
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

fn sq(name: &str) -> Square {
    name.parse().expect("a square")
}

/// A game in which two pawns of White, having gone round the board opposite ways, stand head on at
/// j2 and k2. Black is to move. There is no FEN of a round board, so it has to be played.
const MOVES: [&str; 23] = [
    "c3b3", "l3j1", "b3a3", "m3o1", "a3p3", "n2o2", "p3o2", "m2o3", "o2n3", "k4j4", "n3m3", "l4k4", "m3l3", "k4l4",
    "l3k2", "j1l3", "f2g2", "k1j1", "g2h2", "j1i1", "h2i2", "i1h1", "i2j2",
];

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("zatrikion").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder for the saves");
    dir
}

/// Opens [`MOVES`] as a save of `version`, with Black for the player.
fn load(host: &mut Host, dir: &Path, version: u32) -> (VariantInfo, Snapshot) {
    let file = format!("save-{version}.json");
    let moves = MOVES.map(|mv| format!("\"{mv}\"")).join(",");
    let text = format!(
        r#"{{"format":"fog-chess-save","version":{version},"name":"x","saved_at":1,"variant":"byzantine","human":"Black","bot":"random","level":1,"seed":1,"moves":[{moves}]}}"#
    );
    std::fs::write(dir.join(&file), text).expect("a save");
    game(host.handle(Request::LoadGame { file }))
}

fn save(host: &mut Host) -> String {
    match host.handle(Request::SaveGame { name: "x".to_string() }) {
        Response::Saved { save } => save.file,
        other => panic!("expected a save, got {other:?}"),
    }
}

fn play(host: &mut Host, mv: Move) -> Snapshot {
    match host.handle(Request::MakeMove { mv, hold_bots: true }) {
        Response::View { game } => game,
        other => panic!("expected a view, got {other:?}"),
    }
}

fn written(game: &Snapshot) -> Vec<String> {
    game.moves.iter().filter_map(|record| record.notation.clone()).collect()
}

/// The game as the interface copies it, `edition` when it says which.
fn pgn(moves: &[String], edition: Option<u32>) -> String {
    let edition = edition.map_or(String::new(), |edition| format!("[Edition \"{edition}\"]\n"));
    format!(
        "[VariantId \"byzantine\"]\n{edition}\n{} *\n",
        moves.join(" ").replace(" → ", "→")
    )
}

fn import(host: &mut Host, text: String) -> Response {
    host.handle(Request::ImportGame {
        text,
        human: Some(Color::Black),
        bot: "random".to_string(),
        seed: 1,
        level: 1,
    })
}

#[test]
fn a_lift_is_written_saved_copied_and_taken_back() {
    let dir = save_dir("lift");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let (_, start) = load(&mut host, &dir, 12);
    let lift = Move::action(sq("j2"), LIFT_ACTION);
    assert!(start.view.legal_moves.contains(&lift), "{:?}", start.view.legal_moves);

    // The lift alone leaves the turn with Black, who then has to move.
    let going = play(&mut host, lift.clone());
    assert_eq!((going.view.to_move, going.view.ply), (Color::Black, start.view.ply));
    assert!(going.view.continuation.as_ref().is_some_and(|turn| turn.any_piece));
    assert_eq!(written(&going).last().map(String::as_str), Some("~j2k2"));
    let moved = play(&mut host, "h1g1".parse().expect("a move"));
    assert_eq!((moved.view.to_move, moved.view.ply), (Color::White, start.view.ply + 1));
    let list = written(&moved);
    assert_eq!(
        list.len(),
        MOVES.len() + 1,
        "the lift and the move are one turn: {list:?}"
    );
    assert_eq!(list.last().map(String::as_str), Some("~j2k2 → Tg1"));

    // White answers; saved and copied, the game is the same one.
    let Response::View { game: moved } = host.handle(Request::PlayBots) else {
        panic!("the bot answers")
    };
    let list = written(&moved);
    assert_eq!(list.len(), MOVES.len() + 2);
    let file = save(&mut host);
    let copied = game(import(&mut host, pgn(&list, None))).1;
    assert_eq!(
        (&copied.view.cells, written(&copied)),
        (&moved.view.cells, list.clone())
    );
    let loaded = game(host.handle(Request::LoadGame { file })).1;
    assert_eq!((&loaded.view.cells, written(&loaded)), (&moved.view.cells, list));

    // Taking the turn back puts the pawns back.
    let Response::View { game: back } = host.handle(Request::Takeback) else {
        panic!("the turn is taken back")
    };
    assert_eq!(back.view.cells, start.view.cells);
    assert!(back.view.legal_moves.contains(&lift));
}

/// A game from before the rules has none of them: the pawns stay where they block each other.
#[test]
fn a_game_from_before_keeps_the_rules_it_was_played_by() {
    let dir = save_dir("before");
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    let rules = |(info, game): (VariantInfo, Snapshot)| {
        let lifts = game.view.legal_moves.iter().filter(|mv| mv.action.is_some()).count();
        (info.bare_king, info.blocked_pair.len(), lifts)
    };
    let (before, today) = ((false, 0, 0), (true, 2, 1));
    for (version, expected) in [(11, before), (12, today)] {
        assert_eq!(rules(load(&mut host, &dir, version)), expected, "version {version}");
        // Saved again it stays what it was.
        let file = save(&mut host);
        let again = game(host.handle(Request::LoadGame { file }));
        assert_eq!(rules(again), expected, "version {version}, saved again");
    }
    // A copied game says by its edition when it was played; without one it goes by the rules of today.
    let list = written(&load(&mut host, &dir, 12).1);
    for (edition, expected) in [(Some(42), before), (Some(43), today), (None, today)] {
        let response = import(&mut host, pgn(&list, edition));
        assert_eq!(rules(game(response)), expected, "edition {edition:?}");
    }
}
