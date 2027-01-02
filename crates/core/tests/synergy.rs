//! Roadmaps 52 and 56: races and classes, whose tiers an army reaches with enough different pieces.

mod common;

use chess_core::{
    Boon, Color, GameState, Ground, MADE_SEPARATOR, Move, PieceDef, Rng, Sources, TraitCount, TraitDef, Variant,
    VariantDef, ViewCell, add_synergy, base_id, count_traits, view_for,
};
use common::{build, cell, custom_def, mv, piece_defs, play, sq, tile_defs};

/// The race `beast` and the class `rider`, small enough to be followed by hand.
fn traits() -> Vec<TraitDef> {
    let texts = [
        r#"
        id = "beast"
        axis = "race"
        order = 1
        name = "Thú"
        name_en = "Beasts"
        description = "Thú"
        description_en = "Beasts"
        icon = "bull"
        [[tiers]]
        count = 2
        description = "Lùi"
        description_en = "Back"
        [tiers.boon]
        value = 10
        [[tiers.boon.moves]]
        kind = "leap"
        vectors = [[0, -1]]
        mode = "move"
        [[tiers]]
        count = 3
        description = "Chết theo"
        description_en = "Takes along"
        boon = { kills_captor = true }
        "#,
        r#"
        id = "rider"
        axis = "class"
        order = 1
        name = "Kỵ"
        name_en = "Riders"
        description = "Kỵ"
        description_en = "Riders"
        icon = "horse"
        [[tiers]]
        count = 2
        description = "Học"
        description_en = "Learns"
        boon = { after_capture = { moves_of = "commoner", value = 100 } }
        "#,
        r#"
        id = "leader"
        axis = "class"
        order = 2
        name = "Tướng"
        name_en = "Leaders"
        description = "Tướng"
        description_en = "Leaders"
        icon = "crown"
        [[tiers]]
        count = 2
        description = "Hồi sinh"
        description_en = "Comes back"
        to = "army"
        max_cost = 100
        boon = { revives_as = "self" }
        "#,
    ];
    let known = pieces();
    texts
        .iter()
        .map(|text| {
            let def = TraitDef::from_toml(text).expect("test trait parses");
            def.check(&known).expect("test trait is right");
            def
        })
        .collect()
}

/// The shipped pieces, sorted anew: knights are riding beasts, bishops riders, rooks beasts, queens
/// and kings leaders and beasts.
fn pieces() -> Vec<PieceDef> {
    let mut pieces = piece_defs();
    for piece in &mut pieces {
        piece.traits = match piece.id.as_str() {
            "knight" => vec!["beast", "rider"],
            "bishop" => vec!["rider"],
            "rook" => vec!["beast"],
            "queen" | "king" => vec!["beast", "leader"],
            _ => vec![],
        }
        .into_iter()
        .map(str::to_string)
        .collect();
    }
    pieces
}

fn with_traits(def: &VariantDef) -> Result<Variant, String> {
    let (pieces, tiles, traits) = (pieces(), tile_defs(), traits());
    let sources = Sources {
        pieces: &pieces,
        tiles: &tiles,
        variants: &[],
        guests: chess_core::Guests::All,
        old_rounds: false,
        traits: &traits,
    };
    let mut def = def.clone();
    add_synergy(&mut def, &sources).map_err(|error| error.to_string())?;
    Variant::build(&def, &pieces, &tiles).map_err(|error| error.to_string())
}

fn game(fog: bool, setup: [&str; 8]) -> Variant {
    with_traits(&custom_def(8, fog, &setup)).expect("the game is valid")
}

fn reached(variant: &Variant, army: usize) -> Vec<(String, usize, u8)> {
    let synergy = variant.info().synergy.expect("traits count here");
    let count = |count: &TraitCount| (count.id.clone(), count.pieces.len(), count.reached);
    synergy.armies[army].iter().map(count).collect()
}

fn kind_on<'a>(variant: &'a Variant, state: &GameState, square: &str) -> &'a str {
    let piece = state.board.get(sq(square)).expect("a piece stands there");
    &variant.kind(piece.kind).id
}

fn moves_from(variant: &Variant, state: &GameState, square: &str) -> Vec<String> {
    let mut moves: Vec<String> = state
        .legal_moves(variant)
        .into_iter()
        .filter(|step: &Move| step.from == sq(square))
        .map(|step| step.to.to_string())
        .collect();
    moves.sort();
    moves.dedup();
    moves
}

