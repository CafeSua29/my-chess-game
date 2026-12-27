//! Cờ Tam Quốc (roadmap 19): three xiangqi halves meet at the river. Moves cross into the
//! neighbours' halves turned half round, the middle line forks into both, pieces abroad march
//! towards that half's back rank, taking a Lord wins over its pieces, and the fog keeps its
//! secrets with three players too.

mod common;

use chess_core::{
    Board, Color, DrawReason, GameState, Geometry, Move, Outcome, Piece, Rng, Square, Variant, ViewCell, WinReason,
    movegen, view_for, visible_squares,
};
use common::{build_error, mv, sq, variant, variant_def};

/// A three-kingdoms board with the three Lords at home and `extra` pieces, White to move.
fn position(variant: &Variant, extra: &[(&str, Color, &str)]) -> GameState {
    let mut board = Board::empty(variant.width, variant.height);
    board.set_tiles(variant.tiles_at(0));
    for &(square, color, kind) in [
        ("e1", Color::White, "kingdom_general"),
        ("e6", Color::Black, "kingdom_general"),
        ("e11", Color::Red, "kingdom_general"),
    ]
    .iter()
    .chain(extra)
    {
        let kind = variant.kind_by_id(kind).expect("a piece of the variant");
        board.set(
            sq(square),
            Some(Piece {
                moved: true,
                ..Piece::new(color, kind)
            }),
        );
    }
    GameState::from_board(variant, board, Color::White, None, 0, 0, None).expect("a valid position")
}

fn targets(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut out: Vec<String> = movegen::destinations_from(variant, &state.board, sq(from))
        .into_iter()
        .map(|square| square.to_string())
        .collect();
    out.sort();
    out
}

fn sorted(squares: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = squares.iter().map(|square| square.to_string()).collect();
    out.sort();
    out
}

/// The next player's half: ranks go round by a third of the board.
fn turned(square: Square) -> Square {
    Square::new(square.file, (square.rank + 5) % 15)
}

#[test]
fn the_three_kingdoms_start_alike_in_their_own_halves() {
    let variant = variant("three-kingdoms");
    assert_eq!(variant.geometry(), Geometry::Kingdoms);
    assert_eq!(variant.players(), [Color::White, Color::Black, Color::Red]);
    let board = variant.initial_board();
    for (half, &color) in variant.players().iter().enumerate() {
        let own: Vec<Square> = board
            .pieces()
            .filter(|(_, piece)| piece.color == color)
            .map(|(square, _)| square)
            .collect();
        assert_eq!(own.len(), 18, "{color}: the xiangqi army and two banners");
        assert!(own.iter().all(|square| usize::from(square.rank / 5) == half));
    }
    // Turned by a third, every player has the same moves as the one before.
    let mut moves: Vec<Vec<Move>> = Vec::new();
    for &color in variant.players() {
        let state = GameState::from_board(&variant, variant.initial_board(), color, None, 0, 0, None).unwrap();
        let mut list = state.legal_moves(&variant);
        list.sort_by_key(|mv| (mv.from, mv.to));
        moves.push(list);
    }
    for pair in moves.windows(2) {
        let mut carried: Vec<Move> = pair[0]
            .iter()
            .map(|mv| Move::new(turned(mv.from), turned(mv.to)))
            .collect();
        carried.sort_by_key(|mv| (mv.from, mv.to));
        assert_eq!(carried, pair[1]);
    }
    // The cannon on b3 looks over the river into Red's h file and takes the horse behind
    // Red's cannon, as in xiangqi.
    let state = GameState::new(&variant);
    assert!(targets(&variant, &state, "b3").contains(&"h11".to_string()));
}

