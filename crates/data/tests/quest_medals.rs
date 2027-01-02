//! Roadmap 67, against the real catalog: the medals units bear, the marks that cost something, the
//! relics that count and copy, the shop that shows other wares and buys potions, what an enemy
//! forbids, the detours round a battle, and what events and tonics newly do.

use chess_core::{Color, TraitAxis};
use chess_data::Catalog;
use chess_quest::{
    Action, Ban, Composed, Fought, Group, Loot, NodeKind, Placed, QuestData, RelicEffect, Report, Run, Stage,
    StageView, World, compose, fielded_id, price_of, sale_price, traits_of, worth,
};

fn catalog() -> Catalog {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load(&dir).expect("the catalog loads")
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// A run of the tower that waits before its first battle: a king, a rook, a bishop, a knight and
/// four pawns.
fn at_first_battle(world: &World) -> Run {
    let mut run = Run::begin(world, "tower", "guard", 7).expect("a run begins");
    let node = u32::from(run.reachable()[0]);
    run.act(world, &Action::Go { node })
        .expect("the first step is a battle");
    run
}

/// The first unit of `piece`.
fn unit_of(run: &Run, piece: &str) -> u32 {
    let unit = run.roster.iter().find(|unit| unit.piece == piece);
    unit.unwrap_or_else(|| panic!("a {piece}")).id
}

fn unit_mut(run: &mut Run, id: u32) -> &mut chess_quest::Unit {
    run.roster.iter_mut().find(|unit| unit.id == id).expect("the unit")
}

fn decorate(run: &mut Run, unit: u32, medal: &str) {
    unit_mut(run, unit).medal = Some(medal.to_string());
}

fn engrave(run: &mut Run, unit: u32, mark: &str) {
    unit_mut(run, unit).mark = Some(mark.to_string());
}

fn id_of(world: &World, run: &Run, unit: u32) -> String {
    let unit = run.roster.iter().find(|other| other.id == unit).expect("the unit");
    fielded_id(world, run, unit)
}

/// The battle `run` stands at ends with `result`: the units `fallen` were taken, and `taken` pieces
/// of the enemy.
fn fight(world: &World, run: &mut Run, result: Fought, fallen: &[u32], taken: u32) {
    let survivors = run
        .fielded()
        .filter(|unit| !fallen.contains(&unit.id))
        .map(|unit| fielded_id(world, run, unit))
        .collect();
    run.battle_mut().expect("a battle waits").started = true;
    let report = Report {
        result,
        survivors,
        taken,
        used: Vec::new(),
    };
    run.finish_battle(world, &report).expect("the battle ends");
}

/// `run` after `change` and a battle won in which the units `fallen` were taken.
fn won(world: &World, run: &Run, change: &dyn Fn(&mut Run), fallen: &[u32]) -> Run {
    let mut run = run.clone();
    change(&mut run);
    fight(world, &mut run, Fought::Won, fallen, 5);
    run
}

/// The game of the battle `run` stands at.
fn game(world: &World, run: &mut Run) -> Composed {
    let mut why = String::new();
    for _ in 0..40 {
        let battle = run.battle().expect("a battle waits").clone();
        match compose(world, run, &battle) {
            Ok(composed) => return composed,
            Err(error) => {
                why = error;
                run.rearm(world).expect("another enemy army");
            }
        }
    }
    panic!("no game: {why}");
}

fn groups(run: &Run) -> &[Group] {
    match &run.stage {
        Stage::Reward { groups, .. } => groups,
        other => panic!("a reward after a battle won: {other:?}"),
    }
}

/// Walks `run` on, winning every fight and taking nothing, until it has taken a step of `kind`: a
/// fight of that kind waits unfought. `false`: the run ended first.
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
                fight(world, run, Fought::Won, &[], 0);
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

/// A run of `mode` that has just taken a step of `kind`.
fn standing_on(world: &World, mode: &str, kind: NodeKind) -> Run {
    for seed in 1..40 {
        let mut run = Run::begin(world, mode, "guard", seed).expect("a run begins");
        if walk_to(world, &mut run, kind) {
            return run;
        }
    }
    panic!("no step of {kind:?} in forty runs");
}

/// A run of the tower before a battle against `foe`.
fn against(world: &World, foe: &str) -> Run {
    let mut run = at_first_battle(world);
    run.battle_mut().expect("a battle waits").foe = foe.to_string();
    run
}

fn bans_shown(world: &World, run: &Run) -> Vec<Ban> {
    run.view(world).bans
}

#[test]
fn a_medal_is_pinned_on_the_unit_the_player_names() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = Run::begin(&world, "tower", "guard", 7).expect("a run begins");
    let offer = |run: &mut Run, medal: &str| {
        run.stage = Stage::Reward {
            gold: 0,
            groups: vec![Group {
                loot: vec![Loot::Medal { id: medal.to_string() }],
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
    let pawn = unit_of(&run, "pawn");
    let leader = run.leader(&world).expect("a leader").id;

    offer(&mut run, "gilded");
    assert!(take(&mut run, None).is_err(), "a medal is for a unit");
    let error = take(&mut run, Some(leader)).expect_err("the leader bears none");
    assert!(error.contains("gains nothing"), "{error}");
    take(&mut run, Some(pawn)).expect("the pawn is decorated");
    // It is borne beside a mark, and a new one takes the place of the old.
    engrave(&mut run, pawn, "keen_eyed");
    unit_mut(&mut run, pawn).decorated_for = 4;
    offer(&mut run, "veteran");
    take(&mut run, Some(pawn)).expect("the pawn is decorated again");
    assert_eq!(
        unit_mut(&mut run, pawn).decorated_for,
        0,
        "a new medal has seen no battle"
    );
    let shown = run.view(&world);
    let bearer = shown.roster.iter().find(|unit| unit.id == pawn).expect("the pawn");
    assert_eq!(
        (bearer.medal.as_deref(), bearer.mark.as_deref()),
        (Some("veteran"), Some("keen_eyed"))
    );
    // A medal changes nothing on the board: the unit is the piece its mark makes it.
    assert_eq!(id_of(&world, &run, pawn), "pawn__keen_eyed");
    assert!(world.data.medals.len() >= 18);
    assert_eq!(world.codex().medals.len(), world.data.medals.len());
}

#[test]
fn medals_pay_for_the_battles_their_units_win() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);
    let (rook, bishop) = (unit_of(&run, "rook"), unit_of(&run, "bishop"));
    let gold = |change: &dyn Fn(&mut Run), fallen: &[u32]| won(&world, &run, change, fallen).gold;
    let plain = gold(&|_| {}, &[]);
    assert_eq!(
        gold(&|_| {}, &[bishop]),
        plain,
        "without relics a unit taken costs no gold"
    );

    // Gold that grows with every battle the medal has seen.
    assert_eq!(gold(&|run| decorate(run, rook, "compound"), &[]), plain + 3);
    let seen = |run: &mut Run| {
        decorate(run, rook, "compound");
        unit_mut(run, rook).decorated_for = 2;
    };
    assert_eq!(gold(&seen, &[]), plain + 3 + 2 * 2);
    assert_eq!(unit_mut(&mut won(&world, &run, &seen, &[]), rook).decorated_for, 3);
    // Gold for each of the five enemy pieces taken.
    assert_eq!(gold(&|run| decorate(run, rook, "scavenger"), &[]), plain + 5);
    // A feat: nobody was taken. And one for the unit that was.
    assert_eq!(gold(&|run| decorate(run, rook, "spotless"), &[]), plain + 18);
    assert_eq!(gold(&|run| decorate(run, rook, "spotless"), &[bishop]), plain);
    assert_eq!(gold(&|run| decorate(run, bishop, "pension"), &[bishop]), plain + 20);
    assert_eq!(gold(&|run| decorate(run, rook, "pension"), &[bishop]), plain);
    // A unit that sat the battle out earns and counts nothing.
    let resting = |run: &mut Run| {
        seen(run);
        unit_mut(run, rook).wounded = true;
    };
    assert_eq!(gold(&resting, &[]), plain);
    assert_eq!(unit_mut(&mut won(&world, &run, &resting, &[]), rook).decorated_for, 2);
    // A battle lost pays nothing.
    let mut lost = run.clone();
    seen(&mut lost);
    fight(&world, &mut lost, Fought::Lost, &[], 5);
    assert_eq!(lost.gold, run.gold);
}

#[test]
fn a_feat_leaves_something_to_choose_or_a_recruit() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);
    let rook = unit_of(&run, "rook");
    // The unit is taken: two potions to choose from, after the spoils of the battle.
    let willed = |run: &mut Run| decorate(run, rook, "last_will");
    let whole = won(&world, &run, &willed, &[]);
    let fallen = won(&world, &run, &willed, &[rook]);
    assert_eq!(groups(&fallen).len(), groups(&whole).len() + 1);
    let left = &groups(&fallen).last().expect("a group").loot;
    assert!(left.len() == 2 && left.iter().all(|loot| matches!(loot, Loot::Potion { .. })));

    // An elite beaten: the recruiter brings a unit, where the army has room.
    let elite = standing_on(&world, "tower", NodeKind::Elite);
    let rook = unit_of(&elite, "rook");
    let units = elite.roster.len();
    let joined = won(&world, &elite, &|run| decorate(run, rook, "recruiter"), &[]);
    assert_eq!(joined.roster.len(), units + 1);
    // And a boss: the laurels give a life back.
    let mut boss = standing_on(&world, "tower", NodeKind::Boss);
    let rook = unit_of(&boss, "rook");
    boss.lives = 1;
    let crowned = won(&world, &boss, &|run| decorate(run, rook, "laurels"), &[]);
    assert_eq!(crowned.lives, 2);
    assert_eq!(won(&world, &boss, &|_| {}, &[]).lives, 1);
}