#[test]
fn different_pieces_are_counted_and_two_of_a_kind_once() {
    // Two knights, a rook and the king are three beasts; the enemy has a king and pawns.
    let variant = game(false, ["4k3", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RN2K1N1"]);
    assert_eq!(
        reached(&variant, 0),
        [
            ("beast".to_string(), 3, 2),
            ("rider".to_string(), 1, 0),
            ("leader".to_string(), 1, 0)
        ]
    );
    assert_eq!(
        reached(&variant, 1),
        [("beast".to_string(), 1, 0), ("leader".to_string(), 1, 0)]
    );
    let synergy = variant.info().synergy.unwrap();
    let named: Vec<&str> = synergy.traits.iter().map(|info| info.id.as_str()).collect();
    assert_eq!(named, ["beast", "rider", "leader"], "races first, then classes");
}

#[test]
fn a_reached_tier_brings_the_ones_before_it_and_a_leader_gets_nothing() {
    let variant = game(false, ["4k3", "8", "8", "8", "3RK1n1", "8", "8", "1N6"]);
    let state = GameState::new(&variant);
    let rook = variant.kind(state.board.get(sq("d4")).unwrap().kind);
    assert!(rook.kills_captor, "the third beast");
    assert_eq!(rook.source_id(), "rook");
    let king = variant.kind(state.board.get(sq("e4")).unwrap().kind);
    assert_eq!((king.id.as_str(), king.kills_captor), ("king", false));
    // Both sides have two beasts, whose step goes back to where they come from; Black has no third.
    let mut state = state;
    play(&variant, &mut state, &["b1c3", "g4h6"]);
    assert!(moves_from(&variant, &state, "c3").contains(&"c2".to_string()));
    play(&variant, &mut state, &["c3c2"]);
    assert!(moves_from(&variant, &state, "h6").contains(&"h7".to_string()));
    let theirs = variant.kind(state.board.get(sq("h6")).unwrap().kind);
    assert_eq!((theirs.source_id(), theirs.kills_captor), ("knight", false));
}

#[test]
fn a_step_that_only_moves_takes_nothing() {
    let variant = game(false, ["4k3", "8", "8", "8", "3R4", "3p4", "8", "1N2K3"]);
    let state = GameState::new(&variant);
    // The knight could step back onto b0 at most; the rook reaches d3 by its own rule.
    assert!(moves_from(&variant, &state, "d4").contains(&"d3".to_string()));
    let variant = game(false, ["4k3", "8", "8", "2N5", "2p5", "8", "8", "R3K3"]);
    let state = GameState::new(&variant);
    assert!(!moves_from(&variant, &state, "c5").contains(&"c4".to_string()));
}

#[test]
fn a_piece_learns_from_its_first_capture_and_keeps_it() {
    // Knight and bishop: two riders.
    let variant = game(false, ["4k3", "8", "8", "3p4", "8", "2N5", "8", "2B1K3"]);
    let mut state = GameState::new(&variant);
    assert!(!moves_from(&variant, &state, "c3").contains(&"c4".to_string()));
    play(&variant, &mut state, &["c3d5", "e8e7"]);
    let veteran = variant.kind(state.board.get(sq("d5")).unwrap().kind);
    assert_eq!(veteran.source_id(), "knight");
    assert!(veteran.name.ends_with("lão luyện") && veteran.name_en.starts_with("Veteran"));
    assert!(moves_from(&variant, &state, "d5").contains(&"d6".to_string()));
    let known: Vec<String> = variant.info().pieces.iter().map(|piece| piece.id.clone()).collect();
    assert!(known.contains(&veteran.id), "the interface is told about it");
}

#[test]
fn a_piece_that_comes_back_does_so_once() {
    // King and queen: two leaders, so the pawns come back.
    let variant = game(false, ["r3k3", "8", "8", "8", "8", "8", "P7", "3QK3"]);
    let mut state = GameState::new(&variant);
    assert!(kind_on(&variant, &state, "a2").starts_with("pawn__"));
    play(&variant, &mut state, &["e1f1", "a8a2"]);
    let pawns: Vec<_> = state
        .board
        .pieces()
        .filter(|(_, piece)| variant.kind(piece.kind).source_id() == "pawn")
        .collect();
    assert_eq!(pawns.len(), 1, "it came back in the corner");
    let (square, pawn) = pawns[0];
    assert_eq!((square, pawn.color), (sq("a1"), Color::White));
    assert_eq!(variant.kind(pawn.kind).id, "pawn", "as the piece it is without bonuses");
    play(&variant, &mut state, &["f1g1", "a2a1"]);
    assert!(
        state
            .board
            .pieces()
            .all(|(_, piece)| variant.kind(piece.kind).source_id() != "pawn"),
        "the second time it stays dead"
    );
}

#[test]
fn both_sides_may_have_the_same_piece_with_other_bonuses() {
    let variant = game(false, ["1n2k3", "8", "8", "8", "8", "8", "8", "RN2K3"]);
    let state = GameState::new(&variant);
    let (ours, theirs) = (kind_on(&variant, &state, "b1"), kind_on(&variant, &state, "b8"));
    assert_ne!(ours, theirs);
    assert_eq!((base_id(ours), base_id(theirs)), ("knight", "knight"));
    // The letters of the setup stay apart: a position written down and read again is the same.
    let fen = state.to_fen(&variant).expect("the position can be written down");
    let again = GameState::from_fen(&variant, &fen).expect("the position is read again");
    assert_eq!(again.board, state.board);
}

#[test]
fn a_piece_made_for_the_game_counts_as_the_one_it_was_made_from() {
    let known = pieces();
    let find = |id: &str| known.iter().find(|piece| piece.id == id).unwrap().clone();
    let mut geared = find("knight");
    geared.id = format!("knight{MADE_SEPARATOR}iron_boots");
    geared.traits.push("leader".to_string());
    let counts = count_traits(&traits(), Ground::Square, [&find("knight"), &geared, &find("king")]);
    let of = |id: &str| counts.iter().find(|count| count.id == id).unwrap();
    assert_eq!(of("beast").pieces, ["king", "knight"]);
    assert_eq!(of("leader").pieces, ["king", "knight"], "an emblem counts");
    assert_eq!((of("rider").pieces.len(), of("rider").reached), (1, 0));
}

#[test]
fn games_whose_rules_name_pieces_are_refused() {
    let plain = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "RN2K3"]);
    let refuse = |def: VariantDef, word: &str| {
        let error = with_traits(&def).expect_err("this game has no races and classes");
        assert!(error.contains(word), "{error}");
    };
    refuse(
        VariantDef {
            win: "checkmate".to_string(),
            ..plain.clone()
        },
        "royal piece",
    );
    refuse(
        VariantDef {
            drops: Some(Default::default()),
            ..plain.clone()
        },
        "drops",
    );
    refuse(
        VariantDef {
            tables: 2,
            ..plain.clone()
        },
        "two boards",
    );
    // Without the bonuses it is the game it was.
    assert!(build(&plain).info().synergy.is_none());
}

