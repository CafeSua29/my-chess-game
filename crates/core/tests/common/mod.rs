//! Shared fixtures. The data files are embedded at compile time, so the core still does no I/O.
#![allow(dead_code)]

use chess_core::{
    AmbushRules, GameState, Move, PieceDef, PlayerView, Rng, Square, TileDef, Variant, VariantDef, ViewCell,
};

macro_rules! data {
    ($path:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/", $path))
    };
}

/// Every shipped piece file.
pub const PIECE_FILES: [&str; 412] = [
    data!("pieces/advancer.toml"),
    data!("pieces/advisor.toml"),
    data!("pieces/aegis.toml"),
    data!("pieces/air_force.toml"),
    data!("pieces/air_force_hero.toml"),
    data!("pieces/alchemist.toml"),
    data!("pieces/alfil.toml"),
    data!("pieces/alfil_rider.toml"),
    data!("pieces/alibaba.toml"),
    data!("pieces/amazon.toml"),
    data!("pieces/antelope.toml"),
    data!("pieces/anti_air.toml"),
    data!("pieces/anti_air_hero.toml"),
    data!("pieces/archbishop.toml"),
    data!("pieces/archer.toml"),
    data!("pieces/arquebusier.toml"),
    data!("pieces/artillery.toml"),
    data!("pieces/artillery_hero.toml"),
    data!("pieces/assassin.toml"),
    data!("pieces/aurochs.toml"),
    data!("pieces/baidaq.toml"),
    data!("pieces/banqi_advisor.toml"),
    data!("pieces/banqi_cannon.toml"),
    data!("pieces/banqi_chariot.toml"),
    data!("pieces/banqi_covered.toml"),
    data!("pieces/banqi_elephant.toml"),
    data!("pieces/banqi_general.toml"),
    data!("pieces/banqi_horse.toml"),
    data!("pieces/banqi_soldier.toml"),
    data!("pieces/banshee.toml"),
    data!("pieces/barc.toml"),
    data!("pieces/barricade.toml"),
    data!("pieces/basilisk.toml"),
    data!("pieces/bat.toml"),
    data!("pieces/battering_ram.toml"),
    data!("pieces/beacon.toml"),
    data!("pieces/bear.toml"),
    data!("pieces/bede.toml"),
    data!("pieces/behemoth.toml"),
    data!("pieces/berolina_pawn.toml"),
    data!("pieces/berserker.toml"),
    data!("pieces/bia.toml"),
    data!("pieces/bishop.toml"),
    data!("pieces/bishop_hopper.toml"),
    data!("pieces/bison.toml"),
    data!("pieces/blind_tiger.toml"),
    data!("pieces/blinker.toml"),
    data!("pieces/bombardier.toml"),
    data!("pieces/bowman.toml"),
    data!("pieces/brute_left.toml"),
    data!("pieces/brute_right.toml"),
    data!("pieces/buffalo.toml"),
    data!("pieces/caliph.toml"),
    data!("pieces/camel.toml"),
    data!("pieces/camel_rider.toml"),
    data!("pieces/cannon.toml"),
    data!("pieces/canvasser.toml"),
    data!("pieces/carpenter.toml"),
    data!("pieces/catapult.toml"),
    data!("pieces/cavalier.toml"),
    data!("pieces/centaur.toml"),
    data!("pieces/centurion.toml"),
    data!("pieces/chameleon.toml"),
    data!("pieces/champion.toml"),
    data!("pieces/chancellor.toml"),
    data!("pieces/changeling.toml"),
    data!("pieces/charger.toml"),
    data!("pieces/charging_knight.toml"),
    data!("pieces/charging_rook.toml"),
    data!("pieces/chariot.toml"),
    data!("pieces/chariot_soldier.toml"),
    data!("pieces/charmer.toml"),
    data!("pieces/checker.toml"),
    data!("pieces/checker_king.toml"),
    data!("pieces/chimera.toml"),
    data!("pieces/circular_pawn_left.toml"),
    data!("pieces/circular_pawn_right.toml"),
    data!("pieces/colonel.toml"),
    data!("pieces/comet.toml"),
    data!("pieces/commander.toml"),
    data!("pieces/commoner.toml"),
    data!("pieces/conjurer.toml"),
    data!("pieces/coordinator.toml"),
    data!("pieces/copper.toml"),
    data!("pieces/crab.toml"),
    data!("pieces/crane.toml"),
    data!("pieces/cricket.toml"),
    data!("pieces/crown_prince.toml"),
    data!("pieces/cyclops.toml"),
    data!("pieces/dabbaba.toml"),
    data!("pieces/dabbaba_rider.toml"),
    data!("pieces/djinn.toml"),
    data!("pieces/dog.toml"),
    data!("pieces/doppel.toml"),
    data!("pieces/dragon.toml"),
    data!("pieces/dragon_horse.toml"),
    data!("pieces/dragon_king.toml"),
    data!("pieces/drake.toml"),
    data!("pieces/draughts_man.toml"),
    data!("pieces/druid.toml"),
    data!("pieces/drummer.toml"),
    data!("pieces/drunk_elephant.toml"),
    data!("pieces/duelist.toml"),
    data!("pieces/eagle.toml"),
    data!("pieces/egg.toml"),
    data!("pieces/elephant.toml"),
    data!("pieces/ember.toml"),
    data!("pieces/emperor.toml"),
    data!("pieces/enchanter.toml"),
    data!("pieces/engineer.toml"),
    data!("pieces/engineer_hero.toml"),
    data!("pieces/english_king.toml"),
    data!("pieces/english_man.toml"),
    data!("pieces/evil_wolf.toml"),
    data!("pieces/fad.toml"),
    data!("pieces/ferz.toml"),
    data!("pieces/fibnif.toml"),
    data!("pieces/firebird.toml"),
    data!("pieces/fiveleaper.toml"),
    data!("pieces/flag.toml"),
    data!("pieces/flamingo.toml"),
    data!("pieces/flying_dragon.toml"),
    data!("pieces/flying_king.toml"),
    data!("pieces/flying_ox.toml"),
    data!("pieces/flying_stag.toml"),
    data!("pieces/free_boar.toml"),
    data!("pieces/frog.toml"),
    data!("pieces/frost_giant.toml"),
    data!("pieces/fugitive.toml"),
    data!("pieces/gecko.toml"),
    data!("pieces/general.toml"),
    data!("pieces/ghost.toml"),
    data!("pieces/giraffe.toml"),
    data!("pieces/gnu.toml"),
    data!("pieces/go_between.toml"),
    data!("pieces/gold.toml"),
    data!("pieces/golem.toml"),
    data!("pieces/goose.toml"),
    data!("pieces/gorgon.toml"),
    data!("pieces/grand_leaper.toml"),
    data!("pieces/grasshopper.toml"),
    data!("pieces/griffon.toml"),
    data!("pieces/guardian.toml"),
    data!("pieces/halberdier.toml"),
    data!("pieces/half_duck.toml"),
    data!("pieces/harbinger.toml"),
    data!("pieces/harpooner.toml"),
    data!("pieces/harrier.toml"),
    data!("pieces/hawk.toml"),
    data!("pieces/headquarters.toml"),
    data!("pieces/headquarters_hero.toml"),
    data!("pieces/heir.toml"),
    data!("pieces/herald.toml"),
    data!("pieces/heron.toml"),
    data!("pieces/hex_advancer.toml"),
    data!("pieces/hex_aegis.toml"),
    data!("pieces/hex_amazon.toml"),
    data!("pieces/hex_archbishop.toml"),
    data!("pieces/hex_assassin.toml"),
    data!("pieces/hex_battering_ram.toml"),
    data!("pieces/hex_behemoth.toml"),
    data!("pieces/hex_berolina.toml"),
    data!("pieces/hex_bishop.toml"),
    data!("pieces/hex_camel.toml"),
    data!("pieces/hex_cannon.toml"),
    data!("pieces/hex_chameleon.toml"),
    data!("pieces/hex_chancellor.toml"),
    data!("pieces/hex_charger.toml"),
    data!("pieces/hex_charmer.toml"),
    data!("pieces/hex_comet.toml"),
    data!("pieces/hex_cricket.toml"),
    data!("pieces/hex_dabbaba.toml"),
    data!("pieces/hex_dragon.toml"),
    data!("pieces/hex_elephant.toml"),
    data!("pieces/hex_ferz.toml"),
    data!("pieces/hex_flying_ox.toml"),
    data!("pieces/hex_fugitive.toml"),
    data!("pieces/hex_gold.toml"),
    data!("pieces/hex_gorgon.toml"),
    data!("pieces/hex_grand_leaper.toml"),
    data!("pieces/hex_guard.toml"),
    data!("pieces/hex_horse.toml"),
    data!("pieces/hex_immobilizer.toml"),
    data!("pieces/hex_inquisitor.toml"),
    data!("pieces/hex_jailer.toml"),
    data!("pieces/hex_king.toml"),
    data!("pieces/hex_knight.toml"),
    data!("pieces/hex_lance.toml"),
    data!("pieces/hex_leaper.toml"),
    data!("pieces/hex_lion.toml"),
    data!("pieces/hex_ma.toml"),
    data!("pieces/hex_nightrider.toml"),
    data!("pieces/hex_paoche.toml"),
    data!("pieces/hex_pawn.toml"),
    data!("pieces/hex_phalanx.toml"),
    data!("pieces/hex_phantom.toml"),
    data!("pieces/hex_po.toml"),
    data!("pieces/hex_queen.toml"),
    data!("pieces/hex_ram.toml"),
    data!("pieces/hex_rook.toml"),
    data!("pieces/hex_sergeant.toml"),
    data!("pieces/hex_shield_wall.toml"),
    data!("pieces/hex_silver.toml"),
    data!("pieces/hex_squire.toml"),
    data!("pieces/hex_stalker.toml"),
    data!("pieces/hex_titan.toml"),
    data!("pieces/hex_umbra.toml"),
    data!("pieces/hex_vao.toml"),
    data!("pieces/hex_wazir.toml"),
    data!("pieces/horned_falcon.toml"),
    data!("pieces/horse.toml"),
    data!("pieces/hunter.toml"),
    data!("pieces/hydra.toml"),
    data!("pieces/immobilizer.toml"),
    data!("pieces/infantry.toml"),
    data!("pieces/infantry_hero.toml"),
    data!("pieces/inquisitor.toml"),
    data!("pieces/iron.toml"),
    data!("pieces/jailer.toml"),
    data!("pieces/janggi_cannon.toml"),
    data!("pieces/janggi_elephant.toml"),
    data!("pieces/janggi_soldier.toml"),
    data!("pieces/jester.toml"),
    data!("pieces/juggernaut.toml"),
    data!("pieces/kamikaze.toml"),
    data!("pieces/kangaroo.toml"),
    data!("pieces/khon.toml"),
    data!("pieces/king.toml"),
    data!("pieces/kingdom_banner.toml"),
    data!("pieces/kingdom_general.toml"),
    data!("pieces/kirin.toml"),
    data!("pieces/knight.toml"),
    data!("pieces/knight_hopper.toml"),
    data!("pieces/kraken.toml"),
    data!("pieces/lance.toml"),
    data!("pieces/lancer.toml"),
    data!("pieces/leo.toml"),
    data!("pieces/leon.toml"),
    data!("pieces/leopard.toml"),
    data!("pieces/lion.toml"),
    data!("pieces/lion_hopper.toml"),
    data!("pieces/locust.toml"),
    data!("pieces/long_leaper.toml"),
    data!("pieces/lure.toml"),
    data!("pieces/lurker.toml"),
    data!("pieces/lynx.toml"),
    data!("pieces/mage.toml"),
    data!("pieces/mammoth.toml"),
    data!("pieces/manticore.toml"),
    data!("pieces/marauder.toml"),
    data!("pieces/marcher.toml"),
    data!("pieces/marquis.toml"),
    data!("pieces/marshal.toml"),
    data!("pieces/martyr.toml"),
    data!("pieces/mason.toml"),
    data!("pieces/mesmer.toml"),
    data!("pieces/militia.toml"),
    data!("pieces/militia_hero.toml"),
    data!("pieces/mimic.toml"),
    data!("pieces/minotaur.toml"),
    data!("pieces/mirage.toml"),
    data!("pieces/missile.toml"),
    data!("pieces/missile_hero.toml"),
    data!("pieces/mistweaver.toml"),
    data!("pieces/multi_general.toml"),
    data!("pieces/nao.toml"),
    data!("pieces/navy.toml"),
    data!("pieces/navy_hero.toml"),
    data!("pieces/necromancer.toml"),
    data!("pieces/nightblade.toml"),
    data!("pieces/nightmare.toml"),
    data!("pieces/nightrider.toml"),
    data!("pieces/okapi.toml"),
    data!("pieces/oracle.toml"),
    data!("pieces/osprey.toml"),
    data!("pieces/owl.toml"),
    data!("pieces/palace_cannon.toml"),
    data!("pieces/palace_chariot.toml"),
    data!("pieces/palace_general.toml"),
    data!("pieces/palace_guard.toml"),
    data!("pieces/palace_soldier.toml"),
    data!("pieces/paladin.toml"),
    data!("pieces/panther.toml"),
    data!("pieces/pawn.toml"),
    data!("pieces/peregrine.toml"),
    data!("pieces/phalanx.toml"),
    data!("pieces/phantom.toml"),
    data!("pieces/pheasant.toml"),
    data!("pieces/phoenix.toml"),
    data!("pieces/picket.toml"),
    data!("pieces/pikeman.toml"),
    data!("pieces/pilgrim.toml"),
    data!("pieces/pincer.toml"),
    data!("pieces/pirate.toml"),
    data!("pieces/plaguebearer.toml"),
    data!("pieces/priest.toml"),
    data!("pieces/prowler.toml"),
    data!("pieces/quail_left.toml"),
    data!("pieces/quail_right.toml"),
    data!("pieces/queen.toml"),
    data!("pieces/raider.toml"),
    data!("pieces/ranger.toml"),
    data!("pieces/raven.toml"),
    data!("pieces/reaver.toml"),
    data!("pieces/recruiter.toml"),
    data!("pieces/regent.toml"),
    data!("pieces/reverse_chariot.toml"),
    data!("pieces/rhino.toml"),
    data!("pieces/roc.toml"),
    data!("pieces/rook.toml"),
    data!("pieces/rook_hopper.toml"),
    data!("pieces/royal_knight.toml"),
    data!("pieces/rukh.toml"),
    data!("pieces/sage.toml"),
    data!("pieces/sapper.toml"),
    data!("pieces/scarecrow.toml"),
    data!("pieces/scorpion.toml"),
    data!("pieces/scout.toml"),
    data!("pieces/sentinel.toml"),
    data!("pieces/sergeant.toml"),
    data!("pieces/serpent.toml"),
    data!("pieces/shade.toml"),
    data!("pieces/shah.toml"),
    data!("pieces/shield_wall.toml"),
    data!("pieces/shieldbearer.toml"),
    data!("pieces/shifter_bishop.toml"),
    data!("pieces/shifter_knight.toml"),
    data!("pieces/shifter_queen.toml"),
    data!("pieces/shifter_rook.toml"),
    data!("pieces/shogi_bishop.toml"),
    data!("pieces/shogi_knight.toml"),
    data!("pieces/shogi_pawn.toml"),
    data!("pieces/shogi_rook.toml"),
    data!("pieces/short_rook.toml"),
    data!("pieces/shroud.toml"),
    data!("pieces/side_mover.toml"),
    data!("pieces/side_soldier.toml"),
    data!("pieces/siege_ram.toml"),
    data!("pieces/silver.toml"),
    data!("pieces/siren.toml"),
    data!("pieces/skeleton.toml"),
    data!("pieces/skinwalker.toml"),
    data!("pieces/skirmisher.toml"),
    data!("pieces/skyrider.toml"),
    data!("pieces/smoke_rider.toml"),
    data!("pieces/sniper.toml"),
    data!("pieces/soaring_eagle.toml"),
    data!("pieces/soldier.toml"),
    data!("pieces/soothsayer.toml"),
    data!("pieces/spearman.toml"),
    data!("pieces/sphinx.toml"),
    data!("pieces/springbok.toml"),
    data!("pieces/squire.toml"),
    data!("pieces/squire_errant.toml"),
    data!("pieces/squirrel.toml"),
    data!("pieces/stalker.toml"),
    data!("pieces/standard_bearer.toml"),
    data!("pieces/stone.toml"),
    data!("pieces/strategist.toml"),
    data!("pieces/swamp_witch.toml"),
    data!("pieces/tactician.toml"),
    data!("pieces/tank.toml"),
    data!("pieces/tank_hero.toml"),
    data!("pieces/templar.toml"),
    data!("pieces/thief.toml"),
    data!("pieces/threeleaper.toml"),
    data!("pieces/tiger.toml"),
    data!("pieces/titan.toml"),
    data!("pieces/tokin.toml"),
    data!("pieces/torchbearer.toml"),
    data!("pieces/totem.toml"),
    data!("pieces/trebuchet.toml"),
    data!("pieces/trickster.toml"),
    data!("pieces/tripper.toml"),
    data!("pieces/troll.toml"),
    data!("pieces/tusker.toml"),
    data!("pieces/typhoon.toml"),
    data!("pieces/umbra.toml"),
    data!("pieces/undying.toml"),
    data!("pieces/unicorno.toml"),
    data!("pieces/vampire.toml"),
    data!("pieces/vanguard.toml"),
    data!("pieces/vao.toml"),
    data!("pieces/veil.toml"),
    data!("pieces/vertical_mover.toml"),
    data!("pieces/vertical_soldier.toml"),
    data!("pieces/violent_ox.toml"),
    data!("pieces/vise.toml"),
    data!("pieces/war_elephant.toml"),
    data!("pieces/warden.toml"),
    data!("pieces/warhorse.toml"),
    data!("pieces/warlord.toml"),
    data!("pieces/wasp.toml"),
    data!("pieces/water_buffalo.toml"),
    data!("pieces/wazir.toml"),
    data!("pieces/whale.toml"),
    data!("pieces/whirlwind.toml"),
    data!("pieces/white_horse.toml"),
    data!("pieces/wisp.toml"),
    data!("pieces/withdrawer.toml"),
    data!("pieces/wizard.toml"),
    data!("pieces/wolf.toml"),
    data!("pieces/woody_rook.toml"),
    data!("pieces/wraith.toml"),
    data!("pieces/wrestler.toml"),
    data!("pieces/wyrmling.toml"),
    data!("pieces/wyvern.toml"),
    data!("pieces/zealot.toml"),
    data!("pieces/zebra.toml"),
    data!("pieces/zebra_rider.toml"),
    data!("pieces/zurafa.toml"),
    data!("pieces/horde_pawn.toml"),
];