#[test]
fn a_chariot_crosses_into_a_neighbour_and_the_middle_line_forks() {
    let variant = variant("three-kingdoms");
    let state = position(&variant, &[("c5", Color::White, "chariot")]);
    // Left of the middle: over the river into Red's half, on the mirrored file, towards Red's
    // back rank. Nothing in Black's half.
    assert_eq!(
        targets(&variant, &state, "c5"),
        sorted(&[
            "c1", "c2", "c3", "c4", "a5", "b5", "d5", "e5", "f5", "g5", "h5", "i5", "g15", "g14", "g13", "g12", "g11",
        ])
    );
    // The middle file leads to both neighbours, up to their Lords.
    let state = position(&variant, &[("e5", Color::White, "chariot")]);
    let reached = targets(&variant, &state, "e5");
    for square in ["e15", "e14", "e13", "e12", "e11", "e10", "e9", "e8", "e7", "e6"] {
        assert!(
            reached.contains(&square.to_string()),
            "e5 reaches {square}: {reached:?}"
        );
    }
    // Black's left files lead to White's right ones: its chariot on c10 takes on White's g5.
    let state = position(
        &variant,
        &[("c10", Color::Black, "chariot"), ("g5", Color::White, "soldier")],
    );
    assert!(targets(&variant, &state, "c10").contains(&"g5".to_string()));
}

#[test]
fn a_horse_crosses_to_the_side_it_turns_to_and_can_be_blocked() {
    let variant = variant("three-kingdoms");
    let state = position(&variant, &[("d4", Color::White, "horse")]);
    assert_eq!(
        targets(&variant, &state, "d4"),
        sorted(&["b3", "b5", "f3", "f5", "c2", "e2", "e15", "g15"])
    );
    // From the middle file the two diagonals go to different neighbours.
    let state = position(&variant, &[("e4", Color::White, "horse")]);
    let reached = targets(&variant, &state, "e4");
    assert!(reached.contains(&"d10".to_string()) && reached.contains(&"f15".to_string()));
    // A piece on the leg blocks the crossing.
    let state = position(
        &variant,
        &[("e4", Color::White, "horse"), ("e5", Color::White, "soldier")],
    );
    let reached = targets(&variant, &state, "e4");
    assert!(!reached.contains(&"d10".to_string()) && !reached.contains(&"f15".to_string()));
    // On the bank of the middle file the leg itself forks: four squares abroad.
    let state = position(&variant, &[("e5", Color::White, "horse")]);
    let reached = targets(&variant, &state, "e5");
    for square in ["d14", "f14", "d9", "f9"] {
        assert!(
            reached.contains(&square.to_string()),
            "e5 reaches {square}: {reached:?}"
        );
    }
}

#[test]
fn a_soldier_abroad_marches_towards_that_halfs_back_rank() {
    let variant = variant("three-kingdoms");
    let state = position(
        &variant,
        &[
            ("c5", Color::White, "soldier"),
            ("g14", Color::White, "soldier"),
            ("a11", Color::White, "soldier"),
        ],
    );
    assert_eq!(targets(&variant, &state, "c5"), ["g15"]);
    assert_eq!(targets(&variant, &state, "g14"), sorted(&["f14", "g13", "h14"]));
    assert_eq!(targets(&variant, &state, "a11"), ["b11"]);
}

#[test]
fn elephants_advisors_and_lords_stay_home() {
    let variant = variant("three-kingdoms");
    let state = position(
        &variant,
        &[("c5", Color::White, "elephant"), ("d1", Color::White, "advisor")],
    );
    assert_eq!(targets(&variant, &state, "c5"), sorted(&["a3", "e3"]));
    assert_eq!(targets(&variant, &state, "d1"), ["e2"]);
    assert_eq!(targets(&variant, &state, "e1"), sorted(&["e2", "f1"]));
    // A banner: two points straight, then one diagonally outwards.
    let state = position(&variant, &[("e3", Color::White, "kingdom_banner")]);
    let reached = targets(&variant, &state, "e3");
    for square in ["b2", "b4", "h2", "h4"] {
        assert!(
            reached.contains(&square.to_string()),
            "e3 reaches {square}: {reached:?}"
        );
    }
    // Forward it crosses at e5, one diagonal to each neighbour; backward the Lord blocks it.
    assert!(reached.contains(&"d10".to_string()) && reached.contains(&"f15".to_string()));
    assert_eq!(reached.len(), 6);
}

