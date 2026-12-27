//! Roadmap 40: pieces of other games with ways of their own (hops, lame leaps, promotions, skills)
//! beside the units of Cờ Tư Lệnh, and what the units make of those skills.

mod common;

use std::collections::HashSet;

use chess_core::{
    Board, Cargo, Color, GameState, KindId, Move, ObstacleKind, Piece, Rng, Square, Variant, VariantDef, movegen,
    view_for, visible_squares,
};
use common::{corps_game, mv, piece_defs, sq, tile_defs, variant_def};

const WHITE: Color = Color::White;
const BLACK: Color = Color::Black;

/// The guests and their letters.
const GUESTS: [(&str, &str); 28] = [
    ("cannon", "Γ"),
    ("horse", "Δ"),
    ("martyr", "Θ"),
    ("queen", "Λ"),
    ("kamikaze", "Ξ"),
    ("ember", "Π"),
    ("golem", "Σ"),
    ("aegis", "Φ"),
    ("paladin", "Ψ"),
    ("basilisk", "Ω"),
    ("berserker", "Б"),
    ("trickster", "Г"),
    ("blinker", "Д"),
    ("bowman", "Ж"),
    ("duelist", "И"),
    ("shifter_rook", "Й"),
    ("shifter_bishop", "Л"),
    ("titan", "П"),
    ("griffon", "Ц"),
    ("drake", "Ч"),
    ("archer", "Ш"),
    ("english_king", "Щ"),
    ("necromancer", "Ъ"),
    ("skeleton", "Ы"),
    ("pincer", "Ь"),
    ("squire_errant", "Э"),
    ("lion", "Ю"),
    ("withdrawer", "Я"),
];

/// The pieces that only work in the fog.
const LURKERS: [(&str, &str); 2] = [("assassin", "Ђ"), ("mistweaver", "Љ")];

fn with_guests(id: &str) -> Variant {
    let mut def: VariantDef = variant_def(id);
    let lurkers = if def.fog { &LURKERS[..] } else { &[] };
    for (guest, symbol) in GUESTS.iter().chain(lurkers) {
        def.pieces.push(guest.to_string());
        def.symbols.insert(guest.to_string(), symbol.to_string());
        def.enlisted.push(guest.to_string());
        if let Some(points) = &mut def.points {
            points.pieces.insert(guest.to_string(), 7);
        }
    }
    Variant::build(&def, &piece_defs(), &tile_defs()).expect("a variant with guests")
}

fn chess() -> Variant {
    with_guests("commander-chess")
}

/// What keeps both sides in the game, far from everything: a ship, an aircraft and troops each.
fn set(variant: &Variant, pieces: &str) -> GameState {
    corps_game(variant, &format!("{pieces} Nk1 Fa1 Ib1 nk12 fa12 ib12"))
}

/// The moves of the side to move that start on `from`, as text, sorted.
fn from(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut moves: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from))
        .map(ToString::to_string)
        .collect();
    moves.sort();
    moves
}

fn has(variant: &Variant, state: &GameState, text: &str) -> bool {
    state.legal_moves(variant).contains(&mv(text))
}

/// The ids of the pieces on `square`, the carrier first.
fn on(variant: &Variant, state: &GameState, square: &str) -> Vec<String> {
    state.board.get(sq(square)).map_or_else(Vec::new, |piece| {
        piece.members().map(|kind| variant.kind(kind).id.clone()).collect()
    })
}

#[test]
fn guests_move_as_in_their_own_game() {
    let variant = chess();
    // A cannon jumps over one piece, its own or not, and takes the first behind it. It slides to
    // the coast, and shells a ship at sea over a screen without going there.
    let state = set(&variant, "Ce1 ce12 Γd4 Id6 td9 Mh4 nj4");
    let moves = from(&variant, &state, "d4");
    assert!(moves.contains(&"d4d9".to_string()), "{moves:?}");
    assert!(moves.contains(&"d4d5".to_string()) && !moves.contains(&"d4d6".to_string()));
    assert!(moves.contains(&"d4j4*fire".to_string()), "{moves:?}");
    assert!(!moves.contains(&"d4j4".to_string()), "it cannot stand on the sea");
    // A horse is hobbled by the piece next to it; a griffon steps, then slides.
    let state = set(&variant, "Ce1 ce12 Δd4 Id5 Цf3");
    let moves = from(&variant, &state, "d4");
    assert!(!moves.contains(&"d4e6".to_string()) && moves.contains(&"d4b5".to_string()));
    assert!(has(&variant, &state, "f3g8") && has(&variant, &state, "f3h4"));
    // An archer never stops next to where it stood; a drake walks round corners.
    let state = set(&variant, "Ce1 ce12 Шd4 Чf3 Ig3");
    let moves = from(&variant, &state, "d4");
    assert!(moves.contains(&"d4d6".to_string()) && !moves.contains(&"d4d5".to_string()));
    assert!(has(&variant, &state, "f3g5") && !has(&variant, &state, "f3h3"));
    // Nobody with ways of its own goes on board, however light, and nobody carries it.
    let state = set(&variant, "Ce1 ce12 Θd4 Td5 Πe5 Γd2");
    assert!(!has(&variant, &state, "d4d5") && !has(&variant, &state, "e5d5") && !has(&variant, &state, "d2d4"));
}

