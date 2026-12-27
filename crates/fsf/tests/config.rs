//! Translating variants and pieces for Fairy-Stockfish. None of these tests needs the engine.

mod common;

use chess_core::{Choices, Color, GameState, PlacedPiece, PositionDef, Variant, VariantDef, view_for};
use chess_fsf::betza::{Moves, from_betza, to_betza};
use chess_fsf::{fsf_section, fsf_variant, is_chess, is_xiangqi, plays, uci_move, view_fen};
use common::{SUPPORTED, catalog, coverage_variants, representable, solo_variant};

/// The variants with fog that the bot plays.
const FOGGY: [&str; 6] = [
    "crazyhouse-fog",
    "fantasy-fog",
    "fog",
    "hill-fog",
    "race-fog",
    "xiangqi-fog",
];

#[test]
fn the_variants_without_fog_that_fit_translate() {
    let catalog = catalog();
    for id in SUPPORTED {
        let variant = catalog.variant(id).expect("catalog variant");
        let fsf = fsf_variant(variant).unwrap_or_else(|reasons| panic!("{id}: {reasons:?}"));
        // These are the engine's own: selected by name, nothing to load.
        let own = [
            ("janggi", "janggi"),
            ("xiangqi", "xiangqi"),
            ("racing-kings", "racingkings"),
            ("horde", "horde"),
        ];
        if let Some((_, name)) = own.iter().find(|(ours, _)| *ours == id) {
            assert!(fsf.builtin && fsf.ini.is_empty() && fsf.name == *name);
            continue;
        }
        assert!(!fsf.builtin);
        // One table of bughouse is the engine's crazyhouse without its captures.
        if id == "bughouse" {
            assert_eq!(fsf.ini, "[fc-bughouse:crazyhouse]\ncapturesToHand = false\n");
            continue;
        }
        assert!(fsf.ini.starts_with(&format!("[fc-{id}]\n")), "{}", fsf.ini);
        assert!(fsf.ini.contains("\nstartFen = "), "{}", fsf.ini);
    }
}

/// Only janggi as the engine has it passes, calls bikjang and counts the pieces kept: a janggi
/// changed in any of these ways is refused, with the rule it cannot play.
#[test]
fn only_the_engines_own_janggi_passes_and_counts() {
    let catalog = catalog();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/variants/janggi.toml");
    let text = std::fs::read_to_string(path).expect("read janggi.toml");
    let changed = |change: fn(&mut VariantDef)| {
        let mut def = VariantDef::from_toml(&text).expect("janggi.toml parses");
        change(&mut def);
        let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("still a variant");
        fsf_variant(&variant)
            .map(|fsf| fsf.name)
            .map_err(|reasons| reasons.join(" "))
    };
    assert_eq!(changed(|_| {}), Ok("janggi".to_string()));
    // Without the lineups it is still the engine's janggi.
    assert_eq!(changed(|def| def.lineups.clear()), Ok("janggi".to_string()));
    let refused = |change: fn(&mut VariantDef), rule: &str| {
        let reasons = changed(change).expect_err(rule);
        assert!(reasons.contains(rule), "{rule}: {reasons}");
    };
    refused(|def| def.points = None, "(pass)");
    refused(
        |def| def.points.as_mut().expect("points").second_tenths = 5,
        "([points])",
    );
    refused(
        |def| {
            *def.points
                .as_mut()
                .expect("points")
                .pieces
                .get_mut("palace_cannon")
                .expect("cannon") = 8
        },
        "([points])",
    );
    // A palace without the diagonal through its centre is another game.
    refused(
        |def| {
            let lines = def
                .zones
                .iter_mut()
                .find(|zone| zone.id == "palace_lines")
                .expect("lines");
            lines.squares.retain(|square| square != "e2");
        },
        "(bikjang)",
    );
}

