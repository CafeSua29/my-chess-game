//! Roadmap 43: bent moves, winding paths, the way along the rim and jumps on round boards, the skills
//! that go by a straight line, and the two rules Byzantine chess has beyond shatranj.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use chess_core::{
    Board, Choices, Color, DrawReason, GameState, LIFT_ACTION, Move, MoveKind, MoveMode, Outcome, Piece, PlacedPiece,
    PositionDef, Rng, Square, Turn, Variant, VariantDef, ViewCell, WinReason, movegen, position_start, view_for,
};
use chess_data::Catalog;

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
        Catalog::load(&dir).expect("the shipped data directory is valid")
    })
}

fn sq(text: &str) -> Square {
    Square::parse(text).expect("a square")
}

type Placed = (Color, &'static str, &'static str);
use Color::{Black, White};

const KINGS: [Placed; 2] = [(White, "king", "e1"), (Black, "king", "n1")];

/// A game of `mode` on the round board of 18 sectors and 4 rings, White to move.
fn position(mode: &str, more: &[Placed]) -> (Variant, GameState) {
    let position = PositionDef {
        pieces: KINGS
            .iter()
            .chain(more)
            .map(|&(color, piece, square)| PlacedPiece {
                square: sq(square),
                color,
                piece: piece.to_string(),
            })
            .collect(),
        to_move: White,
        tiles: Vec::new(),
    };
    let choices = Choices {
        position: Some(position.clone()),
        ..Choices::default()
    };
    let variant = catalog().compose_with(mode, "round-18", 1, &choices).expect("composes");
    let usual = catalog().compose(mode, "round-18", 1).expect("composes");
    let start = position_start(&variant, &position, &usual).expect("a fair position");
    (variant, start)
}

fn targets(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let out: BTreeSet<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from) && !mv.is_in_place())
        .map(|mv| mv.to.to_string())
        .collect();
    out.into_iter().collect()
}