#[test]
fn guests_promote_and_turn_into_others() {
    let variant = chess();
    let mut state = set(&variant, "Ce1 ch12 Θd11 Йc3 tc6");
    assert!(!has(&variant, &state, "d11d12") && has(&variant, &state, "d11d12=queen"));
    let event = state.apply(&variant, &mv("d11d12=queen")).expect("a promotion");
    assert_eq!(event.promoted_to, variant.kind_by_id("queen"));
    assert_eq!(on(&variant, &state, "d12"), ["queen"]);
    // The queen it became is a troop as well: heavy, on the mainland.
    state.apply(&variant, &mv("h12h11")).expect("a move");
    assert!(has(&variant, &state, "d12d6"));
    let event = state.apply(&variant, &mv("c3c6")).expect("takes the tank");
    assert_eq!(event.transformed, variant.kind_by_id("shifter_bishop"));
    // One that earns its spurs, and one that leaves a skeleton behind.
    let mut state = set(&variant, "Ce1 ce12 Эc3 id3 Ъf3");
    state.apply(&variant, &mv("c3d3")).expect("takes");
    assert_eq!(on(&variant, &state, "d3"), ["queen"]);
    state.apply(&variant, &mv("e12e11")).expect("a move");
    state.apply(&variant, &mv("f3g4")).expect("a move");
    assert_eq!(on(&variant, &state, "f3"), ["skeleton"]);
}

#[test]
fn a_captor_pays_for_taking_some_guests() {
    let variant = chess();
    // The martyr takes the tank and its load along.
    let mut state = set(&variant, "Ce1 ce12 (TI)d4 θd6");
    let event = state.apply(&variant, &mv("d4d6")).expect("a capture");
    assert_eq!(event.destroyed.len(), 1);
    assert_eq!(event.destroyed[0].1.members().count(), 2);
    assert!(on(&variant, &state, "d6").is_empty() && on(&variant, &state, "d4").is_empty());
    // A lone tank leaves its load behind, and only it dies.
    let mut state = set(&variant, "Ce1 ce12 (TI)d4 θd6");
    state.apply(&variant, &mv("d4d6@tank")).expect("a capture");
    assert_eq!(on(&variant, &state, "d4"), ["infantry"]);
    assert!(on(&variant, &state, "d6").is_empty());
    // One that blows up takes everything around it, loads included; a ship that shells it from afar
    // is out of reach.
    let mut state = set(&variant, "Ce1 ce12 Td4 ξd6 (ti)e7 Ie5");
    let event = state.apply(&variant, &mv("d4d6")).expect("a capture");
    assert_eq!(event.destroyed.len(), 3, "{:?}", event.destroyed);
    for square in ["d6", "e7", "e5"] {
        assert!(on(&variant, &state, square).is_empty(), "{square}");
    }
    let mut state = set(&variant, "Ce1 ce12 Nj5 ξg5 ih5 θf8 Ni8");
    let event = state.apply(&variant, &mv("j5g5*fire")).expect("a shot");
    assert_eq!(on(&variant, &state, "j5"), ["navy"]);
    assert_eq!(
        (event.landed, event.destroyed.len()),
        (sq("j5"), 1),
        "{:?}",
        event.destroyed
    );
    // The martyr is no threat to one that shot it.
    state.apply(&variant, &mv("e12e11")).expect("a move");
    assert!(has(&variant, &state, "i8f8*fire"), "{:?}", from(&variant, &state, "i8"));
    state.apply(&variant, &mv("i8f8*fire")).expect("a shot");
    assert_eq!(on(&variant, &state, "i8"), ["navy"]);
    // An ember comes back in the first corner of its side that is no sea and free.
    let mut state = set(&variant, "Ce1 ce12 Td4 πd6");
    state.apply(&variant, &mv("d4d6")).expect("a capture");
    assert_eq!(on(&variant, &state, "i12"), ["ember"], "j12 and k12 are the sea");
}