#[test]
fn a_trait_file_with_a_mistake_says_what_is_wrong() {
    let known = pieces();
    let wrong = |change: &dyn Fn(&mut TraitDef), word: &str| {
        let mut def = traits().remove(0);
        change(&mut def);
        let error = def.check(&known).expect_err("a mistake").to_string();
        assert!(error.contains(word), "{error}");
    };
    wrong(&|def| def.tiers.reverse(), "fewest");
    wrong(&|def| def.tiers.clear(), "tiers");
    wrong(&|def| def.tiers[0].boon = Default::default(), "changes nothing");
    wrong(&|def| def.tiers[0].boon.moves_of = "unicorn".to_string(), "unicorn");
    wrong(&|def| def.tiers[0].boon.revives_as = "king".to_string(), "king");
    wrong(&|def| def.name_en.clear(), "both languages");
    assert!(TraitDef::from_toml("id = \"x\"\nspeed = 3").is_err());
}

/// `text` as the changes of a tier.
fn boon(text: &str) -> Boon {
    let tier = format!("count = 2\ndescription = \"x\"\ndescription_en = \"x\"\n[boon]\n{text}");
    toml::from_str::<chess_core::TierDef>(&tier)
        .expect("test tier parses")
        .boon
}

#[test]
fn a_board_with_tiers_of_its_own_has_only_those() {
    let mut def = traits().remove(0);
    let own = |count: u8| {
        let mut tier = def.tiers[0].clone();
        tier.count = count;
        vec![tier]
    };
    let (hexagon, commander) = (own(4), own(5));
    assert!(
        def.tiers_on(Ground::Hexagon).is_empty(),
        "squares say nothing of hexagons"
    );
    assert_eq!(def.tiers_on(Ground::Kingdoms), def.tiers);
    assert_eq!(def.tiers_on(Ground::Commander), def.tiers);
    def.hexagon = hexagon;
    def.commander = commander;
    assert_eq!(def.tiers_on(Ground::Hexagon)[0].count, 4);
    assert_eq!(def.tiers_on(Ground::Commander)[0].count, 5);
    assert_eq!(def.tiers_on(Ground::Kingdoms), def.tiers);
    // A game is told its own tiers, the library all of them.
    assert_eq!(def.info_on(Ground::Commander).tiers[0].count, 5);
    let told: Vec<(Ground, u8)> = def
        .info()
        .elsewhere
        .iter()
        .map(|own| (own.ground, own.tiers[0].count))
        .collect();
    assert_eq!(told, [(Ground::Hexagon, 4), (Ground::Commander, 5)]);
}

