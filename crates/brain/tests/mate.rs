//! The mate solver behind the puzzles (roadmap 28).

use std::path::Path;

use chess_brain::mate::{MateSolver, OutOfNodes, left_out};
use chess_core::{GameState, Move, Variant};
use chess_data::Catalog;

const NODES: u64 = 400_000;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn position<'a>(catalog: &'a Catalog, variant: &str, fen: &str) -> (&'a Variant, GameState) {
    let variant = catalog.variant(variant).expect("a shipped variant");
    (variant, GameState::from_fen(variant, fen).expect("a position"))
}

fn moves(list: &[&str]) -> Vec<Move> {
    list.iter().map(|text| Move::parse(text).expect("a move")).collect()
}

#[test]
fn finds_the_back_rank_mate_and_only_that() {
    let catalog = catalog();
    let (variant, state) = position(&catalog, "standard", "6k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1");
    let mut solver = MateSolver::new(variant, NODES);
    assert_eq!(solver.distance(&state, 3), Ok(Some(1)));
    assert_eq!(solver.solutions(&state, 1), Ok(moves(&["a1a8"])));
    assert_eq!(solver.line(&state, 1), Ok(moves(&["a1a8"])));
}

/// Two rooks walk the king to the edge: the checks alone find it too.
#[test]
fn finds_a_mate_in_two_with_the_best_defence_in_between() {
    let catalog = catalog();
    let (variant, state) = position(&catalog, "standard", "7k/8/8/8/8/8/R7/1R4K1 w - - 0 1");
    let mut solver = MateSolver::new(variant, NODES);
    assert_eq!(solver.wins(&state, 1), Ok(false));
    assert_eq!(solver.distance(&state, 3), Ok(Some(2)));
    let line = solver.line(&state, 2).expect("enough nodes");
    assert_eq!(line.len(), 3);
    let mut after = state.clone();
    for mv in &line {
        after.apply(variant, mv).expect("legal");
    }
    assert!(after.outcome.is_some(), "{line:?} does not end the game");

    let mut first = state;
    first.apply(variant, &line[0]).expect("legal");
    assert_eq!(solver.lost(&first, 1), Ok(true));
    assert_eq!(
        solver.best_defence(&first, 1).expect("enough nodes"),
        Some(line[1].clone())
    );
}

/// Black to move is stalemated after the wrong queen move: no win, and nothing to defend.
#[test]
fn a_stalemate_is_not_a_win() {
    let catalog = catalog();
    let (variant, state) = position(&catalog, "standard", "7k/8/6K1/8/8/8/8/5Q2 w - - 0 1");
    let mut solver = MateSolver::new(variant, NODES);
    let wins = solver.solutions(&state, 1).expect("enough nodes");
    assert!(wins.contains(&Move::parse("f1f8").expect("a move")), "{wins:?}");
    assert!(
        !wins.contains(&Move::parse("f1f7").expect("a move")),
        "Qf7 is stalemate"
    );
}

/// In xiangqi a player without a move has lost, and the generals may not face each other.
#[test]
fn knows_the_wins_of_xiangqi() {
    let catalog = catalog();
    let (variant, state) = position(&catalog, "xiangqi", "4g4/9/5S3/9/9/9/9/9/9/3G5 w - - 0 1");
    let mut solver = MateSolver::new(variant, NODES);
    // From f9 the soldier covers e9 and f10, and d10 faces the other general: no check, no move.
    assert_eq!(solver.solutions(&state, 1), Ok(moves(&["f8f9"])));
}

#[test]
fn gives_up_when_the_nodes_run_out() {
    let catalog = catalog();
    let variant = catalog.variant("standard").expect("standard");
    let mut solver = MateSolver::new(variant, 200);
    assert_eq!(solver.wins(&GameState::new(variant), 3), Err(OutOfNodes));
}

/// A sample of the shipped puzzles, worked out again: they win in no fewer moves than they say, by
/// one move only. Those that win something but not the game (roadmap 47) have no mate to find:
/// `only_one_move_wins_what_a_puzzle_is_about` of the host checks them.
#[test]
fn shipped_puzzles_have_one_solution() {
    let catalog = catalog();
    let mut checked = 0;
    for puzzle in catalog
        .puzzles()
        .iter()
        .filter(|puzzle| puzzle.mate <= 2 && !puzzle.gain)
        .step_by(9)
    {
        let variant = catalog.variant(&puzzle.variant).expect("the variant of a puzzle");
        let state = GameState::from_fen(variant, &puzzle.fen).expect("a position");
        let mut solver = MateSolver::new(variant, NODES);
        let moves = puzzle.mate + left_out(variant);
        assert_eq!(solver.distance(&state, moves), Ok(Some(moves)), "{}", puzzle.id);
        assert_eq!(
            solver.solutions(&state, moves),
            Ok(puzzle.moves[..1].to_vec()),
            "{}",
            puzzle.id
        );
        let mut end = state.clone();
        for mv in &puzzle.moves {
            assert!(end.outcome.is_none(), "{}", puzzle.id);
            end.apply(variant, mv).expect("legal");
        }
        assert_eq!(solver.decided(&end, state.to_move), Ok(true), "{}", puzzle.id);
        checked += 1;
    }
    assert!(checked >= 10, "only {checked} puzzles were checked");
}