#[test]
fn a_medal_trains_saves_and_sends_help() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);
    let (rook, pawn) = (unit_of(&run, "rook"), unit_of(&run, "pawn"));

    // After three battles won the unit is a stronger piece, and the medal is gone.
    let mut trained = run.clone();
    decorate(&mut trained, pawn, "seasoned");
    unit_mut(&mut trained, pawn).decorated_for = 2;
    let shown = trained.view(&world);
    let bearer = shown.roster.iter().find(|unit| unit.id == pawn).expect("the pawn");
    assert_eq!(bearer.trains_in, 1);
    fight(&world, &mut trained, Fought::Won, &[], 0);
    let unit = unit_mut(&mut trained, pawn);
    assert!(unit.piece != "pawn" && unit.medal.is_none(), "{unit:?}");

    // A battle lost costs the medal in place of a life, once.
    let mut saved = run.clone();
    decorate(&mut saved, rook, "lifeguard");
    let lives = saved.lives;
    fight(&world, &mut saved, Fought::Lost, &[], 0);
    assert_eq!(
        (saved.lives, unit_mut(&mut saved, rook).medal.as_deref()),
        (lives, None)
    );
    fight(&world, &mut saved, Fought::Lost, &[], 0);
    assert_eq!(saved.lives, lives - 1);

    // A move to take back in the battles the unit fights in.
    let mut led = run.clone();
    assert_eq!(led.takebacks(&world), 0);
    decorate(&mut led, rook, "tactician");
    led.relics = ids(&["hourglass"]);
    assert_eq!(led.takebacks(&world), 2);
    unit_mut(&mut led, rook).wounded = true;
    assert_eq!(led.takebacks(&world), 1);

    // An escort on a free square, and a potion the battle starts with.
    let whites = |composed: &Composed| {
        let pieces = composed.start.board.pieces();
        pieces.filter(|(_, piece)| piece.color == Color::White).count()
    };
    let mut helped = run.clone();
    let plain = game(&world, &mut helped);
    decorate(&mut helped, rook, "flag_bearer");
    decorate(&mut helped, pawn, "sapper");
    let composed = game(&world, &mut helped);
    assert_eq!(whites(&composed), whites(&plain) + 1);
    let lent = |composed: &Composed| {
        let all = composed.satchel.iter().chain(&composed.left);
        all.filter(|id| *id == "rock_wall").count()
    };
    assert_eq!((lent(&plain), lent(&composed)), (0, 1));
}

