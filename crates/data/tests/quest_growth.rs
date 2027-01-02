//! Roadmap 63: what a run grows with beside its units, against the real catalog: the tonics drunk
//! on the way, the relics and the gear that give a boon, and the marks units bear. What roadmap 67
//! added to them is in `quest_medals.rs`.

use chess_core::{Boon, Color};
use chess_data::Catalog;
use chess_quest::{
    Action, Composed, EventEffect, Fought, GearDef, Group, Loot, NodeKind, QuestData, RelicEffect, Report, Run, Stage,
    StageView, World, compose, fielded, fielded_id, ground_of, square_on,
};

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// A run of the tower at its first step, which carries `potions` and nothing else.
fn carrying(world: &World, potions: &[&str]) -> Run {
    let mut run = Run::begin(world, "tower", "guard", 7).expect("a run begins");
    run.potions = ids(potions);
    run
}

fn drink(world: &World, run: &mut Run, at: u32) -> Result<(), String> {
    run.act(world, &Action::Drink { potion: at })
}

#[test]
fn a_tonic_is_drunk_on_the_way_and_works_at_once() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = carrying(&world, &["spark", "healing_draught", "liquid_gold"]);
    run.lives = 1;
    let gold = run.gold;
    drink(&world, &mut run, 1).expect("the draught is drunk");
    assert_eq!((run.lives, &run.potions), (2, &ids(&["spark", "liquid_gold"])));
    drink(&world, &mut run, 1).expect("the gold is drunk");
    assert_eq!((run.gold, &run.potions), (gold + 40, &ids(&["spark"])));
    assert!(!run.notes.is_empty(), "the run says what happened");
    // What is used in a battle is not drunk, and there is nothing at a place nothing is carried at.
    for at in [0, 1] {
        let before = run.clone();
        assert!(drink(&world, &mut run, at).is_err());
        assert_eq!(run, before);
    }
}

#[test]
fn a_tonic_that_would_change_nothing_is_kept() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = carrying(&world, &["healing_draught", "field_dressing", "phoenix_tear"]);
    assert_eq!(run.lives, run.max_lives);
    for at in 0..3 {
        let before = run.clone();
        let error = drink(&world, &mut run, at).expect_err("nothing is missing");
        assert!(error.contains("would change nothing"), "{error}");
        assert_eq!(run, before);
    }
    // One thing it mends is enough.
    let soldier = run.roster.len() - 1;
    run.roster[soldier].wounded = true;
    drink(&world, &mut run, 2).expect("the tear heals the wounded");
    assert!(run.roster.iter().all(|unit| !unit.wounded));
    assert_eq!(run.lives, run.max_lives);
}

#[test]
fn a_recruiting_tonic_brings_a_unit_where_the_army_has_room() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = carrying(&world, &["recruiting_ale", "blood_pact"]);
    let (units, lives) = (run.roster.len(), run.lives);
    drink(&world, &mut run, 0).expect("the ale is drunk");
    assert_eq!(run.roster.len(), units + 1);
    let joined = run.roster.last().expect("a unit").clone();
    assert!(world.piece(&joined.piece).is_some_and(|piece| !piece.royal));
    assert!(
        run.roster
            .iter()
            .all(|unit| unit.id == joined.id || unit.slot != joined.slot),
        "it stands on a square of its own"
    );
    // The same seed brings the same unit.
    let mut again = carrying(&world, &["recruiting_ale", "blood_pact"]);
    drink(&world, &mut again, 0).expect("the ale is drunk");
    assert_eq!(again, run);

    // A full army: nothing is paid for a unit that cannot come.
    let mut full = run.clone();
    while full.roster.len() < full.cap(&world) {
        let mut spare = joined.clone();
        spare.id += 1000 + u32::try_from(full.roster.len()).expect("few units");
        spare.slot = (0..u8::MAX)
            .find(|slot| full.roster.iter().all(|unit| unit.slot != *slot))
            .expect("a free square");
        full.roster.push(spare);
    }
    let before = full.clone();
    let error = drink(&world, &mut full, 0).expect_err("the army is full");
    assert!(error.contains("full"), "{error}");
    assert_eq!(full, before);

    drink(&world, &mut run, 0).expect("the pact is drunk");
    assert_eq!((run.roster.len(), run.lives), (units + 2, lives - 1));
    assert!(run.potions.is_empty());
}

