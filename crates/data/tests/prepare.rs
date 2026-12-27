//! Roadmap 28: what is chosen before a game. Armies within a budget, bans, positions set up by hand,
//! sides that draw different armies, portals anywhere, and the boards of other games than chess.

use std::path::Path;

use chess_core::{
    ArmySlot, Choices, Color, GameState, ModeLayer, PlacedPiece, PositionDef, Rng, Square, Variant, army_cost,
    check_start, piece_cost, position_start, view_for,
};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn sq(text: &str) -> Square {
    Square::parse(text).expect("a square")
}

/// The pieces of `color` as White would have them: by square, turned over the middle for Black.
fn army_of(variant: &Variant, color: Color) -> Vec<(Square, String)> {
    let mut army: Vec<(Square, String)> = variant
        .initial_board()
        .pieces()
        .filter(|(_, piece)| piece.color == color)
        .map(|(square, piece)| {
            let square = if color == Color::White {
                square
            } else {
                Square::new(square.file, variant.height - 1 - square.rank)
            };
            (square, variant.kind(piece.kind).id.clone())
        })
        .collect();
    army.sort_by_key(|(square, _)| (square.rank, square.file));
    army
}

fn worth(catalog: &Catalog, army: &[(Square, String)]) -> u32 {
    army_cost(army.iter().map(|(_, id)| {
        catalog
            .pieces()
            .iter()
            .find(|piece| piece.id == *id)
            .expect("a shipped piece")
    }))
}

#[test]
fn different_armies_differ_and_are_worth_about_the_same() {
    let catalog = catalog();
    let mut different = 0;
    for board in ["square-8", "square-10", "square-16", "xiangqi", "capablanca"] {
        for mode in ["custom+uneven", "legion+uneven", "classic+custom+arcane+uneven"] {
            for seed in 0..12 {
                let variant = catalog.compose(mode, board, seed).expect("the mode composes");
                let (white, black) = (army_of(&variant, Color::White), army_of(&variant, Color::Black));
                let label = format!("{mode} on {board}, seed {seed}");
                assert_eq!(white.len(), black.len(), "{label}");
                different += u32::from(white != black);
                let gap = worth(&catalog, &white).abs_diff(worth(&catalog, &black));
                assert!(gap <= 50, "{label}: the armies are {gap} apart");
                // White's army is the one everybody has without the rule.
                let same = catalog
                    .compose(&mode.replace("+uneven", ""), board, seed)
                    .expect("the mode composes");
                assert_eq!(army_of(&same, Color::White), white, "{label}");
                assert_eq!(army_of(&same, Color::Black), white, "{label}");
            }
        }
    }
    assert_eq!(different, 5 * 3 * 12, "every game has two different armies");
}

#[test]
fn every_player_of_a_larger_game_draws_an_army() {
    let catalog = catalog();
    for board in ["cross-14", "cross-12", "cross-14-3"] {
        let variant = catalog.compose("custom+uneven", board, 3).expect("the mode composes");
        let start = variant.initial_board();
        let mut armies: Vec<Vec<String>> = Vec::new();
        for &color in variant.players() {
            let mut army: Vec<String> = start
                .pieces()
                .filter(|(_, piece)| piece.color == color)
                .map(|(_, piece)| variant.kind(piece.kind).id.clone())
                .collect();
            army.sort();
            assert!(!armies.contains(&army), "{board}: {color} has an army of its own");
            armies.push(army);
        }
    }
}

#[test]
fn the_rule_needs_an_army_that_is_drawn() {
    let error = catalog()
        .compose("classic+uneven", "square-8", 1)
        .expect_err("classic armies are the same for everybody");
    assert!(error.contains("uneven"), "{error}");
}

/// Whether every portal of `variant` has its image on the other side.
fn same_for_both(variant: &Variant, half_turn: bool) -> bool {
    let image = |square: Square| {
        let file = if half_turn {
            variant.width - 1 - square.file
        } else {
            square.file
        };
        Square::new(file, variant.height - 1 - square.rank)
    };
    variant.portals().iter().all(|portal| {
        let (a, b) = (image(portal.a), image(portal.b));
        variant
            .portals()
            .iter()
            .any(|other| (other.a, other.b) == (a, b) || (other.a, other.b) == (b, a))
    })
}