#[test]
fn a_wild_unit_is_one_of_every_race() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = at_first_battle(&world);
    let rook = unit_of(&run, "rook");
    let kin = |run: &Run| {
        let counts = traits_of(&world, run);
        let with_rook = |count: &&chess_core::TraitCount| count.pieces.iter().any(|id| id == "rook");
        counts.iter().filter(with_rook).count()
    };
    let of_axis = |axis: TraitAxis| {
        let traits = catalog.sources().traits;
        traits.iter().filter(|def| def.axis == axis).count()
    };
    assert_eq!(kin(&run), 2, "a piece has a race and a class");
    engrave(&mut run, rook, "cosmopolitan");
    assert_eq!(kin(&run), of_axis(TraitAxis::Race) + 1);
    engrave(&mut run, rook, "polymath");
    assert_eq!(kin(&run), of_axis(TraitAxis::Class) + 1);
    // The game counts it the same way.
    let composed = game(&world, &mut run);
    let synergy = composed.variant.info().synergy.expect("they count");
    assert_eq!(synergy.armies[0], traits_of(&world, &run));

    // A relic does the same for the leader.
    let mut run = at_first_battle(&world);
    let leader = run.leader(&world).expect("a leader").id;
    run.relics = ids(&["banner_of_nations"]);
    assert_eq!(id_of(&world, &run, leader), "king__blessed");
    let royal = traits_of(&world, &run);
    let with_king = royal.iter().filter(|count| count.pieces.iter().any(|id| id == "king"));
    assert_eq!(with_king.count(), of_axis(TraitAxis::Race) + 1);
    game(&world, &mut run);
}

#[test]
fn a_brittle_mark_breaks_with_its_unit_and_a_fading_one_wears_off() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);
    let (rook, bishop) = (unit_of(&run, "rook"), unit_of(&run, "bishop"));
    let glass = |run: &mut Run| {
        engrave(run, bishop, "glass_tower");
        // Nothing brings it back, a lasting medal neither.
        decorate(run, bishop, "veteran");
    };
    let has = |run: &Run, unit: u32| run.roster.iter().any(|other| other.id == unit);
    assert!(has(&won(&world, &run, &glass, &[rook]), bishop), "it was not taken");
    let broken = won(&world, &run, &glass, &[bishop]);
    assert!(!has(&broken, bishop) && has(&broken, rook));
    assert_eq!(broken.stats.lost, 1);
    // An enemy that forbids marks: the unit fought without, and is wounded like any other.
    let mut spared = against(&world, "inquisitors");
    engrave(&mut spared, bishop, "glass_tower");
    fight(&world, &mut spared, Fought::Won, &[bishop], 0);
    assert!(unit_mut(&mut spared, bishop).wounded);

    // A mark that fades is gone after its third battle won.
    let mut painted = run.clone();
    engrave(&mut painted, rook, "war_paint");
    assert_eq!(id_of(&world, &painted, rook), "rook__war_paint");
    let battle = Box::new(painted.battle().expect("a battle waits").clone());
    for left in [2, 1, 0] {
        painted.stage = Stage::Battle(battle.clone());
        let shown = painted.view(&world);
        let bearer = shown.roster.iter().find(|unit| unit.id == rook).expect("the rook");
        assert_eq!(bearer.fades_in, left + 1);
        fight(&world, &mut painted, Fought::Won, &[], 0);
        assert_eq!(unit_mut(&mut painted, rook).mark.is_some(), left > 0);
    }
    // One engraved anew starts over.
    let mut again = run.clone();
    engrave(&mut again, rook, "war_paint");
    unit_mut(&mut again, rook).marked_for = 2;
    again.stage = Stage::Reward {
        gold: 0,
        groups: vec![Group {
            loot: vec![Loot::Mark {
                id: "war_paint".to_string(),
            }],
            taken: false,
        }],
    };
    let take = Action::Take {
        group: 0,
        index: 0,
        unit: Some(rook),
    };
    again.act(&world, &take).expect("the rook is painted again");
    assert_eq!(unit_mut(&mut again, rook).marked_for, 0);
}

#[test]
fn relics_count_what_the_run_has_and_did() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);
    let (rook, bishop) = (unit_of(&run, "rook"), unit_of(&run, "bishop"));
    let gold = |change: &dyn Fn(&mut Run)| won(&world, &run, change, &[]).gold;
    let plain = gold(&|_| {});
    let holding = |relics: &'static [&'static str]| move |run: &mut Run| run.relics = ids(relics);

    assert_eq!(gold(&holding(&["display_case"])), plain + 3);
    assert_eq!(gold(&holding(&["display_case", "potion_belt"])), plain + 2 * 3);
    let room = u32::try_from(run.cap(&world) - run.roster.len()).expect("few units");
    assert_eq!(gold(&holding(&["spare_tents"])), plain + 2 * room);
    let decorated = |run: &mut Run| {
        run.relics = ids(&["honor_roll"]);
        decorate(run, rook, "veteran");
        decorate(run, bishop, "lifeguard");
    };
    assert_eq!(gold(&decorated), plain + 2 * 5);
    let proven = |run: &mut Run| {
        run.relics = ids(&["trophy_wall"]);
        run.stats.bosses = 2;
    };
    assert_eq!(gold(&proven), plain + 2 * 10);
    let wandered = |run: &mut Run| {
        run.relics = ids(&["waymarks"]);
        run.stats.detours = 3;
    };
    assert_eq!(gold(&wandered), plain + 3 * 6);

    // What it does again is what the first relic does that adds up: a boon does not.
    assert_eq!(gold(&holding(&["coin_purse"])), plain + 8);
    assert_eq!(gold(&holding(&["coin_purse", "bronze_mirror"])), plain + 2 * 8);
    assert_eq!(
        gold(&holding(&["royal_stirrups", "bronze_mirror", "coin_purse"])),
        plain + 2 * 8
    );
    assert_eq!(gold(&holding(&["royal_stirrups", "bronze_mirror"])), plain);

    // The enemy comes with less for every boss beaten, up to a third.
    let enemy_of = |bosses: u32| {
        let mut run = Run::begin(&world, "tower", "guard", 7).expect("a run begins");
        run.relics = ids(&["warlords_pact"]);
        run.stats.bosses = bosses;
        let node = u32::from(run.reachable()[0]);
        run.act(&world, &Action::Go { node })
            .expect("the first step is a battle");
        worth(&world, &run.battle().expect("a battle waits").enemy)
    };
    assert!(enemy_of(5) < enemy_of(0), "{} < {}", enemy_of(5), enemy_of(0));
    assert_eq!(enemy_of(5), enemy_of(9), "five bosses are the most it counts");
}