fn play(variant: &Variant, state: &mut GameState, moves: &[&str]) {
    for text in moves {
        let mv = text.parse().expect("a move");
        state
            .apply(variant, &mv)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
}

/// The ids of the pieces on `squares`, or "-".
fn on(variant: &Variant, state: &GameState, squares: &[&str]) -> Vec<String> {
    squares
        .iter()
        .map(|square| {
            state
                .board
                .get(sq(square))
                .map_or("-".to_string(), |piece| variant.kind(piece.kind).id.clone())
        })
        .collect()
}

// ---------- the ways of moving, against a board unrolled into a strip ----------

/// The round board cut open: `depth` runs from the rim of a sector over the middle to the rim of the
/// sector across it, so that every straight line of the round board is one of a plain strip whose
/// `sector`s repeat.
#[derive(Clone, Copy)]
struct Strip {
    sector: i32,
    depth: i32,
}

const SECTORS: i32 = 18;
const RINGS: i32 = 4;

impl Strip {
    /// Where a piece on `square` stands when forward leads deeper into the strip.
    fn of(square: Square, abroad: bool) -> Strip {
        let (file, rank) = (i32::from(square.file), i32::from(square.rank));
        if abroad {
            Strip {
                sector: file - SECTORS / 2,
                depth: 2 * RINGS - 1 - rank,
            }
        } else {
            Strip {
                sector: file,
                depth: rank,
            }
        }
    }

    fn step(self, (df, dr): (i8, i8)) -> Option<Strip> {
        let next = Strip {
            sector: self.sector + i32::from(df),
            depth: self.depth + i32::from(dr),
        };
        (0..2 * RINGS).contains(&next.depth).then_some(next)
    }

    fn square(self) -> Square {
        let (sector, rank) = if self.depth < RINGS {
            (self.sector, self.depth)
        } else {
            (self.sector + SECTORS / 2, 2 * RINGS - 1 - self.depth)
        };
        Square::new(
            u8::try_from(sector.rem_euclid(SECTORS)).expect("a sector"),
            u8::try_from(rank).expect("a ring"),
        )
    }
}

/// The squares the piece on `from` goes to, worked out from its rules on the strip.
fn by_hand(variant: &Variant, board: &Board, from: Square) -> BTreeSet<String> {
    let piece = board.get(from).expect("a piece");
    let start = Strip::of(from, (from.file / 9 == 0) != (piece.color == White));
    let free = |at: Strip| board.get(at.square()).is_none() && !variant.is_hole(at.square());
    let mut out = BTreeSet::new();
    for rule in &variant.kind(piece.kind).rules {
        let mut land = |at: Strip| {
            let fits = match board.get(at.square()) {
                None => rule.mode != MoveMode::Capture,
                Some(other) => rule.mode != MoveMode::Move && other.color != piece.color,
            };
            if fits && !variant.is_hole(at.square()) {
                out.insert(at.square().to_string());
            }
        };
        let mut ride = |first: Strip, step: (i8, i8), done: u32, longest: u8| {
            let (mut at, mut done) = (first, done);
            while longest == 0 || done < u32::from(longest) {
                let Some(next) = at.step(step) else { break };
                if next.square() == from || next.square() == first.square() {
                    break;
                }
                if done + 1 >= u32::from(rule.min) {
                    land(next);
                }
                if !free(next) {
                    break;
                }
                (at, done) = (next, done + 1);
            }
        };
        let steps: Vec<(i8, i8)> = rule
            .vectors
            .iter()
            .map(|&(df, dr)| variant.orient(piece.color, df, dr))
            .collect();
        match rule.kind {
            MoveKind::Leap => steps.iter().filter_map(|&step| start.step(step)).for_each(&mut land),
            MoveKind::Slide => steps.iter().for_each(|&step| ride(start, step, 0, rule.max)),
            MoveKind::Edge if from.rank == 0 => {
                ride(start, (1, 0), 0, 0);
                ride(start, (-1, 0), 0, 0);
            }
            MoveKind::Edge => {}
            MoveKind::Bent => {
                for (df, dr) in steps {
                    let Some(corner) = start.step((df, dr)) else { continue };
                    if rule.min <= 1 {
                        ride(start, (df, dr), 0, 1);
                    }
                    if !free(corner) {
                        continue;
                    }
                    let on = if rule.turn == Some(Turn::Diagonal) {
                        if dr == 0 {
                            [(df, 1), (df, -1)]
                        } else {
                            [(1, dr), (-1, dr)]
                        }
                    } else {
                        [(df, 0), (0, dr)]
                    };
                    for step in on {
                        ride(corner, step, 1, rule.max);
                    }
                }
            }
            MoveKind::Path => {
                // Every way of free squares up to `max` steps long, the first step setting the fan.
                let mut ways: Vec<(Strip, Option<(i8, i8)>)> = vec![(start, None)];
                for _ in 0..rule.max {
                    let mut further = Vec::new();
                    for (at, first) in ways {
                        let on = match (rule.turn, first) {
                            (Some(Turn::Fan), Some(first)) => Turn::fan(first.0, first.1).to_vec(),
                            _ => steps.clone(),
                        };
                        for step in on {
                            if let Some(next) = at.step(step).filter(|next| next.square() != from) {
                                land(next);
                                if free(next) {
                                    further.push((next, first.or(Some(step))));
                                }
                            }
                        }
                    }
                    ways = further;
                }
            }
            MoveKind::Jump => {
                for step in steps {
                    let (mut at, mut steps, mut met) = (start, 0, false);
                    while let Some(next) = at.step(step).filter(|next| next.square() != from) {
                        steps += 1;
                        at = next;
                        if variant.is_hole(at.square()) || (rule.max != 0 && !met && steps > u32::from(rule.max)) {
                            break;
                        }
                        match board.get(at.square()) {
                            None if met => {
                                out.insert(at.square().to_string());
                                if !rule.multi {
                                    break;
                                }
                            }
                            None => {}
                            Some(other) => {
                                let behind = at.step(step).filter(|behind| free(*behind));
                                if other.color == piece.color || behind.is_none() || (met && !rule.multi) {
                                    break;
                                }
                                met = true;
                            }
                        }
                    }
                }
            }
            kind => panic!("no strip rule for {kind:?}"),
        }
    }
    out
}

#[test]
fn every_way_of_moving_is_that_of_the_board_unrolled() {
    let movers = [
        "griffon",
        "sphinx",
        "serpent",
        "zurafa",
        "chimera",
        "raider",
        "skirmisher",
        "wolf",
        "wyrmling",
        "drake",
        "prowler",
        "english_king",
        "flying_king",
        "locust",
        "long_leaper",
        "grand_leaper",
        "panther",
    ];
    let start: Vec<Placed> = movers
        .iter()
        .zip([
            "a2", "a3", "a4", "b2", "b3", "b4", "c2", "c3", "c4", "d2", "d3", "f2", "f3", "g2", "g3", "h2", "h3",
        ])
        .map(|(&piece, square)| (White, piece, square))
        .collect();
    let (variant, state) = position("arcane", &start);
    let squares: Vec<Square> = state
        .board
        .squares()
        .filter(|&square| !variant.is_hole(square))
        .collect();
    let mut rng = Rng::new(43);
    let mut compared = [0usize; 17];
    for _ in 0..600 {
        let mut board = state.board.clone();
        for &square in &squares {
            board.set(square, None);
        }
        let kind = variant.kind_by_id("raider").expect("raiders");
        for _ in 0..8 {
            let color = if rng.below(2) == 0 { White } else { Black };
            board.set(squares[rng.index(squares.len())], Some(Piece::new(color, kind)));
        }
        for (index, id) in movers.iter().enumerate() {
            let color = if rng.below(2) == 0 { White } else { Black };
            let from = squares[rng.index(squares.len())];
            let there = board.get(from);
            board.set(from, Some(Piece::new(color, variant.kind_by_id(id).expect(id))));
            let engine: BTreeSet<String> = movegen::destinations_from(&variant, &board, from)
                .iter()
                .map(ToString::to_string)
                .collect();
            let hand = by_hand(&variant, &board, from);
            assert_eq!(engine, hand, "{color} {id} on {from}\n{board:?}");
            compared[index] += engine.len();
            board.set(from, there);
        }
    }
    for (id, count) in movers.iter().zip(compared) {
        assert!(count > 100, "{id} hardly moved: {count}");
    }
}

/// What a piece attacks is what it may take, also over the middle and round the ring.
#[test]
fn attacks_agree_with_the_captures() {
    let (variant, state) = position(
        "arcane",
        &[
            (White, "griffon", "c4"),
            (White, "raider", "b2"),
            (White, "prowler", "g1"),
            (White, "long_leaper", "d3"),
            (Black, "drake", "o3"),
            (Black, "locust", "l4"),
            (Black, "chimera", "q3"),
            (Black, "wolf", "p2"),
        ],
    );
    let mut rng = Rng::new(7);
    let mut state = state;
    for _ in 0..60 {
        for color in [White, Black] {
            let taken: BTreeSet<Square> = movegen::captures_for(&variant, &state.board, color)
                .iter()
                .flat_map(|mv| {
                    let mut next = state.board.clone();
                    let before: Vec<Square> = next
                        .pieces()
                        .filter(|(_, piece)| piece.color != color)
                        .map(|(at, _)| at)
                        .collect();
                    movegen::play(&variant, &mut next, mv).expect("a capture");
                    before
                        .into_iter()
                        .filter(|&at| next.get(at).is_none_or(|piece| piece.color == color))
                        .collect::<Vec<_>>()
                })
                .collect();
            for (at, _) in state.board.pieces().filter(|(_, piece)| piece.color != color) {
                assert_eq!(
                    movegen::is_attacked(&variant, &state.board, at, color),
                    taken.contains(&at),
                    "{color} on {at}\n{:?}",
                    state.board
                );
            }
        }
        let moves = state.legal_moves(&variant);
        if moves.is_empty() {
            break;
        }
        state
            .apply(&variant, &moves[rng.index(moves.len())])
            .expect("a legal move");
    }
}

// ---------- the skills that go by a straight line ----------

#[test]
fn withdrawing_goes_by_the_shorter_way_round() {
    // The sectors a and r lie side by side: from a3 to b3 it moves away from r3, though a queen could
    // also reach b3 the long way round, were the ring empty.
    let (variant, mut state) = position("arcane", &[(White, "withdrawer", "a3"), (Black, "knight", "r3")]);
    play(&variant, &mut state, &["a3b3"]);
    assert_eq!(on(&variant, &state, &["r3", "b3"]), ["-", "withdrawer"]);
    // Over the middle: away from the knight on c3, from c4 to l4.
    let (variant, mut state) = position("arcane", &[(White, "withdrawer", "c4"), (Black, "knight", "c3")]);
    play(&variant, &mut state, &["c4l4"]);
    assert_eq!(on(&variant, &state, &["c3", "l4"]), ["-", "withdrawer"]);
    // Behind it over the middle: from l4 to l3 the piece on c4 is right behind.
    let (variant, mut state) = position("arcane", &[(White, "withdrawer", "l4"), (Black, "knight", "c4")]);
    play(&variant, &mut state, &["l4l3"]);
    assert_eq!(on(&variant, &state, &["c4", "l3"]), ["-", "withdrawer"]);
    // Aside is not away.
    let (variant, mut state) = position("arcane", &[(White, "withdrawer", "c4"), (Black, "knight", "c3")]);
    play(&variant, &mut state, &["c4d4"]);
    assert_eq!(on(&variant, &state, &["c3"]), ["knight"]);
}

#[test]
fn approaching_looks_ahead_along_the_way_it_came() {
    // In over the middle and on outwards: from c3 over c4 and l4 it stops before the knight on l3.
    let (variant, mut state) = position("arcane", &[(White, "advancer", "c3"), (Black, "knight", "l3")]);
    play(&variant, &mut state, &["c3l4"]);
    assert_eq!(on(&variant, &state, &["l3", "l4"]), ["-", "advancer"]);
    // Round the ring over the last sector.
    let (variant, mut state) = position("arcane", &[(White, "advancer", "b3"), (Black, "knight", "q3")]);
    play(&variant, &mut state, &["b3r3"]);
    assert_eq!(on(&variant, &state, &["q3", "r3"]), ["-", "advancer"]);
}

#[test]
fn pinching_closes_in_over_the_middle_and_the_last_sector() {
    // c4, l4, l3 lie on one line; so do r3, a3, b3.
    let (variant, mut state) = position(
        "arcane",
        &[
            (White, "pincer", "f3"),
            (White, "knight", "l3"),
            (Black, "knight", "l4"),
            (Black, "bishop", "c2"),
        ],
    );
    play(&variant, &mut state, &["f3f4"]);
    assert_eq!(on(&variant, &state, &["l4"]), ["knight"]);
    play(&variant, &mut state, &["n1n2", "f4c4"]);
    assert_eq!(on(&variant, &state, &["l4", "l3", "c4"]), ["-", "knight", "pincer"]);
    let (variant, mut state) = position(
        "arcane",
        &[
            (White, "pincer", "b4"),
            (White, "knight", "r3"),
            (Black, "knight", "a3"),
        ],
    );
    play(&variant, &mut state, &["b4b3"]);
    assert_eq!(on(&variant, &state, &["a3"]), ["-"]);
}

#[test]
fn coordinating_uses_the_sectors_and_rings_of_king_and_piece() {
    // King on e1, piece on b3: the corners are b1 and e3.
    let (variant, mut state) = position(
        "arcane",
        &[
            (White, "coordinator", "b4"),
            (Black, "knight", "b1"),
            (Black, "bishop", "e3"),
            (Black, "rook", "p4"),
        ],
    );
    play(&variant, &mut state, &["b4b3"]);
    assert_eq!(on(&variant, &state, &["b1", "e3", "p4"]), ["-", "-", "rook"]);
}

#[test]
fn pushing_goes_on_over_the_middle() {
    // From c3 it takes on c4: the knight goes over the middle to l4, still further from it.
    let (variant, mut state) = position("arcane", &[(White, "battering_ram", "c3"), (Black, "knight", "c4")]);
    play(&variant, &mut state, &["c3c4"]);
    assert_eq!(on(&variant, &state, &["c4", "l4"]), ["battering_ram", "knight"]);
    // Hit on l4 from c4 it goes on outwards.
    let (variant, mut state) = position("arcane", &[(White, "battering_ram", "c4"), (Black, "knight", "l4")]);
    play(&variant, &mut state, &["c4l4"]);
    assert_eq!(on(&variant, &state, &["l4", "l3"]), ["battering_ram", "knight"]);
    // Over the last sector, and dead when there is no room.
    let (variant, mut state) = position(
        "arcane",
        &[
            (White, "battering_ram", "b3"),
            (Black, "knight", "a3"),
            (Black, "bishop", "r3"),
        ],
    );
    play(&variant, &mut state, &["b3a3"]);
    assert_eq!(on(&variant, &state, &["a3", "r3"]), ["battering_ram", "bishop"]);
    assert_eq!(state.board.pieces().count(), 4, "the knight is gone");
}

#[test]
fn jumps_take_what_they_go_over() {
    // A flying locust from c3: over the middle, over the knight on l3, onto l2.
    let (variant, mut state) = position("arcane", &[(White, "locust", "c3"), (Black, "knight", "l3")]);
    assert!(targets(&variant, &state, "c3").contains(&"l2".to_string()));
    assert_eq!(
        movegen::jumped_squares(&variant, state.board.get(sq("c3")).expect("it"), sq("c3"), sq("l2")),
        [sq("l3")]
    );
    play(&variant, &mut state, &["c3l2"]);
    assert_eq!(on(&variant, &state, &["l3", "l2"]), ["-", "locust"]);
    // A long leap takes two, on a ring that closes on itself: over q3 and o3 onto n3.
    let (variant, mut state) = position(
        "arcane",
        &[
            (White, "long_leaper", "b3"),
            (Black, "knight", "q3"),
            (Black, "bishop", "o3"),
            (Black, "rook", "h3"),
            (Black, "rook", "i3"),
        ],
    );
    play(&variant, &mut state, &["b3n3"]);
    assert_eq!(
        on(&variant, &state, &["q3", "o3", "n3", "h3", "i3"]),
        ["-", "-", "long_leaper", "rook", "rook"]
    );
}

#[test]
fn a_lion_steps_twice_over_the_middle() {
    let (variant, mut state) = position(
        "arcane",
        &[(White, "lion", "c4"), (Black, "knight", "l4"), (Black, "rook", "l3")],
    );
    play(&variant, &mut state, &["c4l4"]);
    assert_eq!(state.to_move, White, "the second step is still to come");
    play(&variant, &mut state, &["l4l3"]);
    assert_eq!(on(&variant, &state, &["c4", "l4", "l3"]), ["-", "-", "lion"]);
    // An eagle goes on or back along its line only: from c4 forward and to the right lies m4, then n3.
    let (variant, mut state) = position("arcane", &[(White, "soaring_eagle", "c4"), (Black, "knight", "m4")]);
    play(&variant, &mut state, &["c4m4"]);
    assert_eq!(targets(&variant, &state, "m4"), ["c4", "n3"]);
}

// ---------- hidden pieces ----------

/// A hidden piece on the way stops the new ways of moving as it stops them on a square board.
#[test]
fn hidden_pieces_stop_the_new_ways() {
    let hidden = |more: &[Placed], concealed: &str| {
        let (variant, mut state) = position("classic+ambush", more);
        let mut piece = state.board.get(sq(concealed)).expect("a piece");
        piece.hidden = true;
        state.board.set(sq(concealed), Some(piece));
        (variant, state)
    };
    // (mover, from, where the knight hides, the move, where it ends), all of them out of the reach in
    // which hidden pieces are detected.
    for (mover, from, at, to, lands) in [
        // Bent over the middle: c4, m4, then outwards; the knight on m2 stops it on m3.
        ("griffon", "c4", "m2", "m1", "m3"),
        // Along the rim, up to its own king: there is one way only, for the gap closes the other.
        ("prowler", "a1", "c1", "d1", "b1"),
        // A jump over the bishop on l3 needs every square before it free: it does not happen.
        ("locust", "c3", "l4", "l2", "c3"),
        // A path that winds, over the middle and outwards.
        ("raider", "c4", "l3", "l2", "l4"),
    ] {
        let mut pieces = vec![(White, mover, from), (Black, "knight", at)];
        if mover == "locust" {
            pieces.push((Black, "bishop", "l3"));
        }
        let (variant, mut state) = hidden(&pieces, at);
        assert!(
            targets(&variant, &state, from).contains(&to.to_string()),
            "{mover} {from}{to} is offered: {:?}",
            targets(&variant, &state, from)
        );
        let view = view_for(&variant, &state, White);
        let cell = &view.cells[state.board.index(sq(at))];
        assert!(!matches!(cell, ViewCell::Piece { .. }), "{at} is seen: {cell:?}");
        play(&variant, &mut state, &[&format!("{from}{to}")]);
        let event = state.history.last().expect("an event");
        assert_eq!((event.landed, event.revealed), (sq(lands), Some(sq(at))), "{mover}");
    }
}

/// Random games in the fog and with ambush, with armies that may have any piece now: the view says
/// nothing about what is out of sight, and every move of the list can be played.
#[test]
fn drawn_armies_keep_the_secrets_round_the_board() {
    let mut met = BTreeSet::new();
    for (mode, seeds) in [("custom+fog", 0..12u64), ("custom+fog+ambush", 0..12)] {
        for seed in seeds {
            let variant = catalog().compose(mode, "round-22", seed).expect("composes");
            let knight = variant.kind_by_id("pawn").expect("pawns");
            for kind in variant.kinds() {
                met.extend(kind.rules.iter().map(|rule| format!("{:?}", rule.kind)).filter(|_| {
                    variant
                        .initial_board()
                        .pieces()
                        .any(|(_, p)| variant.kind(p.kind).id == kind.id)
                }));
            }
            let mut rng = Rng::new(seed);
            let mut state = GameState::new(&variant);
            for _ in 0..50 {
                let moves = state.legal_moves(&variant);
                if state.outcome.is_some() || moves.is_empty() {
                    break;
                }
                for viewer in [White, Black] {
                    let label = format!("{mode}, seed {seed}: {viewer} at ply {}", state.ply);
                    let view = view_for(&variant, &state, viewer);
                    let mut other = state.clone();
                    for (square, mut piece) in state.board.pieces().filter(|(_, piece)| piece.color != viewer) {
                        let shown = &view.cells[state.board.index(square)];
                        let kind = variant.kind(piece.kind);
                        // A piece that acts on its neighbours, seen or not, is no secret-less stand-in.
                        let quiet =
                            !(kind.freezes || kind.paralyzes || kind.shields > 0 || kind.guards > 0 || kind.cloaks);
                        if matches!(shown, ViewCell::Piece { color, .. } if *color == piece.color)
                            || kind.royal
                            || !quiet
                        {
                            continue;
                        }
                        piece.kind = knight;
                        other.board.set(square, Some(piece));
                    }
                    let changed = view_for(&variant, &other, viewer);
                    if variant.has_copiers() {
                        continue;
                    }
                    assert_eq!(view.cells, changed.cells, "{label}");
                    assert_eq!(view.legal_moves, changed.legal_moves, "{label}");
                }
                state
                    .apply(&variant, &moves[rng.index(moves.len())])
                    .expect("a legal move");
            }
        }
    }
    for kind in ["Bent", "Path", "Jump", "Slide", "Hop"] {
        assert!(met.contains(kind), "no army had a {kind} move: {met:?}");
    }
}

// ---------- the games of before ----------

#[test]
fn old_games_keep_their_pieces_and_rules() {
    let old = Choices {
        legacy_round: true,
        ..Choices::default()
    };
    let plain = |variant: &Variant| {
        variant.kinds().iter().all(|kind| {
            kind.rules.iter().all(|rule| {
                matches!(rule.kind, MoveKind::Leap | MoveKind::Slide | MoveKind::Hop) && rule.again.is_none()
            }) && !(kind.withdraws || kind.pinches || kind.approaches || kind.coordinates || kind.pushes)
        })
    };
    let mut wider = 0;
    for seed in 0..12 {
        let before = catalog()
            .compose_with("custom", "round-22", seed, &old)
            .expect("composes");
        assert!(plain(&before), "seed {seed}");
        wider += usize::from(!plain(
            &catalog().compose("custom", "round-22", seed).expect("composes"),
        ));
    }
    assert!(wider >= 6, "only {wider} of 12 armies have a new way of moving");
    let files = catalog().for_choices(&old);
    let byzantine = files.variant("byzantine").expect("shipped");
    assert!(!byzantine.bare_king && byzantine.lifted_kinds().next().is_none());
    assert!(catalog().variant("byzantine").expect("shipped").bare_king);
}

// ---------- Byzantine chess ----------

fn byzantine() -> &'static Variant {
    catalog().variant("byzantine").expect("shipped")
}