/// The pieces of the hand-made test positions: chess plus the three original pieces. The whole
/// catalog cannot share one variant, because its letters clash.
pub const ALL_PIECE_IDS: [&str; 9] = [
    "pawn", "knight", "bishop", "rook", "queen", "king", "dragon", "mage", "scout",
];

pub const TILE_FILES: [&str; 29] = [
    data!("tiles/rock.toml"),
    data!("tiles/bomb.toml"),
    data!("tiles/water.toml"),
    data!("tiles/wall.toml"),
    data!("tiles/void.toml"),
    data!("tiles/chasm.toml"),
    data!("tiles/forest.toml"),
    data!("tiles/watchtower.toml"),
    data!("tiles/sanctuary.toml"),
    data!("tiles/mud.toml"),
    data!("tiles/current_north.toml"),
    data!("tiles/current_south.toml"),
    data!("tiles/current_east.toml"),
    data!("tiles/current_west.toml"),
    data!("tiles/treasure.toml"),
    data!("tiles/shrine.toml"),
    data!("tiles/lever.toml"),
    data!("tiles/gate.toml"),
    data!("tiles/gate_open.toml"),
    data!("tiles/sea.toml"),
    data!("tiles/ground.toml"),
    data!("tiles/trap.toml"),
    data!("tiles/thin_ice.toml"),
    data!("tiles/cracked_ice.toml"),
    data!("tiles/soft_ground.toml"),
    data!("tiles/sapling.toml"),
    data!("tiles/river_east.toml"),
    data!("tiles/river_west.toml"),
    data!("tiles/duck.toml"),
];