#[test]
fn a_tonic_is_not_taken_into_battle() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let tonics: Vec<&str> = world
        .data
        .potions
        .iter()
        .filter(|potion| potion.is_tonic())
        .map(|potion| potion.id.as_str())
        .collect();
    assert!(tonics.len() >= 8, "{} tonics", tonics.len());
    assert_eq!(world.codex().tonics, ids(&tonics));
    let mut run = carrying(&world, &tonics[..2]);
    run.potions.push("spark".to_string());
    let node = u32::from(run.reachable()[0]);
    run.act(&world, &Action::Go { node })
        .expect("the first step is a battle");
    let battle = run.battle().expect("a battle waits").clone();
    let composed = compose(&world, &run, &battle).expect("the battle");
    assert_eq!(composed.satchel, ids(&["spark"]));
    assert_eq!(composed.left, ids(&tonics[..2]));
    assert!(composed.variant.info().items.iter().all(|item| item.id == "spark"));
    // Before the fight it is still drunk; once the battle is fought, nothing is.
    run.lives = 1;
    let at = u32::try_from(
        run.potions
            .iter()
            .position(|id| id == "healing_draught")
            .expect("carried"),
    )
    .expect("few potions");
    let mut waiting = run.clone();
    drink(&world, &mut waiting, at).expect("the battle has not begun");
    run.battle_mut().expect("a battle waits").started = true;
    assert!(drink(&world, &mut run, at).is_err());
}

#[test]
fn every_tonic_does_what_it_says() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    for tonic in world.data.potions.iter().filter(|potion| potion.is_tonic()) {
        let mut run = carrying(&world, &[&tonic.id]);
        // A run that lacks something of everything.
        run.lives = 2;
        run.max_lives = 5;
        let soldier = run.roster.len() - 1;
        run.roster[soldier].wounded = true;
        let before = run.clone();
        drink(&world, &mut run, 0).unwrap_or_else(|error| panic!("{}: {error}", tonic.id));
        assert!(run.potions.is_empty(), "{}", tonic.id);
        assert_eq!(run.stage, before.stage, "{}: the run stays where it stands", tonic.id);
        for effect in &tonic.drink {
            match effect {
                EventEffect::Gold { amount } => assert_eq!(run.gold, before.gold + amount),
                EventEffect::Life { amount } => assert_eq!(run.lives, before.lives + amount),
                EventEffect::Hurt { lives } => assert_eq!(run.lives, before.lives - lives),
                EventEffect::Heal => assert!(run.roster.iter().all(|unit| !unit.wounded)),
                EventEffect::Recruit { .. } | EventEffect::Clone => {
                    assert_eq!(run.roster.len(), before.roster.len() + 1, "{}", tonic.id);
                }
                EventEffect::Lose => assert_eq!(run.roster.len(), before.roster.len() - 1),
                EventEffect::Upgrade => {
                    let changed = run
                        .roster
                        .iter()
                        .zip(&before.roster)
                        .filter(|(now, then)| now.piece != then.piece)
                        .count();
                    assert_eq!(changed, 1, "{}", tonic.id);
                }
                EventEffect::DoubleGold { most } => assert_eq!(run.gold, before.gold + before.gold.min(*most)),
                EventEffect::Coupon => assert_eq!(run.coupons, 1),
                EventEffect::Ally => assert_eq!(run.allies.len(), 1),
                EventEffect::Engrave => assert_eq!(run.roster.iter().filter(|unit| unit.mark.is_some()).count(), 1),
                EventEffect::Decorate => assert_eq!(run.roster.iter().filter(|unit| unit.medal.is_some()).count(), 1),
                EventEffect::Wound { .. }
                | EventEffect::Loot { .. }
                | EventEffect::Pledge { .. }
                | EventEffect::Broke => {
                    panic!("{}: no tonic of the catalog does {effect:?}", tonic.id)
                }
            }
        }
    }
}