/// A position of Byzantine chess.
fn zatrikion(pieces: &[Placed], to_move: Color) -> GameState {
    let variant = byzantine();
    let mut board = Board::empty(variant.width, variant.height);
    let start = variant.initial_board();
    for square in start.squares() {
        board.set_tile(square, start.tile(square));
    }
    for &(color, piece, square) in pieces {
        let kind = variant.kind_by_id(piece).expect(piece);
        board.set(sq(square), Some(Piece::new(color, kind)));
    }
    GameState::from_board(variant, board, to_move, None, 0, 0, None).expect("a position")
}

fn lifts(state: &GameState) -> Vec<String> {
    state
        .legal_moves(byzantine())
        .iter()
        .filter(|mv| mv.action.as_deref() == Some(LIFT_ACTION))
        .map(ToString::to_string)
        .collect()
}

const FAR: [Placed; 4] = [
    (White, "shah", "a1"),
    (White, "rukh", "b3"),
    (Black, "shah", "i1"),
    (Black, "rukh", "j3"),
];

#[test]
fn a_bare_king_loses_unless_it_bares_the_other() {
    let variant = byzantine();
    let won = Some(Outcome::Win {
        winner: White,
        reason: WinReason::BareKing,
    });
    // White takes the last piece, and Black cannot take the rook.
    let mut state = zatrikion(
        &[
            (White, "shah", "a1"),
            (White, "rukh", "d4"),
            (Black, "shah", "i1"),
            (Black, "knight", "f4"),
        ],
        White,
    );
    play(variant, &mut state, &["d4f4"]);
    assert_eq!(state.outcome, won);
    // The king stands beside the rook and takes it: the game goes on for that move, and is drawn.
    let near = [
        (White, "shah", "a1"),
        (White, "rukh", "d2"),
        (Black, "shah", "i1"),
        (Black, "knight", "h2"),
    ];
    let mut state = zatrikion(&near, White);
    play(variant, &mut state, &["d2h2"]);
    assert_eq!(state.outcome, None, "Black still has its move");
    let mut drawn = state.clone();
    play(variant, &mut drawn, &["i1h2"]);
    assert_eq!(
        drawn.outcome,
        Some(Outcome::Draw {
            reason: DrawReason::BareKings
        })
    );
    // It plays something else: it has lost.
    let other = state
        .legal_moves(variant)
        .into_iter()
        .find(|mv| mv.to != sq("h2"))
        .expect("another move");
    state.apply(variant, &other).expect("a legal move");
    assert_eq!(state.outcome, won);
    // A second white piece: taking one of them does not help.
    let mut state = zatrikion(&[&near[..], &[(White, "alfil", "c4")]].concat(), White);
    play(variant, &mut state, &["d2h2"]);
    assert_eq!(state.outcome, won);
    // Protected, the rook cannot be taken.
    let mut state = zatrikion(
        &[
            (White, "shah", "g3"),
            (White, "rukh", "d2"),
            (Black, "shah", "i1"),
            (Black, "knight", "h2"),
        ],
        White,
    );
    play(variant, &mut state, &["d2h2"]);
    assert_eq!(state.outcome, won);
}

