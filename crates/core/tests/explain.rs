//! Roadmap 28: why a piece cannot make a move. The rules are the same for both sides; what keeps
//! one piece from taking another is named, and only when the player sees it.

mod common;

use chess_core::{
    Board, Color, GameState, Move, Obstacle, ObstacleKind, Piece, Rng, Setup, Square, Variant, VariantDef, view_for,
};
use common::{piece_defs, tile_defs};

/// A 9x9 board with a king each in the corners and `pieces` in the variant; nothing hidden unless
/// `fog`.
fn arena(pieces: &[&str], fog: bool, map: Option<Vec<String>>) -> Variant {
    let mut ids = vec!["king".to_string()];
    ids.extend(pieces.iter().map(ToString::to_string));
    // Every piece its own letter, whatever its symbol is: they are set by hand below.
    let symbols = ids
        .iter()
        .zip('A'..='Z')
        .map(|(id, letter)| (id.clone(), letter.to_string()))
        .collect();
    let def = VariantDef {
        id: "arena".to_string(),
        name: "Arena".to_string(),
        width: 9,
        height: 9,
        pieces: ids,
        symbols,
        fog,
        win: "capture_royal".to_string(),
        setup: vec![
            "a8".into(),
            "9".into(),
            "9".into(),
            "9".into(),
            "9".into(),
            "9".into(),
            "9".into(),
            "9".into(),
            "8A".into(),
        ],
        tiles: if map.is_some() {
            vec!["mud".to_string(), "sanctuary".to_string()]
        } else {
            Vec::new()
        },
        map: map.unwrap_or_default(),
        ..VariantDef::default()
    };
    Variant::build(&def, &piece_defs(), &tile_defs()).expect("the arena builds")
}

fn place(variant: &Variant, pieces: &[(Color, &str, &str)], to_move: Color) -> GameState {
    let mut board = variant.initial_board();
    for &(color, id, square) in pieces {
        let kind = variant.kind_by_id(id).expect("a piece of the arena");
        board.set(Square::parse(square).expect("a square"), Some(Piece::new(color, kind)));
    }
    GameState::from_setup(variant, Setup::new(board, to_move)).expect("a position")
}

fn sq(text: &str) -> Square {
    Square::parse(text).expect("a square")
}

fn can(variant: &Variant, state: &GameState, from: &str, to: &str) -> bool {
    state
        .legal_moves(variant)
        .iter()
        .any(|mv| mv.from == sq(from) && mv.to == sq(to))
}

/// The bug report behind this file: "my wolf cannot take theirs, but theirs takes mine". Without
/// anything else around, each takes the other.
#[test]
fn two_wolves_take_each_other_whoever_moves() {
    let variant = arena(&["wolf"], false, None);
    for (mine, theirs) in [("d4", "e5"), ("d4", "d6"), ("d4", "f6"), ("d4", "f5"), ("d4", "e6")] {
        for color in [Color::White, Color::Black] {
            let state = place(
                &variant,
                &[(color, "wolf", mine), (color.opposite(), "wolf", theirs)],
                color,
            );
            assert!(can(&variant, &state, mine, theirs), "{color} {mine} x {theirs}");
            assert_eq!(state.obstacle(&variant, sq(mine), Some(sq(theirs))), None);
            let back = place(
                &variant,
                &[(color, "wolf", mine), (color.opposite(), "wolf", theirs)],
                color.opposite(),
            );
            assert!(can(&variant, &back, theirs, mine), "{color}: {theirs} x {mine}");
        }
    }
}