pub fn tile_defs() -> Vec<TileDef> {
    TILE_FILES
        .iter()
        .map(|text| TileDef::from_toml(text).expect("shipped tile files are valid"))
        .collect()
}

pub fn piece_defs() -> Vec<PieceDef> {
    PIECE_FILES
        .iter()
        .map(|text| PieceDef::from_toml(text).expect("shipped piece files are valid"))
        .collect()
}

/// The definition of one of the shipped variants, for tests that change it before building.
pub fn variant_def(id: &str) -> VariantDef {
    let text = match id {
        "fog" => data!("variants/fog.toml"),
        "fantasy-fog" => data!("variants/fantasy-fog.toml"),
        "open" => data!("variants/open.toml"),
        "standard" => data!("variants/standard.toml"),
        "standard-facedown" => data!("variants/standard-facedown.toml"),
        "ambush-fog" => data!("variants/ambush-fog.toml"),
        "rocks-fog" => data!("variants/rocks-fog.toml"),
        "river-10" => data!("variants/river-10.toml"),
        "wild-12" => data!("variants/wild-12.toml"),
        "mega-16" => data!("variants/mega-16.toml"),
        "quake-fog" => data!("variants/quake-fog.toml"),
        "xiangqi" => data!("variants/xiangqi.toml"),
        "xiangqi-facedown" => data!("variants/xiangqi-facedown.toml"),
        "xiangqi-fog" => data!("variants/xiangqi-fog.toml"),
        "shogi-lite" => data!("variants/shogi-lite.toml"),
        "capablanca" => data!("variants/capablanca.toml"),
        "shatranj" => data!("variants/shatranj.toml"),
        "makruk" => data!("variants/makruk.toml"),
        "courier" => data!("variants/courier.toml"),
        "mythic-fog" => data!("variants/mythic-fog.toml"),
        "bestiary-12" => data!("variants/bestiary-12.toml"),
        "chaos-10" => data!("variants/chaos-10.toml"),
        "chaos-fog" => data!("variants/chaos-fog.toml"),
        "dungeon-12" => data!("variants/dungeon-12.toml"),
        "dungeon-fog" => data!("variants/dungeon-fog.toml"),
        "forest-fog" => data!("variants/forest-fog.toml"),
        "sanctum-10" => data!("variants/sanctum-10.toml"),
        "marsh-fog" => data!("variants/marsh-fog.toml"),
        "hill" => data!("variants/hill.toml"),
        "racing-kings" => data!("variants/racing-kings.toml"),
        "horde" => data!("variants/horde.toml"),
        "duck" => data!("variants/duck.toml"),
        "banqi" => data!("variants/banqi.toml"),
        "bughouse" => data!("variants/bughouse.toml"),
        "hill-fog" => data!("variants/hill-fog.toml"),
        "race-fog" => data!("variants/race-fog.toml"),
        "atomic" => data!("variants/atomic.toml"),
        "flag-fog" => data!("variants/flag-fog.toml"),
        "checkers-10" => data!("variants/checkers-10.toml"),
        "builders-fog" => data!("variants/builders-fog.toml"),
        "labyrinth-12" => data!("variants/labyrinth-12.toml"),
        "necropolis-fog" => data!("variants/necropolis-fog.toml"),
        "legends-12" => data!("variants/legends-12.toml"),
        "beasts-10" => data!("variants/beasts-10.toml"),
        "three-kingdoms" => data!("variants/three-kingdoms.toml"),
        "three-kingdoms-fog" => data!("variants/three-kingdoms-fog.toml"),
        "marseillais" => data!("variants/marseillais.toml"),
        "extinction" => data!("variants/extinction.toml"),
        "rifle" => data!("variants/rifle.toml"),
        "knightmate" => data!("variants/knightmate.toml"),
        "arcana" => data!("variants/arcana.toml"),
        "shadows-fog" => data!("variants/shadows-fog.toml"),
        "commander-chess" => data!("variants/commander-chess.toml"),
        "commander-fog" => data!("variants/commander-fog.toml"),
        "commander-total" => data!("variants/commander-total.toml"),
        "commander-total-fog" => data!("variants/commander-total-fog.toml"),
        "conclave-10" => data!("variants/conclave-10.toml"),
        "ultima" => data!("variants/ultima.toml"),
        "andernach" => data!("variants/andernach.toml"),
        "antichess" => data!("variants/antichess.toml"),
        "circe" => data!("variants/circe.toml"),
        "circular" => data!("variants/circular.toml"),
        "byzantine" => data!("variants/byzantine.toml"),
        "monster" => data!("variants/monster.toml"),
        "progressive" => data!("variants/progressive.toml"),
        "three-check" => data!("variants/three-check.toml"),
        "legion-10" => data!("variants/legion-10.toml"),
        "smoke-fog" => data!("variants/smoke-fog.toml"),
        "siege-10" => data!("variants/siege-10.toml"),
        "benedict" => data!("variants/benedict.toml"),
        "checkers" => data!("variants/checkers.toml"),
        "crazyhouse" => data!("variants/crazyhouse.toml"),
        "crazyhouse-fog" => data!("variants/crazyhouse-fog.toml"),
        "draughts-10" => data!("variants/draughts-10.toml"),
        "minishogi" => data!("variants/minishogi.toml"),
        "shogi" => data!("variants/shogi.toml"),
        "chu-shogi" => data!("variants/chu-shogi.toml"),
        "chu-shogi-fog" => data!("variants/chu-shogi-fog.toml"),
        "janggi" => data!("variants/janggi.toml"),
        "glacier-10" => data!("variants/glacier-10.toml"),
        "ruins-fog" => data!("variants/ruins-fog.toml"),
        "red-cliffs" => data!("variants/red-cliffs.toml"),
        "scattered" => data!("variants/scattered.toml"),
        "scattered-cross" => data!("variants/scattered-cross.toml"),
        "scattered-fog" => data!("variants/scattered-fog.toml"),
        "scattered-gates" => data!("variants/scattered-gates.toml"),
        "scattered-gates-hex" => data!("variants/scattered-gates-hex.toml"),
        "scattered-hex" => data!("variants/scattered-hex.toml"),
        "scattered-quake" => data!("variants/scattered-quake.toml"),
        other => panic!("no shipped variant named '{other}'"),
    };
    VariantDef::from_toml(text).expect("shipped variant files parse")
}