#[test]
fn taking_a_lord_wins_over_its_pieces() {
    let variant = variant("three-kingdoms");
    let mut state = position(
        &variant,
        &[
            ("e5", Color::White, "chariot"),
            ("a6", Color::Black, "chariot"),
            ("c10", Color::Black, "soldier"),
            ("a11", Color::Red, "chariot"),
        ],
    );
    state
        .apply(&variant, &mv("e5e6"))
        .expect("the chariot takes Black's Lord");
    assert_eq!(state.outcome, None);
    assert!(!state.in_game(&variant, Color::Black));
    assert_eq!(state.active_players(&variant), [Color::White, Color::Red]);
    assert_eq!(state.board.get(sq("a6")).map(|piece| piece.color), Some(Color::White));
    assert_eq!(state.board.get(sq("c10")).map(|piece| piece.color), Some(Color::White));
    assert_eq!(state.to_move, Color::Red, "Black is out: Red plays next");
    assert_eq!(view_for(&variant, &state, Color::Red).out, [Color::Black]);
    // The soldier won over in Black's half marches the way White's soldiers go there.
    assert_eq!(targets(&variant, &state, "c10"), sorted(&["b10", "c9", "d10"]));
    // Red moves; then White takes Red's Lord too and wins with everything.
    state.apply(&variant, &mv("a11b11")).unwrap();
    state
        .apply(&variant, &mv("e6e11"))
        .expect("on to Red's Lord through the fork");
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: chess_core::WinReason::RoyalCaptured
        })
    );
    assert!(state.board.pieces().all(|(_, piece)| piece.color == Color::White));
}

#[test]
fn the_board_refuses_what_it_cannot_do_yet() {
    let mut def = variant_def("three-kingdoms");
    def.win = "checkmate".to_string();
    assert!(build_error(&def).contains("capture_royal"));
    let mut def = variant_def("three-kingdoms");
    def.pieces.push("king".to_string());
    assert!(build_error(&def).contains("three-kingdoms board"));
    let mut def = variant_def("three-kingdoms");
    def.players = Some(2);
    assert!(build_error(&def).contains("3 players"));
}

/// The board of Cờ Tam Quốc with `tiles` on it, as in its `map`, from the top row down.
fn with_current(tiles: &[(&str, &str)]) -> Variant {
    let mut def = variant_def("three-kingdoms");
    let mut rows = vec![vec!['.'; 9]; 15];
    for &(square, tile) in tiles {
        let square = sq(square);
        let symbol = common::tile_defs()
            .iter()
            .find(|def| def.id == tile)
            .expect("a shipped tile")
            .symbol_char();
        rows[usize::from(14 - square.rank)][usize::from(square.file)] = symbol;
        if !def.tiles.iter().any(|id| id == tile) {
            def.tiles.push(tile.to_string());
        }
    }
    def.map = rows.into_iter().map(String::from_iter).collect();
    common::build(&def)
}

/// Roadmap 39: a current carries the pieces on it the way the owner of that half sees it, over the
/// river as well; at the fork, where one step leads to two points, it carries nobody.
#[test]
fn a_current_runs_the_way_the_owner_of_the_half_sees_it() {
    let variant = with_current(&[
        ("c3", "current_north"),
        ("c8", "current_north"),
        ("c13", "current_east"),
        ("a5", "current_north"),
        ("e5", "current_north"),
        ("i15", "current_east"),
    ]);
    // White's chariots stand on a current in every half, one step from it going there by itself.
    for (from, stops, drifts) in [
        // Away from the back rank of the half it is in, whoever plays: ranks go up in each.
        ("c2", "c3", "c4"),
        ("c7", "c8", "c9"),
        ("b13", "c13", "d13"),
        // Over the river from Shu's left bank: onto Wu's, on the mirrored file.
        ("a4", "a5", "i15"),
        // The fork: two ways to go, so it stays. So does a piece at the edge of the board.
        ("e4", "e5", "e5"),
        ("i14", "i15", "i15"),
    ] {
        let mut state = position(&variant, &[(from, Color::White, "chariot")]);
        state
            .apply(&variant, &mv(&format!("{from}{stops}")))
            .unwrap_or_else(|error| panic!("{from}{stops}: {error}"));
        assert_eq!(
            state.board.get(sq(drifts)).map(|piece| piece.color),
            Some(Color::White),
            "{from}{stops} drifts to {drifts}"
        );
        assert_eq!(state.board.get(sq(stops)).is_some(), stops == drifts, "{from}{stops}");
    }
}

