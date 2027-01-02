//! Roadmap 63: the items that give a longer turn, blow up a part of the board, turn an enemy piece
//! into a weak one, and let a piece change places with the royal piece.

mod common;

use chess_core::{
    AmbushRules, Color, Continuation, GameState, ItemDef, ItemEffect, LEAST_HASTE, ObstacleKind, Outcome, Variant,
    VariantDef, ViewCell, view_for,
};
use common::{build, build_error, cell, custom_def, mv, play, sq};

fn item(id: &str, effect: ItemEffect) -> ItemDef {
    ItemDef {
        id: id.to_string(),
        name: id.to_string(),
        name_en: String::new(),
        description: String::new(),
        description_en: String::new(),
        icon: String::new(),
        effect,
    }
}

fn items() -> Vec<ItemDef> {
    vec![
        item("haste", ItemEffect::Haste { moves: 2 }),
        item(
            "blast",
            ItemEffect::Blast {
                radius: 1,
                max_value: 500,
            },
        ),
        item(
            "hex",
            ItemEffect::Hex {
                piece: "pawn".to_string(),
                max_value: 500,
            },
        ),
        item("swap", ItemEffect::Swap),
        item("spark", ItemEffect::Strike { max_value: 300 }),
    ]
}

/// An 8x8 test game with the items above; the map may have rocks and sanctuaries.
fn game_def(fog: bool, setup: [&str; 8]) -> VariantDef {
    VariantDef {
        tiles: ["rock", "sanctuary"].map(str::to_string).to_vec(),
        items: items(),
        ..custom_def(8, fog, &setup)
    }
}

fn game(fog: bool, setup: [&str; 8]) -> Variant {
    build(&game_def(fog, setup))
}

/// The start of `variant` with `white` in White's satchel.
fn carrying(variant: &Variant, white: &[&str]) -> GameState {
    let mut state = GameState::new(variant);
    state.equip(variant, Color::White, white).expect("the items exist");
    state
}

fn kind(variant: &Variant, state: &GameState, square: &str) -> Option<(Color, String)> {
    state
        .board
        .get(sq(square))
        .map(|piece| (piece.color, variant.kind(piece.kind).id.clone()))
}

fn piece(color: Color, id: &str) -> Option<(Color, String)> {
    Some((color, id.to_string()))
}

/// The squares the side to move may use `item` on.
fn uses(variant: &Variant, state: &GameState, item: &str) -> Vec<String> {
    let mut squares: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.is_use() && mv.promotion.as_deref() == Some(item))
        .map(|mv| mv.to.to_string())
        .collect();
    squares.sort();
    squares
}

/// A rook that may reach the enemy king in two moves.
const ROOK: [&str; 8] = ["4k3", "p7", "8", "8", "8", "8", "P7", "4K2R"];

#[test]
fn haste_is_used_on_the_royal_piece_and_gives_moves_in_a_row() {
    let variant = game(false, ROOK);
    let mut state = carrying(&variant, &["haste"]);
    assert_eq!(uses(&variant, &state, "haste"), ["e1"]);
    assert!(state.clone().apply(&variant, &mv("h1h1=haste*use")).is_err());
    state.apply(&variant, &mv("e1e1=haste*use")).unwrap();
    assert_eq!((state.to_move, state.ply), (Color::White, 0), "the turn goes on");
    assert!(state.satchel(&variant, Color::White).is_empty(), "the item is used up");
    assert_eq!(
        view_for(&variant, &state, Color::White).continuation,
        Some(Continuation {
            square: sq("e1"),
            moves_left: 2,
            may_stop: false,
            chain: false,
            any_piece: true,
            struck: Vec::new(),
            deploy: false,
            spent: Vec::new(),
            again: None,
            duck: false,
            spares_royals: true,
        })
    );
    // The other side only knows that it is not its turn yet.
    assert_eq!(view_for(&variant, &state, Color::Black).continuation, None);

    play(&variant, &mut state, &["h1h8"]);
    assert_eq!((state.to_move, state.ply), (Color::White, 0));
    assert_eq!(state.pending.map(|pending| pending.moves_left), Some(1));
    // Any piece makes the next move, and it is not skipped.
    let moves = state.legal_moves(&variant);
    assert!(moves.contains(&mv("a2a3")) && moves.contains(&mv("e1e2")) && moves.contains(&mv("h8h2")));
    assert!(
        moves.iter().all(|mv| mv.action.is_none()),
        "no stop, no item: {moves:?}"
    );
    play(&variant, &mut state, &["a2a3"]);
    assert_eq!((state.to_move, state.ply), (Color::Black, 1), "two moves, one turn");
    assert_eq!(state.pending, None);
}