#[test]
fn every_other_catalog_variant_is_refused_with_reasons() {
    let catalog = catalog();
    for variant in catalog.variants() {
        if SUPPORTED.contains(&variant.id.as_str()) {
            continue;
        }
        let reasons = fsf_variant(variant).expect_err(&variant.id);
        assert!(!reasons.is_empty(), "{}", variant.id);
        assert!(reasons.iter().all(|reason| !reason.is_empty()), "{}", variant.id);
    }
}

/// Roadmap 41: `fsf_variant` still refuses every fog, but the bot plays those that the engine plays with
/// the fog lifted, by judging guesses. The rest is refused for what else is in the way.
#[test]
fn in_the_fog_the_bot_plays_what_the_engine_plays_in_the_open() {
    let catalog = catalog();
    let mut foggy = Vec::new();
    for variant in catalog.variants() {
        let id = variant.id.as_str();
        match plays(variant) {
            Ok(()) if variant.fog => foggy.push(id),
            Ok(()) => assert!(SUPPORTED.contains(&id), "{id}"),
            Err(reasons) => {
                assert!(!SUPPORTED.contains(&id), "{id}: {reasons:?}");
                assert!(!reasons.is_empty(), "{id}");
                assert!(
                    reasons.iter().all(|reason| !reason.contains("sương mù:")),
                    "{id}: {reasons:?}"
                );
            }
        }
    }
    assert_eq!(foggy, FOGGY);
}

#[test]
fn the_reasons_name_the_problem() {
    let catalog = catalog();
    let reasons = |id: &str| {
        fsf_variant(catalog.variant(id).expect("catalog variant"))
            .expect_err(id)
            .join(" ")
    };
    assert!(reasons("fog").contains("sương"));
    assert!(reasons("mega-16").contains("16x16"));
    assert!(reasons("bestiary-12").contains("12x12"));
    assert!(reasons("chaos-10").contains("bản đồ"));
    // Roadmap 22: rules on captures the engine does not have.
    assert!(reasons("benedict").contains("benedict"));
    let international = reasons("draughts-10");
    assert!(
        international.contains("capture_all") && international.contains("max_capture"),
        "{international}"
    );
    let draughts = reasons("checkers-10");
    assert!(
        draughts.contains("forced_capture") && draughts.contains("chain_captures"),
        "{draughts}"
    );
    // Roadmap 20: the new rules and skills.
    assert!(reasons("marseillais").contains("Mỗi lượt đi 2 nước"));
    // Extinction goes with capturing the king, not with checkmate.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/variants/extinction.toml");
    let mut def = VariantDef::from_toml(&std::fs::read_to_string(path).expect("read extinction.toml")).expect("parses");
    def.win = "checkmate".to_string();
    let mated = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("still a variant");
    assert!(
        fsf_variant(&mated)
            .expect_err("refused")
            .join(" ")
            .contains("tuyệt chủng")
    );
    assert!(reasons("rifle").contains("rifle"));
    let arcana = reasons("arcana");
    for id in ["withdrawer", "pincer", "immobilizer", "enchanter"] {
        assert!(arcana.contains(id), "{id}: {arcana}");
    }
    // Roadmap 21.
    assert!(reasons("andernach").contains("andernach"));
    assert!(reasons("circe").contains("circe"));
    assert!(reasons("monster").contains("Trắng đi 2 nước, Đen đi 1 nước"));
    assert!(reasons("progressive").contains("progressive"));
    let ultima = reasons("ultima");
    for skill in ["coordinates", "copies", "jump"] {
        assert!(ultima.contains(skill), "{skill}: {ultima}");
    }
    let siege = reasons("siege-10");
    assert!(siege.contains("pushes") && siege.contains("approaches"), "{siege}");
    assert!(reasons("smoke-fog").contains("sương"));
    let commander = reasons("commander-chess");
    assert!(
        commander.contains("Cờ Tư Lệnh") && commander.contains("[[losses]]"),
        "{commander}"
    );
}