#[test]
fn the_piece_that_guards_a_wolf_is_named() {
    let variant = arena(&["wolf", "guardian"], false, None);
    for color in [Color::White, Color::Black] {
        let enemy = color.opposite();
        let pieces = [(color, "wolf", "d4"), (enemy, "wolf", "d6"), (enemy, "guardian", "e7")];
        let state = place(&variant, &pieces, color);
        assert!(!can(&variant, &state, "d4", "d6"));
        assert_eq!(
            state.obstacle(&variant, sq("d4"), Some(sq("d6"))),
            Some(Obstacle {
                kind: ObstacleKind::Guarded,
                by: Some(sq("e7")),
            })
        );
        // The other wolf has no guard against it, and takes.
        let answer = place(&variant, &pieces, enemy);
        assert!(can(&variant, &answer, "d6", "d4"));
        // A square the wolf does not reach has no story.
        assert_eq!(state.obstacle(&variant, sq("d4"), Some(sq("d8"))), None);
    }
}

#[test]
fn the_piece_that_paralyzes_a_wolf_is_named() {
    let variant = arena(&["wolf", "immobilizer"], false, None);
    let state = place(
        &variant,
        &[
            (Color::White, "wolf", "d4"),
            (Color::Black, "wolf", "d6"),
            (Color::Black, "immobilizer", "c3"),
        ],
        Color::White,
    );
    let frozen = Some(Obstacle {
        kind: ObstacleKind::Frozen,
        by: Some(sq("c3")),
    });
    assert_eq!(state.obstacle(&variant, sq("d4"), Some(sq("d6"))), frozen);
    assert_eq!(state.obstacle(&variant, sq("d4"), None), frozen);
}

#[test]
fn mud_and_sanctuaries_are_named() {
    let mut map = vec![".".repeat(9); 9];
    let tiles = tile_defs();
    let symbol = |id: &str| {
        let tile = tiles.iter().find(|tile| tile.id == id).expect("a shipped tile");
        tile.symbol_char()
    };
    // Rows from the top: d4 is row 6 (rank 4), d6 row 4.
    map[5] = format!("...{}.....", symbol("mud"));
    let variant = arena(&["wolf"], false, Some(map.clone()));
    let pieces = [(Color::White, "wolf", "d4"), (Color::Black, "wolf", "d6")];
    let state = place(&variant, &pieces, Color::White);
    assert_eq!(
        state
            .obstacle(&variant, sq("d4"), Some(sq("d6")))
            .map(|obstacle| obstacle.kind),
        Some(ObstacleKind::Slowed)
    );
    map[5] = ".".repeat(9);
    map[3] = format!("...{}.....", symbol("sanctuary"));
    let variant = arena(&["wolf"], false, Some(map));
    let state = place(&variant, &pieces, Color::White);
    assert_eq!(
        state.obstacle(&variant, sq("d4"), Some(sq("d6"))),
        Some(Obstacle {
            kind: ObstacleKind::Sanctuary,
            by: Some(sq("d6")),
        })
    );
}

#[test]
fn a_move_that_leaves_the_king_attacked_says_so() {
    let variant = common::variant("standard");
    let state = GameState::from_fen(&variant, "4r2k/8/8/8/8/8/4N3/4K3 w - - 0 1").expect("a position");
    assert_eq!(
        state
            .obstacle(&variant, sq("e2"), Some(sq("c3")))
            .map(|obstacle| obstacle.kind),
        Some(ObstacleKind::Check)
    );
    assert_eq!(
        state.obstacle(&variant, sq("e2"), None).map(|obstacle| obstacle.kind),
        Some(ObstacleKind::Check)
    );
    // Not that player's piece, an empty square: nothing to explain.
    assert_eq!(state.obstacle(&variant, sq("e8"), None), None);
    assert_eq!(state.obstacle(&variant, sq("a1"), None), None);
}

/// Two positions that differ only in what the player does not see get the same answers.
#[test]
fn in_the_fog_nothing_unseen_is_named() {
    let variant = arena(&["wolf", "guardian", "immobilizer", "rook"], true, None);
    let seen = [(Color::White, "wolf", "d4"), (Color::Black, "wolf", "d6")];
    let plain = place(&variant, &seen, Color::White);
    // A guard behind the enemy wolf, out of sight of the white one (two steps, d6 in the way).
    let mut guarded = seen.to_vec();
    guarded.push((Color::Black, "guardian", "d7"));
    let guarded = place(&variant, &guarded, Color::White);
    assert_eq!(
        view_for(&variant, &plain, Color::White),
        view_for(&variant, &guarded, Color::White),
        "the guard is out of sight"
    );
    for square in plain.board.squares() {
        assert_eq!(
            plain.obstacle(&variant, sq("d4"), Some(square)),
            guarded.obstacle(&variant, sq("d4"), Some(square)),
            "{square}"
        );
    }
}

