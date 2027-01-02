//! Roadmap 61, 66: the games shipped with the app.

use std::path::Path;

use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{GameRecord, LibraryHead, Request, Response};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn library(host: &mut Host, variant: &str) -> Result<Vec<LibraryHead>, String> {
    match host.handle(Request::Library {
        variant: variant.to_string(),
    }) {
        Response::Library { games } => Ok(games),
        Response::Error { message } => Err(message),
        other => panic!("{other:?}"),
    }
}

fn game(host: &mut Host, variant: &str, index: u32) -> Result<GameRecord, String> {
    match host.handle(Request::LibraryGame {
        variant: variant.to_string(),
        index,
    }) {
        Response::Records { mut records } => Ok(records.remove(0)),
        Response::Error { message } => Err(message),
        other => panic!("{other:?}"),
    }
}

/// Every game of `variant` is listed with what it needs to be found, and the games opened are the ones
/// listed. All of them were played through when the files were made; here one in a hundred is.
/// `first` is the header of the side that begins, `least` the moves of the shortest game.
fn listed_and_played_through(variant: &str, first: &str, least: u32) -> Vec<LibraryHead> {
    let mut host = host();
    let heads = library(&mut host, variant).unwrap();
    assert!(heads.len() > 30_000, "{} games", heads.len());
    for (index, head) in heads.iter().enumerate() {
        assert!(head.moves >= least, "game {index} has {} moves", head.moves);
        assert!(
            matches!(head.result.as_str(), "1-0" | "0-1" | "1/2-1/2" | "*"),
            "game {index}: {}",
            head.result
        );
        assert!(!head.event.is_empty(), "game {index} has no event");
    }
    for index in (0..heads.len()).step_by(101) {
        let head = &heads[index];
        let record = game(&mut host, variant, index as u32).unwrap();
        assert_eq!(record.problem, None, "game {index}");
        assert_eq!(record.nodes.len(), head.moves as usize, "game {index}");
        // The files write each move as a player of that chess does, where it can be written so.
        let written: Vec<String> = (record.nodes.iter().take(20))
            .map(|node| node.mv.traditional.clone().unwrap_or_else(|| node.mv.notation.clone()))
            .collect();
        assert_eq!(head.start, written.join(" "), "game {index}");
        let tag = |name: &str| {
            record
                .tags
                .iter()
                .find(|tag| tag.name == name)
                .map(|tag| tag.value.clone())
        };
        assert_eq!(tag(first).unwrap_or_default(), head.white, "game {index}");
        assert_eq!(tag("Result").unwrap_or_default(), head.result, "game {index}");
    }
    heads
}

#[test]
fn the_shipped_games_are_listed_and_can_be_played_through() {
    let heads = listed_and_played_through("xiangqi", "Red", 20);
    // The records of xiangqi tell no ratings.
    assert!(
        heads
            .iter()
            .all(|head| head.white_elo.is_none() && head.black_elo.is_none())
    );
    // Roadmap 66: the masters are named the way they are known in Vietnam.
    assert!(heads.iter().any(|head| head.white == "Hồ Vinh Hoa (Hu Ronghua)"));
}

/// Roadmap 66: the chess games are those of players rated [`MASTERS`] or more, and say so.
#[test]
fn the_chess_games_tell_how_strong_their_players_are() {
    const MASTERS: u32 = 2500;
    // A record of 20 moves may end in two that only tell the result (kings set in the middle).
    let heads = listed_and_played_through("standard", "White", 18);
    for (index, head) in heads.iter().enumerate() {
        let ratings = [head.white_elo, head.black_elo].map(|elo| elo.unwrap_or(0));
        assert!(
            ratings.iter().all(|elo| (MASTERS..3000).contains(elo)),
            "game {index}: {ratings:?}"
        );
        assert!(
            !head.white.is_empty() && !head.black.is_empty(),
            "game {index} has no players"
        );
    }
}

#[test]
fn what_is_not_there_is_an_error_or_nothing() {
    let mut host = host();
    // A kind of chess without games has none; it is no error.
    assert_eq!(library(&mut host, "makruk").unwrap(), Vec::new());
    assert!(library(&mut host, "fog").unwrap_err().contains("hides"));
    assert!(
        library(&mut host, "../puzzles")
            .unwrap_err()
            .contains("unknown variant")
    );
    assert!(game(&mut host, "makruk", 0).unwrap_err().contains("no game 0"));
    // A game can be opened before the list was asked for.
    assert!(game(&mut host, "xiangqi", 0).is_ok());
    assert!(game(&mut host, "xiangqi", u32::MAX).unwrap_err().contains("no game"));
}