/// One of the shipped variants; one with `[scatter]` (roadmap 33) on the map of seed 0.
pub fn variant(id: &str) -> Variant {
    chess_core::scatter::scattered(&variant_def(id), &piece_defs(), &tile_defs(), 0)
        .expect("shipped variant files are valid")
}

/// A shipped variant with another starting position.
pub fn variant_with_setup(id: &str, setup: &[&str]) -> Variant {
    let mut def = variant_def(id);
    def.setup = setup.iter().map(|row| row.to_string()).collect();
    build(&def)
}

/// A variant definition with every shipped piece and the given board. Height is the number of rows.
pub fn custom_def(width: u8, fog: bool, setup: &[&str]) -> VariantDef {
    VariantDef {
        id: "custom".to_string(),
        name: "Custom".to_string(),
        description: "Test position".to_string(),
        width,
        height: u8::try_from(setup.len()).expect("test setups are small"),
        pieces: ALL_PIECE_IDS.iter().map(|id| id.to_string()).collect(),
        fog,
        win: "capture_royal".to_string(),
        max_plies: 300,
        setup: setup.iter().map(|row| row.to_string()).collect(),
        ambush: None,
        ..VariantDef::default()
    }
}

/// Every shipped variant id.
pub const VARIANT_IDS: [&str; 83] = [
    "ambush-fog",
    "andernach",
    "arcana",
    "atomic",
    "beasts-10",
    "benedict",
    "bestiary-12",
    "builders-fog",
    "byzantine",
    "capablanca",
    "chaos-10",
    "chaos-fog",
    "checkers",
    "checkers-10",
    "chu-shogi",
    "chu-shogi-fog",
    "circe",
    "circular",
    "commander-chess",
    "commander-fog",
    "commander-total",
    "commander-total-fog",
    "conclave-10",
    "courier",
    "crazyhouse",
    "crazyhouse-fog",
    "draughts-10",
    "dungeon-12",
    "dungeon-fog",
    "extinction",
    "fantasy-fog",
    "flag-fog",
    "fog",
    "forest-fog",
    "glacier-10",
    "hill",
    "hill-fog",
    "janggi",
    "knightmate",
    "labyrinth-12",
    "legends-12",
    "legion-10",
    "makruk",
    "marseillais",
    "marsh-fog",
    "mega-16",
    "minishogi",
    "monster",
    "mythic-fog",
    "necropolis-fog",
    "open",
    "progressive",
    "quake-fog",
    "race-fog",
    "red-cliffs",
    "rifle",
    "river-10",
    "rocks-fog",
    "ruins-fog",
    "sanctum-10",
    "scattered",
    "scattered-cross",
    "scattered-fog",
    "scattered-gates",
    "scattered-gates-hex",
    "scattered-hex",
    "scattered-quake",
    "shadows-fog",
    "shatranj",
    "shogi",
    "shogi-lite",
    "siege-10",
    "smoke-fog",
    "standard",
    "standard-facedown",
    "three-check",
    "three-kingdoms",
    "three-kingdoms-fog",
    "ultima",
    "wild-12",
    "xiangqi",
    "xiangqi-facedown",
    "xiangqi-fog",
];