#[test]
fn units_heed_what_protects_or_holds_a_piece() {
    let variant = chess();
    // Only the Commander takes a golem.
    let state = set(&variant, "Cd2 ce12 Td8 σd6 Ie6");
    assert!(!has(&variant, &state, "d8d6") && !has(&variant, &state, "e6d6"));
    let why = state.obstacle(&variant, sq("d8"), Some(sq("d6"))).expect("a reason");
    assert_eq!(why.kind, ObstacleKind::RoyalOnly);
    let state = set(&variant, "Cd5 ce12 σd6");
    assert!(has(&variant, &state, "d5d6"));
    // An aegis guards what stands around it, itself aside; a paladin the Commander next to it.
    let state = set(&variant, "Cd2 ce12 Td8 td6 φe6 Tg6");
    assert!(!has(&variant, &state, "d8d6"));
    let why = state.obstacle(&variant, sq("d8"), Some(sq("d6"))).expect("a reason");
    assert_eq!((why.kind, why.by), (ObstacleKind::Guarded, Some(sq("e6"))));
    assert!(has(&variant, &state, "g6e6"));
    let state = set(&variant, "Cd2 cd8 Td6 ψe8");
    assert!(!has(&variant, &state, "d6d8"));
    let state = set(&variant, "Cd2 cd8 Td6");
    assert!(has(&variant, &state, "d6d8"));
    // Nobody next to a basilisk moves, whoever is on board.
    let state = set(&variant, "Cd2 ce12 (TI)d6 ωe7 Tg6");
    assert!(from(&variant, &state, "d6").is_empty());
    assert!(!from(&variant, &state, "g6").is_empty());
    assert_eq!(
        state.obstacle(&variant, sq("d6"), None).map(|why| why.kind),
        Some(ObstacleKind::Frozen)
    );
}

#[test]
fn guests_deal_with_whole_stacks() {
    let variant = chess();
    // A trickster changes places with a loaded tank, a titan pushes one, alive with its load.
    let mut state = set(&variant, "Ce1 ce12 Гd4 (TI)f6 Пg3 (ti)g6");
    assert!(!has(&variant, &state, "d4k1"), "the ship would stand on the land");
    let event = state.apply(&variant, &mv("g3g6")).expect("a push");
    assert_eq!(on(&variant, &state, "g7"), ["tank", "infantry"], "{event:?}");
    state.apply(&variant, &mv("e12e11")).expect("a move");
    state.apply(&variant, &mv("d4f6")).expect("a swap");
    assert_eq!(on(&variant, &state, "d4"), ["tank", "infantry"]);
    assert_eq!(on(&variant, &state, "f6"), ["trickster"]);
    // A blinker goes anywhere on the land. One that jumps takes the stack it goes over.
    let mut state = set(&variant, "Ce1 ce12 Дd4 Щe5 (ti)f6");
    assert!(has(&variant, &state, "d4a9") && !has(&variant, &state, "d4k6"));
    let event = state.apply(&variant, &mv("e5g7")).expect("a jump");
    assert_eq!(event.captured.map(|piece| piece.members().count()), Some(2));
    // A bowman stays home, a duelist falls with its victim, a berserker goes on.
    let mut state = set(&variant, "Ce1 ce12 Жd4 (ti)d6 Иf2 mf5 Бb3 ib4 mc5");
    state.apply(&variant, &mv("d4d6")).expect("a shot");
    assert_eq!(on(&variant, &state, "d4"), ["bowman"]);
    state.apply(&variant, &mv("e12e11")).expect("a move");
    state.apply(&variant, &mv("f2f5")).expect("a duel");
    assert!(on(&variant, &state, "f5").is_empty());
    state.apply(&variant, &mv("e11e10")).expect("a move");
    state.apply(&variant, &mv("b3b4")).expect("a capture");
    assert_eq!(state.to_move, WHITE, "it goes on");
    assert!(state.legal_moves(&variant).iter().all(|mv| mv.from == sq("b4")));
    state.apply(&variant, &mv("b4c5")).expect("another");
    assert_eq!(state.to_move, BLACK);
}