#[test]
fn a_relic_may_cost_something_for_as_long_as_it_is_held() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);
    let drawbacks = world.data.relics.iter().filter(|relic| relic.drawback.is_some());
    assert!(drawbacks.count() >= 4);

    // Twice the gold of a battle, for a life the run never has again.
    let mut bargain = Run::begin(&world, "tower", "guard", 7).expect("a run begins");
    let (lives, most) = (bargain.lives, bargain.max_lives);
    bargain.stage = Stage::Reward {
        gold: 0,
        groups: vec![Group {
            loot: vec![Loot::Relic {
                id: "devils_bargain".to_string(),
            }],
            taken: false,
        }],
    };
    let take = Action::Take {
        group: 0,
        index: 0,
        unit: None,
    };
    bargain.act(&world, &take).expect("the bargain is struck");
    assert_eq!((bargain.lives, bargain.max_lives), (lives - 1, most - 1));
    let plain = won(&world, &run, &|_| {}, &[]).gold - run.gold;
    let rich = won(&world, &run, &|run| run.relics = ids(&["devils_bargain"]), &[]).gold - run.gold;
    assert_eq!(rich, 2 * plain);

    // One more thing to choose from, at dearer prices.
    let ware = Loot::Potion {
        id: "spark".to_string(),
    };
    let mut gambler = run.clone();
    gambler.relics = ids(&["gamblers_purse"]);
    assert!(gambler.price(&world, &ware) > run.price(&world, &ware));
    let choices = |run: &Run| groups(&won(&world, run, &|_| {}, &[]))[0].loot.len();
    assert_eq!(choices(&gambler), choices(&run) + 1);

    // A boon for the soldiers, and the fallen fare a step worse: in the tower they are gone.
    let (rook, pawn) = (unit_of(&run, "rook"), unit_of(&run, "pawn"));
    let mut bloody = run.clone();
    bloody.relics = ids(&["blood_banner"]);
    assert_eq!(id_of(&world, &bloody, pawn), "pawn__blessed");
    assert_eq!(id_of(&world, &bloody, rook), "rook");
    fight(&world, &mut bloody, Fought::Won, &[rook], 0);
    assert!(bloody.roster.iter().all(|unit| unit.id != rook));
}

#[test]
fn relics_bless_twins_loners_and_small_armies() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = at_first_battle(&world);
    let leader = run.leader(&world).expect("a leader").id;
    let (rook, pawn) = (unit_of(&run, "rook"), unit_of(&run, "pawn"));
    let blessed = |run: &Run, unit: u32| id_of(&world, run, unit).ends_with("__blessed");

    // The four pawns are twins; the rook is the only one of its kind, and so is the leader, who
    // is no loner all the same.
    run.relics = ids(&["twin_banners"]);
    assert!(blessed(&run, pawn) && !blessed(&run, rook) && !blessed(&run, leader));
    run.relics = ids(&["lone_wolf_pelt"]);
    assert!(!blessed(&run, pawn) && blessed(&run, rook) && !blessed(&run, leader));
    // A unit that sits a battle out is still of the army: the others stay what they were.
    unit_mut(&mut run, rook).wounded = true;
    run.relics = ids(&["twin_banners"]);
    assert!(blessed(&run, pawn));
    unit_mut(&mut run, rook).wounded = false;

    // Eight units are too many for the small band; six are not.
    run.relics = ids(&["small_band"]);
    assert!(!blessed(&run, rook) && !blessed(&run, leader));
    for piece in ["bishop", "knight"] {
        let unit = unit_of(&run, piece);
        run.act(&world, &Action::Dismiss { unit }).expect("a unit leaves");
    }
    assert_eq!(run.roster.len(), 6);
    assert!(blessed(&run, rook) && blessed(&run, pawn) && blessed(&run, leader));
    game(&world, &mut run);
}

#[test]
fn a_battle_lost_may_cost_no_life_and_a_battle_won_may_leave_a_potion() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let run = at_first_battle(&world);

    // Once in each act.
    let mut charmed = run.clone();
    charmed.relics = ids(&["guardian_charm"]);
    let lives = charmed.lives;
    fight(&world, &mut charmed, Fought::Lost, &[], 0);
    assert_eq!(charmed.lives, lives);
    fight(&world, &mut charmed, Fought::Lost, &[], 0);
    assert_eq!(charmed.lives, lives - 1);
    charmed.act += 1;
    fight(&world, &mut charmed, Fought::Lost, &[], 0);
    assert_eq!(charmed.lives, lives - 1);

    // Now and then, and never more than the run can carry.
    let mut found = 0;
    for seed in 1..=30 {
        let mut lucky = Run::begin(&world, "tower", "guard", seed).expect("a run begins");
        lucky.relics = ids(&["lucky_flask"]);
        lucky.potions.clear();
        let node = u32::from(lucky.reachable()[0]);
        // The first floor of a way is all battles.
        lucky.act(&world, &Action::Go { node }).expect("a step is taken");
        let mut full = lucky.clone();
        fight(&world, &mut lucky, Fought::Won, &[], 0);
        found += lucky.potions.len();
        full.potions = vec!["spark".to_string(); full.potion_slots(&world)];
        let carried = full.potions.clone();
        fight(&world, &mut full, Fought::Won, &[], 0);
        assert_eq!(full.potions, carried);
    }
    assert!((3..=18).contains(&found), "{found} potions in thirty battles");
}

