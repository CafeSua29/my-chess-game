mod common;

use chess_core::{CoreError, GameState, PieceDef, Variant, VariantDef};
use common::{custom_def, piece_defs, variant};

const KNIGHT_WITH: &str = r#"
id = "knight"
name = "Knight"
symbol = "N"
value = 300
"#;

const KNIGHT_MOVES: &str = r#"
[[moves]]
kind = "leap"
vectors = [[1, 2]]
symmetry = "all8"
"#;

fn build_error(def: &VariantDef, pieces: &[PieceDef]) -> String {
    match Variant::build(def, pieces, &common::tile_defs()) {
        Ok(_) => panic!("variant should have been rejected"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn shipped_pieces_load() {
    let defs = piece_defs();
    assert_eq!(defs.len(), 412);
    // Ids are unique and every shipped piece says which family it belongs to.
    for (index, def) in defs.iter().enumerate() {
        assert!(!def.family.is_empty(), "{} has no family", def.id);
        assert!(
            defs[..index].iter().all(|other| other.id != def.id),
            "{} appears twice",
            def.id
        );
    }
    let families = |family: &str| defs.iter().filter(|def| def.family == family).count();
    assert_eq!(
        (
            families("chess"),
            families("original"),
            families("xiangqi"),
            families("janggi"),
            families("shogi"),
            families("fairy"),
            families("rogue"),
            families("historic"),
            families("makruk"),
            families("hex"),
            families("arcane"),
            families("legion")
        ),
        (7, 48, 9, 8, 46, 67, 45, 7, 2, 6, 45, 38)
    );
    assert_eq!(families("circular"), 2);
    assert_eq!(families("banqi"), 8);
    let king = defs.iter().find(|def| def.id == "king").unwrap();
    assert!(king.royal);
    let pawn = defs.iter().find(|def| def.id == "pawn").unwrap();
    assert_eq!(pawn.promotes_to, ["queen", "rook", "bishop", "knight"]);
    assert_eq!(defs.iter().find(|def| def.id == "dragon").unwrap().value, 1200);
}

#[test]
fn piece_with_abilities_is_rejected() {
    let text = format!("{KNIGHT_WITH}abilities = [\"fireball\"]\n{KNIGHT_MOVES}");
    let error = PieceDef::from_toml(&text).unwrap_err();
    assert!(
        error.to_string().contains("not implemented"),
        "unexpected message: {error}"
    );
}

#[test]
fn piece_with_unknown_field_is_rejected() {
    let text = format!("{KNIGHT_WITH}flying = true\n{KNIGHT_MOVES}");
    assert!(matches!(PieceDef::from_toml(&text), Err(CoreError::Parse { .. })));

    let text = format!("{KNIGHT_WITH}{KNIGHT_MOVES}jumps = 2\n");
    assert!(matches!(PieceDef::from_toml(&text), Err(CoreError::Parse { .. })));
}

#[test]
fn piece_rules_are_validated() {
    let with_moves = |moves: &str| PieceDef::from_toml(&format!("{KNIGHT_WITH}{moves}"));

    let leap_with_max = with_moves("[[moves]]\nkind = \"leap\"\nvectors = [[1, 2]]\nmax = 2\n").unwrap_err();
    assert!(
        leap_with_max.to_string().contains("max"),
        "unexpected message: {leap_with_max}"
    );

    assert!(with_moves("").is_err(), "a piece needs at least one rule");
    assert!(
        with_moves("[[moves]]\nkind = \"leap\"\nvectors = []\n").is_err(),
        "a rule needs a vector"
    );
    assert!(
        with_moves("[[moves]]\nkind = \"leap\"\nvectors = [[0, 0]]\n").is_err(),
        "null vector"
    );
    assert!(with_moves("[[moves]]\nkind = \"slide\"\nvectors = [[1, 0]]\nmax = 2\n").is_ok());

    let lowercase_symbol = KNIGHT_WITH.replace("\"N\"", "\"n\"");
    assert!(PieceDef::from_toml(&format!("{lowercase_symbol}{KNIGHT_MOVES}")).is_err());
    let bad_id = KNIGHT_WITH.replace("\"knight\"", "\"Knight\"");
    assert!(PieceDef::from_toml(&format!("{bad_id}{KNIGHT_MOVES}")).is_err());
}

#[test]
fn shipped_variants_have_the_expected_opening_moves() {
    for (id, expected) in [("fog", 20), ("open", 20), ("fantasy-fog", 22)] {
        let variant = variant(id);
        let state = GameState::new(&variant);
        assert_eq!(state.legal_moves(&variant).len(), expected, "opening moves of {id}");
    }
    assert!(variant("fog").fog);
    assert!(variant("fantasy-fog").fog);
    assert!(!variant("open").fog);
}

#[test]
fn variant_info_lists_its_pieces() {
    let variant = variant("fantasy-fog");
    let info = variant.info();
    assert_eq!((info.width, info.height), (8, 8));
    assert_eq!(info.pieces.len(), 8);
    let dragon = info.pieces.iter().find(|piece| piece.id == "dragon").unwrap();
    assert_eq!((dragon.symbol.as_str(), dragon.value, dragon.royal), ("D", 1200, false));
    assert_eq!(variant.summary().id, "fantasy-fog");
}

#[test]
fn unknown_piece_is_rejected() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.pieces.push("unicorn".to_string());
    assert!(build_error(&def, &piece_defs()).contains("unknown piece 'unicorn'"));

    def.pieces.pop();
    def.pieces.push("pawn".to_string());
    assert!(build_error(&def, &piece_defs()).contains("more than once"));
}

#[test]
fn setup_with_wrong_width_is_rejected() {
    let def = custom_def(8, false, &["4k3", "8", "8", "9", "8", "8", "8", "4K3"]);
    assert!(build_error(&def, &piece_defs()).contains("covers 9 files, expected 8"));

    let def = custom_def(8, false, &["4k3", "8", "8", "ppp", "8", "8", "8", "4K3"]);
    assert!(build_error(&def, &piece_defs()).contains("covers 3 files, expected 8"));
}

#[test]
fn setup_with_wrong_height_is_rejected() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.setup.pop();
    assert!(build_error(&def, &piece_defs()).contains("setup has 7 rows, expected 8"));
}

#[test]
fn missing_royal_is_rejected() {
    let def = custom_def(8, false, &["8", "8", "8", "8", "8", "8", "8", "4K3"]);
    assert!(build_error(&def, &piece_defs()).contains("Black has no royal piece"));

    let def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4Q3"]);
    assert!(build_error(&def, &piece_defs()).contains("White has no royal piece"));
}

#[test]
fn promotion_target_outside_the_variant_is_rejected() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.pieces = vec!["pawn".to_string(), "king".to_string()];
    assert!(build_error(&def, &piece_defs()).contains("promotes to 'queen'"));
}