#[test]
fn a_potion_is_used_in_a_battle_or_drunk_and_not_both() {
    let catalog = catalog();
    let data = catalog.quest();
    let refused = |change: &dyn Fn(&mut QuestData)| -> String {
        let mut broken = data.clone();
        change(&mut broken);
        broken
            .validate(catalog.pieces(), catalog.tiles())
            .expect_err("the data is refused")
    };
    let at = |id: &str| {
        data.potions
            .iter()
            .position(|potion| potion.id == id)
            .expect("the potion")
    };
    let (spark, draught) = (at("spark"), at("healing_draught"));
    let error = refused(&|data| data.potions[spark].drink = data.potions[draught].drink.clone());
    assert!(error.contains("spark") && error.contains("one of the two"), "{error}");
    let error = refused(&|data| data.potions[draught].drink.clear());
    assert!(error.contains("healing_draught"), "{error}");
    let error = refused(&|data| {
        data.potions[draught].drink.push(EventEffect::Loot {
            loot: chess_quest::LootKind::Relic,
            choices: 1,
            rarity: None,
        });
    });
    assert!(error.contains("asks for a choice"), "{error}");
    // An enemy and a relic have nothing to drink in a battle.
    let error = refused(&|data| {
        let foe = data
            .foes
            .iter()
            .position(|foe| !foe.potions.is_empty())
            .expect("a foe with potions");
        data.foes[foe].potions.push("healing_draught".to_string());
    });
    assert!(error.contains("healing_draught"), "{error}");
    let error = refused(&|data| {
        for relic in &mut data.relics {
            if let chess_quest::RelicEffect::BattlePotion { item } = &mut relic.effect {
                *item = "healing_draught".to_string();
            }
        }
    });
    assert!(error.contains("drunk on the way"), "{error}");
}

/// A run of the tower that waits before its first battle.
fn at_first_battle(world: &World) -> Run {
    let mut run = Run::begin(world, "tower", "guard", 7).expect("a run begins");
    let node = u32::from(run.reachable()[0]);
    run.act(world, &Action::Go { node })
        .expect("the first step is a battle");
    run
}

/// The game of the battle `run` stands at, on the ground `arena`.
fn game_on(world: &World, run: &mut Run, arena: &str) -> Composed {
    let mut why = String::new();
    for _ in 0..40 {
        run.battle_mut().expect("a battle waits").arena = arena.to_string();
        let battle = run.battle().expect("a battle waits").clone();
        match compose(world, run, &battle) {
            Ok(composed) => return composed,
            Err(error) => {
                why = error;
                run.rearm(world).expect("another enemy army");
            }
        }
    }
    panic!("no game on {arena}: {why}");
}

/// The battle `run` stands at ends with `result`, the units `fallen` taken.
fn fight(world: &World, run: &mut Run, result: Fought, fallen: &[u32]) {
    let survivors = run
        .fielded()
        .filter(|unit| !fallen.contains(&unit.id))
        .map(|unit| fielded_id(world, run, unit))
        .collect();
    run.battle_mut().expect("a battle waits").started = true;
    let report = Report {
        result,
        survivors,
        taken: 0,
        used: Vec::new(),
    };
    run.finish_battle(world, &report).expect("the battle ends");
}