/// Random positions with random pieces out of sight: whenever the views of two of them are the same,
/// so is every answer.
#[test]
fn answers_follow_from_the_view() {
    let kinds = [
        "wolf",
        "guardian",
        "templar",
        "aegis",
        "gorgon",
        "immobilizer",
        "rook",
        "knight",
    ];
    let variant = arena(&kinds, true, None);
    let mut rng = Rng::new(28);
    let mut compared = 0;
    for _ in 0..400 {
        let mut pieces: Vec<(Color, &str, Square)> = Vec::new();
        let mut taken: Vec<Square> = vec![sq("a9"), sq("i1")];
        for color in [Color::White, Color::White, Color::Black, Color::Black] {
            let square = Square::new(pick(&mut rng, 9), pick(&mut rng, 9));
            if !taken.contains(&square) {
                taken.push(square);
                pieces.push((color, kinds[rng.index(kinds.len())], square));
            }
        }
        let state = position(&variant, &pieces);
        let view = view_for(&variant, &state, Color::White);
        // One more black piece, on a square White does not see.
        let hidden = Square::new(pick(&mut rng, 9), pick(&mut rng, 9));
        if taken.contains(&hidden) {
            continue;
        }
        pieces.push((Color::Black, kinds[rng.index(kinds.len())], hidden));
        let more = position(&variant, &pieces);
        if view_for(&variant, &more, Color::White) != view {
            continue;
        }
        compared += 1;
        for &(color, _, from) in &pieces {
            if color != Color::White {
                continue;
            }
            assert_eq!(
                state.obstacle(&variant, from, None),
                more.obstacle(&variant, from, None)
            );
            for to in state.board.squares() {
                assert_eq!(
                    state.obstacle(&variant, from, Some(to)),
                    more.obstacle(&variant, from, Some(to)),
                    "{pieces:?}: {from} to {to}"
                );
            }
        }
    }
    assert!(compared > 100, "only {compared} pairs compared");
}

fn pick(rng: &mut Rng, count: usize) -> u8 {
    u8::try_from(rng.index(count)).unwrap_or_default()
}

fn position(variant: &Variant, pieces: &[(Color, &str, Square)]) -> GameState {
    let mut board: Board = variant.initial_board();
    for &(color, id, square) in pieces {
        let kind = variant.kind_by_id(id).expect("a piece of the arena");
        board.set(square, Some(Piece::new(color, kind)));
    }
    GameState::from_setup(variant, Setup::new(board, Color::White)).expect("a position")
}

/// A legal move has no obstacle, and a piece with a legal move is never said to have none.
#[test]
fn legal_moves_have_no_obstacle() {
    for id in ["standard", "xiangqi", "fog", "chu-shogi", "arcana", "checkers"] {
        let variant = common::variant(id);
        let mut state = GameState::new(&variant);
        let mut rng = Rng::new(5);
        for _ in 0..40 {
            let moves: Vec<Move> = state.legal_moves(&variant);
            if state.outcome.is_some() || moves.is_empty() {
                break;
            }
            for mv in moves.iter().filter(|mv| !mv.is_in_place()) {
                assert_eq!(state.obstacle(&variant, mv.from, Some(mv.to)), None, "{id}: {mv}");
                assert_eq!(state.obstacle(&variant, mv.from, None), None, "{id}: {mv}");
            }
            let mv = moves[rng.index(moves.len())].clone();
            state.apply(&variant, &mv).expect("a legal move");
        }
    }
}