/// A variant built from `def` with the shipped pieces and tiles.
pub fn build(def: &VariantDef) -> Variant {
    Variant::build(def, &piece_defs(), &tile_defs()).expect("test variant is valid")
}

/// The error message of building `def` with the shipped pieces and tiles.
pub fn build_error(def: &VariantDef) -> String {
    match Variant::build(def, &piece_defs(), &tile_defs()) {
        Ok(_) => panic!("the variant should have been rejected"),
        Err(error) => error.to_string(),
    }
}

/// An 8-file position with every shipped piece available. The setup still goes through validation,
/// so both sides need a king.
pub fn custom(fog: bool, setup: &[&str]) -> Variant {
    Variant::build(&custom_def(8, fog, setup), &piece_defs(), &tile_defs()).expect("test setup is valid")
}

/// Like [`custom`], with the ambush action: each side may hide `max_hidden` pieces.
pub fn custom_ambush(fog: bool, max_hidden: u8, setup: &[&str]) -> Variant {
    let mut def = custom_def(8, fog, setup);
    def.ambush = Some(AmbushRules { max_hidden });
    Variant::build(&def, &piece_defs(), &tile_defs()).expect("test setup is valid")
}

pub fn sq(text: &str) -> Square {
    Square::parse(text).expect("test square is valid")
}

