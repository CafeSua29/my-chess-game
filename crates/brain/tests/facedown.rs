//! Roadmap 44: the bots play with pieces that lie face down, theirs and the opponent's. They know no
//! more than their view tells: what may lie there, not what does.

use std::path::Path;

use chess_brain::arena::play_match;
use chess_brain::belief::Belief;
use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain, GreedyBrain, RandomBrain, draw};
use chess_core::{Color, Face, GameState, Move, PlayerView, Rng, Square, Variant, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn alphabeta(seed: u64, nodes: u64) -> AlphaBetaBrain {
    AlphaBetaBrain::with_limits(seed, Limits::nodes(nodes))
}

/// A game between `brains`, one for each player, of at most `plies` plies; every move is legal.
fn play(variant: &Variant, seed: u64, brains: &mut [Box<dyn Brain>], plies: u32) -> GameState {
    let mut state = GameState::dealt(variant, seed);
    while state.outcome.is_none() && state.ply < plies {
        let seat = variant.players().iter().position(|&color| color == state.to_move);
        let view = view_for(variant, &state, state.to_move);
        let mv = brains[seat.expect("a player is to move")]
            .choose_move(variant, &view)
            .expect("the game goes on: there is a move");
        assert!(view.legal_moves.contains(&mv), "{} seed {seed}: {mv}", variant.id);
        state.apply(variant, &mv).expect("a legal move");
    }
    state
}

/// The kinds that may lie under the pieces of `color`, with how many there are.
fn pool(view: &PlayerView, color: Color) -> Vec<(String, u8)> {
    let known = view.facedown.as_ref().expect("pieces lie face down");
    let pool = known.pools.iter().find(|pool| pool.color == color);
    pool.map(|pool| {
        pool.pieces
            .iter()
            .map(|piece| (piece.kind.clone(), piece.count))
            .collect()
    })
    .unwrap_or_default()
}

#[test]
fn every_bot_plays_every_kind_of_chess_face_down() {
    let catalog = catalog();
    // In the open and in the fog; with hands, ambush, combined arms, other boards, more players.
    for (mode, board) in [
        ("classic+facedown", "square-8"),
        ("classic+facedown", "xiangqi"),
        ("classic+facedown+fog", "xiangqi"),
        ("classic+facedown+drops+fog", "shogi"),
        ("classic+facedown+ambush", "square-10"),
        ("classic+facedown+fog", "commander"),
        ("classic+facedown", "hex-11"),
        ("classic+facedown+fog", "kingdoms"),
        ("classic+facedown", "cross-12"),
        ("classic+facedown", "round-18"),
    ] {
        let variant = catalog
            .compose(mode, board, 5)
            .unwrap_or_else(|error| panic!("{mode} on {board}: {error}"));
        assert!(variant.facedown);
        let mut brains: Vec<Box<dyn Brain>> = (0u64..)
            .zip(variant.players())
            .map(|(seat, _)| -> Box<dyn Brain> {
                match seat % 3 {
                    0 => Box::new(alphabeta(seat, 1_000)),
                    1 => Box::new(GreedyBrain::new(seat)),
                    _ => Box::new(RandomBrain::new(seat)),
                }
            })
            .collect();
        play(&variant, 3, &mut brains, 40);
    }
}

#[test]
fn the_same_view_gives_the_same_move_whatever_lies_there() {
    let catalog = catalog();
    let variant = catalog.variant("xiangqi-facedown").expect("catalog variant");
    let mut moves = Vec::new();
    for seed in 0..4 {
        let state = GameState::dealt(variant, seed);
        let view = view_for(variant, &state, state.to_move);
        moves.push(alphabeta(7, 6_000).choose_move(variant, &view));
    }
    assert!(moves[0].is_some());
    assert!(moves.iter().all(|mv| *mv == moves[0]), "{moves:?}");
}

/// A rook can take a knight that stands open or a piece that lies face down. It takes the second when
/// what is left to lie there is worth more.
#[test]
fn a_piece_face_down_is_worth_what_may_lie_there() {
    let catalog = catalog();
    let variant = catalog.variant("standard-facedown").expect("catalog variant");
    let mut board = GameState::new(variant).board;
    let square = |name: &str| name.parse::<Square>().expect("a square");
    let kind = |id: &str| variant.kind_by_id(id).expect("a piece of chess");
    // The kings, a white rook that is face up, and two black pieces it can take: a knight in the open
    // and a piece face down that moves like a pawn. A pawn on e7 keeps the rook from giving check.
    let others: Vec<Square> = board
        .pieces()
        .filter(|(_, piece)| !variant.kind(piece.kind).royal)
        .map(|(at, _)| at)
        .collect();
    for at in others {
        board.set(at, None);
    }
    let template = GameState::new(variant).board.get(square("a7")).expect("a black pawn");
    let rook = chess_core::Piece {
        color: Color::White,
        kind: kind("rook"),
        face: Face::Up,
        moved: true,
        ..template
    };
    board.set(square("h4"), Some(rook));
    for (at, id) in [("h7", "knight"), ("e7", "pawn")] {
        let open = chess_core::Piece {
            kind: kind(id),
            face: Face::Up,
            moved: true,
            ..template
        };
        board.set(square(at), Some(open));
    }
    let under = |real: &str| chess_core::Piece {
        face: Face::Down(kind(real)),
        ..template
    };
    let choice = |real: &str| {
        let mut board = board.clone();
        board.set(square("a4"), Some(under(real)));
        let state = GameState::from_board(variant, board, Color::White, None, 0, 20, None).expect("a position");
        let view = view_for(variant, &state, Color::White);
        assert_eq!(pool(&view, Color::Black), [(real.to_string(), 1)]);
        let greedy = GreedyBrain::new(1).choose_move(variant, &view).expect("a move");
        let deep = alphabeta(1, 20_000).choose_move(variant, &view).expect("a move");
        (greedy.to_string(), deep.to_string())
    };
    // Only one piece of Black is not accounted for, so the view tells what it is.
    assert_eq!(choice("queen"), ("h4a4".to_string(), "h4a4".to_string()));
    assert_eq!(choice("pawn"), ("h4h7".to_string(), "h4h7".to_string()));
}

/// What the bot takes to lie under each piece in the fog comes from what may still lie there, and its
/// own pieces are dealt too: it does not know them.
#[test]
fn guesses_in_the_fog_deal_what_is_left() {
    let catalog = catalog();
    let variant = catalog
        .compose("classic+facedown+fog", "xiangqi", 1)
        .expect("a mode of the shipped data");
    for seed in 0..6 {
        let mut state = GameState::dealt(&variant, seed);
        let mut rng = Rng::new(seed);
        let me = Color::Black;
        let mut belief = Belief::new();
        while state.outcome.is_none() && state.ply < 40 {
            let view = view_for(&variant, &state, me);
            belief.update(&variant, &view);
            if state.to_move == me {
                let board = chess_brain::position::view_board(&variant, &view).expect("a board");
                let sampler = belief.sampler(&variant, &view, &board);
                for _ in 0..4 {
                    let guess = sampler.draw(&variant, &mut rng);
                    for color in [Color::White, Color::Black] {
                        let mut left = pool(&view, color);
                        for (at, piece) in guess.pieces().filter(|(_, piece)| piece.color == color) {
                            if !piece.is_down() || (color == me && !known_down(&view, at)) {
                                continue;
                            }
                            if color != me {
                                let id = &variant.kind(piece.real()).id;
                                let entry = left.iter_mut().find(|(kind, _)| kind == id);
                                let entry = entry.unwrap_or_else(|| panic!("no {id} may lie on {at}"));
                                assert!(entry.1 > 0, "seed {seed}: one {id} too many");
                                entry.1 -= 1;
                            }
                        }
                    }
                }
            }
            let legal = state.legal_moves(&variant);
            let mv: Move = legal[rng.index(legal.len())].clone();
            if state.to_move == me {
                belief.chose(&variant, &view, &mv);
            }
            state.apply(&variant, &mv).expect("a legal move");
        }
    }
}

fn known_down(view: &PlayerView, square: Square) -> bool {
    view.facedown
        .as_ref()
        .is_some_and(|known| known.squares.contains(&square))
}

#[test]
fn a_match_deals_anew_for_every_pair_of_games() {
    let catalog = catalog();
    let variant = catalog.variant("standard-facedown").expect("catalog variant");
    let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
    let games = || {
        let mut records = Vec::new();
        play_match(variant, 6, 4, &greedy, &greedy, &mut |record| {
            records.push(record.clone())
        });
        records
    };
    assert_eq!(games(), games(), "the same seed gives the same match");
}

#[test]
fn alphabeta_beats_greedy_face_down() {
    let catalog = catalog();
    for id in ["xiangqi-facedown", "standard-facedown"] {
        let variant = catalog.variant(id).expect("catalog variant");
        let strong = |seed: u64| -> Box<dyn Brain> { Box::new(alphabeta(seed, 4_000)) };
        let greedy = |seed: u64| -> Box<dyn Brain> { Box::new(GreedyBrain::new(seed)) };
        let result = play_match(variant, 6, 2, &strong, &greedy, &mut |_| {});
        assert!(result.wins >= 5, "{id}: {result:?}");
    }
}

/// The bots weigh an offer of a draw with what may lie under each piece, not with the pieces of the
/// squares.
#[test]
fn an_offer_of_a_draw_counts_what_may_lie_there() {
    let catalog = catalog();
    let variant = catalog.variant("standard-facedown").expect("catalog variant");
    let square = |name: &str| name.parse::<Square>().expect("a square");
    let kind = |id: &str| variant.kind_by_id(id).expect("a piece of chess");
    let start = GameState::new(variant).board;
    let accepts = |mine: &str| {
        let mut board = start.clone();
        for (at, piece) in start.pieces() {
            let stays = variant.kind(piece.kind).royal || [square("a2"), square("a7")].contains(&at);
            let real = if piece.color == Color::White { mine } else { "rook" };
            board.set(
                at,
                stays.then_some(chess_core::Piece {
                    face: match piece.face {
                        Face::Down(_) => Face::Down(kind(real)),
                        face => face,
                    },
                    ..piece
                }),
            );
        }
        let state = GameState::from_board(variant, board, Color::White, None, 0, 60, None).expect("a position");
        draw::accepts_draw(variant, &view_for(variant, &state, Color::White))
    };
    assert!(accepts("pawn"), "a pawn against a rook, both on the squares of pawns");
    assert!(!accepts("queen"));
}