/// Walks `run` on, winning every fight and taking nothing, until it has taken a step of `kind`;
/// a fight of that kind waits unfought. `false`: the run ended first.
fn walk_to(world: &World, run: &mut Run, kind: NodeKind) -> bool {
    for _ in 0..300 {
        let action = match &run.stage {
            Stage::Over { .. } => return false,
            Stage::Path => {
                let open = run.reachable();
                let floor = &run.map[usize::from(run.floor)];
                let node = open
                    .iter()
                    .copied()
                    .find(|node| floor[usize::from(*node)].kind == kind)
                    .unwrap_or(open[0]);
                run.act(world, &Action::Go { node: u32::from(node) })
                    .expect("a step is taken");
                if run.standing_on() == Some(kind) {
                    return true;
                }
                continue;
            }
            Stage::Battle(_) => {
                fight(world, run, Fought::Won, &[]);
                continue;
            }
            Stage::Event { id } => {
                let event = world.data.event(id).expect("the event");
                let free = event.options.iter().rposition(|option| option.gold == 0);
                Action::Answer {
                    option: u32::try_from(free.expect("a free answer")).expect("few answers"),
                }
            }
            Stage::Upgrade { .. } => Action::Promote { index: 0 },
            Stage::Reward { .. } | Stage::Shop { .. } | Stage::Camp | Stage::Puzzle { .. } => Action::Next,
        };
        run.act(world, &action)
            .unwrap_or_else(|error| panic!("{action:?}: {error}"));
    }
    panic!("the way does not go on");
}

/// A run of the tower that holds `relics` and has just taken a step of `kind`.
fn standing_on(world: &World, kind: NodeKind, relics: &[&str]) -> Run {
    for seed in 1..40 {
        let mut run = Run::begin(world, "tower", "guard", seed).expect("a run begins");
        run.relics = ids(relics);
        if walk_to(world, &mut run, kind) {
            return run;
        }
    }
    panic!("no step of {kind:?} in forty runs");
}

fn soldiers(world: &World, run: &Run) -> Vec<u32> {
    let leader = run.leader(world).expect("a leader").id;
    run.roster
        .iter()
        .map(|unit| unit.id)
        .filter(|id| *id != leader)
        .collect()
}

fn unit_mut(run: &mut Run, id: u32) -> &mut chess_quest::Unit {
    run.roster.iter_mut().find(|unit| unit.id == id).expect("the unit")
}

/// Whether a unit of `piece` may be given `gear`, as the run asks when it is taken.
fn wears(world: &World, piece: &str, gear: &GearDef) -> bool {
    let piece = world.piece(piece).expect("the piece");
    !piece.traits.contains(&gear.emblem) && gear.worn_by(piece, &|id| world.piece(id)).validate().is_ok()
}

/// The relics that make pieces stronger.
fn blessings<'a>(world: &World<'a>) -> Vec<&'a str> {
    world
        .data
        .relics
        .iter()
        .filter(|relic| matches!(relic.effect, RelicEffect::Boon { .. }))
        .map(|relic| relic.id.as_str())
        .collect()
}

#[test]
fn what_units_wear_and_bear_takes_the_field_on_every_ground() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let data = world.data;
    let blessed = blessings(&world);
    assert!(blessed.len() >= 12, "{} relics with a boon", blessed.len());
    assert!(data.marks.len() >= 40 && data.gear.len() >= 40);
    let mut run = at_first_battle(&world);
    let army = soldiers(&world, &run);
    let mut gear: Vec<&GearDef> = data.gear.iter().collect();
    let mut borne = 0;
    let mut games = 0;
    while !gear.is_empty() || borne < data.marks.len() {
        // Each soldier wears the next thing it can wear, and bears the next mark.
        for id in &army {
            let piece = unit_mut(&mut run, *id).piece.clone();
            let fits = gear.iter().position(|gear| wears(&world, &piece, gear));
            let unit = unit_mut(&mut run, *id);
            unit.gear = fits.map(|at| gear.remove(at).id.clone());
            unit.mark = Some(data.marks[borne % data.marks.len()].id.clone());
            borne += 1;
        }
        for relics in [&[][..], &blessed[..]] {
            run.relics = ids(relics);
            // The grounds the enemy of a first battle may be met on: two armies, no rules of its
            // own. The others are fought on by the runs of `quest.rs`, with what they took.
            let duels = world
                .grounds()
                .iter()
                .filter(|ground| ground.rules.is_empty() && ground.players == 2);
            for arena in duels.map(|ground| ground.def) {
                let composed = game_on(&world, &mut run, &arena.id);
                let ground = ground_of(&world, run.battle().expect("a battle waits")).expect("its ground");
                for unit in run.fielded() {
                    let stands = composed
                        .start
                        .board
                        .get(square_on(ground, unit.slot))
                        .unwrap_or_else(|| panic!("unit {} stands on {}", unit.id, arena.id));
                    assert_eq!(stands.color, Color::White);
                    assert_eq!(
                        composed.variant.kind(stands.kind).source_id(),
                        fielded_id(&world, &run, unit),
                        "{}",
                        arena.id
                    );
                }
                games += 1;
            }
        }
    }
    assert!(games >= 100, "{games} games");
}