/// The troops of Cờ Tư Lệnh have no skills: a tier gives them ways to move and to shoot, and a
/// piece of another game beside them also the skills it may bring there.
#[test]
fn troops_take_ways_to_move_and_no_skills() {
    let known = piece_defs();
    let find = |id: &str| known.iter().find(|piece| piece.id == id);
    let gains =
        boon("sight = 1\nkills_captor = true\nmoves = [{ kind = \"leap\", vectors = [[0, 2]], mode = \"capture\" }]");
    let given = |id: &str, ground: Ground| {
        let source = find(id).expect("a shipped piece");
        (source, gains.given_to(source, ground, find))
    };
    let (source, soldier) = given("infantry", Ground::Commander);
    assert_eq!((soldier.sight, soldier.kills_captor), (source.sight + 1, false));
    let shot = soldier.moves.last().expect("a new rule");
    assert_eq!(soldier.moves.len(), source.moves.len() + 1);
    assert_eq!(
        shot.remote,
        Some(chess_core::Remote::WhenBarred),
        "it shoots at ships like before"
    );
    let (_, guest) = given("knight", Ground::Commander);
    assert!(guest.kills_captor && guest.moves.last().unwrap().remote.is_none());
    let flier = boon("tags = [\"flying\"]").given_to(&guest, Ground::Commander, find);
    assert_eq!(flier.tags, guest.tags, "a flying guest would leave its skills behind");
}

#[test]
fn a_bonus_no_piece_of_a_board_can_have_is_refused() {
    let known = piece_defs();
    let refuse = |ground: Ground, text: &str, word: &str| {
        let mut def = traits().remove(0);
        let mut tier = def.tiers[0].clone();
        tier.boon = boon(text);
        let tiers = match ground {
            Ground::Square => &mut def.tiers,
            Ground::Hexagon => &mut def.hexagon,
            Ground::Kingdoms => &mut def.kingdoms,
            Ground::Commander => &mut def.commander,
        };
        *tiers = vec![tier];
        let error = def.check(&known).expect_err("no piece can have it").to_string();
        assert!(
            error.contains(word) && error.contains(&format!("{ground:?}")),
            "{error}"
        );
    };
    refuse(Ground::Kingdoms, "approaches = true", "approaches");
    refuse(Ground::Kingdoms, "withdraws = true", "withdraws");
    refuse(Ground::Kingdoms, "pinches = true", "pinches");
    refuse(Ground::Commander, "mirrors = true", "mirrors");
    refuse(Ground::Commander, "converts = true", "converts");
    refuse(Ground::Commander, "grants = \"ferz\"", "grants");
    refuse(Ground::Commander, "tags = [\"flying\"]", "flying");
    refuse(Ground::Hexagon, "moves_of = \"ferz\"", "does not stand on this board");
    refuse(
        Ground::Square,
        "moves_of = \"hex_ferz\"",
        "does not stand on this board",
    );
}