#[test]
fn pawns_that_block_each_other_are_lifted_by_the_other_side() {
    let variant = byzantine();
    let pawns: [Placed; 2] = [
        (Black, "circular_pawn_right", "d4"),
        (Black, "circular_pawn_left", "e4"),
    ];
    let mut state = zatrikion(&[&FAR[..], &pawns].concat(), White);
    assert_eq!(lifts(&state), ["d4d4*lift"]);
    let before = state.clone();
    play(variant, &mut state, &["d4d4*lift"]);
    assert_eq!(on(variant, &state, &["d4", "e4"]), ["-", "-"]);
    // It cost nothing: White still has its move, and has to make one.
    assert_eq!((state.to_move, state.ply), (White, before.ply));
    assert!(lifts(&state).is_empty());
    let pending = state.pending.expect("the turn goes on");
    assert!(pending.any_piece && !pending.may_stop);
    let moves = |state: &GameState| -> BTreeSet<String> {
        let legal = state.legal_moves(variant);
        legal.iter().map(ToString::to_string).collect()
    };
    let open: Vec<Placed> = FAR.to_vec();
    assert_eq!(moves(&state), moves(&zatrikion(&open, White)));
    play(variant, &mut state, &["b3b4"]);
    assert_eq!((state.to_move, state.ply), (Black, before.ply + 1));
    // The view of the owner says which squares it lost.
    let view = view_for(variant, &state, Black);
    assert_eq!(view.lost, [sq("d4"), sq("e4")]);
    // The owner does not lift its own, and a turn that was not used for it may still be.
    let state = zatrikion(&[&FAR[..], &pawns].concat(), Black);
    assert!(lifts(&state).is_empty());
    let mut waiting = zatrikion(&[&FAR[..], &pawns].concat(), White);
    play(variant, &mut waiting, &["b3b4", "i1i2"]);
    assert_eq!(lifts(&waiting), ["d4d4*lift"]);
}