#[test]
fn a_shop_shows_other_wares_and_buys_potions() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = standing_on(&world, "tower", NodeKind::Shop);
    let stock_of = |run: &Run| match &run.stage {
        Stage::Shop { stock, restocks } => (stock.clone(), *restocks),
        other => panic!("a shop: {other:?}"),
    };
    let medals = |run: &Run| {
        let (stock, _) = stock_of(run);
        let medals = stock.iter().filter(|ware| matches!(ware.loot, Loot::Medal { .. }));
        medals.count()
    };
    assert_eq!(medals(&run), 1, "a shop sells a medal");
    run.gold = 100;
    run.potions = ids(&["spark"]);

    // Other wares, for a price that rises in this shop.
    let (first, _) = stock_of(&run);
    assert_eq!(run.restock_price(&world), Some(15));
    run.act(&world, &Action::Restock).expect("other wares");
    let (second, restocks) = stock_of(&run);
    assert_eq!((run.gold, restocks), (85, 1));
    assert_ne!(first, second);
    assert_eq!(medals(&run), 1);
    assert_eq!(second.last().map(|ware| &ware.loot), Some(&Loot::Life));
    assert_eq!(run.restock_price(&world), Some(25));
    let mut again = run.clone();
    again.act(&world, &Action::Restock).expect("other wares");
    assert_eq!(again.gold, 60);
    let mut poor = run.clone();
    poor.gold = 24;
    assert!(poor.act(&world, &Action::Restock).is_err());
    // A relic shows them once for nothing, in every shop.
    let mut belled = run.clone();
    belled.relics = ids(&["peddlers_bell"]);
    assert_eq!(belled.restock_price(&world), Some(15));
    belled.stage = Stage::Shop {
        stock: second.clone(),
        restocks: 0,
    };
    assert_eq!(belled.restock_price(&world), Some(0));

    // The view says what it costs and what the shop gives for each potion.
    let sale = sale_price(&world, "spark");
    assert!(
        sale > 0
            && sale
                < price_of(
                    &world,
                    &Loot::Potion {
                        id: "spark".to_string()
                    }
                )
    );
    let StageView::Shop { restock, sells, .. } = run.view(&world).stage else {
        panic!("the view of a shop")
    };
    assert_eq!((restock, sells), (25, vec![sale]));
    run.act(&world, &Action::Sell { potion: 0 })
        .expect("the potion is sold");
    assert_eq!((run.gold, run.potions.len()), (85 + sale, 0));
    assert!(run.act(&world, &Action::Sell { potion: 0 }).is_err());

    // A coupon pays for the next thing bought, whatever it costs.
    let potion = second
        .iter()
        .position(|ware| matches!(ware.loot, Loot::Potion { .. }))
        .expect("a potion on sale");
    let buy = Action::Buy {
        index: u32::try_from(potion).expect("few wares"),
        unit: None,
    };
    let mut guest = run.clone();
    (guest.gold, guest.coupons) = (0, 1);
    assert!(guest.view(&world).coupons == 1 && guest.price(&world, &second[potion].loot) == 0);
    guest.act(&world, &buy).expect("it costs nothing");
    assert_eq!((guest.gold, guest.coupons, guest.potions.len()), (0, 0, 1));
    assert!(guest.price(&world, &second[0].loot) > 0);

    // A relic makes one kind of ware cheaper, and no other.
    let mut herbalist = run.clone();
    herbalist.relics = ids(&["herbalists_sign"]);
    let unit = Loot::Unit {
        piece: "knight".to_string(),
    };
    assert_eq!(herbalist.price(&world, &unit), run.price(&world, &unit));
    let dear = run.price(&world, &second[potion].loot);
    assert_eq!(herbalist.price(&world, &second[potion].loot), dear.div_ceil(2));

    // Nothing of it outside a shop.
    let mut away = at_first_battle(&world);
    away.potions = ids(&["spark"]);
    assert_eq!(away.restock_price(&world), None);
    assert!(away.act(&world, &Action::Restock).is_err());
    assert!(away.act(&world, &Action::Sell { potion: 0 }).is_err());
}