/// Roadmap 34: portals stand anywhere on the board, under a piece as well, not the same for both
/// sides, and nobody takes anything through one before the other side has moved. A game saved
/// before keeps its own.
#[test]
fn portals_stand_anywhere_on_the_board() {
    let catalog = catalog();
    let (mut alike, mut games, mut under) = (0, 0, 0);
    let mut places = std::collections::BTreeSet::new();
    for board in ["square-8", "square-12", "xiangqi", "shogi"] {
        for seed in 0..40 {
            let label = format!("{board}, seed {seed}");
            let variant = catalog.compose("wander", board, seed).expect("the mode composes");
            assert_eq!(variant.portals().len(), 2, "{label}: one for each side");
            games += 1;
            alike += u32::from(same_for_both(&variant, board == "shogi"));
            let start = variant.initial_board();
            for portal in variant.portals() {
                places.insert((board, portal.a, portal.b));
                for end in [portal.a, portal.b] {
                    let Some(piece) = start.get(end) else {
                        continue;
                    };
                    under += 1;
                    assert!(
                        !variant.kind(piece.kind).royal,
                        "{label}: a king on the portal on {end}"
                    );
                }
            }
            for color in [Color::White, Color::Black] {
                let setup = chess_core::Setup::new(start.clone(), color);
                let state = GameState::from_setup(&variant, setup).expect("the start");
                for mv in state.legal_moves(&variant) {
                    let through = variant.portal_exit(start.portal_stop(), mv.to);
                    assert!(
                        mv.is_in_place()
                            || through
                                .and_then(|exit| start.get(exit))
                                .is_none_or(|piece| piece.color == color),
                        "{label}: {color} takes something with {mv}"
                    );
                }
            }
        }
    }
    assert!(
        alike * 10 < games,
        "{alike} of {games} games have the same portals for both sides"
    );
    assert!(places.len() > 250, "only {} different portals", places.len());
    assert!(under > 60, "only {under} portals start under a piece");
    // The mirrored ones of the games from before, and the older ones that all face each other.
    let old = Choices {
        legacy_maps: true,
        ..Choices::default()
    };
    let older = Choices {
        legacy_portals: true,
        ..old.clone()
    };
    for seed in 0..20 {
        for board in ["square-8", "shogi"] {
            let variant = catalog
                .compose_with("wander", board, seed, &old)
                .expect("the mode composes");
            assert!(same_for_both(&variant, board == "shogi"), "{board}, seed {seed}");
            assert!(
                variant
                    .portals()
                    .iter()
                    .all(|portal| variant.initial_board().get(portal.a).is_none())
            );
        }
        let variant = catalog
            .compose_with("wander", "square-8", seed, &older)
            .expect("the mode composes");
        assert!(
            variant
                .portals()
                .iter()
                .all(|portal| portal.a.file == portal.b.file && portal.a.rank + portal.b.rank == variant.height - 1),
            "seed {seed}"
        );
    }
}

#[test]
fn banned_pieces_are_not_drawn() {
    let catalog = catalog();
    let all = catalog.compose("custom", "square-8", 7).expect("the mode composes");
    let mut bans: Vec<String> = army_of(&all, Color::White)
        .into_iter()
        .map(|(_, id)| id)
        .filter(|id| id != "pawn" && id != "king")
        .collect();
    bans.sort();
    bans.dedup();
    let choices = Choices {
        bans: bans.clone(),
        ..Choices::default()
    };
    for seed in 0..30 {
        for mode in ["custom", "custom+uneven", "classic+custom"] {
            let mut choices = choices.clone();
            if mode == "classic+custom" {
                choices.bans = vec!["queen".into(), "rook".into()];
            }
            let variant = catalog
                .compose_with(mode, "square-8", seed, &choices)
                .expect("the mode composes around the bans");
            for color in [Color::White, Color::Black] {
                for (square, id) in army_of(&variant, color) {
                    assert!(!choices.bans.contains(&id), "{mode}, seed {seed}: {id} on {square}");
                }
            }
        }
    }
}