#[test]
fn only_pawns_that_run_into_each_other_are_lifted() {
    for (what, pawns) in [
        (
            "apart",
            [
                (Black, "circular_pawn_right", "d4"),
                (Black, "circular_pawn_left", "f4"),
            ],
        ),
        (
            "back to back",
            [
                (Black, "circular_pawn_left", "d4"),
                (Black, "circular_pawn_right", "e4"),
            ],
        ),
        (
            "the same way",
            [
                (Black, "circular_pawn_right", "d4"),
                (Black, "circular_pawn_right", "e4"),
            ],
        ),
        (
            "one of each side",
            [
                (White, "circular_pawn_right", "d4"),
                (Black, "circular_pawn_left", "e4"),
            ],
        ),
        (
            "on two rings",
            [
                (Black, "circular_pawn_right", "d4"),
                (Black, "circular_pawn_left", "e3"),
            ],
        ),
        (
            "White's own",
            [
                (White, "circular_pawn_right", "d4"),
                (White, "circular_pawn_left", "e4"),
            ],
        ),
    ] {
        let state = zatrikion(&[&FAR[..], &pawns].concat(), White);
        assert_eq!(lifts(&state), Vec::<String>::new(), "{what}");
        let mut forced = state.clone();
        for square in ["d4", "e4"] {
            assert!(
                forced
                    .apply(byzantine(), &Move::action(sq(square), LIFT_ACTION))
                    .is_err(),
                "{what}"
            );
        }
        assert_eq!(forced, state, "{what}: a refused action changes nothing");
    }
    // Over the last sector they meet as well.
    let state = zatrikion(
        &[
            &FAR[..],
            &[
                (Black, "circular_pawn_right", "p4"),
                (Black, "circular_pawn_left", "a4"),
            ],
        ]
        .concat(),
        White,
    );
    assert_eq!(lifts(&state), ["p4p4*lift"]);
}