/// Roadmap 39: the map of this board changes by its schedule like any other. In Trận Xích Bích the
/// banks of the three kingdoms are flooded alike, and the water turns.
#[test]
fn the_banks_of_red_cliffs_are_flooded_by_the_schedule() {
    let variant = variant("red-cliffs");
    assert_eq!(variant.geometry(), Geometry::Kingdoms);
    let at = |ply: u32| -> Vec<String> {
        variant
            .tiles_at(ply)
            .iter()
            .map(|&tile| variant.tile_kind(tile).id.clone())
            .collect()
    };
    for (ply, left, right) in [
        (0, "plain", "plain"),
        (29, "plain", "plain"),
        (30, "river_west", "river_east"),
        (59, "river_west", "river_east"),
        (60, "plain", "plain"),
        (90, "river_east", "river_west"),
        (120, "plain", "plain"),
        (150, "river_west", "river_east"),
    ] {
        for (index, id) in at(ply).iter().enumerate() {
            let (file, rank) = (index % 9, index / 9);
            let wet = rank % 5 == 4 && ![1, 4, 7].contains(&file);
            let expected = match file {
                _ if !wet => "plain",
                0..4 => left,
                _ => right,
            };
            assert_eq!(id, expected, "ply {ply}, file {file}, rank {rank}");
        }
    }

    let state = GameState::new(&variant);
    assert_eq!(view_for(&variant, &state, Color::White).next_terrain_change, Some(30));
}

/// Random games of Trận Xích Bích: the tiles follow the schedule, and what a move promises happens.
#[test]
fn random_games_go_on_through_the_tide() {
    let variant = variant("red-cliffs");
    let mut drifted = 0;
    for seed in 0..12 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() && state.ply < 200 {
            let moves = state.legal_moves(&variant);
            let mv = moves[rng.index(moves.len())].clone();
            let event = state.apply(&variant, &mv).expect("a legal move");
            drifted += event.pushed.len();
            assert_eq!(
                state.board.tiles(),
                variant.tiles_at(state.ply),
                "seed {seed}, ply {}",
                state.ply
            );
        }
    }
    assert!(drifted > 20, "pieces were carried off: {drifted}");
}

/// Roadmap 35: how far apart two squares are, counted over the river; the middle file is next to
/// both other halves there.
#[test]
fn squares_are_measured_over_the_river() {
    let variant = variant("three-kingdoms");
    let next = |square: &str| {
        let near: Vec<String> = variant.neighbours(sq(square)).map(|near| near.to_string()).collect();
        sorted(&near.iter().map(String::as_str).collect::<Vec<_>>())
    };
    assert_eq!(next("e2"), sorted(&["d1", "e1", "f1", "d2", "f2", "d3", "e3", "f3"]));
    // Shu's bank: rank 5. To the left of the middle file it faces Wei, to the right Wu.
    let bank = next("e5");
    assert!(
        bank.contains(&"e10".to_string()) && bank.contains(&"e15".to_string()),
        "{bank:?}"
    );
    let squares: Vec<Square> = variant.initial_board().squares().collect();
    for &a in &squares {
        assert_eq!(variant.apart(a, a), 0);
        for &b in &squares {
            assert_eq!(variant.apart(a, b), variant.apart(b, a), "{a} {b}");
            assert_eq!(
                variant.apart(turned(a), turned(b)),
                variant.apart(a, b),
                "the same for every kingdom: {a} {b}"
            );
            assert_eq!(
                variant.apart(a, b) == 1,
                variant.neighbours(a).any(|near| near == b),
                "{a} {b}"
            );
        }
    }
    assert_eq!(variant.apart(sq("a1"), sq("a5")), 4);
    assert_eq!(variant.apart(sq("e5"), sq("e10")), 1);
}