pub fn mv(text: &str) -> Move {
    Move::parse(text).expect("test move is valid")
}

/// Plays the moves in order, panicking on the first illegal one.
pub fn play(variant: &Variant, state: &mut GameState, moves: &[&str]) {
    for text in moves {
        state
            .apply(variant, &mv(text))
            .unwrap_or_else(|error| panic!("{text} should be legal: {error}"));
    }
}

/// Plays uniformly random moves until the game ends.
pub fn random_game(variant: &Variant, seed: u64) -> GameState {
    let mut rng = Rng::new(seed);
    let mut state = GameState::new(variant);
    while state.outcome.is_none() {
        let moves = state.legal_moves(variant);
        let choice = moves[rng.index(moves.len())].clone();
        state.apply(variant, &choice).expect("generated moves are legal");
    }
    state
}

pub fn cell<'a>(view: &'a PlayerView, square: &str) -> &'a ViewCell {
    let square = sq(square);
    &view.cells[usize::from(square.rank) * usize::from(view.width) + usize::from(square.file)]
}

pub fn count_fog(view: &PlayerView) -> usize {
    view.cells.iter().filter(|cell| matches!(cell, ViewCell::Fog)).count()
}

/// A game of `variant` with the given pieces, White to move: `"Ce1 (NI)j2 tf7"` is a Commander on
/// e1, a ship with troops on j2 and a black tank on f7.
pub fn corps_game(variant: &Variant, pieces: &str) -> GameState {
    let mut rows = vec![vec![String::new(); usize::from(variant.width)]; usize::from(variant.height)];
    for token in pieces.split_whitespace() {
        let at = token
            .find(|c: char| c.is_ascii_digit())
            .map(|digit| digit - 1)
            .expect("a piece, then its square");
        let square = sq(&token[at..]);
        rows[usize::from(square.rank)][usize::from(square.file)] = token[..at].to_string();
    }
    let rows: Vec<String> = rows
        .iter()
        .rev()
        .map(|row| {
            // Counts that follow each other would read as one number.
            let mut text = String::new();
            let mut empty = 0;
            for cell in row {
                if cell.is_empty() {
                    empty += 1;
                } else {
                    if empty > 0 {
                        text += &empty.to_string();
                    }
                    empty = 0;
                    text += cell;
                }
            }
            if empty > 0 {
                text += &empty.to_string();
            }
            text
        })
        .collect();
    let fen = format!("{} w - - 0 1", rows.join("/"));
    GameState::from_fen(variant, &fen).unwrap_or_else(|error| panic!("{pieces} ({fen}): {error}"))
}
