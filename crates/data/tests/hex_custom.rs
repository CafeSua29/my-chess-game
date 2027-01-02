//! Roadmap 33: the custom army on a hexagonal board draws hexagonal fairy pieces (family
//! `hex_fairy`) in place of the hex queen, rooks, bishops and knights; the king and the pawns stay.
//! Roadmap 35: every other army draws pieces made for hexagons too, and a game for two may be won by
//! checkmate there.

use std::path::Path;

use chess_core::{Choices, Color, GameState, Outcome, Rng, Variant, ViewCell, WinCondition, view_for};
use chess_data::Catalog;

const HEXAGONS: [&str; 5] = ["hex-11", "hex-15", "hex-11-3", "hex-13-5", "hex-13-6"];

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// Every piece on the board: square, owner, piece id.
fn army(variant: &Variant) -> Vec<(chess_core::Square, Color, String)> {
    variant
        .initial_board()
        .pieces()
        .map(|(square, piece)| (square, piece.color, variant.kind(piece.kind).id.clone()))
        .collect()
}

#[test]
fn the_custom_army_swaps_every_piece_but_the_king_and_the_pawns() {
    let catalog = catalog();
    let value = |id: &str| {
        catalog
            .pieces()
            .iter()
            .find(|piece| piece.id == id)
            .unwrap_or_else(|| panic!("no piece '{id}'"))
            .value
    };
    let mut drawn: Vec<String> = Vec::new();
    for board in HEXAGONS {
        for seed in 0..10 {
            let classic = catalog.compose("classic", board, seed).expect("classic");
            let custom = catalog.compose("custom", board, seed).expect("custom on a hexagon");
            let (before, after) = (army(&classic), army(&custom));
            assert_eq!(before.len(), after.len(), "{board}, seed {seed}");
            // Swap by kind: the same kind takes the same piece everywhere, for every player.
            let mut swaps: Vec<(String, String)> = Vec::new();
            for ((square, color, old), (at, owner, new)) in before.iter().zip(&after) {
                assert_eq!((square, color), (at, owner), "{board}, seed {seed}");
                if old == "hex_king" || old == "hex_pawn" {
                    assert_eq!(old, new, "{board}, seed {seed}: {old} stays");
                    continue;
                }
                let piece = catalog.pieces().iter().find(|piece| &piece.id == new).expect("a piece");
                assert_eq!(piece.family, "hex_fairy", "{board}, seed {seed}: {new} for {old}");
                let (was, now) = (value(old), value(new));
                assert!(
                    now >= was * 3 / 5 && now <= was * 3 / 2,
                    "{new} ({now}) for {old} ({was})"
                );
                match swaps.iter().find(|(kind, _)| kind == old) {
                    Some((_, chosen)) => assert_eq!(chosen, new, "{board}, seed {seed}: one swap per kind"),
                    None => swaps.push((old.clone(), new.clone())),
                }
                if !drawn.contains(new) {
                    drawn.push(new.clone());
                }
            }
            // Two kinds never become the same piece.
            let mut chosen: Vec<&String> = swaps.iter().map(|(_, new)| new).collect();
            chosen.sort();
            chosen.dedup();
            assert_eq!(chosen.len(), swaps.len(), "{board}, seed {seed}: {swaps:?}");
        }
    }
    assert!(drawn.len() >= 8, "only {drawn:?} drawn");
}

#[test]
fn random_games_of_custom_pieces_on_hexagons_play_on() {
    let catalog = catalog();
    let mut rng = Rng::new(3333);
    for (round, board) in HEXAGONS.iter().cycle().take(12).enumerate() {
        let mode = if round % 3 == 2 { "custom+fog" } else { "custom" };
        let variant = catalog.compose(mode, board, rng.next_u64() >> 12).expect("composes");
        let mut state = GameState::new(&variant);
        for _ in 0..80 {
            let moves = state.legal_moves(&variant);
            if state.outcome.is_some() || moves.is_empty() {
                break;
            }
            let mv = moves[rng.index(moves.len())].clone();
            state
                .apply(&variant, &mv)
                .unwrap_or_else(|error| panic!("{mode} on {board}: {mv:?}: {error}"));
        }
    }
}

