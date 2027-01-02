//! Roadmap 56: races and classes on hexagons, on the board of Cờ Tam Quốc and on that of Cờ Tư Lệnh,
//! where they have tiers of their own.

use chess_core::{
    Choices, Color, GameState, Ground, KindId, Outcome, Piece, Rng, Sources, Square, Variant, VariantDef, ViewCell,
    WinReason, add_synergy_to, base_id, compose_with, view_for,
};
use chess_data::Catalog;

/// The boards with a ground of their own.
const BOARDS: [(&str, Ground); 4] = [
    ("hex-11", Ground::Hexagon),
    ("hex-11-3", Ground::Hexagon),
    ("kingdoms", Ground::Kingdoms),
    ("commander", Ground::Commander),
];

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

fn composed(catalog: &Catalog, mode: &str, board: &str, seed: u64) -> VariantDef {
    let mode = catalog.mode(mode).expect("a shipped mode");
    let board = catalog.board(board).expect("a shipped board");
    compose_with(&mode, board, &catalog.sources(), seed, &Choices::default()).expect("composes")
}

fn play_on(variant: &Variant, seed: u64, most: usize, mut look: impl FnMut(&GameState)) -> GameState {
    let mut rng = Rng::new(seed);
    let mut state = GameState::dealt(variant, seed);
    for _ in 0..most {
        if state.outcome.is_some() {
            break;
        }
        look(&state);
        let moves = state.legal_moves(variant);
        let choice = moves[rng.index(moves.len())].clone();
        state.apply(variant, &choice).expect("generated moves are legal");
    }
    state
}

#[test]
fn every_game_is_told_the_tiers_of_its_board() {
    let catalog = catalog();
    for (board, ground) in BOARDS {
        for mode in ["classic+synergy", "custom+synergy"] {
            let variant = catalog.compose(mode, board, 2).expect("the rule goes on this board");
            let synergy = variant.info().synergy.expect("traits count here");
            assert!(
                synergy.armies[0].iter().any(|count| count.reached > 0),
                "{mode} on {board} reaches nothing"
            );
            assert_eq!(synergy.armies.len(), variant.players().len());
            assert!(
                synergy.armies.iter().all(|army| *army == synergy.armies[0]),
                "{mode} on {board}: everybody starts with the same pieces"
            );
            for told in &synergy.traits {
                let def = catalog.traits().iter().find(|def| def.id == told.id).unwrap();
                assert_eq!(*told, def.info_on(ground), "{mode} on {board}");
                assert!(
                    told.elsewhere.is_empty(),
                    "the tiers of other boards are for the library"
                );
            }
        }
    }
}

/// Everybody's army is counted by itself, also where one setup stands for all of them.
#[test]
fn a_bonus_for_one_player_changes_no_other_army() {
    let catalog = catalog();
    for board in BOARDS
        .map(|(board, _)| board)
        .into_iter()
        .chain(["square-8", "round-18"])
    {
        let plain = composed(&catalog, "custom", board, 2);
        let players = usize::from(plain.players.unwrap_or(2));
        for favoured in 0..players {
            let mut def = plain.clone();
            def.win = "capture_royal".to_string();
            add_synergy_to(&mut def, &catalog.sources(), |player| player == favoured).expect("traits count here");
            let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("builds");
            let mut changed = vec![0; players];
            for (_, piece) in GameState::new(&variant).board.pieces() {
                let player = variant.players().iter().position(|color| *color == piece.color);
                changed[player.unwrap()] +=
                    usize::from(variant.kind(piece.kind).source_id() != variant.kind(piece.kind).id);
            }
            for (player, &count) in changed.iter().enumerate() {
                assert_eq!(
                    count > 0,
                    player == favoured,
                    "{board}, bonuses for {favoured}: {changed:?}"
                );
            }
        }
    }
}