#[test]
fn a_relic_makes_the_pieces_it_names_stronger_and_no_others() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = at_first_battle(&world);
    let plain: Vec<String> = run.fielded().map(|unit| fielded_id(&world, &run, unit)).collect();
    assert_eq!(
        plain,
        run.fielded().map(|unit| unit.piece.clone()).collect::<Vec<_>>(),
        "without gear, marks and relics a unit is its piece"
    );
    let blessed = |run: &Run, piece: &str| {
        let unit = run.roster.iter().find(|unit| unit.piece == piece).expect("the unit");
        fielded_id(&world, run, unit) == format!("{piece}__blessed")
    };

    // The front rank alone.
    run.relics = ids(&["drill_manual"]);
    assert!(blessed(&run, "pawn"));
    assert!(!blessed(&run, "rook") && !blessed(&run, "king"));
    let pawn = run.roster.iter().find(|unit| unit.piece == "pawn").expect("a pawn");
    let drilled = fielded(&world, &run, pawn, &[]).expect("the piece");
    assert_eq!(
        drilled.moves.len(),
        world.piece("pawn").expect("the pawn").moves.len() + 1
    );

    // The pieces of a class, and those an emblem makes one of them.
    run.relics = ids(&["riders_pennant"]);
    assert!(blessed(&run, "knight"));
    assert!(!blessed(&run, "rook") && !blessed(&run, "pawn") && !blessed(&run, "king"));
    let rook = run.roster.iter().find(|unit| unit.piece == "rook").expect("a rook").id;
    unit_mut(&mut run, rook).gear = Some("emblem_rider".to_string());
    let rook = run.roster.iter().find(|unit| unit.id == rook).expect("the rook");
    assert_eq!(fielded_id(&world, &run, rook), "rook__emblem_rider__blessed");

    // The leader: it leaps like a knight from the first move on.
    run.relics = ids(&["royal_stirrups"]);
    assert!(blessed(&run, "king") && !blessed(&run, "knight"));
    for (relics, leaps) in [(&[][..], false), (&["royal_stirrups"][..], true)] {
        run.relics = ids(relics);
        let arena = run.battle().expect("a battle waits").arena.clone();
        let composed = game_on(&world, &mut run, &arena);
        let ground = ground_of(&world, run.battle().expect("a battle waits")).expect("its ground");
        let home = square_on(ground, run.leader(&world).expect("a leader").slot);
        let leap =
            composed.start.legal_moves(&composed.variant).into_iter().any(|mv| {
                mv.from == home && mv.from.file.abs_diff(mv.to.file) + mv.from.rank.abs_diff(mv.to.rank) == 3
            });
        assert_eq!(leap, leaps, "{relics:?}");
    }
}

