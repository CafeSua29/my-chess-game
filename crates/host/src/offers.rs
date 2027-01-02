//! Which games of the menu an engine plays (roadmap 50). A game that is composed of an army, rules and a
//! board is no variant of the catalog, so the list of those does not name it: the window asks by the id
//! the composed game gets.

use chess_core::{ModeLayer, Variant};
use chess_data::{Catalog, side_by_side};

/// The army a game has unless its players choose another; the only one that is the same with every seed.
const ARMY: &str = "classic";

/// The ids of the games of the classic army that `plays`, on every board and with every set of rules
/// that are offered together. Only rules that draw nothing from the seed but the order of the back rank
/// count: with others the engine knows the pieces of one game and not those of the next. A set of rules
/// is only looked at when the engine plays the game without the last of them, so that few are composed.
pub fn composed_games(catalog: &Catalog, plays: impl Fn(&Variant) -> bool + Sync) -> Vec<String> {
    let rules: Vec<&str> = catalog
        .modes()
        .iter()
        .filter(|mode| mode.layer == ModeLayer::Rule && !mode.draws_pieces())
        .map(|mode| mode.id.as_str())
        .collect();
    let mut games: Vec<String> = side_by_side(catalog.boards(), |board| {
        let game = |mode: &str| -> Option<String> {
            catalog.check_offered(mode).ok()?;
            let variant = catalog.compose(mode, &board.id, 0).ok()?;
            plays(&variant).then_some(variant.id)
        };
        games_on(&rules, game)
    })
    .into_iter()
    .flatten()
    .collect();
    games.sort();
    games.dedup();
    games
}

/// The games of one board; `game` gives the id of the one with these parts when it is played.
fn games_on(rules: &[&str], game: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let Some(plain) = game(ARMY) else {
        return Vec::new();
    };
    let mut games = vec![plain];
    let mut known: Vec<&str> = Vec::new();
    let mut open: Vec<(usize, String)> = Vec::new();
    for rule in rules {
        let mode = format!("{ARMY}+{rule}");
        if let Some(id) = game(&mode) {
            games.push(id);
            open.push((known.len(), mode));
            known.push(rule);
        }
    }
    while let Some((last, mode)) = open.pop() {
        for (next, rule) in known.iter().enumerate().skip(last + 1) {
            let mode = format!("{mode}+{rule}");
            if let Some(id) = game(&mode) {
                games.push(id);
                open.push((next, mode));
            }
        }
    }
    games
}