#[test]
fn duplicate_symbol_is_rejected() {
    let mut pieces = piece_defs();
    let mut nightrider = pieces.iter().find(|piece| piece.id == "knight").unwrap().clone();
    nightrider.id = "nightrider".to_string();
    pieces.push(nightrider);
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.pieces.push("nightrider".to_string());
    assert!(build_error(&def, &pieces).contains("share the symbol 'N'"));
}

#[test]
fn setup_letter_without_a_piece_is_rejected() {
    let def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "X3K3"]);
    assert!(build_error(&def, &piece_defs()).contains("not the symbol of any piece"));

    // A symbol that exists in the data but is not part of this variant.
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "D3K3"]);
    def.pieces.retain(|id| id != "dragon");
    assert!(build_error(&def, &piece_defs()).contains("not the symbol of any piece"));
}

#[test]
fn board_size_and_win_condition_are_validated() {
    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.width = 17;
    assert!(build_error(&def, &piece_defs()).contains("width 17"));

    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.win = "checkmate".to_string();
    assert!(Variant::build(&def, &piece_defs(), &common::tile_defs()).is_ok());
    def.fog = true;
    assert!(build_error(&def, &piece_defs()).contains("cannot be combined with fog"));

    let mut def = custom_def(8, false, &["4k3", "8", "8", "8", "8", "8", "8", "4K3"]);
    def.win = "atomic".to_string();
    assert!(build_error(&def, &piece_defs()).contains("unknown win condition 'atomic'"));
}

#[test]
fn multi_digit_runs_are_one_number() {
    let pieces = piece_defs();
    let ten_wide = custom_def(10, false, &["4k5", "10", "4K5"]);
    let variant = Variant::build(&ten_wide, &pieces, &common::tile_defs()).expect("\"10\" means ten empty squares");
    assert_eq!((variant.width, variant.height), (10, 3));
    assert_eq!(variant.initial_board().pieces().count(), 2);

    let eleven = custom_def(10, false, &["4k5", "11", "4K5"]);
    assert!(build_error(&eleven, &pieces).contains("covers 11 files, expected 10"));

    let sixteen_wide = custom_def(16, false, &["k15", "16", "15K"]);
    assert!(Variant::build(&sixteen_wide, &pieces, &common::tile_defs()).is_ok());
}

#[test]
fn variant_file_with_unknown_field_is_rejected() {
    let text = r#"
id = "x"
name = "X"
description = "d"
width = 8
height = 1
pieces = ["king"]
fog = false
win = "capture_royal"
setup = ["k6K"]
wrap = true
"#;
    assert!(matches!(VariantDef::from_toml(text), Err(CoreError::Parse { .. })));

    let without_extra = text.replace("wrap = true\n", "");
    let def = VariantDef::from_toml(&without_extra).unwrap();
    assert_eq!(def.max_plies, 300, "max_plies defaults to 300");
}