#[test]
fn every_army_goes_on_a_hexagon_with_pieces_made_for_it() {
    let catalog = catalog();
    let infos = catalog.mode_infos();
    let on = |id: &str, board: &str| {
        infos
            .iter()
            .find(|info| info.id == id)
            .unwrap_or_else(|| panic!("no mode '{id}'"))
            .boards
            .iter()
            .any(|other| other == board)
    };
    for board in HEXAGONS {
        // The drawn front rank since roadmap 36 (deep_armies.rs).
        for mode in ["custom", "arcane", "legion", "eastern", "uneven", "atomic", "front"] {
            assert!(on(mode, board), "{mode} on {board}");
        }
        for mode in ["shuffle", "river", "ranks5"] {
            assert!(!on(mode, board), "{mode} on {board}");
        }
        for mode in ["drops", "giveaway", "checks", "circe"] {
            let for_two = ["hex-11", "hex-15"].contains(&board);
            assert_eq!(on(mode, board), for_two, "{mode} on {board}: for two only");
        }
    }
    let family = |id: &str| {
        let piece = catalog.pieces().iter().find(|piece| piece.id == id).expect("a piece");
        piece.family.clone()
    };
    for (mode, families) in [
        ("arcane", vec!["hex_arcane"]),
        ("legion", vec!["hex_legion"]),
        ("eastern", vec!["hex_eastern"]),
        ("arcane+fog", vec!["hex_arcane"]),
        ("classic+legion", vec!["hex", "hex_legion"]),
        ("custom+arcane+eastern", vec!["hex_fairy", "hex_arcane", "hex_eastern"]),
        ("legion+uneven", vec!["hex_legion"]),
    ] {
        let mut drawn: Vec<String> = Vec::new();
        let mut differ = 0;
        for board in HEXAGONS {
            for seed in 0..12 {
                let variant = catalog.compose(mode, board, seed).expect("the army goes");
                for (_, _, id) in army(&variant) {
                    if id == "hex_king" || id == "hex_pawn" {
                        continue;
                    }
                    assert!(
                        families.contains(&family(&id).as_str()),
                        "{mode} on {board}, seed {seed}: {id}"
                    );
                    if !drawn.contains(&id) {
                        drawn.push(id);
                    }
                }
                let kinds = |color: Color| {
                    let mut own: Vec<String> = army(&variant)
                        .into_iter()
                        .filter(|(_, owner, _)| *owner == color)
                        .map(|(_, _, id)| id)
                        .collect();
                    own.sort();
                    own
                };
                differ += u32::from(kinds(Color::White) != kinds(Color::Black));
            }
        }
        assert!(drawn.len() >= 6, "{mode}: only {drawn:?}");
        assert_eq!(
            differ > 0,
            mode.contains("uneven"),
            "{mode}: {differ} games of two armies"
        );
    }
    // Nothing changes for the classic army.
    let a = catalog.compose("classic", "hex-11", 5).expect("classic");
    assert!(army(&a).iter().all(|(_, _, id)| family(id) == "hex"));
    // The pieces of hexagons stay there.
    for board in ["square-8", "kingdoms"] {
        let muster = catalog.muster("custom", board, 100).expect("an army");
        assert!(
            muster.pool.iter().all(|piece| !piece.family.starts_with("hex")),
            "{board}"
        );
    }
}

/// Every move offered is made, and nobody sees a hidden piece they have not found.
#[test]
fn random_games_with_every_army_and_rule_play_on_a_hexagon() {
    let catalog = catalog();
    let mut rng = Rng::new(35);
    let (mut kept, mut mates) = (0, 0);
    for (round, mode) in [
        "arcane",
        "legion",
        "eastern",
        "arcane+fog",
        "legion+fog+ambush",
        "eastern+ambush+forest",
        "classic+custom+legion+atomic",
        "arcane+legion+eastern+uneven+fog+objects",
        "classic+atomic",
        "custom+drops",
        "eastern+drops",
        "classic+giveaway",
        "classic+checks",
        "custom+circe",
        "legion+double",
        "classic+progressive",
    ]
    .into_iter()
    .enumerate()
    {
        for board in HEXAGONS {
            let Ok(variant) = catalog.compose(mode, board, rng.next_u64() >> 12) else {
                assert_ne!(board, "hex-11", "{mode} goes on the board for two");
                continue;
            };
            let mut state = GameState::new(&variant);
            for _ in 0..(if round % 2 == 0 { 120 } else { 80 }) {
                let moves = state.legal_moves(&variant);
                if state.outcome.is_some() || moves.is_empty() {
                    break;
                }
                for &viewer in variant.players() {
                    let view = view_for(&variant, &state, viewer);
                    for (square, piece) in state.board.pieces().filter(|(_, piece)| piece.hidden) {
                        let found = state.board.pieces().any(|(other, mine)| {
                            mine.color == viewer && variant.apart(other, square) <= variant.kind(mine.kind).detect
                        });
                        if piece.color != viewer && !found {
                            kept += 1;
                            assert!(
                                !matches!(view.cells[state.board.index(square)], ViewCell::Piece { .. }),
                                "{mode} on {board}: {viewer} sees the hidden piece on {square}"
                            );
                        }
                    }
                }
                let mv = moves[rng.index(moves.len())].clone();
                state
                    .apply(&variant, &mv)
                    .unwrap_or_else(|error| panic!("{mode} on {board}: {mv}: {error}"));
            }
            mates += u32::from(matches!(state.outcome, Some(Outcome::Win { .. })));
        }
    }
    assert!(kept > 100, "pieces hid {kept} times");
    assert!(mates > 0, "somebody wins");
}

/// Roadmap 35: a game for two on a hexagon is won as its mode says; one saved before that by taking
/// the king.
#[test]
fn hexagonal_chess_for_two_is_won_by_checkmate() {
    let catalog = catalog();
    let win = |mode: &str, board: &str, old: bool| {
        let choices = Choices {
            legacy_rules: old,
            ..Choices::default()
        };
        catalog
            .compose_with(mode, board, 3, &choices)
            .expect("the mode goes")
            .win
    };
    for mode in ["classic", "custom", "eastern", "terrain", "checks", "drops", "ambush"] {
        assert_eq!(win(mode, "hex-11", false), WinCondition::Checkmate, "{mode}");
    }
    for mode in ["fog", "arcane"] {
        assert_eq!(win(mode, "hex-11", false), WinCondition::CaptureRoyal, "{mode}");
    }
    assert_eq!(win("classic", "hex-11", true), WinCondition::CaptureRoyal);
    assert_eq!(win("classic", "hex-11-3", false), WinCondition::CaptureRoyal);
}