#[test]
fn an_enemy_forbids_what_it_says_and_nothing_else() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let outfit = |run: &mut Run| {
        let (rook, pawn) = (unit_of(run, "rook"), unit_of(run, "pawn"));
        unit_mut(run, rook).gear = Some("lantern".to_string());
        engrave(run, rook, "keen_eyed");
        run.relics = ids(&["drill_manual", "hourglass"]);
        run.potions = ids(&["spark"]);
        (rook, pawn)
    };
    let mut free = at_first_battle(&world);
    let (rook, pawn) = outfit(&mut free);
    assert!(bans_shown(&world, &free).is_empty());
    assert_eq!(id_of(&world, &free, rook), "rook__lantern__keen_eyed");
    assert_eq!(id_of(&world, &free, pawn), "pawn__blessed");
    assert_eq!(free.takebacks(&world), 1);

    for (foe, bans, rook_is, pawn_is) in [
        ("inquisitors", &[Ban::Marks][..], "rook__lantern", "pawn__blessed"),
        ("rust_monks", &[Ban::Gear][..], "rook__keen_eyed", "pawn__blessed"),
        ("iconoclast", &[Ban::Gear, Ban::Marks][..], "rook", "pawn__blessed"),
        (
            "leveller",
            &[Ban::Tiers, Ban::Blessings][..],
            "rook__lantern__keen_eyed",
            "pawn",
        ),
    ] {
        let mut run = against(&world, foe);
        outfit(&mut run);
        assert_eq!(bans_shown(&world, &run), bans, "{foe}");
        assert_eq!(id_of(&world, &run, rook), rook_is, "{foe}");
        assert_eq!(id_of(&world, &run, pawn), pawn_is, "{foe}");
        let known = world.codex().foes.into_iter().find(|entry| entry.entry.id == foe);
        assert_eq!(known.expect("the enemy is listed").bans, bans, "{foe}");
        // The game is made of the same pieces, and the run knows them again after it.
        let composed = game(&world, &mut run);
        let kinds = composed
            .start
            .board
            .pieces()
            .filter(|(_, piece)| piece.color == Color::White);
        let kinds: Vec<&str> = kinds
            .map(|(_, piece)| composed.variant.kind(piece.kind).source_id())
            .collect();
        assert!(kinds.contains(&rook_is) && kinds.contains(&pawn_is), "{foe}: {kinds:?}");
        let synergy = composed.variant.info().synergy.expect("they count");
        assert_eq!(synergy.armies[0].is_empty(), bans.contains(&Ban::Tiers), "{foe}");
        assert!(!synergy.armies[1].is_empty(), "{foe}: the enemy keeps its own");
        fight(&world, &mut run, Fought::Won, &[rook], 0);
        let wounded: Vec<u32> = run
            .roster
            .iter()
            .filter(|unit| unit.wounded)
            .map(|unit| unit.id)
            .collect();
        assert_eq!(wounded, [rook], "{foe}");
    }

    // No potion is taken into the battle, and no move back: what is carried stays carried.
    let mut silenced = against(&world, "silent_abbot");
    outfit(&mut silenced);
    assert_eq!(bans_shown(&world, &silenced), [Ban::Potions, Ban::Takebacks]);
    assert_eq!(silenced.takebacks(&world), 0);
    let composed = game(&world, &mut silenced);
    assert!(composed.satchel.is_empty() && composed.left == ids(&["spark"]));
    fight(&world, &mut silenced, Fought::Won, &[], 0);
    assert_eq!(silenced.potions, ids(&["spark"]));

    // A relic unbinds the run.
    let mut unbound = against(&world, "iconoclast");
    outfit(&mut unbound);
    unbound.relics.push("counter_charm".to_string());
    assert!(bans_shown(&world, &unbound).is_empty());
    assert_eq!(id_of(&world, &unbound, rook), "rook__lantern__keen_eyed");
}

/// What roadmap 67 tells of a battle is the enemy's ban and the way round it. Where the enemy
/// stands and how many it brings of a kind stays with the host: another army of the same kinds
/// shows the same.
#[test]
fn the_view_of_a_battle_says_nothing_of_where_the_enemy_stands() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = against(&world, "inquisitors");
    run.battle_mut().expect("a battle waits").detour = Some("gold_vein".to_string());
    let shown = run.view(&world);
    let StageView::Battle { enemy, .. } = &shown.stage else {
        panic!("the view of a battle")
    };
    assert_eq!(
        (shown.bans.as_slice(), shown.detour.as_deref()),
        (&[Ban::Marks][..], Some("gold_vein"))
    );
    let mut once = enemy.clone();
    once.dedup();
    assert_eq!(&once, enemy, "each kind is named once");

    let mut other = run.clone();
    let battle = other.battle_mut().expect("a battle waits");
    let (first, second) = (battle.enemy[0].slot, battle.enemy[1].slot);
    (battle.enemy[0].slot, battle.enemy[1].slot) = (second, first);
    let free = (0..16).find(|slot| battle.enemy.iter().all(|placed| placed.slot != *slot));
    let piece = battle.enemy.last().expect("an enemy piece").piece.clone();
    battle.enemy.push(Placed {
        slot: free.expect("a free square"),
        piece,
    });
    assert_ne!(other, run);
    assert_eq!(other.view(&world), shown);
}

#[test]
fn a_plain_battle_may_be_passed_by_on_a_detour() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    // The first battle of sixty runs of a mode: the first floor of a way is all battles.
    let first = |mode: &str| -> Vec<Run> {
        let rules = world
            .data
            .modes
            .iter()
            .find(|rules| rules.id == mode)
            .expect("the mode");
        let army = &world.data.warbands_of(rules).next().expect("an army").id;
        let begun = (1..=60).map(|seed| Run::begin(&world, mode, army, seed).expect("a run begins"));
        begun
            .map(|mut run| {
                let node = u32::from(run.reachable()[0]);
                run.act(&world, &Action::Go { node }).expect("a step is taken");
                run
            })
            .collect()
    };
    let runs = first("tower");
    let with_detour = runs.iter().filter(|run| run.detour().is_some()).count();
    assert!((5..=30).contains(&with_detour), "{with_detour} of sixty battles");
    let run = runs.into_iter().find(|run| run.detour().is_some()).expect("a detour");
    let id = run.detour().expect("a detour").to_string();
    assert_eq!(run.view(&world).detour.as_deref(), Some(id.as_str()));
    assert!(world.codex().detours.iter().any(|entry| entry.id == id));

    // It is there until the battle was fought once.
    let mut fought = run.clone();
    fight(&world, &mut fought, Fought::Lost, &[], 0);
    assert_eq!(fought.detour(), None);
    assert!(fought.act(&world, &Action::Detour).is_err());
    // An enemy drawn anew for a higher stake leaves it where it was.
    let mut raised = first("gamble")
        .into_iter()
        .find(|run| run.detour().is_some() && run.may_raise(&world))
        .expect("a detour in a mode of stakes");
    let way = raised.detour().expect("a detour").to_string();
    raised.act(&world, &Action::Raise).expect("the stake is raised");
    assert_eq!(raised.detour(), Some(way.as_str()));

    // Every detour of the catalog can be taken: the battle is passed by, and is no battle won.
    for detour in &world.data.detours {
        let mut passed = run.clone();
        passed.battle_mut().expect("a battle waits").detour = Some(detour.id.clone());
        let floor = passed.floor;
        passed
            .act(&world, &Action::Detour)
            .unwrap_or_else(|error| panic!("{}: {error}", detour.id));
        assert!(!matches!(passed.stage, Stage::Battle(_)), "{}", detour.id);
        assert_eq!((passed.stats.detours, passed.stats.battles), (1, 0), "{}", detour.id);
        assert_eq!(
            passed.floor, floor,
            "{}: the step is done, the next one is not taken",
            detour.id
        );
        assert!(!passed.notes.is_empty(), "{}", detour.id);
    }

    // No way leads round an elite, a boss or a trial.
    for kind in [NodeKind::Elite, NodeKind::Boss, NodeKind::Trial] {
        for seed in [3, 11] {
            let mut run = Run::begin(&world, "tower", "guard", seed).expect("a run begins");
            if walk_to(&world, &mut run, kind) {
                assert_eq!(run.detour(), None, "{kind:?}");
                assert!(run.act(&world, &Action::Detour).is_err());
            }
        }
    }
}