#[test]
fn an_army_is_checked_against_every_rule() {
    let catalog = catalog();
    let muster = catalog
        .muster("classic", "square-8", 100)
        .expect("armies are built here");
    let home = muster.ordinary(&[]);
    assert_eq!(home.len(), 16);
    assert_eq!(muster.check(&home, &[]).map_err(|error| error.to_string()), Ok(()));
    // Classic chess: rooks, knights, bishops, a queen and eight pawns, rounded up to half a pawn.
    assert!((3800..=4200).contains(&muster.budget), "{}", muster.budget);
    let swap = |square: &str, piece: &str| {
        let mut army = home.clone();
        army.retain(|slot| slot.square != sq(square));
        if !piece.is_empty() {
            army.push(ArmySlot {
                square: sq(square),
                piece: piece.to_string(),
            });
        }
        army
    };
    let refused = |army: &[ArmySlot], bans: &[&str]| {
        let bans: Vec<String> = bans.iter().map(ToString::to_string).collect();
        muster.check(army, &bans).expect_err("the army is refused").to_string()
    };
    assert!(refused(&swap("d1", "amazon"), &[]).contains("more than the"));
    assert!(refused(&swap("e1", ""), &[]).contains("royal"));
    assert!(refused(&swap("d1", "king"), &[]).contains("royal"));
    assert!(refused(&swap("a2", "rook"), &[]).contains("front rank"));
    assert!(refused(&swap("d1", "general"), &[]).contains("cannot be brought"));
    assert!(refused(&swap("d1", "nothing"), &[]).contains("cannot be brought"));
    assert!(refused(&home, &["queen"]).contains("banned"));
    let mut far = home.clone();
    far[0].square = sq("a5");
    assert!(refused(&far, &[]).contains("nothing starts on"));
    let mut twice = home.clone();
    twice[0].square = twice[1].square;
    assert!(refused(&twice, &[]).contains("two pieces"));
    // Fewer pieces are fine, and so is a cheaper one.
    assert!(muster.check(&swap("a2", ""), &[]).is_ok());
    assert!(muster.check(&swap("d1", "wolf"), &[]).is_ok());
    // Queens instead of knights: too many of a strong piece, whatever it costs.
    let rich = catalog.muster("classic", "square-8", 200).expect("a large budget");
    let mut queens = home.clone();
    for slot in &mut queens {
        if slot.piece == "knight" {
            slot.piece = "queen".to_string();
        }
    }
    let error = rich.check(&queens, &[]).expect_err("three queens").to_string();
    assert!(error.contains("at most"), "{error}");
}

#[test]
fn drawn_armies_obey_the_rules_and_use_the_budget() {
    let catalog = catalog();
    let mut rng = Rng::new(28);
    let bans: Vec<String> = ["queen", "rook", "wolf"].iter().map(ToString::to_string).collect();
    let mut seen = std::collections::BTreeSet::new();
    for board in [
        "square-8",
        "square-12",
        "cross-14",
        "xiangqi",
        "shogi",
        "janggi",
        "makruk",
    ] {
        for mode in ["classic", "classic+fog", "classic+double"] {
            for percent in [70, 100, 170] {
                let Ok(muster) = catalog.muster(mode, board, percent) else {
                    panic!("{mode} on {board} builds armies")
                };
                for bans in [&[][..], &bans] {
                    let army = muster.draw(bans, &mut rng);
                    let label = format!("{mode} on {board} at {percent}%");
                    let checked = muster.check(&army, bans).map_err(|error| error.to_string());
                    if percent >= 100 {
                        assert_eq!(checked, Ok(()), "{label}: {army:?}");
                    }
                    let cost: u32 = army
                        .iter()
                        .map(|slot| {
                            let piece = catalog.pieces().iter().find(|piece| piece.id == slot.piece);
                            piece_cost(piece.expect("a shipped piece"))
                        })
                        .sum();
                    if checked.is_ok() {
                        assert!(cost <= muster.budget, "{label}");
                        assert!(cost * 100 >= muster.budget * 75, "{label}: {cost} of {}", muster.budget);
                    }
                    seen.extend(army.into_iter().map(|slot| slot.piece));
                }
            }
        }
    }
    assert!(seen.len() > 120, "only {} pieces ever drawn", seen.len());
}