#[test]
fn several_pairs_and_checks() {
    let variant = byzantine();
    // Two pairs: one, the other or both.
    let two: [Placed; 4] = [
        (Black, "circular_pawn_right", "d4"),
        (Black, "circular_pawn_left", "e4"),
        (Black, "circular_pawn_right", "m2"),
        (Black, "circular_pawn_left", "n2"),
    ];
    let mut state = zatrikion(&[&FAR[..], &two].concat(), White);
    assert_eq!(lifts(&state), ["m2m2*lift", "d4d4*lift"]);
    play(variant, &mut state, &["d4d4*lift", "m2m2*lift"]);
    assert_eq!(on(variant, &state, &["d4", "e4", "m2", "n2"]), ["-"; 4]);
    play(variant, &mut state, &["b3b4"]);
    assert_eq!(state.to_move, Black);
    // The pair shields White's king from a rook: lifting it would leave the king in check, which a
    // move may still parry (the king steps aside), so it is allowed; the check has to be met.
    let mut state = zatrikion(
        &[
            (White, "shah", "a4"),
            (White, "rukh", "f1"),
            (Black, "shah", "i1"),
            (Black, "rukh", "e4"),
            (Black, "circular_pawn_right", "c4"),
            (Black, "circular_pawn_left", "d4"),
        ],
        White,
    );
    play(variant, &mut state, &["c4c4*lift"]);
    assert!(state.in_check(variant));
    let stays = state.clone().apply(variant, &"f1f2".parse().expect("a move"));
    assert!(stays.is_err(), "the king is in check");
    play(variant, &mut state, &["a4a3"]);
    assert_eq!(state.to_move, Black);
}

