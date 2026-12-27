//! Roadmap 44: cờ úp goes over every kind of chess the program has, with every other rule that does
//! not take the board apart, and what lies face down shows nowhere.

use std::path::Path;

use chess_core::{GameState, Rng, Variant, view_for};
use chess_data::Catalog;

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

/// Every piece that is dealt lies face down, two deals look the same to everybody, and a random game
/// of at most `plies` plies only offers moves that are legal.
fn check(variant: &Variant, name: &str, plies: u32) {
    let [one, other] = [1, 2].map(|seed| GameState::dealt(variant, seed));
    assert_ne!(one.board, other.board, "{name}: two seeds, one deal");
    for &color in variant.players() {
        assert_eq!(
            view_for(variant, &one, color),
            view_for(variant, &other, color),
            "{name}: {color} sees the deal"
        );
    }
    let mut rng = Rng::new(3);
    let mut state = one;
    while state.outcome.is_none() && state.ply < plies {
        let view = view_for(variant, &state, state.to_move);
        assert_eq!(view.legal_moves, state.legal_moves(variant), "{name}");
        let known = view
            .facedown
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: nothing is said"));
        assert!(known.real.is_empty(), "{name}: the view tells what lies there");
        let mv = view.legal_moves[rng.index(view.legal_moves.len())].clone();
        state
            .apply(variant, &mv)
            .unwrap_or_else(|error| panic!("{name}: {mv} was offered but refused: {error}"));
    }
}

#[test]
fn every_board_is_played_face_down() {
    let catalog = catalog();
    let infos = catalog.mode_infos();
    let boards = |id: &str| {
        let info = infos
            .iter()
            .find(|info| info.id == id)
            .expect("a mode of the shipped data");
        info.boards.clone()
    };
    // Wherever a kind of chess is played with its own pieces, it is played face down as well.
    assert_eq!(boards("facedown"), boards("classic"));
    for board in boards("facedown") {
        let name = format!("classic+facedown on {board}");
        let variant = catalog
            .compose("classic+facedown", &board, 3)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(variant.facedown);
        for &color in variant.players() {
            // Whatever lies up from the start has a reason to: it is royal, never moves, or stands
            // where no other kind of its side could (the ships of Cờ Tư Lệnh).
            let dealt = variant.dealt_squares(color);
            assert!(
                dealt.len() >= 5,
                "{name}: only {} pieces of {color} lie face down",
                dealt.len()
            );
            let board = variant.initial_board();
            let mine = || board.pieces().filter(|(_, piece)| piece.color == color);
            for (square, piece) in mine().filter(|(square, _)| !dealt.iter().any(|(at, _)| at == square)) {
                let kind = variant.kind(piece.kind);
                let alone = mine().all(|(_, other)| {
                    let still = variant.kind(other.kind);
                    still.royal
                        || still.immobile
                        || other.kind == piece.kind
                        || !variant.share_ground(piece.kind, other.kind)
                });
                assert!(
                    kind.royal || kind.immobile || alone,
                    "{name}: the {} on {square} lies up",
                    kind.id
                );
            }
        }
        check(&variant, &name, 40);
    }
}

#[test]
fn every_other_rule_goes_with_pieces_face_down() {
    let catalog = catalog();
    let infos = catalog.mode_infos();
    let facedown = infos.iter().find(|info| info.id == "facedown").expect("the rule");
    let mut alone = Vec::new();
    for info in &infos {
        if info.id == "facedown" || !info.boards.iter().any(|board| board == "square-10") {
            continue;
        }
        if facedown.clashes.iter().any(|clash| clash.id == info.id) {
            alone.push(info.id.clone());
            continue;
        }
        let mode = match info.id.as_str() {
            "classic" | "custom" | "arcane" | "legion" | "eastern" => format!("{}+facedown", info.id),
            // Drawing every side its own pieces takes an army that is drawn.
            "uneven" => "custom+uneven+facedown".to_string(),
            rule => format!("classic+{rule}+facedown"),
        };
        let variant = catalog
            .compose(&mode, "square-10", 4)
            .unwrap_or_else(|error| panic!("{mode}: {error}"));
        check(&variant, &mode, 40);
    }
    assert_eq!(alone, Vec::<String>::new(), "rules that do not go with it");
}