#[test]
fn having_no_move_left_is_translated_as_the_variant_says() {
    let catalog = catalog();
    let ini = |id: &str| {
        fsf_section(catalog.variant(id).expect("catalog variant"))
            .unwrap_or_else(|reasons| panic!("{id}: {reasons:?}"))
            .ini
    };
    for (id, value) in [
        ("standard", "draw"),
        ("xiangqi", "loss"),
        ("shatranj", "loss"),
        ("shogi-lite", "loss"),
    ] {
        let line = format!("stalemateValue = {value}");
        assert!(ini(id).lines().any(|l| l == line), "{id}: no '{line}'");
    }
}

#[test]
fn chess_becomes_the_engine_chess() {
    let catalog = catalog();
    let ini = fsf_variant(catalog.variant("standard").expect("standard"))
        .expect("standard translates")
        .ini;
    for line in [
        "maxFile = 8",
        "maxRank = 8",
        "pawn = p",
        "knight = n",
        "bishop = b",
        "rook = r",
        "queen = q",
        "king = k",
        "doubleStep = true",
        "doubleStepRank = 2",
        "promotionRank = 8",
        "promotionPieceTypes = qrbn",
        "mandatoryPawnPromotion = true",
        "castling = true",
        "castlingKingFile = e",
        "castlingKingsideFile = g",
        "castlingQueensideFile = c",
        "startFen = rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    ] {
        assert!(ini.lines().any(|l| l == line), "missing '{line}' in\n{ini}");
    }
}

#[test]
fn capture_royal_makes_the_king_a_commoner_that_must_survive() {
    let catalog = catalog();
    let ini = fsf_variant(catalog.variant("open").expect("open"))
        .expect("open translates")
        .ini;
    for line in [
        "commoner = k",
        "extinctionValue = loss",
        "extinctionPieceTypes = k",
        "castlingKingPiece = k",
        "nMoveRule = 0",
        "nFoldRule = 0",
    ] {
        assert!(ini.lines().any(|l| l == line), "missing '{line}' in\n{ini}");
    }
    assert!(!ini.lines().any(|l| l.starts_with("king =")), "{ini}");
}

#[test]
fn xiangqi_keeps_its_palace_river_and_generals() {
    let catalog = catalog();
    let xiangqi = catalog.variant("xiangqi").expect("xiangqi");
    let ini = fsf_section(xiangqi).expect("xiangqi translates").ini;
    for line in [
        "maxFile = 9",
        "maxRank = 10",
        // The general steps like a wazir.
        "king = g:W",
        "soldier = s",
        "horse = h",
        "elephant = e",
        "cannon = c",
        "flyingGeneral = true",
        "soldierPromotionRank = 6",
        "mobilityRegionWhiteKing = d1 e1 f1 d2 e2 f2 d3 e3 f3",
        "mobilityRegionBlackKing = d8 e8 f8 d9 e9 f9 d10 e10 f10",
        "mobilityRegionWhiteElephant = a1 b1 c1 d1 e1 f1 g1 h1 i1 a2 b2 c2 d2 e2 f2 g2 h2 i2 a3 b3 c3 d3 e3 f3 g3 h3 i3 a4 b4 c4 d4 e4 f4 g4 h4 i4 a5 b5 c5 d5 e5 f5 g5 h5 i5",
        "castling = false",
    ] {
        assert!(ini.lines().any(|l| l == line), "missing '{line}' in\n{ini}");
    }
    // Fairy-Stockfish 14.0.1 knows no `kingType`.
    assert!(!ini.contains("kingType") && !ini.contains("wazir"), "{ini}");
    // Written like this it is the engine's own xiangqi, which has a network: that one is played.
    let fsf = fsf_variant(xiangqi).expect("xiangqi translates");
    assert!(fsf.builtin && fsf.ini.is_empty() && fsf.name == "xiangqi");
    assert!(is_xiangqi(xiangqi));
}