/// What guests take, or take along, counts for the points of the total war with all it carried.
#[test]
fn points_count_what_guests_take() {
    let variant = with_guests("commander-total");
    let worth = |pieces: &str| {
        let before = set(&variant, pieces);
        let rules = variant.points.clone().expect("a total war");
        let stack = before.board.get(sq("d6")).expect("a stack");
        rules.worth(stack)
    };
    let pieces = "Ce1 ce12 Λd4 (ti)d6";
    let mut state = set(&variant, pieces);
    state.apply(&variant, &mv("d4d6")).expect("a capture");
    assert_eq!(state.points, [worth(pieces), 0]);
    // The martyr takes the captor along: both sides score.
    let mut state = set(&variant, "Ce1 ce12 (TI)d4 θd6");
    let martyr = worth("Ce1 ce12 θd6");
    state.apply(&variant, &mv("d4d6")).expect("a capture");
    assert_eq!(state.points, [martyr, worth(pieces)]);
}

/// Both sides with every guest, some next to stacks, ships and aircraft.
fn at_war(variant: &Variant, seed: u64) -> GameState {
    let mut rng = Rng::new(seed);
    let mut state = set(variant, "Cd1 (NTI)j3 (TM)b2 Gc2 cd12 (nti)j10 (tm)b11 gc11");
    let mut guests: Vec<KindId> = GUESTS
        .iter()
        .chain(&LURKERS)
        .filter_map(|(id, _)| variant.kind_by_id(id))
        .collect();
    for _ in 0..10 {
        let kind = guests.swap_remove(rng.index(guests.len()));
        for color in [WHITE, BLACK] {
            let free: Vec<Square> = state
                .board
                .squares()
                .filter(|&square| {
                    let own = if color == WHITE { square.rank } else { 11 - square.rank };
                    (2..5).contains(&own)
                        && state.board.get(square).is_none()
                        && variant.kind(kind).enter[usize::from(state.board.tile(square))]
                })
                .collect();
            state
                .board
                .set(free[rng.index(free.len())], Some(Piece::new(color, kind)));
        }
    }
    // From the text of the position, so that everything it keeps besides the board is right.
    GameState::from_fen(variant, &state.to_fen(variant).expect("a text")).expect("a position")
}

/// Every offered move is accepted and listed once, nothing stands where it may not, nothing vanishes
/// but by dying, and what the bots ask of the board agrees with playing the moves out.
#[test]
fn random_games_with_every_guest_play_on() {
    let (mut fired, mut turned, mut died, mut extra) = (0, 0, 0, 0);
    for id in ["commander-chess", "commander-fog", "commander-total-fog"] {
        let variant = with_guests(id);
        let count = |board: &Board| board.pieces().map(|(_, piece)| piece.members().count()).sum::<usize>();
        for seed in 0..12 {
            let mut rng = Rng::new(seed);
            let mut state = at_war(&variant, seed);
            while state.outcome.is_none() && state.ply < 200 {
                let label = format!("{id} {seed}, ply {}", state.ply);
                let moves = state.legal_moves(&variant);
                assert!(!moves.is_empty(), "{label}");
                let distinct: HashSet<&Move> = moves.iter().collect();
                assert_eq!(distinct.len(), moves.len(), "{label}");
                let choice = moves[rng.index(moves.len())].clone();
                let (before, mover) = (count(&state.board), state.to_move);
                if state.ply % 5 == 0 && !variant.fog {
                    let mut played = state.board.clone();
                    if !choice.is_in_place() {
                        movegen::play(&variant, &mut played, &choice)
                            .unwrap_or_else(|error| panic!("{label}: {error}"));
                    }
                    let target = state
                        .board
                        .pieces()
                        .find(|(_, piece)| piece.color != mover && variant.holds_royal(*piece))
                        .map(|(square, _)| square)
                        .expect("a commander");
                    check_threats(&variant, &state.board, mover, target, &label);
                }
                let event = state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("{label}: {choice} was offered but refused: {error}"));
                let lost = event.captured.map_or(0, |piece| piece.members().count())
                    + event
                        .destroyed
                        .iter()
                        .map(|(_, piece)| piece.members().count())
                        .sum::<usize>();
                let now = count(&state.board);
                // An ember comes back, a necromancer leaves a skeleton, a pushed piece lives on.
                assert!(now + lost >= before && now <= before + 1, "{label}: {choice} {event:?}");
                extra += usize::from(state.to_move == mover && state.outcome.is_none());
                fired += usize::from(choice.is_fire());
                turned += usize::from(event.promoted_to.or(event.transformed).is_some());
                died += event.destroyed.len();
                for (square, piece) in state.board.pieces() {
                    let kind = variant.kind(piece.kind);
                    assert!(
                        kind.enter[usize::from(state.board.tile(square))],
                        "{label}: {choice} left {} on {square}",
                        kind.id
                    );
                }
            }
        }
    }
    assert!(
        fired > 30 && turned > 20 && died > 25 && extra > 100,
        "{fired} shots, {turned} turned into others, {died} died, {extra} more moves"
    );
}