/// Walks on, taking nothing, until `run` stands before a battle. `false`: the run is over.
fn to_battle(world: &World, run: &mut Run) -> bool {
    for _ in 0..60 {
        let action = match &run.stage {
            Stage::Battle(_) => return true,
            Stage::Over { .. } => return false,
            Stage::Path => Action::Go {
                node: u32::from(run.reachable()[0]),
            },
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

#[test]
fn a_mode_without_detours_has_the_runs_it_had() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut plain: QuestData = world.data.clone();
    for mode in &mut plain.modes {
        mode.detours = 0;
    }
    let with_detours: Vec<_> = world.data.modes.iter().filter(|mode| mode.detours > 0).collect();
    assert!(with_detours.len() >= 4, "{} modes", with_detours.len());
    let before = World::new(&plain, catalog.sources(), catalog.boards(), catalog.modes(), &|id| {
        catalog.mode(id)
    })
    .expect("the world without detours");
    let mut met = 0;
    for mode in with_detours {
        let warband = world.data.warbands_of(mode).next().expect("an army");
        let mode = &mode.id;
        let mut old = Run::begin(&before, mode, &warband.id, 31).expect("a run begins");
        let mut new = Run::begin(&world, mode, &warband.id, 31).expect("a run begins");
        for _ in 0..8 {
            let (more, also) = (to_battle(&before, &mut old), to_battle(&world, &mut new));
            assert_eq!(more, also, "{mode}");
            if !more {
                break;
            }
            // The detour is all that differs, as long as nobody takes it.
            let battle = new.battle_mut().expect("a battle waits");
            met += usize::from(battle.detour.take().is_some());
            assert_eq!(old, new, "{mode}: the same run");
            fight(&before, &mut old, Fought::Won, &[], 3);
            fight(&world, &mut new, Fought::Won, &[], 3);
        }
        assert_eq!(old, new, "{mode}: the same run");
    }
    assert!(met > 0, "no battle had a detour");
}

#[test]
fn tonics_and_events_ally_engrave_decorate_and_clone() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = Run::begin(&world, "tower", "guard", 7).expect("a run begins");
    let leader = run.leader(&world).expect("a leader").id;
    let drink = |run: &mut Run, tonic: &str| {
        run.potions = ids(&[tonic]);
        run.act(&world, &Action::Drink { potion: 0 })
            .unwrap_or_else(|error| panic!("{tonic}: {error}"));
    };

    // The leader joins the race or class the army has the most different pieces of.
    assert_eq!(id_of(&world, &run, leader), "king");
    let own = world.piece("king").expect("the king").traits.clone();
    let counts = traits_of(&world, &run);
    let most = counts
        .iter()
        .filter(|count| !own.contains(&count.id))
        .map(|count| count.pieces.len())
        .max()
        .expect("a race or class the king is not of");
    drink(&mut run, "alliance_wine");
    let ally = run.allies.first().expect("an ally").clone();
    assert_eq!(run.view(&world).allies, std::slice::from_ref(&ally));
    assert_eq!(id_of(&world, &run, leader), "king__blessed");
    let joined = traits_of(&world, &run);
    let count = joined.iter().find(|count| count.id == ally).expect("the ally counts");
    assert_eq!(count.pieces.len(), most + 1);
    assert!(count.pieces.iter().any(|id| id == "king"));
    // A second alliance is with another one.
    drink(&mut run, "alliance_wine");
    assert!(run.allies.len() == 2 && run.allies[0] != run.allies[1]);

    // As much gold again as the run holds, forty at most.
    run.gold = 25;
    drink(&mut run, "misers_draught");
    assert_eq!(run.gold, 50);
    drink(&mut run, "misers_draught");
    assert_eq!(run.gold, 90);

    // A mark and a medal for a unit that has none: the leader bears no medal.
    drink(&mut run, "engraving_ink");
    let marked: Vec<&chess_quest::Unit> = run.roster.iter().filter(|unit| unit.mark.is_some()).collect();
    assert_eq!(marked.len(), 1);
    let mark = marked[0].mark.as_deref().expect("a mark");
    assert!(id_of(&world, &run, marked[0].id).contains(&format!("__{mark}")));
    for _ in 1..run.roster.len() {
        drink(&mut run, "toast_of_honour");
    }
    assert!(
        run.roster
            .iter()
            .all(|unit| unit.medal.is_some() != (unit.id == leader))
    );
    run.potions = ids(&["toast_of_honour"]);
    let error = run
        .act(&world, &Action::Drink { potion: 0 })
        .expect_err("nobody is left to decorate");
    assert!(error.contains("would change nothing"), "{error}");

    // Another unit of the dearest piece, which wears and bears nothing.
    let units = run.roster.len();
    drink(&mut run, "mirror_water");
    let twin = run.roster.last().expect("a unit");
    assert_eq!(run.roster.len(), units + 1);
    assert_eq!(
        (twin.piece.as_str(), &twin.mark, &twin.medal, &twin.gear),
        ("rook", &None, &None, &None)
    );

    // Gold for the head of the next boss.
    let mut boss = standing_on(&world, "tower", NodeKind::Boss);
    let plain = won(&world, &boss, &|_| {}, &[]).gold;
    boss.pledged = 80;
    assert_eq!(boss.view(&world).pledged, 80);
    let paid = won(&world, &boss, &|_| {}, &[]);
    assert_eq!((paid.gold, paid.pledged), (plain + 80, 0));
    let mut plain_battle = at_first_battle(&world);
    plain_battle.pledged = 80;
    fight(&world, &mut plain_battle, Fought::Won, &[], 0);
    assert_eq!(plain_battle.pledged, 80, "a plain battle is no boss");
}

#[test]
fn an_event_takes_all_the_gold_or_clones_for_a_life() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let at_event = |id: &str| {
        let mut run = standing_on(&world, "tower", NodeKind::Event);
        assert!(world.data.event(id).is_some(), "the event '{id}'");
        run.stage = Stage::Event { id: id.to_string() };
        run
    };
    let mut run = at_event("spectre");
    run.gold = 77;
    run.act(&world, &Action::Answer { option: 0 }).expect("the bargain");
    assert_eq!(run.gold, 0);
    assert!(matches!(groups(&run)[0].loot[..], [Loot::Relic { .. }, ..]));

    let mut run = at_event("medal_foundry");
    run.act(&world, &Action::Answer { option: 1 }).expect("a medal");
    assert!(matches!(groups(&run)[0].loot[..], [Loot::Medal { .. }]));

    let mut run = at_event("twin_mirror");
    run.lives = 2;
    let units = run.roster.len();
    run.act(&world, &Action::Answer { option: 1 })
        .expect("the twin steps out");
    assert_eq!((run.roster.len(), run.lives), (units + 1, 1));
    // With nobody to copy the answer is refused, and the other one is open.
    let mut alone = at_event("twin_mirror");
    let leader = alone.leader(&world).expect("a leader").id;
    alone.roster.retain(|unit| unit.id == leader);
    let before = alone.clone();
    assert!(alone.act(&world, &Action::Answer { option: 1 }).is_err());
    assert_eq!(alone, before);
    alone.act(&world, &Action::Answer { option: 0 }).expect("the frame");

    let mut run = at_event("patron");
    run.act(&world, &Action::Answer { option: 1 }).expect("a promise");
    assert_eq!(run.pledged, 80);
}