/// Only xiangqi as the engine has it is played as its `xiangqi`: with another rule it is a section
/// of the file like any variant, and Pikafish is not asked.
#[test]
fn only_the_engines_own_xiangqi_is_played_as_it() {
    let catalog = catalog();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/variants/xiangqi.toml");
    let text = std::fs::read_to_string(path).expect("read xiangqi.toml");
    let changed = |change: fn(&mut VariantDef)| {
        let mut def = VariantDef::from_toml(&text).expect("xiangqi.toml parses");
        change(&mut def);
        let variant = Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("still a variant");
        let fsf = fsf_variant(&variant).unwrap_or_else(|reasons| panic!("{reasons:?}"));
        assert_eq!(fsf.builtin, is_xiangqi(&variant));
        (fsf.builtin, fsf.name)
    };
    assert_eq!(changed(|_| {}), (true, "xiangqi".to_string()));
    // The pieces may stand anywhere, and some kinds may be missing.
    assert_eq!(
        changed(|def| {
            def.pieces.retain(|id| id != "cannon" && id != "advisor");
            def.setup = ["4g4", "9", "9", "s1s1s1s1s", "9", "9", "9", "9", "4R4", "3HG4"]
                .map(String::from)
                .to_vec();
        }),
        (true, "xiangqi".to_string())
    );
    assert_eq!(
        changed(|def| def.stalemate_loses = false),
        (false, "fc-xiangqi".to_string())
    );
    assert_eq!(changed(|def| def.perpetual = None), (false, "fc-xiangqi".to_string()));
    assert_eq!(
        changed(|def| def.repetition = Some(5)),
        (false, "fc-xiangqi".to_string())
    );
}

/// Chess is what an engine of chess plays: the same pieces and rules, wherever the pieces start.
#[test]
fn only_chess_is_chess() {
    let catalog = catalog();
    let chess: Vec<&str> = catalog
        .variants()
        .iter()
        .filter(|variant| is_chess(variant))
        .map(|variant| variant.id.as_str())
        .collect();
    assert_eq!(chess, ["standard"]);
    let classic = catalog.compose("classic", "square-8", 5).expect("the board composes");
    assert!(is_chess(&classic), "the chess of the menu");
    let shuffled = catalog.compose("classic+shuffle", "square-8", 5).expect("it composes");
    assert!(shuffled.fischer_castling && is_chess(&shuffled), "Chess960");
    let mut others = 0;
    for mode in [
        "fog",
        "atomic",
        "checks",
        "drops",
        "duck",
        "stalemate",
        "extinction",
        "forced",
        "custom",
        "double",
        "facedown",
        "giveaway",
        "rifle",
        "circe",
        "andernach",
        "benedict",
        "progressive",
        "terrain",
        "objects",
        "ambush",
        "uneven",
    ] {
        let Ok(variant) = catalog
            .compose(&format!("classic+{mode}"), "square-8", 5)
            .or_else(|_| catalog.compose(mode, "square-8", 5))
        else {
            continue;
        };
        assert!(!is_chess(&variant), "{mode}");
        others += 1;
    }
    assert!(others > 12, "only {others} other games were tried");
    let larger = catalog.compose("classic", "square-10", 5).expect("the board composes");
    assert!(!is_chess(&larger), "ten by ten");

    // A position: the pieces stand anywhere, and some kinds are not there at all.
    let from = |pieces: &str| {
        let words: Vec<&str> = pieces.split_whitespace().collect();
        let pieces = words
            .chunks(3)
            .map(|word| PlacedPiece {
                color: if word[0] == "w" { Color::White } else { Color::Black },
                piece: word[1].to_string(),
                square: word[2].parse().expect("a square"),
            })
            .collect();
        let choices = Choices {
            position: Some(PositionDef {
                pieces,
                to_move: Color::White,
                tiles: Vec::new(),
            }),
            ..Choices::default()
        };
        catalog.compose_with("classic", "square-8", 5, &choices)
    };
    for pieces in [
        "w king g1 b king c8 w rook a1 b rook h8",
        "w king e1 b king e8 w pawn e5 b pawn a7",
        "w king a1 b king h8 w queen d4",
        "w king b2 b king g7 w knight c3 w bishop c1 b pawn h4",
    ] {
        let variant = from(pieces).expect("the position composes");
        assert!(is_chess(&variant), "{pieces}");
    }

    // Any other rule makes it another game.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/variants/standard.toml");
    let text = std::fs::read_to_string(path).expect("read standard.toml");
    let changed = |change: fn(&mut VariantDef)| {
        let mut def = VariantDef::from_toml(&text).expect("standard.toml parses");
        change(&mut def);
        is_chess(&Variant::build(&def, catalog.pieces(), catalog.tiles()).expect("still a variant"))
    };
    assert!(changed(|_| {}));
    assert!(changed(|def| def.setup[1] = "pppp1ppp".to_string()), "a pawn less");
    assert!(!changed(|def| def.stalemate_loses = true));
    assert!(!changed(|def| def.repetition = Some(5)));
    assert!(!changed(|def| def.win = "capture_royal".to_string()));
    assert!(!changed(|def| def.checks_to_win = 3));
}