/// Duck chess (roadmap 46): the turn is a move and the duck, and a king is taken, not mated. The rook
/// attacks on the back rank; only a duck on the rank itself saves the king, so the square next to it
/// must be taken by White's own duck. Nothing else keeps Black from blocking.
#[test]
fn finds_the_place_of_the_duck_that_wins() {
    let catalog = catalog();
    let (variant, state) = position(&catalog, "duck", "7k/6pp/8/8/8/8/8/R5K1 w - - 0 1");
    let mut solver = MateSolver::new(variant, NODES);
    assert_eq!(solver.wins(&state, 1), Ok(false));
    // The rook on a8 leaves Black the duck: b8 to f8 all stop it.
    assert_eq!(solver.distance(&state, 1), Ok(None));

    // The king itself can be taken: one step, and no duck after it.
    let (variant, state) = position(&catalog, "duck", "R3*2k/6pp/8/8/8/8/8/6K1 w - - 0 1");
    assert_eq!(solver.wins(&state, 1), Ok(false), "the duck stands between them");
    let (_, state) = position(&catalog, "duck", "R6k/6pp/4*3/8/8/8/8/6K1 w - - 0 1");
    let mut solver = MateSolver::new(variant, NODES);
    assert_eq!(solver.distance(&state, 2), Ok(Some(1)));
    assert_eq!(solver.solutions(&state, 1), Ok(moves(&["a8h8"])));
    assert_eq!(solver.line(&state, 1), Ok(moves(&["a8h8"])));
}

/// A knight cannot be blocked: it wins in two turns when the king has no square, wherever the duck of
/// Black goes.
#[test]
fn finds_a_win_in_two_turns_of_two_steps() {
    let catalog = catalog();
    let (variant, state) = position(&catalog, "duck", "6rk/6pp/8/4N3/8/8/8/6K1 w - - 0 1");
    let mut solver = MateSolver::new(variant, 4 * NODES);
    assert_eq!(solver.distance(&state, 2), Ok(Some(2)));
    let line = solver.line(&state, 2).expect("enough nodes");
    assert_eq!(line.len(), 5, "{line:?}");
    assert_eq!(line[0], Move::parse("e5f7").expect("a move"));
    let mut after = state;
    let mut sides = Vec::new();
    for mv in &line {
        assert!(after.legal_moves(variant).contains(mv), "{mv} in {line:?}");
        sides.push(after.to_move);
        after.apply(variant, mv).expect("legal");
    }
    assert!(after.outcome.is_some(), "{line:?} does not end the game");
    assert_eq!(sides[0], sides[1]);
    assert_eq!(sides[2], sides[3]);
    assert_ne!(sides[1], sides[2]);
}

/// Roadmap 48: White takes the knight, Red drops it, and whatever Black and Blue do in between the
/// king in the corner cannot get out.
const KNIGHT_FOR_RED: &str = "4k3/8/8/n7/8/8/8/R3K3[]|5brk/6pp/6pp/8/8/8/8/7K[] w Q|- -|- 0 1";

#[test]
fn both_partners_of_a_team_win_together() {
    let catalog = catalog();
    let (variant, state) = position(&catalog, "bughouse", KNIGHT_FOR_RED);
    let mut solver = MateSolver::new(variant, NODES);
    assert_eq!(solver.distance(&state, 4), Ok(Some(4)));
    assert_eq!(solver.solutions(&state, 4), Ok(moves(&["a1a5"])));
    let line = solver.line(&state, 4).expect("enough nodes");
    assert_eq!(line.len(), 7, "{line:?}");
    assert!(
        line[2].is_drop() && line[2].promotion.as_deref() == Some("knight"),
        "{line:?}"
    );
    assert_eq!(line[2].to.to_string(), "p7");
    let mut after = state;
    for mv in &line {
        after.apply(variant, mv).expect("legal");
    }
    assert!(matches!(after.outcome, Some(chess_core::Outcome::Win { winner, .. }) if winner == chess_core::Color::Red));
}