/// What a side is told follows from what it sees, with the bonuses of these boards as well: the
/// enemy pieces out of its sight change places, and the view stays the same.
#[test]
fn the_view_under_fog_says_nothing_of_what_is_out_of_sight() {
    let catalog = catalog();
    for (board, _) in BOARDS {
        let variant = catalog.compose("custom+fog+synergy", board, 4).expect("composes");
        let mut swapped = 0;
        for seed in 0..3 {
            play_on(&variant, seed, 40, |state| {
                for &color in variant.players() {
                    let view = view_for(&variant, state, color);
                    let fogged = |square: Square| {
                        let at = usize::from(square.rank) * usize::from(variant.width) + usize::from(square.file);
                        matches!(view.cells[at], ViewCell::Fog)
                    };
                    let hidden: Vec<_> = state
                        .board
                        .pieces()
                        .filter(|(square, piece)| {
                            piece.color != color && !variant.kind(piece.kind).royal && fogged(*square)
                        })
                        .collect();
                    // Two different ones of the same army that stand on the same tiles, each on the
                    // other's square.
                    let pair = hidden.iter().enumerate().find_map(|(at, (from, one))| {
                        let other = hidden[at + 1..].iter().find(|(_, other)| {
                            other.color == one.color
                                && other.kind != one.kind
                                && variant.kind(other.kind).tags == variant.kind(one.kind).tags
                        })?;
                        Some((*from, *one, other.0, other.1))
                    });
                    let Some((from, one, to, other)) = pair else { continue };
                    let mut changed = state.clone();
                    changed.board.set(from, Some(other));
                    changed.board.set(to, Some(one));
                    let told = view_for(&variant, &changed, color);
                    assert_eq!(told.cells, view.cells, "{board}, seed {seed}");
                    assert_eq!(told.legal_moves, view.legal_moves, "{board}, seed {seed}");
                    swapped += 1;
                }
            });
        }
        assert!(swapped > 30, "{board}: only {swapped} looks");
    }
}

/// On the board of Cờ Tư Lệnh a side still loses with its last ship, whatever its ships were made
/// into, and guests a tier changed still fight as guests.
#[test]
fn the_rules_of_commander_chess_know_the_troops_that_were_changed() {
    let catalog = catalog();
    let plain = composed(&catalog, "classic", "commander", 1);
    let def = composed(&catalog, "classic+synergy", "commander", 1);
    assert!(!def.made.is_empty(), "the ordinary army reaches a tier");
    for (group, old) in def.losses.iter().zip(&plain.losses) {
        for id in &def.pieces {
            assert_eq!(
                group.pieces.contains(id),
                old.pieces.iter().any(|piece| piece == base_id(id)),
                "{id}"
            );
        }
    }
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("builds");
    let left = |state: &GameState, color: Color, group: &[String]| {
        let own = |id: &str| group.iter().any(|piece| piece == id);
        state
            .board
            .pieces()
            .any(|(_, piece)| piece.color == color && own(&variant.kind(piece.kind).id))
    };
    let mut lost = 0;
    for seed in 0..12 {
        let state = play_on(&variant, seed, 400, |state| {
            for color in [Color::White, Color::Black] {
                assert!(
                    left(state, color, &def.losses[0].pieces),
                    "seed {seed}: a fleet is gone"
                );
            }
        });
        if let Some(Outcome::Win { reason, .. }) = state.outcome {
            lost += u32::from(reason == WinReason::GroupLost);
        }
    }
    assert!(lost > 0, "no side ever lost its last ship or plane");

    let mixed = composed(&catalog, "legion+synergy", "commander", 1);
    let guests = mixed.made.iter().filter(|made| mixed.enlisted.contains(&made.piece.id));
    assert!(
        guests.count() > 0,
        "a guest of a race that counts is changed and enlisted"
    );
}

/// Hero and soldier are the same piece to the player: a bonus does not go away with a promotion.
#[test]
fn a_hero_keeps_the_bonus_of_its_soldier() {
    let catalog = catalog();
    let def = composed(&catalog, "classic+synergy", "commander", 1);
    let find = |id: &str| def.made.iter().find(|made| made.piece.id == id);
    let mut heroes = 0;
    for soldier in def.made.iter().filter(|made| !made.piece.hero.is_empty()) {
        let source = |id: &str| catalog.pieces().iter().find(|piece| piece.id == id).unwrap();
        let gained = soldier.piece.moves.len() - source(&soldier.of).moves.len();
        let hero = find(&soldier.piece.hero).unwrap_or_else(|| panic!("{} loses its bonus", soldier.of));
        assert!(
            gained > 0 && hero.piece.moves.len() > source(&hero.of).moves.len(),
            "{}",
            soldier.of
        );
        heroes += 1;
    }
    assert!(heroes > 0);
}