/// Roadmap 35: a hidden piece stops the pieces that run into it over the river, and shows itself.
#[test]
fn a_hidden_piece_is_run_into_over_the_river() {
    let mut def = variant_def("three-kingdoms");
    def.repetition = None;
    def.ambush = Some(chess_core::AmbushRules { max_hidden: 2 });
    let variant = common::build(&def);
    let hidden = |extra: &[(&str, Color, &str)], at: &str| {
        let mut state = position(&variant, extra);
        let square = sq(at);
        let piece = state.board.get(square).expect("a piece to hide");
        state.board.set(square, Some(Piece { hidden: true, ..piece }));
        state
    };
    let across = |state: &GameState, from: &str| -> Vec<String> { targets(&variant, state, from) };
    // Where the chariot on e4 goes with the way free: up the middle file into both halves.
    let free = position(&variant, &[("e4", Color::White, "chariot")]);
    let ways = across(&free, "e4");
    assert!(
        ways.contains(&"e9".to_string()) && ways.contains(&"e14".to_string()),
        "{ways:?}"
    );
    // Black hides on e10, over the river: the way to e9 ends on the bank, the one to e14 is free.
    let men = [("e4", Color::White, "chariot"), ("e10", Color::Black, "chariot")];
    let mut state = hidden(&men, "e10");
    assert!(state.legal_moves(&variant).contains(&mv("e4e9")), "White does not know");
    let event = state.apply(&variant, &mv("e4e9")).expect("the move is made");
    assert_eq!(event.revealed, Some(sq("e10")));
    assert_eq!(state.board.get(sq("e5")).map(|piece| piece.color), Some(Color::White));
    assert!(state.board.get(sq("e10")).is_some_and(|piece| !piece.hidden));
    let mut state = hidden(&men, "e10");
    let event = state.apply(&variant, &mv("e4e14")).expect("the other way is free");
    assert_eq!(event.revealed, None);
    // The cannon believes in one screen; the second one it meets stops it where it stands.
    let men = [
        ("e3", Color::White, "cannon"),
        ("e4", Color::White, "soldier"),
        ("e9", Color::Black, "chariot"),
        ("e10", Color::Black, "horse"),
    ];
    let mut state = hidden(&men, "e10");
    assert!(state.legal_moves(&variant).contains(&mv("e3e9")));
    let event = state.apply(&variant, &mv("e3e9")).expect("the shot is tried");
    assert_eq!(event.revealed, Some(sq("e10")));
    assert!(event.captured.is_none());
    assert!(state.board.get(sq("e3")).is_some());
}

/// White's view does not change when Red's pieces move where White cannot see, and nobody ever
/// sees an enemy piece out of sight.
#[test]
fn the_fog_of_three_kingdoms_keeps_its_secrets() {
    let variant = variant("three-kingdoms-fog");
    let start = GameState::new(&variant);
    let mut board = variant.initial_board();
    let horse = board.get(sq("b11")).expect("Red's horse");
    board.set(sq("b11"), None);
    board.set(sq("c12"), Some(Piece { moved: true, ..horse }));
    let sight = visible_squares(&variant, &variant.initial_board(), Color::White);
    assert!(!sight[board.index(sq("b11"))] && !sight[board.index(sq("c12"))]);
    let moved = GameState::from_board(&variant, board, Color::White, None, 0, 0, None).unwrap();
    assert_eq!(
        view_for(&variant, &start, Color::White),
        view_for(&variant, &moved, Color::White)
    );
    assert_ne!(
        view_for(&variant, &start, Color::Red),
        view_for(&variant, &moved, Color::Red)
    );

    for seed in 0..4 {
        let mut rng = Rng::new(seed);
        let mut state = GameState::new(&variant);
        for _ in 0..240 {
            if state.outcome.is_some() {
                break;
            }
            for &viewer in variant.players() {
                let view = view_for(&variant, &state, viewer);
                let sight = visible_squares(&variant, &state.board, viewer);
                for (index, cell) in view.cells.iter().enumerate() {
                    if let ViewCell::Piece { color, .. } = cell {
                        assert!(
                            *color == viewer || sight[index],
                            "{viewer} sees a {color} piece out of sight at ply {}",
                            state.ply
                        );
                    }
                }
                assert_eq!(view.legal_moves.is_empty(), state.to_move != viewer);
            }
            let moves = state.legal_moves(&variant);
            let choice = moves[rng.index(moves.len())].clone();
            state.apply(&variant, &choice).expect("generated moves are legal");
        }
    }
}