/// Two armies that players brought stand where they put them, each on its own side.
#[test]
fn brought_armies_stand_where_they_were_put() {
    let catalog = catalog();
    for board in ["square-8", "xiangqi", "shogi", "square-14"] {
        let muster = catalog.muster("classic", board, 130).expect("armies are built here");
        let mut rng = Rng::new(9);
        for seed in 0..10 {
            let armies = vec![muster.draw(&[], &mut rng), muster.draw(&[], &mut rng)];
            let choices = Choices {
                armies: armies.clone(),
                ..Choices::default()
            };
            let variant = catalog
                .compose_with("classic+terrain", board, seed, &choices)
                .unwrap_or_else(|error| panic!("{board}, seed {seed}: {error}"));
            assert!(variant.name.contains("Đội hình tự chọn"), "{}", variant.name);
            let start = variant.initial_board();
            for (color, army) in [Color::White, Color::Black].into_iter().zip(&armies) {
                let count = start.pieces().filter(|(_, piece)| piece.color == color).count();
                assert_eq!(count, army.len(), "{board}: {color}");
                for slot in army {
                    let rank = variant.height - 1 - slot.square.rank;
                    let square = match (color, board) {
                        (Color::White, _) => slot.square,
                        (_, "shogi") => Square::new(variant.width - 1 - slot.square.file, rank),
                        _ => Square::new(slot.square.file, rank),
                    };
                    let piece = start.get(square).expect("the piece stands there");
                    assert_eq!((piece.color, &variant.kind(piece.kind).id), (color, &slot.piece));
                }
            }
        }
    }
}

fn position(pieces: &[(Color, &str, &str)], to_move: Color) -> Choices {
    Choices {
        position: Some(PositionDef {
            pieces: pieces
                .iter()
                .map(|&(color, piece, square)| PlacedPiece {
                    square: sq(square),
                    color,
                    piece: piece.to_string(),
                })
                .collect(),
            to_move,
            tiles: Vec::new(),
        }),
        ..Choices::default()
    }
}

fn start_of(catalog: &Catalog, mode: &str, board: &str, choices: &Choices) -> Result<(Variant, GameState), String> {
    let variant = catalog.compose_with(mode, board, 1, choices)?;
    let usual = catalog.compose(mode, board, 1)?;
    let position = choices.position.as_ref().expect("a position");
    let start = position_start(&variant, position, &usual).map_err(|error| error.to_string())?;
    Ok((variant, start))
}

#[test]
fn a_position_set_up_by_hand_is_played_on() {
    let catalog = catalog();
    // Castling: the king and the rook stand where they start, so both may still castle; the pawn on
    // e4 has moved and has no double step.
    let choices = position(
        &[
            (Color::White, "king", "e1"),
            (Color::White, "rook", "h1"),
            (Color::White, "pawn", "e4"),
            (Color::White, "pawn", "a2"),
            (Color::Black, "king", "e8"),
            (Color::Black, "wolf", "a8"),
        ],
        Color::White,
    );
    let (variant, start) = start_of(&catalog, "classic", "square-8", &choices).expect("a fair position");
    assert_eq!(variant.name, "Thế cờ tự xếp · 8×8");
    let moves = start.legal_moves(&variant);
    let has = |from: &str, to: &str| moves.iter().any(|mv| mv.from == sq(from) && mv.to == sq(to));
    assert!(has("e1", "g1") && has("a2", "a4") && has("e4", "e5"));
    assert!(!has("e4", "e6"));

    // Black to move, on the board of xiangqi.
    let choices = position(
        &[
            (Color::White, "general", "e1"),
            (Color::White, "chariot", "a1"),
            (Color::Black, "general", "d10"),
            (Color::Black, "soldier", "e5"),
        ],
        Color::Black,
    );
    let (variant, start) = start_of(&catalog, "classic", "xiangqi", &choices).expect("a fair position");
    assert_eq!(start.to_move, Color::Black);
    assert!(variant.name.starts_with("Cờ tướng"), "{}", variant.name);
    // A soldier over the river steps sideways.
    assert!(
        start
            .legal_moves(&variant)
            .iter()
            .any(|mv| mv.from == sq("e5") && mv.to == sq("d5"))
    );
}

#[test]
fn a_position_that_makes_no_game_is_refused() {
    let catalog = catalog();
    let error = |mode: &str, pieces: &[(Color, &str, &str)], to_move: Color| {
        start_of(&catalog, mode, "square-8", &position(pieces, to_move)).expect_err("the position is refused")
    };
    let kings = [(Color::White, "king", "e1"), (Color::Black, "king", "e8")];
    let with = |more: &[(Color, &'static str, &'static str)]| {
        let mut pieces = kings.to_vec();
        pieces.extend(more);
        pieces
    };
    let taken = with(&[(Color::White, "rook", "e4")]);
    assert!(error("classic", &taken, Color::White).contains("can be taken at once"));
    assert!(error("classic+fog", &taken, Color::White).contains("can be taken at once"));
    assert!(start_of(&catalog, "classic", "square-8", &position(&taken, Color::Black)).is_ok());
    assert!(error("classic", &kings[..1], Color::White).contains("royal"));
    assert!(error("classic", &with(&[(Color::White, "rook", "e8")]), Color::White).contains("e8"));
    assert!(error("classic", &with(&[(Color::White, "rook", "j9")]), Color::White).contains("not on the board"));
    assert!(error("classic", &with(&[(Color::White, "nobody", "a4")]), Color::White).contains("nobody"));
}