#[test]
fn a_run_saved_before_medals_bears_its_old_marks_as_medals() {
    let catalog = catalog();
    let world = catalog.quest_world().expect("the world");
    let mut run = at_first_battle(&world);
    let (rook, bishop, knight) = (unit_of(&run, "rook"), unit_of(&run, "bishop"), unit_of(&run, "knight"));
    engrave(&mut run, rook, "gilded");
    engrave(&mut run, bishop, "veteran");
    engrave(&mut run, knight, "keen_eyed");
    let error = run.check(&world).expect_err("they are no marks any more");
    assert!(error.contains("gilded") || error.contains("veteran"), "{error}");
    run.renew(&world);
    run.check(&world).expect("the run goes on");
    let borne = |run: &mut Run, unit: u32| {
        let unit = unit_mut(run, unit);
        (unit.mark.clone(), unit.medal.clone())
    };
    assert_eq!(borne(&mut run, rook), (None, Some("gilded".to_string())));
    assert_eq!(borne(&mut run, bishop), (None, Some("veteran".to_string())));
    assert_eq!(borne(&mut run, knight), (Some("keen_eyed".to_string()), None));
    // What names nothing of the catalog is still refused.
    engrave(&mut run, rook, "no_such_mark");
    run.renew(&world);
    assert!(run.check(&world).is_err());
}

#[test]
fn data_that_cannot_be_is_refused() {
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
        let medal = data.medals.iter().position(|medal| medal.id == id);
        medal.unwrap_or_else(|| panic!("the medal '{id}'"))
    };
    let error = refused(&|data| data.medals[at("gilded")].gold = 0);
    assert!(error.contains("gilded") && error.contains("changes nothing"), "{error}");
    let error = refused(&|data| data.medals[at("flag_bearer")].escort = "king".to_string());
    assert!(error.contains("flag_bearer"), "{error}");
    let error = refused(&|data| data.medals[at("sapper")].lends = "healing_draught".to_string());
    assert!(error.contains("sapper"), "{error}");
    let error = refused(&|data| {
        if let Some(feat) = &mut data.medals[at("pension")].feat {
            feat.effects.clear();
        }
    });
    assert!(error.contains("pension"), "{error}");
    let error = refused(&|data| data.medals[at("golden")].id = "gilded".to_string());
    assert!(error.contains("declared twice"), "{error}");
    let error = refused(&|data| data.detours[0].effects.clear());
    assert!(error.contains(&data.detours[0].id), "{error}");

    // Only a relic copies, and a percentage leaves something.
    let error = refused(&|data| data.curses[0].effect = RelicEffect::Copy);
    assert!(error.contains(&data.curses[0].id), "{error}");
    let mirror = data.relics.iter().position(|relic| relic.effect == RelicEffect::Copy);
    let mirror = mirror.expect("a relic that copies");
    let error = refused(&|data| data.relics[mirror].drawback = Some(RelicEffect::Copy));
    assert!(error.contains(&data.relics[mirror].id), "{error}");
    let error = refused(&|data| {
        for relic in &mut data.relics {
            if let RelicEffect::Cheaper { percent, .. } = &mut relic.effect {
                *percent = 100;
            }
        }
    });
    assert!(error.contains("leaves nothing"), "{error}");

    // Detours are for the modes whose battles cost a life, and there must be some to draw.
    let mode = |id: &str| {
        let mode = data.modes.iter().position(|mode| mode.id == id);
        mode.unwrap_or_else(|| panic!("the mode '{id}'"))
    };
    let error = refused(&|data| data.modes[mode("league")].detours = 20);
    assert!(error.contains("league"), "{error}");
    let error = refused(&|data| data.modes[mode("tower")].detours = 101);
    assert!(error.contains("tower"), "{error}");
    let error = refused(&|data| data.detours.clear());
    assert!(error.contains("[[detour]]"), "{error}");
}