/// Lifting the last pieces of a side leaves its king bare; the side that lifts moves first.
#[test]
fn lifting_the_last_pawns_leaves_a_bare_king() {
    let variant = byzantine();
    let mut state = zatrikion(
        &[
            (White, "shah", "a1"),
            (White, "knight", "b3"),
            (Black, "shah", "i1"),
            (Black, "circular_pawn_right", "d4"),
            (Black, "circular_pawn_left", "e4"),
        ],
        White,
    );
    play(variant, &mut state, &["d4d4*lift"]);
    assert_eq!(state.outcome, None, "White has to move first");
    play(variant, &mut state, &["b3c1"]);
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: White,
            reason: WinReason::BareKing
        })
    );
}

/// Random games, with every move of the list playable, always end or go on with a move to make.
#[test]
fn random_games_of_byzantine_chess_hold_together() {
    let variant = byzantine();
    let (mut lifted, mut ends) = (0, BTreeSet::new());
    for seed in 0..120 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(variant);
        for _ in 0..600 {
            let moves = state.legal_moves(variant);
            if state.outcome.is_some() {
                assert!(moves.is_empty());
                break;
            }
            assert!(
                !moves.is_empty(),
                "seed {seed}: no move and no result\n{:?}",
                state.board
            );
            // Captures more often, or the games never end.
            let takes: Vec<&Move> = moves
                .iter()
                .filter(|mv| mv.action.is_some() || state.board.get(mv.to).is_some())
                .collect();
            let mv = if !takes.is_empty() && rng.below(3) > 0 {
                takes[rng.index(takes.len())].clone()
            } else {
                moves[rng.index(moves.len())].clone()
            };
            lifted += usize::from(mv.action.is_some());
            state.apply(variant, &mv).expect("a legal move");
        }
        ends.insert(format!(
            "{:?}",
            state.outcome.map(|outcome| match outcome {
                Outcome::Win { reason, .. } => format!("{reason:?}"),
                Outcome::Draw { reason } => format!("{reason:?}"),
            })
        ));
    }
    assert!(lifted > 0, "nobody ever lifted a pair");
    assert!(ends.iter().any(|end| end.contains("BareKing")), "{ends:?}");
}