#[test]
fn the_run_knows_its_units_again_after_a_battle() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = at_first_battle(&world);
    let army = soldiers(&world, &run);
    run.relics = ids(&["scout_lanterns"]);
    unit_mut(&mut run, army[0]).gear = Some("lantern".to_string());
    unit_mut(&mut run, army[0]).mark = Some("keen_eyed".to_string());
    unit_mut(&mut run, army[1]).medal = Some("gilded".to_string());
    unit_mut(&mut run, army[2]).medal = Some("veteran".to_string());
    let first = run.roster.iter().find(|unit| unit.id == army[0]).expect("the unit");
    assert_eq!(
        fielded_id(&world, &run, first),
        format!("{}__lantern__keen_eyed__blessed", first.piece)
    );

    // Nobody falls: nobody is wounded.
    let mut whole = run.clone();
    fight(&world, &mut whole, Fought::Won, &[]);
    assert!(whole.roster.iter().all(|unit| !unit.wounded));
    // Two fall: the one with a lasting medal is back at once.
    let mut hurt = run.clone();
    fight(&world, &mut hurt, Fought::Won, &[army[0], army[2]]);
    let wounded: Vec<u32> = hurt
        .roster
        .iter()
        .filter(|unit| unit.wounded)
        .map(|unit| unit.id)
        .collect();
    assert_eq!(wounded, [army[0]]);

    // Where the fallen are gone for good, it stays as well.
    let mut grim = Run::begin(&world, "ironman", "guard", 7).expect("a run begins");
    let node = u32::from(grim.reachable()[0]);
    grim.act(&world, &Action::Go { node })
        .expect("the first step is a battle");
    let army = soldiers(&world, &grim);
    unit_mut(&mut grim, army[0]).medal = Some("veteran".to_string());
    fight(&world, &mut grim, Fought::Won, &[army[0], army[1]]);
    let left: Vec<u32> = grim.roster.iter().map(|unit| unit.id).collect();
    assert!(left.contains(&army[0]) && !left.contains(&army[1]));
}

#[test]
fn a_mark_is_engraved_on_the_unit_the_player_names() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = Run::begin(&world, "tower", "guard", 7).expect("a run begins");
    let offer = |run: &mut Run, mark: &str| {
        run.stage = Stage::Reward {
            gold: 0,
            groups: vec![Group {
                loot: vec![Loot::Mark { id: mark.to_string() }],
                taken: false,
            }],
        };
    };
    let take = |run: &mut Run, unit: Option<u32>| {
        run.act(
            &world,
            &Action::Take {
                group: 0,
                index: 0,
                unit,
            },
        )
    };
    let pawn = run.roster.iter().find(|unit| unit.piece == "pawn").expect("a pawn").id;
    let leader = run.leader(&world).expect("a leader").id;

    offer(&mut run, "keen_eyed");
    assert!(take(&mut run, None).is_err(), "a mark is for a unit");
    take(&mut run, Some(pawn)).expect("the pawn is keen-eyed");
    assert_eq!(unit_mut(&mut run, pawn).mark.as_deref(), Some("keen_eyed"));
    let shown = run.view(&world);
    let bearer = shown.roster.iter().find(|unit| unit.id == pawn).expect("the pawn");
    assert_eq!(bearer.mark.as_deref(), Some("keen_eyed"));
    // A unit bears one mark: the new one takes the place of the old.
    offer(&mut run, "knighted");
    take(&mut run, Some(pawn)).expect("the pawn is knighted");
    assert_eq!(unit_mut(&mut run, pawn).mark.as_deref(), Some("knighted"));
    // The leader bears one too, but none that gives it nothing: a leader does not come back.
    offer(&mut run, "knighted");
    take(&mut run, Some(leader)).expect("the leader is knighted");
    offer(&mut run, "reborn");
    let error = take(&mut run, Some(leader)).expect_err("a leader is not reborn");
    assert!(error.contains("gains nothing"), "{error}");
    assert_eq!(unit_mut(&mut run, leader).mark.as_deref(), Some("knighted"));
    // It stays when the unit becomes another piece.
    assert!(world.codex().marks.iter().any(|mark| mark.id == "knighted"));
}

#[test]
fn a_medal_pays_after_every_battle_its_unit_fought_and_won() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);
    let army = soldiers(&world, &run);
    // The same battle, won by the same army: what differs is what the medals pay.
    let gold_with = |change: &dyn Fn(&mut Run)| {
        let mut run = run.clone();
        change(&mut run);
        fight(&world, &mut run, Fought::Won, &[]);
        run.gold
    };
    let plain = gold_with(&|_| {});
    let gilded = |run: &mut Run| {
        unit_mut(run, army[0]).medal = Some("gilded".to_string());
        unit_mut(run, army[1]).medal = Some("golden".to_string());
    };
    assert_eq!(gold_with(&gilded), plain + 6 + 14);
    let minted = gold_with(&|run| {
        gilded(run);
        run.relics.push("mint".to_string());
    });
    assert_eq!(minted, plain + 2 * (6 + 14));
    // A unit that sat the battle out earns nothing.
    let resting = gold_with(&|run| {
        gilded(run);
        unit_mut(run, army[1]).wounded = true;
    });
    assert_eq!(resting, plain + 6);
    // A battle lost pays nothing at all.
    let mut lost = run.clone();
    gilded(&mut lost);
    fight(&world, &mut lost, Fought::Lost, &[]);
    assert_eq!(lost.gold, run.gold);
}