#[test]
fn random_games_of_three_kingdoms_end_with_one_kingdom() {
    let variant = variant("three-kingdoms");
    for seed in 0..6 {
        let mut rng = Rng::new(seed + 11);
        let mut state = GameState::new(&variant);
        while state.outcome.is_none() {
            let moves = state.legal_moves(&variant);
            assert!(!moves.is_empty(), "seed {seed}: the player to move has a move");
            let choice = moves[rng.index(moves.len())].clone();
            state.apply(&variant, &choice).expect("generated moves are legal");
            for &color in variant.players() {
                if !state.in_game(&variant, color) {
                    assert!(
                        state.board.pieces().all(|(_, piece)| piece.color != color),
                        "seed {seed}: {color} is out but has pieces"
                    );
                }
            }
        }
        match state.outcome {
            Some(Outcome::Win { winner, .. }) => assert_eq!(state.active_players(&variant), [winner]),
            Some(Outcome::Draw { .. }) => assert!(state.ply >= variant.max_plies),
            None => unreachable!(),
        }
    }
}

/// Shu's chariot goes after Wei's cannon in Shu's half while Wu walks to and fro (roadmap 26).
const HUNT: [&str; 6] = ["b1c1", "c4b4", "e11d11", "c1b1", "b4c4", "d11e11"];

fn hunt(variant: &Variant, extra: &[(&str, Color, &str)], rounds: usize) -> GameState {
    let mut pieces = vec![("b1", Color::White, "chariot"), ("c4", Color::Black, "cannon")];
    pieces.extend_from_slice(extra);
    let mut state = position(variant, &pieces);
    for text in HUNT.iter().cycle().take(HUNT.len() * rounds) {
        if state.outcome.is_some() || state.active_players(variant).len() < 3 {
            break;
        }
        state
            .apply(variant, &mv(text))
            .unwrap_or_else(|error| panic!("{text} on ply {}: {error}", state.ply));
    }
    state
}

/// The kingdom that forces the repetition is out; the other two play on.
#[test]
fn a_kingdom_that_chases_for_ever_is_out() {
    let open = variant("three-kingdoms");
    let state = hunt(&open, &[], 3);
    // The position stands on the board for the third time after two rounds.
    assert_eq!((state.ply, state.outcome), (12, None));
    assert_eq!(state.active_players(&open), [Color::Black, Color::Red]);
    assert_eq!(state.to_move, Color::Black);
    assert!(state.board.pieces().all(|(_, piece)| piece.color != Color::White));
    // The game goes on, and the last kingdom still wins it.
    let mut rest = state.clone();
    rest.apply(&open, &mv("c4c5")).unwrap();
    rest.resign(&open, Color::Black).unwrap();
    assert!(matches!(rest.outcome, Some(Outcome::Win { winner: Color::Red, .. })));

    // Protected by a chariot the cannon is no prey: a draw.
    let state = hunt(&open, &[("i4", Color::Black, "chariot")], 3);
    assert_eq!(
        (state.ply, state.outcome),
        (
            12,
            Some(Outcome::Draw {
                reason: DrawReason::Repetition
            })
        )
    );
}

/// In the fog the hunter goes by its own sight: out after its third look at the same scene, whether
/// or not something it does not see protects the prey.
#[test]
fn a_kingdom_that_chases_for_ever_in_the_fog_is_out() {
    let fog = variant("three-kingdoms-fog");
    let ends: Vec<(u32, Vec<Color>, Color)> = [&[][..], &[("i4", Color::Black, "chariot")][..]]
        .iter()
        .map(|extra| {
            let state = hunt(&fog, extra, 4);
            assert_eq!(state.outcome, None);
            (state.ply, state.active_players(&fog), state.to_move)
        })
        .collect();
    // b1c1 leads to the same scene on plies 1, 7 and 13.
    assert_eq!(ends[0], (13, vec![Color::Black, Color::Red], Color::Black));
    assert_eq!(ends[0], ends[1]);
}

/// With one kingdom out already, the last one standing wins by the rule itself.
#[test]
fn the_last_kingdom_wins_when_the_other_one_chases_for_ever() {
    let open = variant("three-kingdoms");
    let mut state = position(
        &open,
        &[("b1", Color::White, "chariot"), ("c4", Color::Black, "cannon")],
    );
    state.resign(&open, Color::Red).unwrap();
    for text in ["b1c1", "c4b4", "c1b1", "b4c4"].iter().cycle().take(12) {
        if state.outcome.is_some() {
            break;
        }
        state.apply(&open, &mv(text)).unwrap();
    }
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::Black,
            reason: WinReason::PerpetualChase
        })
    );
}