/// The skills roadmap 67 lets a bonus bring: each goes to a piece it fits, the greater number
/// stays, and what a piece or a board cannot be with is left out.
#[test]
fn a_bonus_brings_the_skills_of_the_guards_and_of_ultima() {
    let known = piece_defs();
    let find = |id: &str| known.iter().find(|piece| piece.id == id);
    let knight = find("knight").expect("a shipped piece");
    let skills = "guards = 1\nshields = 2\nparalyzes = true\nwithdraws = true\npinches = true\nmirrors = true";
    let skilled = boon(skills).given_to(knight, Ground::Square, find);
    assert_eq!((skilled.guards, skilled.shields), (1, 2));
    assert!(skilled.paralyzes && skilled.withdraws && skilled.pinches && skilled.mirrors);
    skilled.validate().expect("a piece the game plays");
    let again = boon("guards = 2\nshields = 1").given_to(&skilled, Ground::Square, find);
    assert_eq!((again.guards, again.shields), (2, 2), "the greater number stays");

    // More moves in a turn, or a capture that is the last thing the piece does: not both, and
    // neither for a piece that moves again after a capture.
    let fast = boon("steps = 2").given_to(knight, Ground::Square, find);
    assert_eq!(fast.steps, 2);
    fast.validate().expect("a piece the game plays");
    assert_eq!(boon("steps = 3").given_to(&fast, Ground::Square, find).steps, 3);
    assert_eq!(boon("steps = 1").given_to(&fast, Ground::Square, find).steps, 2);
    assert!(!boon("perishes = true").given_to(&fast, Ground::Square, find).perishes);
    let doomed = boon("perishes = true").given_to(knight, Ground::Square, find);
    assert!(doomed.perishes);
    assert_eq!(boon("steps = 2").given_to(&doomed, Ground::Square, find).steps, 1);
    let eager = boon("moves_again = true").given_to(knight, Ground::Square, find);
    let kept = boon("steps = 2\nperishes = true\nsight = 1").given_to(&eager, Ground::Square, find);
    assert_eq!((kept.steps, kept.perishes, kept.sight), (1, false, knight.sight + 1));
    // One that promotes by taking does not turn into what it takes.
    let promoted = known.iter().find(|piece| !piece.promotes_on_capture.is_empty());
    let promoted = promoted.expect("a shipped piece that promotes by taking");
    assert!(!boon("mirrors = true").given_to(promoted, Ground::Square, find).mirrors);

    // Across the seams of Cờ Tam Quốc no piece withdraws or pinches; the rest stays.
    let seams = boon(skills).given_to(knight, Ground::Kingdoms, find);
    assert!(!seams.withdraws && !seams.pinches);
    assert!(seams.paralyzes && seams.mirrors && seams.guards == 1);
    // The troops of Cờ Tư Lệnh take no skills at all; a guest beside them does not mirror.
    let guest = boon(skills).given_to(knight, Ground::Commander, find);
    assert!(!guest.mirrors && guest.paralyzes);
}

/// What a side is told must follow from what it sees: the enemy pieces out of its sight are moved
/// about and exchanged, and the view stays the same.
#[test]
fn the_view_of_a_foggy_game_says_nothing_of_what_is_out_of_sight() {
    let variant = game(
        true,
        ["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"],
    );
    assert!(!reached(&variant, 1).is_empty(), "both armies have bonuses");
    for seed in 0..24 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        for _ in 0..60 {
            if state.outcome.is_some() {
                break;
            }
            for color in [Color::White, Color::Black] {
                let view = view_for(&variant, &state, color);
                let mut hidden = state.clone();
                let mut moved = false;
                for rank in 0..8 {
                    for file in 0..8 {
                        let square = chess_core::Square::new(file, rank);
                        let fogged = matches!(cell(&view, &square.to_string()), ViewCell::Fog);
                        let piece = hidden.board.get(square);
                        let plain = piece.filter(|piece| piece.color != color && !variant.kind(piece.kind).royal);
                        if fogged && let Some(mut piece) = plain {
                            // Another kind of the same army stands there instead.
                            let other = state.board.pieces().find(|(_, other)| {
                                other.color != color && other.kind != piece.kind && !variant.kind(other.kind).royal
                            });
                            if let Some((_, other)) = other {
                                piece.kind = other.kind;
                                hidden.board.set(square, Some(piece));
                                moved = true;
                            }
                        }
                    }
                }
                if moved {
                    let told = view_for(&variant, &hidden, color);
                    assert_eq!(told.cells, view.cells, "seed {seed}");
                    assert_eq!(told.legal_moves, view.legal_moves, "seed {seed}");
                }
            }
            let moves = state.legal_moves(&variant);
            let choice = moves[rng.index(moves.len())].clone();
            state.apply(&variant, &choice).expect("generated moves are legal");
        }
    }
}

#[test]
fn games_with_bonuses_are_played_to_the_end() {
    let variant = game(
        false,
        ["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"],
    );
    for seed in 0..20 {
        let state = common::random_game(&variant, seed);
        assert!(state.outcome.is_some());
    }
    assert_eq!(mv("e2e4").to_string(), "e2e4");
}
