//! Roadmaps 52 and 56: the shipped races and classes, on the shipped boards.

use chess_core::{Choices, Color, GameState, Ground, PieceDef, Rng, TierDef, TraitAxis, Variant, piece_cost, view_for};
use chess_data::Catalog;

/// The least a piece costs that can carry an army.
const MAIN_PIECE: u32 = 700;

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

fn members<'a>(catalog: &'a Catalog, id: &str) -> Vec<&'a PieceDef> {
    let of = |piece: &&PieceDef| piece.traits.iter().any(|own| own == id);
    catalog.pieces().iter().filter(of).collect()
}

fn random_game(variant: &Variant, seed: u64, most: usize) -> GameState {
    let mut rng = Rng::new(seed);
    let mut state = GameState::dealt(variant, seed);
    for _ in 0..most {
        if state.outcome.is_some() {
            break;
        }
        let moves = state.legal_moves(variant);
        let choice = moves[rng.index(moves.len())].clone();
        state.apply(variant, &choice).expect("generated moves are legal");
    }
    state
}

/// The pieces of the race or class `id` a player may have on `ground`, the royal ones aside.
fn fighters<'a>(catalog: &'a Catalog, ground: Ground, id: &str) -> Vec<&'a PieceDef> {
    members(catalog, id)
        .into_iter()
        .filter(|piece| !piece.royal && ground.has(piece))
        .collect()
}

#[test]
fn every_tier_can_be_reached_and_every_race_has_a_piece_to_carry_it() {
    let catalog = catalog();
    let races = catalog
        .traits()
        .iter()
        .filter(|def| def.axis == TraitAxis::Race)
        .count();
    assert_eq!((races, catalog.traits().len()), (10, 18));
    for ground in Ground::ALL {
        for def in catalog.traits() {
            let fighters = fighters(&catalog, ground, &def.id);
            let Some(last) = def.tiers_on(ground).last() else {
                assert!(fighters.is_empty(), "{} has pieces and no tiers on {ground:?}", def.id);
                continue;
            };
            assert!(
                fighters.len() >= usize::from(last.count),
                "{} on {ground:?}: {} pieces",
                def.id,
                fighters.len()
            );
            // The other boards take only some of the pieces, and may leave a race the light ones.
            if def.axis == TraitAxis::Race && ground == Ground::Square {
                assert!(
                    fighters.iter().any(|piece| piece_cost(piece) >= MAIN_PIECE),
                    "{} has nobody to carry it",
                    def.id
                );
            }
        }
    }
}