/// [`movegen::threats`] finds the moves after which `by` attacks `target`, as playing them does.
fn check_threats(variant: &Variant, board: &Board, by: Color, target: Square, label: &str) {
    let (_, found) = movegen::threats(variant, board, by, target);
    let attacked = |board: &Board| movegen::is_attacked(variant, board, target, by);
    for (from, landing) in found {
        let reaches = movegen::moves_from(variant, board, from).into_iter().any(|mv| {
            let mut after = board.clone();
            if movegen::play(variant, &mut after, &mv).is_err() {
                return false;
            }
            let takes = after.get(target).is_none_or(|piece| piece.color == by);
            (mv.to == landing || mv.is_fire() || after.get(landing).is_some_and(|piece| piece.color == by))
                && (takes || attacked(&after))
        });
        assert!(
            reaches,
            "{label}: {by} from {from} to {landing} does not threaten {target}"
        );
    }
}

/// The view of a side never changes when the enemy pieces it does not see are other pieces.
#[test]
fn the_fog_keeps_the_guests_to_itself() {
    let (mut changes, mut hidden_lurkers, mut met) = (0, 0, 0);
    for id in ["commander-fog", "commander-total-fog"] {
        let variant = with_guests(id);
        let tank = variant.kind_by_id("tank").expect("a tank");
        for seed in 20..32 {
            let mut rng = Rng::new(seed);
            let mut state = at_war(&variant, seed);
            while state.outcome.is_none() && state.ply < 120 {
                for viewer in [WHITE, BLACK] {
                    let view = view_for(&variant, &state, viewer);
                    let seen = visible_squares(&variant, &state.board, viewer);
                    let mut other = state.clone();
                    for (square, piece) in state.board.pieces().filter(|(_, piece)| piece.color != viewer) {
                        let index = state.board.index(square);
                        let shown = matches!(view.cells[index], chess_core::ViewCell::Piece { .. });
                        if shown || variant.holds_royal(piece) {
                            continue;
                        }
                        if seen[index] {
                            // Concealed by itself or by a neighbour.
                            hidden_lurkers += 1;
                            continue;
                        }
                        let stands = variant.kind(tank).enter[usize::from(state.board.tile(square))];
                        let kind = variant.kind(piece.kind);
                        // What conceals its neighbours in sight says so by their absence.
                        if stands && !kind.cloaks {
                            let changed = Piece {
                                kind: tank,
                                cargo: Cargo::EMPTY,
                                ..piece
                            };
                            changes += usize::from(changed != piece);
                            other.board.set(square, Some(changed));
                        }
                    }
                    assert_eq!(
                        view,
                        view_for(&variant, &other, viewer),
                        "{id} {seed}, ply {}: {viewer}",
                        state.ply
                    );
                }
                let moves = state.legal_moves(&variant);
                let choice = moves[rng.index(moves.len())].clone();
                let event = state
                    .apply(&variant, &choice)
                    .unwrap_or_else(|error| panic!("{id} {seed}: {choice} was offered but refused: {error}"));
                met += usize::from(event.revealed.is_some());
            }
        }
    }
    assert!(
        changes > 1_000 && hidden_lurkers > 20 && met > 5,
        "{changes} changes, {hidden_lurkers} lurkers, {met} met in the dark"
    );
}

/// A piece out of sight that holds a unit, or guards its target, shows itself and the move does not
/// happen.
#[test]
fn what_the_fog_hides_still_holds_and_guards() {
    let variant = with_guests("commander-fog");
    // The militia behind the tank blocks its view of the aegis on f8.
    let mut state = set(&variant, "Cd1 ch11 Td6 md8 φf8");
    let seen = visible_squares(&variant, &state.board, WHITE);
    assert!(!seen[state.board.index(sq("f8"))], "the aegis is in the fog");
    assert!(has(&variant, &state, "d6d8"));
    let event = state.apply(&variant, &mv("d6d8")).expect("tried in the dark");
    assert_eq!(
        (event.revealed, event.landed, event.captured),
        (Some(sq("f8")), sq("d6"), None)
    );
    assert_eq!(on(&variant, &state, "d8"), ["militia"]);
    assert_eq!(state.to_move, BLACK, "the turn is used up");
}