/// Every piece that is offered for a position can really stand in one.
#[test]
fn every_placeable_piece_can_be_placed() {
    let catalog = catalog();
    for (mode, board, king) in [
        ("classic", "square-8", "king"),
        ("classic+fog", "square-10", "king"),
        ("classic", "xiangqi", "general"),
        ("classic", "shogi", "king"),
    ] {
        let ids = catalog.placeable(mode, board).expect("positions are set up here");
        assert!(ids.len() > 150, "{mode} on {board}: only {} pieces", ids.len());
        assert!(ids.iter().any(|id| id == king));
        for id in &ids {
            let choices = position(
                &[
                    (Color::White, king, "e1"),
                    (Color::Black, king, "d8"),
                    (Color::White, id, "a1"),
                ],
                Color::Black,
            );
            let variant = catalog
                .compose_with(mode, board, 1, &choices)
                .unwrap_or_else(|error| panic!("{mode} on {board}, {id}: {error}"));
            assert!(variant.kind_by_id(id).is_some());
        }
    }
}

/// The boards of other games are those games when nothing is changed.
#[test]
fn the_board_of_another_game_plays_that_game() {
    let catalog = catalog();
    let mut based = 0;
    for board in catalog.boards().iter().filter(|board| !board.base.is_empty()) {
        based += 1;
        let variant = catalog.compose("classic", &board.id, 5).expect("the game itself");
        let own = catalog.variant(&board.base).expect("the variant it is based on");
        assert_eq!(variant.info(), own.info());
        assert_eq!(variant.initial_board(), own.initial_board());
        let fog = catalog.compose("classic+fog", &board.id, 5).expect("with fog");
        assert!(fog.fog && fog.name.contains(&own.name), "{}", fog.name);
        assert_eq!(
            fog.initial_board().pieces().count(),
            own.initial_board().pieces().count()
        );
    }
    assert!(based >= 8, "only {based} boards of other games");
}

/// Random games over everything a player may ask for: nothing breaks, and no view of a player says
/// more than its fog allows (`view_for` is the only thing that leaves the host).
#[test]
fn random_prepared_games_play_on() {
    let catalog = catalog();
    let mut rng = Rng::new(2812);
    let infos = catalog.mode_infos();
    let rules: Vec<_> = infos.iter().filter(|mode| mode.layer == ModeLayer::Rule).collect();
    let boards = [
        "square-8",
        "square-10",
        "xiangqi",
        "shogi",
        "janggi",
        "makruk",
        "cross-12",
    ];
    let (mut games, mut refused) = (0, 0);
    while games < 60 {
        let board = boards[rng.index(boards.len())];
        let rule = rules[rng.index(rules.len())];
        // Rules that draw or shuffle the pieces take no army.
        if !rule.boards.iter().any(|id| id == board) || rule.arranges {
            continue;
        }
        let mode = format!("classic+{}", rule.id);
        let muster = catalog.muster(&mode, board, 130).expect("armies are built here");
        let players = usize::from(catalog.board(board).expect("a shipped board").player_count());
        let choices = Choices {
            armies: (0..players).map(|_| muster.draw(&[], &mut rng)).collect(),
            ..Choices::default()
        };
        let variant = catalog
            .compose_with(&mode, board, rng.next_u64() >> 12, &choices)
            .unwrap_or_else(|error| panic!("{mode} on {board}: {error}"));
        let mut state = GameState::new(&variant);
        if check_start(&variant, &state, true).is_err() {
            refused += 1;
            continue;
        }
        games += 1;
        for _ in 0..50 {
            let moves = state.legal_moves(&variant);
            if state.outcome.is_some() || moves.is_empty() {
                break;
            }
            let view = view_for(&variant, &state, state.to_move);
            assert_eq!(view.legal_moves.len(), moves.len());
            let mv = moves[rng.index(moves.len())].clone();
            state
                .apply(&variant, &mv)
                .unwrap_or_else(|error| panic!("{mode} on {board}: {mv}: {error}"));
        }
    }
    assert!(refused <= games, "{refused} armies threaten the king at the start");
}