/// Every tier changes most of the pieces it is for: a bonus nobody can take would be a promise that
/// is not kept.
#[test]
fn every_tier_changes_the_pieces_it_is_for() {
    let catalog = catalog();
    let find = |id: &str| catalog.pieces().iter().find(|piece| piece.id == id);
    let changes = |ground: Ground, tiers: &[TierDef], piece: &PieceDef| {
        let (last, earlier) = tiers.split_last().expect("a tier");
        let mut before = piece.clone();
        for tier in earlier.iter().filter(|tier| tier.suits(piece)) {
            before = tier.boon.given_to(&before, ground, find);
        }
        let learned = |boon: &chess_core::Boon| boon.after_capture.is_some() || !boon.revives_as.is_empty();
        let mut after = last.boon.given_to(&before, ground, find);
        after.value = before.value;
        after.cost = before.cost;
        after != before || learned(&last.boon)
    };
    let mut wrong = Vec::new();
    for ground in Ground::ALL {
        for def in catalog.traits() {
            let tiers = def.tiers_on(ground);
            for (at, tier) in tiers.iter().enumerate() {
                let army = tier.to == chess_core::Recipients::Army;
                let due: Vec<&PieceDef> = catalog
                    .pieces()
                    .iter()
                    .filter(|piece| {
                        !piece.traits.is_empty()
                            && !piece.royal
                            && ground.has(piece)
                            && (army || piece.traits.contains(&def.id))
                            && tier.suits(piece)
                    })
                    .collect();
                let changed = due.iter().filter(|piece| changes(ground, &tiers[..=at], piece)).count();
                if due.is_empty() || changed * 10 < due.len() * 6 {
                    wrong.push(format!(
                        "{} at {} on {ground:?}: {changed} of {}",
                        def.id,
                        tier.count,
                        due.len()
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "tiers that change too few pieces:\n{}",
        wrong.join("\n")
    );
}

/// A hero is the soldier it was, so it counts like one.
#[test]
fn a_hero_is_of_the_race_and_class_of_its_soldier() {
    let catalog = catalog();
    let mut heroes = 0;
    for soldier in catalog.pieces().iter().filter(|piece| !piece.hero.is_empty()) {
        let hero = catalog.pieces().iter().find(|piece| piece.id == soldier.hero);
        assert_eq!(hero.expect("a shipped piece").traits, soldier.traits, "{}", soldier.id);
        heroes += 1;
    }
    assert_eq!(heroes, 10);
}

#[test]
fn both_players_of_an_ordinary_game_start_with_the_same_bonuses() {
    let catalog = catalog();
    let variant = catalog.compose("classic+synergy", "square-8", 3).expect("composes");
    let synergy = variant.info().synergy.expect("traits count here");
    assert_eq!(synergy.armies.len(), 2);
    assert_eq!(synergy.armies[0], synergy.armies[1]);
    assert!(synergy.armies[0].iter().any(|count| count.reached > 0));
    // A seed always gives the same game.
    let again = catalog.compose("classic+synergy", "square-8", 3).expect("composes");
    assert_eq!(again.info(), variant.info());
}

/// Every board that takes the rule, with each army and much else at once: the game is played on, and
/// what a bot is given of it can be rebuilt from the view.
#[test]
fn the_rule_goes_with_every_army_on_every_board_it_is_offered_on() {
    let catalog = catalog();
    let infos = catalog.mode_infos();
    let mut played = 0;
    for board in catalog.boards() {
        for army in ["classic", "custom", "arcane", "legion", "eastern"] {
            for rules in [
                "synergy",
                "fog+ambush+terrain+objects+synergy",
                "shuffle+uneven+synergy",
            ] {
                let id = format!("{army}+{rules}");
                let offered = |part: &str| {
                    let info = infos.iter().find(|info| info.id == part).expect("a shipped mode");
                    info.boards.contains(&board.id)
                };
                if catalog.check_offered(&id).is_err() || !id.split('+').all(offered) {
                    continue;
                }
                for seed in 0..2 {
                    let variant = catalog
                        .compose(&id, &board.id, seed)
                        .unwrap_or_else(|error| panic!("{id} on {}, seed {seed}: {error}", board.id));
                    let synergy = variant.info().synergy.expect("traits count here");
                    assert_eq!(synergy.armies.len(), variant.players().len());
                    let state = random_game(&variant, seed, 80);
                    let view = view_for(&variant, &state, Color::White);
                    assert_eq!(
                        view.cells.len(),
                        usize::from(variant.width) * usize::from(variant.height)
                    );
                    played += 1;
                }
            }
        }
    }
    assert!(played > 100, "only {played} games");
}

/// Deep armies that differ, each piece with bonuses of its own, need the most letters: one for every
/// kind of piece of the game.
#[test]
fn the_largest_armies_have_letters_enough() {
    let catalog = catalog();
    let infos = catalog.mode_infos();
    let mut most = 0;
    for board in catalog.boards() {
        for rules in ["uneven+ranks7+front+synergy", "uneven+front+synergy"] {
            let id = format!("custom+arcane+legion+eastern+{rules}");
            let offered = |part: &str| {
                let info = infos.iter().find(|info| info.id == part).expect("a shipped mode");
                info.boards.contains(&board.id)
            };
            if !id.split('+').all(offered) {
                continue;
            }
            for seed in 0..4 {
                let variant = catalog
                    .compose(&id, &board.id, seed)
                    .unwrap_or_else(|error| panic!("{id} on {}, seed {seed}: {error}", board.id));
                most = most.max(variant.kinds().len());
            }
        }
    }
    println!("{most} kinds at most");
    assert!((60..150).contains(&most), "{most} kinds of pieces at most");
}

#[test]
fn a_set_army_reaches_what_it_was_picked_for() {
    let catalog = catalog();
    let army = |row: &[(&str, &str)]| -> Vec<chess_core::ArmySlot> {
        row.iter()
            .map(|(square, piece)| chess_core::ArmySlot {
                square: chess_core::Square::parse(square).unwrap(),
                piece: (*piece).to_string(),
            })
            .collect()
    };
    let choices = Choices {
        armies: vec![
            army(&[
                ("e1", "king"),
                ("a1", "vampire"),
                ("b1", "wraith"),
                ("c1", "reaver"),
                ("d1", "banshee"),
                ("a2", "pawn"),
            ]),
            army(&[("e1", "king"), ("a1", "rook"), ("a2", "pawn")]),
        ],
        ..Choices::default()
    };
    let variant = catalog
        .compose_with("custom+synergy", "square-8", 1, &choices)
        .expect("composes");
    let synergy = variant.info().synergy.unwrap();
    let undead = synergy.armies[0].iter().find(|count| count.id == "undead").unwrap();
    assert_eq!((undead.pieces.len(), undead.reached), (4, 2));
    assert!(synergy.armies[1].iter().all(|count| count.id != "undead"));
}

/// A copy of the shipped data with one file changed, in a directory of its own.
fn changed(name: &str, file: &str, change: impl Fn(&str) -> String) -> Result<Catalog, String> {
    let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let to = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("synergy-{name}"));
    let _ = std::fs::remove_dir_all(&to);
    for part in ["pieces", "tiles", "traits", "variants"] {
        std::fs::create_dir_all(to.join(part)).unwrap();
        for entry in std::fs::read_dir(from.join(part)).unwrap() {
            let entry = entry.unwrap();
            if part != "variants" || entry.file_name() == "standard.toml" {
                std::fs::copy(entry.path(), to.join(part).join(entry.file_name())).unwrap();
            }
        }
    }
    let path = to.join(file);
    let text = std::fs::read_to_string(&path).unwrap();
    let new = change(&text);
    assert_ne!(new, text, "the file is changed");
    std::fs::write(&path, new).unwrap();
    Catalog::load(&to).map_err(|error| error.to_string())
}

#[test]
fn every_piece_has_one_race_and_one_class() {
    let refuse = |name: &str, file: &str, from: &str, to: &str, word: &str| {
        let error = changed(name, file, |text| text.replace(from, to)).expect_err("refused");
        assert!(error.contains(word) && error.contains("toml"), "{error}");
    };
    let own = r#"traits = ["human", "rider"]"#;
    refuse("one", "pieces/knight.toml", own, r#"traits = ["human"]"#, "one of each");
    refuse(
        "order",
        "pieces/knight.toml",
        own,
        r#"traits = ["rider", "human"]"#,
        "one of each",
    );
    refuse(
        "typo",
        "pieces/knight.toml",
        own,
        r#"traits = ["humans", "rider"]"#,
        "humans",
    );
    refuse("none", "pieces/knight.toml", own, "", "one of each");
    refuse(
        "banqi",
        "pieces/banqi_horse.toml",
        "\nvalue",
        "\ntraits = [\"human\", \"soldier\"]\nvalue",
        "do not count",
    );
    let hexagonal = r#"traits = ["human", "soldier"]"#;
    refuse("bare", "pieces/hex_pawn.toml", hexagonal, "", "one of each");
    refuse(
        "nowhere",
        "pieces/hex_pawn.toml",
        hexagonal,
        r#"traits = ["fae", "soldier"]"#,
        "[[hexagon]]",
    );
    refuse(
        "stranger",
        "traits/leader.toml",
        r#"grants = "hex_ferz""#,
        r#"grants = "ferz""#,
        "does not stand on this board",
    );
    refuse(
        "stem",
        "traits/beast.toml",
        r#"id = "beast""#,
        r#"id = "beasts""#,
        "beasts",
    );
    refuse(
        "field",
        "traits/beast.toml",
        "[tiers.boon]",
        "[tiers.boon]\nspeed = 2",
        "speed",
    );
}