#[test]
fn an_elite_and_a_boss_leave_a_mark_and_a_shop_sells_one() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    // The marks of such a group come with one medal (roadmap 67): one of them is taken.
    let mark_groups = |run: &Run| {
        let Stage::Reward { groups, .. } = &run.stage else {
            panic!("a reward after a battle won: {:?}", run.stage)
        };
        let medals = |group: &&Group| {
            group
                .loot
                .iter()
                .filter(|loot| matches!(loot, Loot::Medal { .. }))
                .count()
        };
        let engraved = |group: &&Group| {
            let marks = group.loot.len() - medals(group);
            marks > 0 && group.loot[..marks].iter().all(|loot| matches!(loot, Loot::Mark { .. }))
        };
        let found: Vec<&Group> = groups.iter().filter(engraved).collect();
        assert!(found.iter().all(|group| medals(group) == 1), "{found:?}");
        found.len()
    };
    for (kind, marks) in [(NodeKind::Battle, 0), (NodeKind::Elite, 1), (NodeKind::Boss, 1)] {
        let mut run = standing_on(&world, kind, &[]);
        fight(&world, &mut run, Fought::Won, &[]);
        if matches!(run.stage, Stage::Over { .. }) {
            continue;
        }
        assert_eq!(mark_groups(&run), marks, "{kind:?}");
    }

    let stock_of = |run: &Run| {
        let Stage::Shop { stock, .. } = &run.stage else {
            panic!("a shop: {:?}", run.stage)
        };
        stock.iter().map(|ware| ware.loot.clone()).collect::<Vec<Loot>>()
    };
    let mut run = standing_on(&world, NodeKind::Shop, &[]);
    let stock = stock_of(&run);
    let marks: Vec<usize> = (0..stock.len())
        .filter(|at| matches!(stock[*at], Loot::Mark { .. }))
        .collect();
    assert_eq!(marks.len(), 1, "{stock:?}");
    run.gold = 500;
    let index = u32::try_from(marks[0]).expect("few wares");
    // A mark is for a unit it gives something: one of the army is.
    let buy = |run: &mut Run, unit: u32| {
        run.act(
            &world,
            &Action::Buy {
                index,
                unit: Some(unit),
            },
        )
    };
    let bearer = soldiers(&world, &run)
        .into_iter()
        .find(|unit| buy(&mut run, *unit).is_ok())
        .expect("the mark is bought");
    assert!(unit_mut(&mut run, bearer).mark.is_some() && run.gold < 500);

    // A pass of the market: the same wares, and more.
    let richer = stock_of(&standing_on(&world, NodeKind::Shop, &["market_pass"]));
    assert!(richer.len() > stock.len(), "{} wares", richer.len());
    // But for the relics: the pass itself is not sold to the run that holds it.
    let kept = |ware: &&Loot| !matches!(ware, Loot::Relic { .. });
    assert!(stock.iter().filter(kept).all(|ware| richer.contains(ware)));
}