#[test]
fn no_royal_piece_is_taken_in_a_turn_haste_made_longer() {
    let variant = game(false, ROOK);
    let mut state = carrying(&variant, &["haste"]);
    play(&variant, &mut state, &["e1e1=haste*use", "h1h8"]);
    // The rook stands next to the way to the king, and may not take it now.
    let taking = mv("h8e8");
    assert!(!state.legal_moves(&variant).contains(&taking));
    assert!(!state.moves_to_try(&variant).contains(&taking));
    let before = state.clone();
    let error = state.apply(&variant, &taking).unwrap_err().to_string();
    assert!(error.contains("no royal piece is taken"), "{error}");
    assert_eq!(state, before, "a refused move changes nothing");
    // Asked why, the game names the turn, and no other rule.
    let why = |state: &GameState, to: &str| {
        state
            .obstacle(&variant, sq("h8"), Some(sq(to)))
            .map(|obstacle| obstacle.kind)
    };
    assert_eq!(why(&state, "e8"), Some(ObstacleKind::TurnSparesRoyals));
    assert_eq!(why(&state, "f8"), None);
    assert!(
        state.legal_moves(&variant).contains(&mv("h8f8")),
        "every other move is there"
    );
    // Once the turn is over it is a move like any other.
    play(&variant, &mut state, &["a2a3", "a7a6"]);
    assert!(state.legal_moves(&variant).contains(&taking));
    assert_eq!(why(&state, "e8"), None);
    state.apply(&variant, &taking).unwrap();
    assert!(matches!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
}

#[test]
fn what_stands_in_the_fog_does_not_change_the_moves_of_a_hasted_turn() {
    // The king the rook could take stands where White does not see it, or somewhere else.
    let moves_with = |setup: [&str; 8]| {
        let variant = game(true, setup);
        let mut state = carrying(&variant, &["haste"]);
        play(&variant, &mut state, &["e1e1=haste*use", "a2a3"]);
        let view = view_for(&variant, &state, Color::White);
        assert_eq!(cell(&view, "c6"), &ViewCell::Fog);
        // Nor does it change why a piece cannot go somewhere.
        let whys: Vec<_> = state
            .board
            .squares()
            .flat_map(|to| [sq("a3"), sq("e1")].map(|from| state.obstacle(&variant, from, Some(to))))
            .collect();
        (view, whys)
    };
    let here = moves_with(["8", "8", "2k5", "8", "8", "8", "P7", "4K3"]);
    let there = moves_with(["8", "8", "6k1", "8", "8", "8", "P7", "4K3"]);
    assert_eq!(here, there);
}

#[test]
fn the_moves_of_haste_come_on_top_of_those_the_turn_had() {
    let mut def = game_def(false, ROOK);
    def.moves_per_turn = 2;
    let variant = build(&def);
    let mut state = carrying(&variant, &["haste", "spark"]);
    // White's first turn has one move; Black's has two.
    play(&variant, &mut state, &["a2a3", "a7a6", "a6a5"]);
    assert_eq!((state.to_move, state.pending), (Color::White, None));
    // The item takes one of the two moves of the turn and gives two.
    play(&variant, &mut state, &["e1e1=haste*use"]);
    assert_eq!(state.pending.map(|pending| pending.moves_left), Some(3));
    // Another item is one of those moves.
    play(&variant, &mut state, &["a5a5=spark*use"]);
    assert_eq!(kind(&variant, &state, "a5"), None);
    assert_eq!(state.pending.map(|pending| pending.moves_left), Some(2));
    play(&variant, &mut state, &["h1h2", "h2h3"]);
    assert_eq!((state.to_move, state.pending), (Color::Black, None));
}

/// A knight and two pawns around the black king; a knight of White's next to them.
fn crowd() -> Variant {
    let mut def = game_def(false, ["3qk3", "2zpnp2", "4N3", "8", "8", "8", "8", "4K3"]);
    def.pieces.push("zealot".to_string());
    def.symbols.insert("zealot".to_string(), "Z".to_string());
    def.map = ["8", "5+2", "8", "8", "8", "8", "8", "8"].map(str::to_string).to_vec();
    let variant = build(&def);
    assert!(variant.kind(variant.kind_by_id("zealot").unwrap()).bomb_proof);
    variant
}

#[test]
fn a_blast_kills_what_stands_around_its_square_on_both_sides() {
    let variant = crowd();
    let mut state = carrying(&variant, &["blast"]);
    // Every square next to a piece it would kill: the pawn on d7 and the knight on e7. The queen
    // is too strong, the zealot withstands it, the pawn on f7 stands on a sanctuary.
    assert_eq!(
        uses(&variant, &state, "blast"),
        ["c6", "c7", "c8", "d6", "d7", "d8", "e6", "e7", "e8", "f6", "f7", "f8"]
    );
    let event = state.apply(&variant, &mv("e7e7=blast*use")).unwrap();
    for gone in ["d7", "e7", "e6"] {
        assert_eq!(kind(&variant, &state, gone), None, "{gone}");
    }
    assert_eq!(kind(&variant, &state, "e8"), piece(Color::Black, "king"));
    assert_eq!(kind(&variant, &state, "d8"), piece(Color::Black, "queen"));
    assert_eq!(kind(&variant, &state, "c7"), piece(Color::Black, "zealot"));
    assert_eq!(kind(&variant, &state, "f7"), piece(Color::Black, "pawn"));
    assert_eq!(event.destroyed.len(), 3);
    assert_eq!((state.to_move, state.outcome), (Color::Black, None));
    assert!(state.satchel(&variant, Color::White).is_empty());
    // Black is shown where it lost pieces, as after any move.
    let mut lost = view_for(&variant, &state, Color::Black).lost;
    lost.sort_by_key(ToString::to_string);
    assert_eq!(lost, [sq("d7"), sq("e7")]);
}

#[test]
fn a_blast_that_would_kill_nothing_in_sight_is_not_offered() {
    // Only pieces it does not kill stand around f8.
    let variant = crowd();
    let state = carrying(&variant, &["blast"]);
    for square in ["g8", "g7", "g6", "b8", "a1", "e5"] {
        let used = mv(&format!("{square}{square}=blast*use"));
        let error = state.clone().apply(&variant, &used).unwrap_err().to_string();
        assert!(error.contains("within its reach"), "{square}: {error}");
    }
}

#[test]
fn a_piece_killed_by_a_blast_dies_like_a_piece_taken() {
    let mut def = game_def(false, ["4k3", "8", "8", "1xn5", "8", "8", "8", "4K3"]);
    def.pieces.push("kamikaze".to_string());
    def.symbols.insert("kamikaze".to_string(), "X".to_string());
    let variant = build(&def);
    assert!(variant.kind(variant.kind_by_id("kamikaze").unwrap()).explodes > 0);
    let mut state = carrying(&variant, &["blast"]);
    // The knight is out of the reach of a blast on a5; the kamikaze it kills takes it along.
    let event = state.apply(&variant, &mv("a5a5=blast*use")).unwrap();
    assert_eq!(kind(&variant, &state, "b5"), None);
    assert_eq!(kind(&variant, &state, "c5"), None);
    assert_eq!(event.destroyed.len(), 2);
}

#[test]
fn under_fog_a_blast_counts_only_the_pieces_in_sight() {
    // White's rook sees up the a-file to the pawn; a knight stands beside the file, in the fog.
    let view_with = |setup: [&str; 8]| {
        let variant = game(true, setup);
        let state = carrying(&variant, &["blast", "hex"]);
        let view = view_for(&variant, &state, Color::White);
        assert_eq!(cell(&view, "b5"), &ViewCell::Fog);
        (variant, state, view)
    };
    let (variant, mut state, near) = view_with(["7k", "p7", "8", "1n6", "8", "8", "8", "R3K3"]);
    let (_, _, far) = view_with(["7k", "p7", "8", "6n1", "8", "8", "8", "R3K3"]);
    let (other, mut without, nowhere) = view_with(["7k", "p7", "8", "8", "8", "8", "8", "R3K3"]);
    assert_eq!(near, far);
    assert_eq!(near, nowhere);
    // Around the pawn, as far as White sees (a8 is behind it); not around the knight.
    assert_eq!(uses(&variant, &state, "blast"), ["a6", "a7"]);
    assert_eq!(uses(&variant, &state, "hex"), Vec::<String>::new(), "a pawn already");
    let error = state
        .clone()
        .apply(&variant, &mv("a4a4=blast*use"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("within its reach"), "{error}");

    // What the blast takes out of sight, it takes without a word: the knight dies with the pawn,
    // and White sees what it would see if no knight had been there.
    let used = mv("a6a6=blast*use");
    let event = state.apply(&variant, &used).unwrap();
    assert_eq!(event.destroyed.len(), 2);
    assert_eq!(kind(&variant, &state, "b5"), None);
    assert_eq!(event.revealed, None);
    without.apply(&other, &used).unwrap();
    assert_eq!(
        view_for(&variant, &state, Color::White),
        view_for(&other, &without, Color::White)
    );
}

#[test]
fn a_blast_brings_no_concealed_piece_to_light() {
    let mut def = game_def(true, ["7k", "p7", "8", "n7", "8", "8", "8", "R3K3"]);
    def.ambush = Some(AmbushRules { max_hidden: 1 });
    let variant = build(&def);
    // The knight hides on the file of the rook, or leaves it for a square out of sight.
    let after = |black: &str| {
        let mut state = carrying(&variant, &["blast"]);
        play(&variant, &mut state, &["e1d1", black]);
        let before = view_for(&variant, &state, Color::White);
        let event = state.apply(&variant, &mv("a6a6=blast*use")).unwrap();
        assert_eq!(event.revealed, None);
        assert!(state.satchel(&variant, Color::White).is_empty());
        (before, view_for(&variant, &state, Color::White), state)
    };
    let (hidden_before, hidden_after, hidden) = after("a5a5*ambush");
    let (gone_before, gone_after, gone) = after("a5c4");
    assert_eq!(hidden_before, gone_before);
    assert_eq!(hidden_after, gone_after);
    // The concealed knight was within reach and died; the other one was not.
    assert_eq!(kind(&variant, &hidden, "a5"), None);
    assert_eq!(kind(&variant, &gone, "c4"), piece(Color::Black, "knight"));
    assert_eq!(hidden_after.collision, None);
}

#[test]
fn a_hex_makes_an_enemy_piece_a_weak_one() {
    let variant = game(false, ["4k3", "p2q4", "8", "3n4", "8", "8", "8", "4K3"]);
    let mut state = carrying(&variant, &["hex"]);
    // The pawn is one already, the queen is too strong, the king is royal.
    assert_eq!(uses(&variant, &state, "hex"), ["d5"]);
    let event = state.apply(&variant, &mv("d5d5=hex*use")).unwrap();
    assert_eq!(kind(&variant, &state, "d5"), piece(Color::Black, "pawn"));
    assert_eq!(event.captured, None);
    assert_eq!(state.to_move, Color::Black);
    assert!(state.satchel(&variant, Color::White).is_empty());
    // It is still the piece it was to whoever counts the armies, and both sides are shown that.
    let knight = variant.kind_by_id("knight");
    assert_eq!(state.board.get(sq("d5")).and_then(|piece| piece.origin), knight);
    for color in [Color::White, Color::Black] {
        let view = view_for(&variant, &state, color);
        assert!(
            view.promoted
                .iter()
                .any(|promoted| promoted.square == sq("d5") && promoted.from == "knight"),
            "{color:?}: {:?}",
            view.promoted
        );
    }
    // The pawn it became moves as a pawn of its side.
    assert!(state.legal_moves(&variant).contains(&mv("d5d4")));
}

#[test]
fn a_piece_changes_places_with_the_royal_piece() {
    let variant = game(false, ["r3k3", "8", "8", "8", "8", "8", "8", "R3K2N"]);
    let mut state = carrying(&variant, &["swap"]);
    // Any piece of the side but the royal one; nothing of the enemy's.
    assert_eq!(uses(&variant, &state, "swap"), ["a1", "h1"]);
    state.apply(&variant, &mv("a1a1=swap*use")).unwrap();
    assert_eq!(kind(&variant, &state, "a1"), piece(Color::White, "king"));
    assert_eq!(kind(&variant, &state, "e1"), piece(Color::White, "rook"));
    assert_eq!(state.to_move, Color::Black);
    assert!(state.satchel(&variant, Color::White).is_empty());
    // Both have moved: there is no castling with either afterwards.
    let view = view_for(&variant, &state, Color::White);
    assert!(!view.unmoved.contains(&sq("a1")) && !view.unmoved.contains(&sq("e1")));
    assert!(view.unmoved.contains(&sq("h1")));
}

#[test]
fn pieces_do_not_change_places_where_one_of_them_could_not_stand() {
    // A rock under nobody: the squares next to it are fine, and no piece stands on a rock anyway.
    // What is refused here is a square that does something: the end of a portal.
    let mut def = game_def(false, ["4k3", "8", "8", "8", "8", "8", "8", "R3K2N"]);
    def.portals = vec![["a1".to_string(), "a8".to_string()]];
    let variant = build(&def);
    let state = carrying(&variant, &["swap"]);
    assert_eq!(uses(&variant, &state, "swap"), ["h1"]);
    let error = state
        .clone()
        .apply(&variant, &mv("a1a1=swap*use"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("portals"), "{error}");
}

#[test]
fn items_that_cannot_work_are_refused_when_the_variant_is_built() {
    let with = |effect: ItemEffect| {
        let mut def = game_def(false, ROOK);
        def.items = vec![item("odd", effect)];
        build_error(&def)
    };
    let error = with(ItemEffect::Haste { moves: LEAST_HASTE - 1 });
    assert!(error.contains("`moves` is 2 or more"), "{error}");
    let error = with(ItemEffect::Hex {
        piece: "king".to_string(),
        max_value: 500,
    });
    assert!(error.contains("royal piece"), "{error}");
    let error = with(ItemEffect::Hex {
        piece: "no_such_piece".to_string(),
        max_value: 500,
    });
    assert!(error.contains("does not have"), "{error}");
}