#[test]
fn shogi_pieces_promote_shogi_style() {
    let catalog = catalog();
    let variant = catalog.variant("shogi-lite").expect("shogi-lite");
    let fsf = fsf_variant(variant).expect("shogi-lite translates");
    assert!(fsf.ini.lines().any(|l| l == "promotionRank = 7"), "{}", fsf.ini);
    assert!(
        fsf.ini.lines().any(|l| l == "mandatoryPiecePromotion = false"),
        "{}",
        fsf.ini
    );
    let promoted = fsf
        .ini
        .lines()
        .find_map(|l| l.strip_prefix("promotedPieceType = "))
        .expect("promotedPieceType");
    for pair in ["s:g", "n:g", "l:g", "p:t"] {
        assert!(promoted.split(' ').any(|p| p == pair), "{promoted}");
    }
    // The tokin moves like a gold, so it needs a piece of its own.
    let tokin = fsf
        .ini
        .lines()
        .find_map(|l| l.strip_prefix("customPiece1 = t:"))
        .expect("tokin as a custom piece");
    assert_eq!(from_betza(tokin), from_betza("WfF"));
}

fn has_lines(ini: &str, lines: &[&str]) {
    for line in lines {
        assert!(ini.lines().any(|l| l == *line), "missing '{line}' in\n{ini}");
    }
}

#[test]
fn drops_are_translated_with_their_restrictions() {
    let catalog = catalog();
    let ini = |id: &str| {
        fsf_variant(catalog.variant(id).expect("catalog variant"))
            .unwrap_or_else(|reasons| panic!("{id}: {reasons:?}"))
            .ini
    };
    let xiangqi = fsf_section(catalog.variant("xiangqi").expect("xiangqi"))
        .expect("xiangqi translates")
        .ini;
    has_lines(
        &ini("crazyhouse"),
        &[
            "pieceDrops = true",
            "capturesToHand = true",
            "firstRankPawnDrops = false",
            "startFen = rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR[] w KQkq - 0 1",
        ],
    );
    has_lines(
        &ini("shogi"),
        &[
            "shogiPawn = p",
            "dropNoDoubled = p",
            "shogiPawnDropMateIllegal = true",
            "immobilityIllegal = true",
            "nFoldRule = 4",
            "perpetualCheckIllegal = true",
        ],
    );
    has_lines(&xiangqi, &["nFoldRule = 3", "perpetualCheckIllegal = true"]);
    // Fairy-Stockfish 14.0.1 knows no such option.
    assert!(!xiangqi.contains("chasingRule"));
    assert!(!ini("standard").contains("perpetual"));
    assert!(!ini("standard").contains("pieceDrops"));
}