#[test]
fn the_new_rules_say_what_they_do_not_go_with() {
    let text =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/variants/byzantine.toml"))
            .expect("the file");
    let def = VariantDef::from_toml(&text).expect("parses");
    let build = |change: &dyn Fn(&mut VariantDef)| {
        let mut def = def.clone();
        change(&mut def);
        Variant::build(&def, catalog().pieces(), catalog().tiles())
            .map(drop)
            .expect_err("refused")
            .to_string()
    };
    assert!(build(&|def| def.win = "capture_royal".to_string()).contains("bare_king needs win = \"checkmate\""));
    assert!(build(&|def| def.forced_capture = true).contains("does not go with forced_capture"));
    assert!(build(&|def| def.blocked_pair = vec!["knight".to_string()]).contains("names two pieces, not 1"));
    let pair = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
    let right = "circular_pawn_right";
    assert!(build(&|def| def.blocked_pair = pair(right, right)).contains("opposite directions"));
    assert!(build(&|def| def.blocked_pair = pair(right, "knight")).contains("no pawn that moves one way"));
    assert!(build(&|def| def.blocked_pair = pair(right, "queen")).contains("not in the pieces"));
    let info = byzantine().info();
    assert!(info.bare_king);
    assert_eq!(info.blocked_pair, [right, "circular_pawn_left"]);
}