#[test]
fn relics_give_more_time_at_a_trial_and_more_tries_at_a_puzzle() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let deadline = |relics: &[&str]| {
        let run = standing_on(&world, NodeKind::Trial, relics);
        let battle = run.battle().expect("the trial is a battle");
        let trial = battle.trial.as_ref().expect("a trial");
        (battle.deadline, world.data.trial(&trial.id).expect("the trial").turns)
    };
    let (plain, asked) = deadline(&[]);
    assert_eq!(plain, asked);
    let (longer, asked) = deadline(&["long_glass"]);
    assert_eq!(longer, asked + 2);

    let rules = world.data.puzzles.as_ref().expect("the puzzles of the way");
    let mut run = standing_on(&world, NodeKind::Puzzle, &["book_of_problems"]);
    let StageView::Puzzle { tries, .. } = run.view(&world).stage else {
        panic!("the view of a puzzle")
    };
    assert_eq!(tries, rules.tries + 1);
    for _ in 0..tries {
        run.answer_puzzle(&world, false).expect("a wrong move");
        assert!(matches!(run.stage, Stage::Puzzle { .. }), "forgiven");
    }
    run.answer_puzzle(&world, false).expect("a wrong move");
    assert!(!matches!(run.stage, Stage::Puzzle { .. }), "one too many");
}

#[test]
fn events_bring_units_and_marks() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let at_event = |id: &str| {
        let mut run = standing_on(&world, NodeKind::Event, &[]);
        assert!(world.data.event(id).is_some(), "the event '{id}'");
        run.stage = Stage::Event { id: id.to_string() };
        run
    };
    let mut run = at_event("lost_patrol");
    let units = run.roster.len();
    run.act(&world, &Action::Answer { option: 0 }).expect("he joins");
    assert_eq!(run.roster.len(), units + 1);
    assert!(!matches!(run.stage, Stage::Event { .. }), "the way goes on");

    // A full army: the answer is refused, and another one is still open.
    let mut full = at_event("lost_patrol");
    let spare = full.roster.last().expect("a unit").clone();
    while full.roster.len() < full.cap(&world) {
        let mut spare = spare.clone();
        spare.id += 1000 + u32::try_from(full.roster.len()).expect("few units");
        spare.slot = (0..u8::MAX)
            .find(|slot| full.roster.iter().all(|unit| unit.slot != *slot))
            .expect("a free square");
        full.roster.push(spare);
    }
    let before = full.clone();
    assert!(full.act(&world, &Action::Answer { option: 0 }).is_err());
    assert_eq!(full, before);
    full.act(&world, &Action::Answer { option: 2 })
        .expect("he is shown the way");

    let mut run = at_event("engraver");
    run.act(&world, &Action::Answer { option: 1 }).expect("a sample");
    let Stage::Reward { groups, .. } = &run.stage else {
        panic!("a mark to take: {:?}", run.stage)
    };
    assert!(matches!(groups[0].loot[..], [Loot::Mark { .. }]));
}

#[test]
fn boons_and_marks_that_cannot_be_are_refused() {
    let catalog = catalog();
    let data = catalog.quest();
    let refused = |change: &dyn Fn(&mut QuestData)| -> String {
        let mut broken = data.clone();
        change(&mut broken);
        broken
            .validate(catalog.pieces(), catalog.tiles())
            .expect_err("the data is refused")
    };
    let relic = data
        .relics
        .iter()
        .position(|relic| matches!(relic.effect, RelicEffect::Boon { .. }))
        .expect("a relic with a boon");
    // Kinds of their own are made for the tiers of a race or class alone.
    let error = refused(&|data| {
        if let RelicEffect::Boon { boon, .. } = &mut data.relics[relic].effect {
            boon.revives_as = "pawn".to_string();
        }
    });
    assert!(error.contains(&data.relics[relic].id), "{error}");
    let error = refused(&|data| {
        data.marks[0].boon.after_capture = Some(Box::new(Boon {
            sight: 1,
            ..Boon::default()
        }));
    });
    assert!(error.contains(&data.marks[0].id), "{error}");
    let error = refused(&|data| data.gear[0].boon.moves_of = "no_such_piece".to_string());
    assert!(error.contains(&data.gear[0].id), "{error}");
    let error = refused(&|data| data.marks[0].boon = Boon::default());
    assert!(error.contains("changes nothing"), "{error}");
    // The id of a piece in a battle names its gear and its mark.
    let error = refused(&|data| data.marks[0].id = data.gear[0].id.clone());
    assert!(error.contains("declared twice"), "{error}");
    let error = refused(&|data| data.gear[0].id = "blessed".to_string());
    assert!(error.contains("blessed"), "{error}");
}