#[test]
fn goals_checks_and_counting_are_translated() {
    let catalog = catalog();
    let ini = |id: &str| {
        fsf_variant(catalog.variant(id).expect("catalog variant"))
            .unwrap_or_else(|reasons| panic!("{id}: {reasons:?}"))
            .ini
    };
    has_lines(
        &ini("hill"),
        &["flagPiece = k", "whiteFlag = d4 e4 d5 e5", "blackFlag = d4 e4 d5 e5"],
    );
    has_lines(
        &ini("three-check"),
        &[
            "checkCounting = true",
            "startFen = rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1",
        ],
    );
    has_lines(&ini("makruk"), &["countingRule = makruk"]);
}

#[test]
fn hands_promotions_checks_and_counts_reach_the_fen() {
    let catalog = catalog();
    let written = |id: &str, fen: &str, moves: &[&str]| {
        let variant = catalog.variant(id).expect("catalog variant");
        let fsf = fsf_variant(variant).expect("translates");
        let mut state = GameState::from_fen(variant, fen).unwrap_or_else(|error| panic!("{id}: {error}"));
        for text in moves {
            let mv = chess_core::Move::parse(text).expect("move");
            state
                .apply(variant, &mv)
                .unwrap_or_else(|error| panic!("{id} {text}: {error}"));
        }
        let view = view_for(variant, &state, state.to_move);
        let drops: Vec<String> = view
            .legal_moves
            .iter()
            .filter(|mv| mv.is_drop())
            .map(|mv| uci_move(&fsf, variant, &view, mv).expect("uci"))
            .collect();
        (view_fen(&fsf, variant, &view).expect("fen"), drops)
    };
    // A promoted pawn keeps its mark, and each hand has its own case.
    let (fen, drops) = written("crazyhouse", "7k/P7/8/8/8/8/8/K7[Nbb] w - - 0 1", &["a7a8=queen"]);
    assert_eq!(fen, "Q~6k/8/8/8/8/8/8/K7[Nbb] b - - 0 1");
    assert!(drops.contains(&"B@c8".to_string()), "{drops:?}");
    // A promoted silver is written as a silver with `+`, whatever it moves like now.
    let (fen, _) = written("shogi", "8k/9/4S4/9/9/9/9/9/K8[] w - - 0 1", &["e7e8=gold"]);
    assert!(fen.starts_with("8k/4+S4/9/"), "{fen}");
    // Two checks left to give for White.
    let (fen, _) = written("three-check", "7k/8/8/8/8/8/8/R3K3 w - - 0 1", &["a1a8"]);
    assert!(fen.contains(" - 2+3 "), "{fen}");
    // Makruk: a bare king against one rukh is given 16 moves; the count starts at the three
    // pieces on the board. In the engine's plies.
    let (fen, _) = written("makruk", "8/8/8/3k4/8/4K3/8/3R4 w - - 0 1", &["e3e2", "d5e5", "e2e3"]);
    assert!(fen.contains(" b - 32 8 "), "{fen}");
}

#[test]
fn betza_parsing_follows_the_engine() {
    let knight = from_betza("N");
    assert_eq!(knight.steps[0].len(), 8);
    assert_eq!(knight.steps[0], knight.steps[1]);
    // Pawn: one quiet step forward, captures diagonally forward.
    let pawn = from_betza("fmWfceF");
    assert_eq!(pawn.steps[0].keys().copied().collect::<Vec<_>>(), vec![(0, 1)]);
    assert_eq!(pawn.steps[1].keys().copied().collect::<Vec<_>>(), vec![(-1, 1), (1, 1)]);
    // Soldier: forward and sideways (the engine splits fs for orthogonal atoms).
    let soldier = from_betza("fsW");
    assert_eq!(
        soldier.steps[0].keys().copied().collect::<Vec<_>>(),
        vec![(-1, 0), (0, 1), (1, 0)]
    );
    // Narrow forward knight moves.
    let narrow = from_betza("ffN");
    assert_eq!(
        narrow.steps[0].keys().copied().collect::<Vec<_>>(),
        vec![(-1, 2), (1, 2)]
    );
    // The engine keeps a rider's range for the atoms that follow.
    assert_eq!(from_betza("R2B").slider[0][&(1, 1)], 2);
    // And the lame flag.
    assert_eq!(from_betza("nNW").steps[0][&(1, 0)], -1);
}