/// Cannons, anti-aircraft guns and rockets cross the river at the fords only: no tier takes them
/// over it anywhere else.
#[test]
fn no_tier_takes_heavy_arms_over_the_river() {
    let catalog = catalog();
    // Every way of the piece from the ranks before the river to those behind it, on an empty board.
    let crossings = |variant: &Variant, id: &str| -> Vec<(Square, Square)> {
        let kind = variant.kinds().iter().position(|piece| piece.source_id() == id);
        let kind = KindId(u16::try_from(kind.expect("a piece of the game")).unwrap());
        let mut empty = GameState::dealt(variant, 0);
        let fighters: Vec<(Square, Piece)> = empty.board.pieces().collect();
        for (square, _) in fighters.iter().filter(|(_, piece)| !variant.kind(piece.kind).royal) {
            empty.board.set(*square, None);
        }
        let mut ways = Vec::new();
        for (file, rank) in (0..9).flat_map(|file| (3..6).map(move |rank| (file, rank))) {
            let from = Square::new(file, rank);
            let mut state = empty.clone();
            let heavy = Piece { kind, ..fighters[0].1 };
            state.board.set(
                from,
                Some(Piece {
                    color: Color::White,
                    ..heavy
                }),
            );
            let over = |mv: &chess_core::Move| mv.from == from && mv.to.rank >= 6;
            ways.extend(
                state
                    .legal_moves(variant)
                    .iter()
                    .filter(|mv| over(mv))
                    .map(|mv| (mv.from, mv.to)),
            );
        }
        ways.sort_unstable();
        ways.dedup();
        ways
    };
    let plain = catalog.compose("classic", "commander", 1).expect("composes");
    let changed = catalog.compose("classic+synergy", "commander", 1).expect("composes");
    for id in ["artillery", "anti_air", "missile"] {
        let usual = crossings(&plain, id);
        assert!(!usual.is_empty(), "the {id} crosses at a ford");
        assert_eq!(crossings(&changed, id), usual, "{id}");
    }
}

/// What a tier teaches the troops can be played: a tank of seven Constructs shoots four squares
/// away, over what stands between, and stays where it is when it cannot go there.
#[test]
fn troops_fight_with_what_their_tiers_taught_them() {
    let catalog = catalog();
    let mut construct = catalog
        .traits()
        .iter()
        .find(|def| def.id == "construct")
        .unwrap()
        .clone();
    construct.commander = construct.commander.split_off(1);
    construct.commander[0].count = 1;
    let traits = [construct];
    let sources = Sources {
        traits: &traits,
        ..catalog.sources()
    };
    let mut def = composed(&catalog, "classic", "commander", 1);
    def.win = "capture_royal".to_string();
    add_synergy_to(&mut def, &sources, |player| player == 0).expect("traits count here");
    let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("builds");
    let mut state = GameState::new(&variant);
    let find = |id: &str, color: Color| {
        let own = |piece: &Piece| piece.color == color && variant.kind(piece.kind).source_id() == id;
        state.board.pieces().find(|(_, piece)| own(piece)).unwrap().1
    };
    let (tank, target) = (find("tank", Color::White), find("infantry", Color::Black));
    let ship = find("navy", Color::Black);
    let fighters: Vec<(Square, Piece)> = state.board.pieces().collect();
    for (square, _) in fighters.iter().filter(|(_, piece)| !variant.kind(piece.kind).royal) {
        state.board.set(*square, None);
    }
    let at = |text: &str| Square::parse(text).unwrap();
    state.board.set(at("e5"), Some(tank));
    state.board.set(at("e9"), Some(target));
    state.board.set(at("f5"), Some(target));
    state.board.set(at("e7"), Some(target));
    let hits = |state: &GameState| -> Vec<String> {
        let moves = state.legal_moves(&variant);
        let mut hits: Vec<String> = moves
            .iter()
            .filter(|mv| mv.from == at("e5"))
            .map(ToString::to_string)
            .collect();
        hits.sort();
        hits
    };
    assert!(hits(&state).contains(&"e5e9".to_string()), "{:?}", hits(&state));
    state.board.set(at("e5"), None);
    state.board.set(at("g5"), Some(tank));
    state.board.set(at("k5"), Some(ship));
    let shot = state
        .legal_moves(&variant)
        .into_iter()
        .find(|mv| mv.from == at("g5") && mv.to == at("k5"));
    assert!(shot.expect("the ship is hit").is_fire(), "a tank does not go to sea");
}