/// A mate at one table holds only when nothing the partner of the defender takes can stand in its way.
#[test]
fn a_piece_taken_at_the_other_table_saves_a_king() {
    let catalog = catalog();
    let shut = "6k1/5ppp/8/8/8/8/8/R5K1[]";
    for (other, wins) in [
        ("7k/8/8/8/8/8/8/K7[]", true),
        // Black takes a pawn, which Blue may not drop on the last rank; a knight it may.
        ("r6k/8/8/8/P7/8/8/7K[]", true),
        ("r6k/8/8/8/N7/8/8/7K[]", false),
        // Black takes the king first.
        ("r6k/8/8/8/8/8/8/K7[]", false),
    ] {
        let (variant, state) = position(&catalog, "bughouse", &format!("{shut}|{other} w -|- -|- 0 1"));
        let mut solver = MateSolver::new(variant, NODES);
        assert_eq!(solver.wins(&state, 2), Ok(false), "{other}");
        assert_eq!(solver.wins(&state, 3), Ok(wins), "{other}");
        if wins {
            assert_eq!(solver.solutions(&state, 3), Ok(moves(&["a1a8"])), "{other}");
        }
    }
}

/// Whether the team to move takes a king within `turns` moves of its own, by looking at everything.
fn wins_by_trying_all(variant: &Variant, state: &GameState, turns: u32) -> bool {
    let mover = state.to_move;
    state.legal_moves(variant).iter().any(|mv| {
        let mut next = state.clone();
        next.apply(variant, mv).expect("legal");
        match next.outcome {
            Some(chess_core::Outcome::Win { winner, .. }) => variant.same_side(winner, mover),
            Some(_) => false,
            None => {
                turns > 1
                    && next.legal_moves(variant).iter().all(|reply| {
                        let mut after = next.clone();
                        after.apply(variant, reply).expect("legal");
                        match after.outcome {
                            Some(chess_core::Outcome::Win { winner, .. }) => variant.same_side(winner, mover),
                            Some(_) => false,
                            None => wins_by_trying_all(variant, &after, turns - 1),
                        }
                    })
            }
        }
    })
}

/// A small table, by its ranks from the top, with the pieces in hand: the king of the top player stands in
/// the corner behind a few pawns when it is `shut`.
fn small_table(rng: &mut chess_core::Rng, shut: bool) -> String {
    fn put(cells: &mut [[char; 8]; 8], rng: &mut chess_core::Rng, pieces: &str, ranks: std::ops::Range<usize>) {
        let piece = pieces.chars().nth(rng.index(pieces.len())).expect("a piece");
        loop {
            let (rank, file) = (ranks.start + rng.index(ranks.len()), rng.index(8));
            if cells[rank][file] == '1' {
                cells[rank][file] = piece;
                return;
            }
        }
    }
    let mut cells = [['1'; 8]; 8];
    if shut {
        cells[0][7] = 'k';
        cells[1][7] = 'p';
        cells[1][6] = ['p', 'p', '1'][rng.index(3)];
        cells[0][6] = ['1', 'r', 'n'][rng.index(3)];
        cells[7][0] = 'K';
        cells[6][0] = 'P';
        cells[6][1] = ['P', '1'][rng.index(2)];
        put(&mut cells, rng, "RNr", 2..6);
    } else {
        put(&mut cells, rng, "k", 0..1);
        put(&mut cells, rng, "K", 7..8);
        for _ in 0..3 {
            put(&mut cells, rng, "pPnNRrRrqQ", 1..6);
        }
    }
    let hand = ["", "", "N", "p", "R"][if shut { rng.index(2) } else { rng.index(5) }];
    let rows: Vec<String> = cells.iter().map(|row| row.iter().collect()).collect();
    format!("{}[{hand}]", rows.join("/"))
}

#[test]
fn the_solver_for_teams_agrees_with_trying_everything() {
    let catalog = catalog();
    let variant = catalog.variant("bughouse").expect("bughouse");
    let mut rng = chess_core::Rng::new(48);
    let mut found = [0u32; 3];
    for look in 0..240 {
        let shut = look % 2 != 0;
        let tables = [small_table(&mut rng, shut), small_table(&mut rng, shut)];
        let mover = ["w", "b", "r", "u"][rng.index(4)];
        let fen = joined(&format!("{}|{} {mover} -|- -|- 0 1", tables[0], tables[1]));
        let state = GameState::from_fen(variant, &fen).unwrap_or_else(|error| panic!("{fen}: {error}"));
        let mut solver = MateSolver::new(variant, u64::MAX);
        for turns in 1..=if shut { 3 } else { 2 } {
            let wins = wins_by_trying_all(variant, &state, turns);
            assert_eq!(solver.wins(&state, turns), Ok(wins), "{fen} in {turns}");
            if wins {
                found[turns as usize - 1] += 1;
                break;
            }
        }
    }
    assert!(found.iter().all(|&count| count > 3), "too little to compare: {found:?}");
}

/// Adds up the empty squares of a FEN written as ones.
fn joined(fen: &str) -> String {
    let (boards, rest) = fen.split_once(' ').expect("fields");
    let mut out = String::new();
    let mut ones = 0;
    for letter in boards.chars() {
        if letter == '1' {
            ones += 1;
            continue;
        }
        if ones > 0 {
            out.push_str(&ones.to_string());
            ones = 0;
        }
        out.push(letter);
    }
    format!("{out} {rest}")
}
