//! Roadmaps 52 and 56 on the host: a game that counts races and classes says so to everybody, its moves are
//! written with the letters players know, and it is saved and read back as it was.

use std::path::{Path, PathBuf};

use chess_core::{Color, Move, Rng, VariantInfo, ViewCell};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{MoveRecord, Request, Response, Snapshot};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("synergy").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// A game of two people at this screen.
fn new_game(mode: &str, board: &str, seed: u32) -> Request {
    Request::NewGame {
        variant: String::new(),
        mode: Some(mode.to_string()),
        board: Some(board.to_string()),
        human: Color::White,
        bot: "random".to_string(),
        seed,
        level: 1,
        clock: None,
        people: Some(vec![Color::White, Color::Black]),
        bots: None,
        prepare: None,
        series: false,
    }
}

fn game(response: Response) -> (VariantInfo, Snapshot) {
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

fn play(host: &mut Host, mv: &Move) -> Snapshot {
    snapshot(host.handle(Request::MakeMove {
        mv: mv.clone(),
        hold_bots: false,
    }))
}

fn texts(moves: &[MoveRecord]) -> Vec<String> {
    moves
        .iter()
        .map(|record| record.notation.clone().expect("every move is public"))
        .collect()
}

/// Each side draws its own pieces: one kind may be stronger on one side only.
const MODE: &str = "custom+uneven+synergy";

/// A random game of the drawn armies of `seed`.
fn random_game(host: &mut Host, board: &str, seed: u32, plies: u32) -> (VariantInfo, Snapshot) {
    let mut request = new_game(MODE, board, seed);
    if let (Request::NewGame { people, .. }, "kingdoms") = (&mut request, board) {
        *people = Some(vec![Color::White, Color::Black, Color::Red]);
    }
    let (info, mut state) = game(host.handle(request));
    let mut rng = Rng::new(u64::from(seed));
    while state.view.outcome.is_none() && state.view.ply < plies {
        let mv = state.view.legal_moves[rng.index(state.view.legal_moves.len())].clone();
        state = play(host, &mv);
    }
    (info, state)
}

#[test]
fn everybody_is_told_what_both_armies_add_up_to() {
    let mut host = Host::new(catalog());
    for mode in ["custom+synergy", "custom+uneven+fog+synergy", "classic+synergy"] {
        let (info, state) = game(host.handle(new_game(mode, "square-10", 5)));
        let synergy = info
            .synergy
            .as_ref()
            .unwrap_or_else(|| panic!("{mode}: nothing is counted"));
        assert_eq!(synergy.armies.len(), 2, "{mode}");
        for count in synergy.armies.iter().flatten() {
            let told = synergy.traits.iter().find(|entry| entry.id == count.id);
            let told = told.unwrap_or_else(|| panic!("{mode}: nothing is said of '{}'", count.id));
            let due = told
                .tiers
                .iter()
                .filter(|tier| usize::from(tier.count) <= count.pieces.len());
            assert_eq!(usize::from(count.reached), due.count(), "{mode}: {}", count.id);
        }
        // What stands on the board is told by its own id, which names what it was made from.
        for cell in &state.view.cells {
            let ViewCell::Piece { kind, .. } = cell else { continue };
            let piece = info
                .pieces
                .iter()
                .find(|piece| piece.id == *kind)
                .expect("a listed piece");
            assert!(piece.made_of.is_empty() || kind.starts_with(&format!("{}__", piece.made_of)));
        }
    }
    let (info, _) = game(host.handle(new_game("custom", "square-10", 5)));
    assert!(info.synergy.is_none(), "nothing counts without the rule");
    assert!(info.pieces.iter().all(|piece| piece.made_of.is_empty()));
}

#[test]
fn moves_are_written_with_the_letters_players_know() {
    let mut host = Host::new(catalog());
    let mut odd = 0;
    for seed in 0..12 {
        let (info, state) = random_game(&mut host, "square-10", seed, 30);
        let known = |id: &str| info.pieces.iter().find(|piece| piece.id == id).expect("a listed piece");
        // Two kinds may be written alike only when one was made out of the other.
        for (index, piece) in info.pieces.iter().enumerate() {
            let letter = |piece: &chess_core::PieceInfo| match piece.letter.as_str() {
                "" => piece.symbol.clone(),
                letter => letter.to_string(),
            };
            let source = |piece: &chess_core::PieceInfo| match piece.made_of.as_str() {
                "" => piece.id.clone(),
                of => of.to_string(),
            };
            for other in &info.pieces[index + 1..] {
                assert_eq!(
                    letter(piece) == letter(other),
                    source(piece) == source(other),
                    "{} and {} of seed {seed}",
                    piece.id,
                    other.id
                );
            }
        }
        for record in &state.moves {
            let piece = known(record.piece.as_deref().expect("a public move names its piece"));
            if piece.letter.is_empty() || piece.letter == "P" {
                continue;
            }
            odd += 1;
            let text = record.notation.as_deref().expect("a public move");
            assert!(
                text.starts_with(&piece.letter) || text.starts_with("O-O"),
                "{text} is a move of the {}, written {}",
                piece.id,
                piece.letter
            );
        }
    }
    assert!(odd > 20, "only {odd} moves of pieces with another symbol");
}

/// The record of a game, as the interface writes it.
fn record(board: &str, seed: u32, moves: &[MoveRecord]) -> String {
    format!(
        "[Mode \"{MODE}\"]\n[Board \"{board}\"]\n[Seed \"{seed}\"]\n[Edition \"50\"]\n\n{}",
        texts(moves).join(" ")
    )
}

fn read(host: &mut Host, text: String) -> Snapshot {
    snapshot(host.handle(Request::ImportGame {
        text,
        human: Some(Color::White),
        bot: "random".into(),
        seed: 99,
        level: 1,
    }))
}

/// The boards with tiers of their own beside the ordinary one (roadmap 56).
const BOARDS: [&str; 4] = ["square-10", "hex-11", "kingdoms", "commander"];

#[test]
fn a_written_move_names_one_move() {
    let mut host = Host::new(catalog());
    for board in BOARDS {
        for seed in 0..10 {
            let (info, played) = random_game(&mut host, board, seed, 60);
            // White is to move after whole rounds: the bots have not added a move of their own.
            let players = usize::from(info.players);
            let count = played.moves.len() / players * players;
            let again = read(&mut host, record(board, seed, &played.moves[..count]));
            let (read_back, written) = (texts(&again.moves), texts(&played.moves[..count]));
            assert_eq!(read_back.len(), count, "{board}, seed {seed}");
            assert_eq!(read_back[..count - 1], written[..count - 1], "{board}, seed {seed}");
            // A record does not say that a turn was ended early (troops left on board): when that is
            // the last one, it is still open, and the bot goes on with it.
            let (now, then) = (&read_back[count - 1], &written[count - 1]);
            assert!(
                now == then || now.starts_with(&format!("{then} → ")),
                "{board}, seed {seed}: {then} was read as {now}"
            );
            if count == played.moves.len() && now == then {
                assert_eq!(again.view.cells, played.view.cells, "{board}, seed {seed}");
            }
        }
    }
}

#[test]
fn a_game_is_saved_and_read_back_as_it_was() {
    let mut host = Host::new(catalog()).with_saves(save_dir("here"));
    for (board, seed) in BOARDS.iter().flat_map(|board| [3, 8].map(|seed| (*board, seed))) {
        let (info, played) = random_game(&mut host, board, seed, 24);
        assert!(info.synergy.is_some(), "{board}: nothing is counted");
        let save = match host.handle(Request::SaveGame { name: "tiers".into() }) {
            Response::Saved { save } => save,
            other => panic!("expected Saved, got {other:?}"),
        };
        host.handle(new_game("classic", "square-8", 1));
        let (loaded_info, loaded) = game(host.handle(Request::LoadGame { file: save.file }));
        assert_eq!(loaded_info, info, "{board}");
        assert_eq!(loaded.view.cells, played.view.cells, "{board}");
        assert_eq!(texts(&loaded.moves), texts(&played.moves), "{board}");
    }
}