#[test]
fn written_betza_reads_back_whatever_the_order() {
    let samples = [
        "N", "NN", "N3", "WfF", "mRcpR", "gQ", "pB", "nN", "nA", "nZ", "fR", "R2B", "mNcB", "KN", "fsW", "ffNbbN",
        "FfWbF", "RF", "BW", "FR4", "gRB", "nNW",
    ];
    for betza in samples {
        let moves: Moves = from_betza(betza);
        let written = to_betza(&moves).unwrap_or_else(|reason| panic!("{betza}: {reason}"));
        assert_eq!(from_betza(&written), moves, "{betza} -> {written}");
    }
}

#[test]
fn most_pieces_are_representable_and_the_rest_have_reasons() {
    let catalog = catalog();
    let supported = representable(&catalog);
    for piece in catalog.pieces() {
        if supported.contains(&piece.id) {
            continue;
        }
        let reasons = fsf_variant(&solo_variant(&catalog, &piece.id)).expect_err(&piece.id);
        // A piece that lays tiles never plays without a map, and a stealthy one never without fog,
        // which the engine refuses as a whole.
        let expected = if !piece.leaves_tile.is_empty() {
            "bản đồ"
        } else if piece.needs_fog() {
            "sương"
        } else {
            piece.id.as_str()
        };
        assert!(
            reasons.iter().any(|r| r.contains(expected)),
            "{}: {reasons:?}",
            piece.id
        );
    }
    for id in [
        "pawn",
        "knight",
        "bishop",
        "rook",
        "queen",
        "king",
        "archbishop",
        "chancellor",
        "cannon",
        "horse",
        "elephant",
        "advisor",
        "soldier",
        "general",
        "gold",
        "silver",
        "lance",
        "grasshopper",
        "shah",
        "ferz",
        "alfil",
    ] {
        assert!(supported.iter().any(|s| s == id), "{id} should be representable");
    }
    // Black moves rotated by 180 degrees in the engine: lopsided pieces cannot be expressed.
    let quail = fsf_variant(&solo_variant(&catalog, "quail_left"))
        .expect_err("quail_left")
        .join(" ");
    assert!(quail.contains("đối xứng"), "{quail}");
}

#[test]
fn coverage_variants_translate() {
    let catalog = catalog();
    let variants = coverage_variants(&catalog);
    assert!(variants.len() >= 3, "{}", variants.len());
    for variant in &variants {
        fsf_variant(variant).unwrap_or_else(|reasons| panic!("{}: {reasons:?}", variant.id));
    }
}

#[test]
fn the_view_becomes_a_fen_and_moves_become_uci() {
    let catalog = catalog();
    let variant = catalog.variant("standard").expect("standard");
    let fsf = fsf_variant(variant).expect("standard translates");
    let mut state = GameState::new(variant);
    for text in ["e2e4", "c7c5", "e4e5", "d7d5"] {
        let mv = chess_core::Move::parse(text).expect("move");
        state.apply(variant, &mv).expect("legal");
    }
    let view = view_for(variant, &state, state.to_move);
    assert_eq!(
        view_fen(&fsf, variant, &view).expect("fen"),
        "rnbqkbnr/pp2pppp/8/2ppP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3"
    );
    let promotion = chess_core::Move {
        from: chess_core::Square::new(4, 4),
        to: chess_core::Square::new(4, 5),
        promotion: None,
        action: None,
        unit: None,
    };
    assert_eq!(uci_move(&fsf, variant, &view, &promotion).expect("uci"), "e5e6");
}
