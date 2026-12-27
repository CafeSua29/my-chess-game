use chess_core::{Move, Rng, Square, Symmetry};

#[test]
fn squares_round_trip() {
    for text in ["a1", "e4", "h8", "p16", "v5"] {
        let square = Square::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"));
        assert_eq!(square.to_string(), text);
    }
    assert_eq!(Square::parse("e4").unwrap(), Square { file: 4, rank: 3 });
    assert_eq!(Square::parse("p16").unwrap(), Square { file: 15, rank: 15 });
}

/// Letters go up to `v`: a round board has up to 22 sectors (roadmap 41).
#[test]
fn bad_squares_are_rejected() {
    for text in ["A1", "a0", "a17", "w1", "", "a", "4e", "a01", "a1 ", "é1"] {
        assert!(Square::parse(text).is_err(), "'{text}' should be rejected");
    }
}

#[test]
fn square_offsets_stop_at_the_board_edge() {
    let a1 = Square::new(0, 0);
    assert_eq!(a1.offset(1, 2, 8, 8), Some(Square::new(1, 2)));
    assert_eq!(a1.offset(-1, 0, 8, 8), None);
    assert_eq!(a1.offset(0, -1, 8, 8), None);
    assert_eq!(Square::new(7, 7).offset(1, 0, 8, 8), None);
    assert_eq!(Square::new(7, 7).offset(1, 1, 16, 16), Some(Square::new(8, 8)));
}

#[test]
fn moves_round_trip() {
    for text in ["e2e4", "a10a12", "e7e8=queen", "d1d1*ambush"] {
        let mv = Move::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"));
        assert_eq!(mv.to_string(), text);
    }
    let promotion = Move::parse("e7e8=queen").unwrap();
    assert_eq!(promotion.from, Square::parse("e7").unwrap());
    assert_eq!(promotion.to, Square::parse("e8").unwrap());
    assert_eq!(promotion.promotion.as_deref(), Some("queen"));
    let wide = Move::parse("a10a12").unwrap();
    assert_eq!((wide.from.rank, wide.to.rank), (9, 11));
}

#[test]
fn bad_moves_are_rejected() {
    for text in [
        "e2",
        "e7e8=",
        "",
        "e2e",
        "e2e4e5",
        "e7e8=Queen",
        "e7e8=q=q",
        "E2E4",
        "d1d1*",
        "d1*ambush",
        "d1d1*Ambush",
    ] {
        assert!(Move::parse(text).is_err(), "'{text}' should be rejected");
    }
}

#[test]
fn symmetry_expansion_drops_duplicates() {
    assert_eq!(Symmetry::All8.expand(&[[1, 2]]).len(), 8);
    assert_eq!(Symmetry::Rotate4.expand(&[[1, 0]]).len(), 4);
    assert_eq!(Symmetry::All8.expand(&[[1, 1]]).len(), 4);
    assert_eq!(Symmetry::Mirror.expand(&[[1, 1]]).len(), 2);
    assert_eq!(Symmetry::Mirror.expand(&[[0, 1]]).len(), 1);
    assert_eq!(Symmetry::None.expand(&[[0, 1], [0, 1]]), vec![[0, 1]]);
    assert_eq!(
        Symmetry::Rotate4.expand(&[[1, 0]]),
        vec![[1, 0], [0, 1], [-1, 0], [0, -1]]
    );
}

#[test]
fn rng_is_deterministic_and_bounded() {
    let mut a = Rng::new(42);
    let mut b = Rng::new(42);
    let first: Vec<u64> = (0..16).map(|_| a.next_u64()).collect();
    let second: Vec<u64> = (0..16).map(|_| b.next_u64()).collect();
    assert_eq!(first, second);
    assert_ne!(first, (0..16).map(|_| Rng::new(43).next_u64()).collect::<Vec<_>>());

    let mut rng = Rng::new(7);
    let mut seen = [false; 5];
    for _ in 0..500 {
        let value = rng.below(5);
        assert!(value < 5);
        seen[value as usize] = true;
    }
    assert!(seen.iter().all(|hit| *hit), "every value below 5 should appear");
    assert_eq!(rng.below(0), 0);
    assert_eq!(rng.index(0), 0);

    let mut parent = Rng::new(1);
    let mut child = parent.fork();
    assert_ne!(parent.next_u64(), child.next_u64());
}
