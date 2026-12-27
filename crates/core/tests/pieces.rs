//! The pieces imported from xiangqi, janggi, shogi and fairy chess: how each of them moves, and
//! the rules that only exist in their home games.

mod common;

use chess_core::{
    Board, Color, GameState, Outcome, Piece, PieceDef, Variant, VariantDef, WinReason, ZoneDef, movegen, perft,
};
use common::{build, mv, piece_defs, play, sq, tile_defs, variant, variant_def, variant_with_setup};

/// A variant made for one piece: kings, the piece, and whatever it promotes to, and the tile it
/// leaves behind (with fog when that tile conceals or the piece is stealthy). Every zone a piece
/// file may name is defined, so that any shipped piece can be built into it.
fn solo(id: &str, width: u8, height: u8) -> Variant {
    let defs = piece_defs();
    // The king castles, which combined arms do not know.
    let combined = defs.iter().any(|def| def.id == id && def.combined_arms().is_some());
    let royal = if combined { "shah" } else { "king" };
    let mut ids = vec![royal.to_string()];
    let mut tiles: Vec<String> = Vec::new();
    let mut queue = vec![id.to_string()];
    while let Some(next) = queue.pop() {
        if ids.contains(&next) {
            continue;
        }
        let def: &PieceDef = defs.iter().find(|def| def.id == next).expect("the piece is shipped");
        queue.extend(def.promotes_to.iter().cloned());
        // What it turns into must be in the variant too.
        queue.extend(
            [
                &def.becomes,
                &def.promotes_on_capture,
                &def.leaves,
                &def.grants,
                &def.hero,
            ]
            .into_iter()
            .filter(|target| !target.is_empty())
            .cloned(),
        );
        if !def.leaves_tile.is_empty() && !tiles.contains(&def.leaves_tile) {
            tiles.push(def.leaves_tile.clone());
        }
        ids.push(next);
    }
    // Stealthy pieces need fog to hide in.
    let fog = tile_defs().iter().any(|tile| tile.conceals && tiles.contains(&tile.id))
        || defs.iter().any(|def| ids.contains(&def.id) && def.needs_fog());
    // Letters are handed out afresh: the shipped ones clash across families.
    let letters = "ABCDEFGHIJLMNOPQRSTUVWXYZ";
    let symbols = ids
        .iter()
        .skip(1)
        .zip(letters.chars())
        .map(|(id, letter)| (id.clone(), letter.to_string()))
        .collect();
    let zone = |id: &str, squares: String| ZoneDef {
        id: id.to_string(),
        squares: vec![squares],
        shared: false,
    };
    let last = char::from(b'a' + width - 1);
    let mut setup = vec![width.to_string(); usize::from(height)];
    setup[0] = format!("k{}", width - 1);
    setup[usize::from(height) - 1] = format!("{}K", width - 1);
    build(&VariantDef {
        id: "solo".to_string(),
        name: "Solo".to_string(),
        description: "One piece on an empty board".to_string(),
        width,
        height,
        pieces: ids,
        symbols,
        fog,
        win: "capture_royal".to_string(),
        max_plies: 100,
        setup,
        tiles,
        zones: vec![
            zone("palace", "d1:f3".to_string()),
            zone("home_side", format!("a1:{last}{}", height / 2)),
            zone("far_side", format!("a{}:{last}{height}", height / 2 + 1)),
            zone("promotion_zone", format!("a{}:{last}{height}", height - 2)),
            zone("home", format!("a1:{last}{}", height / 2)),
            zone("far", format!("a{}:{last}{height}", height / 2 + 1)),
            zone("far_line", format!("a{height}:{last}{height}")),
            zone("ford", format!("d1:d{height}")),
            zone("camp", format!("a1:{last}2")),
            zone("second", format!("a2:{last}2")),
            ZoneDef {
                id: "palace_lines".to_string(),
                squares: ["d1", "f1", "e2", "d3", "f3"].map(String::from).to_vec(),
                shared: false,
            },
        ],
        ..VariantDef::default()
    })
}

/// The squares a lone white `id` reaches from `square` on an empty board.
fn reach(id: &str, width: u8, height: u8, square: &str) -> usize {
    let variant = solo(id, width, height);
    let mut board = Board::empty(width, height);
    board.set(
        sq(square),
        Some(Piece::new(Color::White, variant.kind_by_id(id).unwrap())),
    );
    movegen::destinations_from(&variant, &board, sq(square)).len()
}

/// A board of `variant` with the given pieces: `("e3", Color::White, "elephant")`.
fn position(variant: &Variant, pieces: &[(&str, Color, &str)]) -> Board {
    let mut board = variant.initial_board();
    let occupied: Vec<_> = board.pieces().map(|(square, _)| square).collect();
    for square in occupied {
        board.set(square, None);
    }
    for (square, color, id) in pieces {
        let kind = variant
            .kind_by_id(id)
            .unwrap_or_else(|| panic!("'{id}' is not in this variant"));
        board.set(sq(square), Some(Piece::new(*color, kind)));
    }
    board
}

fn targets(variant: &Variant, board: &Board, from: &str) -> Vec<String> {
    let mut squares: Vec<String> = movegen::destinations_from(variant, board, sq(from))
        .iter()
        .map(ToString::to_string)
        .collect();
    squares.sort();
    squares
}

fn moves_of(variant: &Variant, state: &GameState, from: &str) -> Vec<String> {
    let mut moves: Vec<String> = state
        .legal_moves(variant)
        .iter()
        .filter(|mv| mv.from == sq(from))
        .map(ToString::to_string)
        .collect();
    moves.sort();
    moves
}

/// Squares reached on an empty board from d4 and a1 of an 8x8 board and from f6 of a 10x10 one,
/// counted independently of the engine (docs/dev/testing.md). Chess and the three original
/// pieces are in `movegen.rs`; the four xiangqi pieces tied to a zone have tests of their own.
const EMPTY_BOARD: [(&str, usize, usize, usize); 393] = [
    // Roadmap 46: banqi. One step along a file or rank, whatever the rank of the piece.
    ("banqi_general", 4, 2, 4),
    ("banqi_advisor", 4, 2, 4),
    ("banqi_elephant", 4, 2, 4),
    ("banqi_chariot", 4, 2, 4),
    ("banqi_horse", 4, 2, 4),
    ("banqi_cannon", 4, 2, 4),
    ("banqi_soldier", 4, 2, 4),
    ("banqi_covered", 0, 0, 0),
    // Roadmap 23: Cờ Tư Lệnh. The heavy pieces stay on their side of the river, between the two
    // halves of these boards; the d-file is a ford.
    ("commander", 14, 14, 18),
    ("infantry", 4, 2, 4),
    ("infantry_hero", 16, 6, 16),
    ("militia", 8, 3, 8),
    ("militia_hero", 16, 6, 16),
    ("engineer", 4, 2, 4),
    ("engineer_hero", 16, 6, 16),
    ("tank", 8, 4, 8),
    ("tank_hero", 24, 9, 24),
    ("artillery", 18, 9, 15),
    ("artillery_hero", 20, 10, 20),
    ("anti_air", 4, 2, 3),
    ("anti_air_hero", 12, 6, 10),
    ("missile", 10, 5, 8),
    ("missile_hero", 16, 8, 13),
    ("air_force", 27, 12, 32),
    ("air_force_hero", 27, 15, 35),
    ("navy", 27, 12, 32),
    ("navy_hero", 27, 15, 35),
    ("headquarters", 0, 0, 0),
    ("headquarters_hero", 16, 6, 16),
    // Roadmap 04: pieces with abilities. A copying piece without anything to copy moves like a
    // king; a teleport reaches every empty square.
    ("shifter_rook", 14, 14, 18),
    ("shifter_bishop", 13, 7, 17),
    ("squire_errant", 12, 4, 12),
    ("undying", 8, 3, 8),
    ("plaguebearer", 8, 3, 8),
    ("reaver", 8, 3, 8),
    ("whirlwind", 16, 5, 16),
    ("raider", 24, 9, 24),
    ("marauder", 8, 3, 8),
    ("mimic", 8, 3, 8),
    ("doppel", 8, 3, 8),
    ("blinker", 63, 63, 99),
    ("horse", 8, 2, 8),
    ("chariot", 14, 14, 18),
    ("cannon", 14, 14, 18),
    ("janggi_elephant", 8, 2, 8),
    ("janggi_cannon", 0, 0, 0),
    ("janggi_soldier", 3, 2, 3),
    ("gold", 6, 3, 6),
    ("silver", 5, 2, 5),
    ("shogi_knight", 2, 1, 2),
    ("lance", 4, 7, 4),
    ("shogi_pawn", 1, 1, 1),
    ("tokin", 6, 3, 6),
    ("shogi_rook", 14, 14, 18),
    ("shogi_bishop", 13, 7, 17),
    ("dragon_king", 18, 15, 22),
    ("dragon_horse", 17, 9, 21),
    ("copper", 4, 2, 4),
    ("iron", 3, 2, 3),
    ("stone", 2, 1, 2),
    ("drunk_elephant", 7, 3, 7),
    ("blind_tiger", 7, 2, 7),
    ("leopard", 6, 2, 6),
    ("evil_wolf", 5, 3, 5),
    ("kirin", 8, 3, 8),
    ("phoenix", 8, 3, 8),
    ("go_between", 2, 1, 2),
    ("side_mover", 9, 8, 11),
    ("vertical_mover", 9, 8, 11),
    ("reverse_chariot", 7, 7, 9),
    ("flying_ox", 20, 14, 26),
    ("free_boar", 20, 14, 26),
    ("flying_stag", 13, 9, 15),
    ("violent_ox", 8, 4, 8),
    ("flying_dragon", 8, 2, 8),
    ("archbishop", 21, 9, 25),
    ("chancellor", 22, 16, 26),
    ("amazon", 35, 23, 43),
    ("centaur", 16, 5, 16),
    ("commoner", 8, 3, 8),
    ("wazir", 4, 2, 4),
    ("ferz", 4, 1, 4),
    ("alfil", 4, 1, 4),
    ("dabbaba", 4, 2, 4),
    ("camel", 8, 2, 8),
    ("zebra", 8, 2, 8),
    ("giraffe", 4, 2, 8),
    ("nightrider", 12, 6, 16),
    ("grasshopper", 0, 0, 0),
    ("squirrel", 16, 5, 16),
    ("wizard", 12, 3, 12),
    ("champion", 12, 5, 12),
    ("gnu", 16, 4, 16),
    ("bison", 16, 4, 16),
    ("okapi", 16, 4, 16),
    ("buffalo", 24, 6, 24),
    ("hawk", 16, 6, 16),
    ("vao", 13, 7, 17),
    ("leo", 27, 21, 35),
    ("berolina_pawn", 4, 2, 4),
    ("bede", 17, 9, 21),
    ("fad", 12, 4, 12),
    ("woody_rook", 8, 4, 8),
    ("war_elephant", 8, 2, 8),
    ("short_rook", 14, 8, 16),
    ("alfil_rider", 5, 3, 8),
    ("dabbaba_rider", 6, 6, 8),
    ("camel_rider", 8, 4, 8),
    // The second batch: roguelike-inspired, historic, makruk, more shogi, more fairy pieces.
    ("chimera", 40, 25, 56),
    ("archer", 19, 18, 27),
    ("trebuchet", 11, 9, 13),
    ("pilgrim", 10, 7, 13),
    ("sentinel", 0, 0, 0),
    ("marcher", 4, 3, 4),
    ("skyrider", 12, 4, 16),
    ("warlord", 16, 5, 16),
    ("squire", 12, 4, 12),
    ("shah", 8, 3, 8),
    ("rukh", 14, 14, 18),
    ("baidaq", 1, 1, 1),
    ("picket", 9, 6, 13),
    ("zurafa", 4, 8, 12),
    ("unicorno", 20, 12, 28),
    ("leon", 12, 4, 12),
    ("khon", 5, 2, 5),
    ("bia", 1, 1, 1),
    ("crane", 6, 2, 6),
    ("pheasant", 3, 1, 3),
    ("quail_left", 8, 7, 9),
    ("quail_right", 8, 7, 10),
    ("goose", 3, 1, 3),
    ("eagle", 17, 9, 20),
    ("white_horse", 14, 14, 17),
    ("whale", 13, 7, 18),
    ("water_buffalo", 24, 16, 30),
    ("chariot_soldier", 24, 16, 30),
    ("side_soldier", 10, 9, 12),
    ("vertical_soldier", 9, 9, 9),
    ("dog", 3, 1, 3),
    ("multi_general", 10, 7, 13),
    ("griffon", 24, 13, 32),
    ("manticore", 24, 14, 32),
    ("osprey", 16, 12, 24),
    ("mammoth", 16, 6, 16),
    ("alibaba", 8, 3, 8),
    ("lynx", 16, 4, 16),
    ("marquis", 12, 4, 12),
    ("priest", 12, 3, 12),
    ("carpenter", 12, 4, 12),
    ("banshee", 25, 13, 33),
    ("raven", 26, 20, 34),
    ("caliph", 21, 9, 25),
    ("canvasser", 22, 16, 26),
    ("zebra_rider", 8, 4, 8),
    ("antelope", 4, 2, 8),
    ("flamingo", 0, 2, 0),
    ("tripper", 4, 1, 4),
    ("threeleaper", 4, 2, 4),
    ("frog", 8, 3, 8),
    ("fiveleaper", 4, 4, 10),
    ("half_duck", 12, 5, 12),
    ("crab", 4, 1, 4),
    ("barc", 4, 1, 4),
    ("fibnif", 8, 2, 8),
    ("charging_rook", 14, 14, 16),
    ("charging_knight", 9, 3, 9),
    ("colonel", 20, 17, 22),
    ("sergeant", 3, 2, 3),
    ("lion_hopper", 0, 0, 0),
    ("rook_hopper", 0, 0, 0),
    ("bishop_hopper", 0, 0, 0),
    ("knight_hopper", 0, 0, 0),
    ("nao", 12, 6, 16),
    // The Ouroboros King set, second part.
    ("shifter_queen", 27, 21, 35),
    ("shifter_knight", 8, 2, 8),
    ("skirmisher", 12, 5, 12),
    ("standard_bearer", 8, 3, 8),
    ("lure", 0, 0, 0),
    ("drake", 36, 12, 36),
    ("wyrmling", 16, 6, 16),
    ("egg", 0, 0, 0),
    ("basilisk", 27, 21, 35),
    ("prowler", 8, 28, 8),
    ("zealot", 8, 3, 8),
    ("roc", 38, 27, 50),
    ("sphinx", 37, 21, 49),
    ("mirage", 27, 21, 35),
    ("arquebusier", 11, 8, 13),
    ("firebird", 16, 6, 16),
    ("ember", 8, 3, 8),
    ("heir", 8, 3, 8),
    ("recruiter", 8, 3, 8),
    ("wraith", 8, 3, 8),
    ("halberdier", 8, 3, 8),
    ("conjurer", 20, 5, 20),
    ("brute_left", 18, 0, 18),
    ("brute_right", 18, 9, 18),
    // Roadmap 11: the new pieces of Fog Chess, counted by a separate script (capture-only rules,
    // jumps and swaps reach nothing on an empty board; a teleport reaches every empty square).
    ("checker", 2, 1, 2),
    ("checker_king", 13, 7, 17),
    // Roadmap 22: draughts by the international and the English rules.
    ("draughts_man", 2, 1, 2),
    ("flying_king", 13, 7, 17),
    ("english_man", 2, 1, 2),
    ("english_king", 4, 1, 4),
    ("locust", 27, 21, 35),
    ("panther", 8, 2, 8),
    ("mason", 8, 3, 8),
    ("druid", 12, 5, 12),
    ("swamp_witch", 12, 4, 12),
    ("wyvern", 24, 9, 24),
    ("ghost", 17, 9, 21),
    ("golem", 4, 2, 4),
    ("kraken", 18, 9, 20),
    ("pirate", 16, 6, 16),
    ("juggernaut", 9, 8, 11),
    ("ranger", 8, 2, 8),
    ("beacon", 0, 0, 0),
    ("oracle", 8, 3, 8),
    ("torchbearer", 1, 1, 1),
    ("hydra", 12, 5, 12),
    ("necromancer", 12, 3, 12),
    ("skeleton", 4, 2, 4),
    ("kamikaze", 16, 6, 16),
    ("martyr", 1, 1, 1),
    ("bombardier", 14, 14, 18),
    ("vampire", 12, 4, 12),
    ("thief", 8, 2, 8),
    ("berserker", 16, 6, 16),
    ("hunter", 8, 2, 8),
    ("sniper", 8, 3, 8),
    ("bowman", 1, 1, 1),
    ("paladin", 16, 5, 16),
    ("frost_giant", 8, 3, 8),
    ("drummer", 4, 2, 4),
    ("totem", 0, 0, 0),
    ("scarecrow", 0, 0, 0),
    ("barricade", 0, 0, 0),
    ("sage", 4, 1, 4),
    ("shieldbearer", 3, 2, 3),
    ("shade", 63, 63, 99),
    ("trickster", 8, 2, 8),
    ("jester", 8, 2, 8),
    ("nightmare", 39, 27, 51),
    ("cavalier", 12, 4, 12),
    ("spearman", 1, 1, 1),
    ("emperor", 8, 3, 8),
    ("flag", 0, 0, 0),
    // Roadmap 15: the pieces of hexagonal chess, in axial coordinates, counted here on a board of
    // squares by hand (the pawn is unmoved: one or two steps forward, captures need a victim).
    ("hex_king", 12, 3, 12),
    ("hex_rook", 20, 14, 26),
    ("hex_bishop", 13, 7, 17),
    ("hex_queen", 33, 21, 43),
    ("hex_knight", 12, 2, 12),
    ("hex_pawn", 2, 2, 2),
    // Roadmap 33: the hexagonal fairy pieces, counted on squares as their vectors read there.
    ("hex_amazon", 45, 23, 55),
    ("hex_archbishop", 25, 9, 29),
    ("hex_camel", 8, 2, 12),
    ("hex_cannon", 20, 14, 26),
    ("hex_chancellor", 32, 16, 38),
    ("hex_dragon", 26, 15, 32),
    ("hex_elephant", 10, 2, 12),
    ("hex_guard", 12, 3, 12),
    ("hex_horse", 19, 9, 23),
    ("hex_nightrider", 14, 6, 16),
    ("hex_ram", 12, 4, 12),
    ("hex_squire", 18, 4, 18),
    // Roadmap 35: more of them, with the abilities of the arcane and legion families and the ways of
    // the eastern games.
    ("hex_aegis", 12, 3, 12),
    ("hex_assassin", 18, 4, 18),
    ("hex_charmer", 12, 3, 12),
    ("hex_comet", 21, 9, 28),
    ("hex_fugitive", 12, 3, 12),
    ("hex_gorgon", 19, 9, 23),
    ("hex_immobilizer", 33, 21, 43),
    ("hex_inquisitor", 30, 9, 32),
    ("hex_jailer", 20, 14, 26),
    ("hex_phantom", 18, 5, 20),
    ("hex_stalker", 18, 6, 18),
    ("hex_umbra", 33, 21, 43),
    ("hex_advancer", 33, 21, 43),
    ("hex_battering_ram", 12, 4, 12),
    ("hex_behemoth", 20, 14, 26),
    ("hex_chameleon", 33, 21, 43),
    ("hex_charger", 18, 6, 18),
    ("hex_cricket", 12, 3, 12),
    ("hex_grand_leaper", 45, 23, 55),
    ("hex_leaper", 33, 21, 43),
    ("hex_phalanx", 6, 2, 6),
    ("hex_shield_wall", 6, 2, 6),
    ("hex_titan", 33, 21, 43),
    ("hex_flying_ox", 20, 14, 26),
    ("hex_gold", 8, 3, 8),
    ("hex_lance", 12, 14, 13),
    ("hex_lion", 18, 5, 18),
    ("hex_ma", 12, 2, 12),
    ("hex_paoche", 20, 14, 26),
    ("hex_po", 0, 0, 0),
    ("hex_silver", 7, 3, 7),
    ("hex_vao", 13, 7, 17),
    // Roadmap 36: the light ones of the front rank.
    ("hex_berolina", 2, 1, 2),
    ("hex_dabbaba", 6, 2, 6),
    ("hex_ferz", 6, 1, 6),
    ("hex_sergeant", 3, 2, 3),
    ("hex_wazir", 6, 2, 6),
    // Roadmap 19: the banner of Cờ Tam Quốc, a lame (1, 3) leap.
    ("kingdom_banner", 8, 2, 8),
    // Roadmap 20: the royal piece of Knightmate, and the arcane family. Teleports reach every
    // empty square; hops and capture-only rules reach nothing on an empty board.
    ("royal_knight", 8, 2, 8),
    ("assassin", 16, 5, 16),
    ("phantom", 16, 5, 16),
    ("nightblade", 12, 3, 12),
    ("lurker", 8, 3, 8),
    ("umbra", 27, 21, 35),
    ("stalker", 16, 7, 16),
    ("withdrawer", 27, 21, 35),
    ("harrier", 16, 6, 16),
    ("fugitive", 8, 3, 8),
    ("pincer", 14, 14, 18),
    ("jailer", 14, 14, 18),
    ("vise", 12, 5, 12),
    ("immobilizer", 27, 21, 35),
    ("warden", 8, 3, 8),
    ("gorgon", 17, 9, 21),
    ("guardian", 8, 3, 8),
    ("templar", 12, 5, 12),
    ("aegis", 8, 3, 8),
    ("enchanter", 13, 7, 17),
    ("siren", 8, 2, 8),
    ("charmer", 8, 3, 8),
    ("duelist", 27, 21, 35),
    ("wasp", 12, 3, 12),
    ("harbinger", 8, 3, 8),
    ("mesmer", 12, 4, 12),
    ("inquisitor", 24, 9, 24),
    ("minotaur", 16, 6, 16),
    ("serpent", 20, 6, 20),
    ("cyclops", 12, 5, 12),
    ("owl", 12, 3, 12),
    ("bat", 12, 4, 12),
    ("scorpion", 8, 3, 8),
    ("wolf", 24, 8, 24),
    ("bear", 12, 5, 12),
    ("tiger", 16, 4, 16),
    ("peregrine", 17, 9, 21),
    ("lancer", 9, 8, 9),
    ("comet", 19, 9, 24),
    ("herald", 16, 5, 16),
    ("alchemist", 16, 6, 16),
    ("troll", 12, 5, 12),
    ("djinn", 63, 63, 99),
    ("catapult", 27, 21, 35),
    ("rhino", 13, 9, 15),
    ("centurion", 10, 5, 10),
    // Roadmap 21: the legion. Captures by approaching, coordinating, pushing and long leaps need
    // pieces to take, so on an empty board only the moves count; a chameleon has nothing to copy.
    ("advancer", 27, 21, 35),
    ("coordinator", 27, 21, 35),
    ("long_leaper", 27, 21, 35),
    ("chameleon", 27, 21, 35),
    ("battering_ram", 8, 4, 8),
    ("wrestler", 8, 3, 8),
    ("titan", 27, 21, 35),
    ("behemoth", 14, 14, 18),
    ("tusker", 12, 4, 12),
    ("mistweaver", 8, 3, 8),
    ("veil", 13, 7, 17),
    ("smoke_rider", 8, 2, 8),
    ("shroud", 14, 14, 18),
    ("harpooner", 12, 4, 12),
    ("charger", 12, 6, 12),
    ("pikeman", 4, 2, 4),
    ("marshal", 8, 3, 8),
    ("strategist", 8, 2, 8),
    ("tactician", 16, 6, 16),
    ("kangaroo", 8, 3, 8),
    ("cricket", 4, 1, 4),
    ("heron", 13, 7, 17),
    ("springbok", 8, 2, 8),
    ("grand_leaper", 35, 23, 43),
    ("gecko", 8, 3, 8),
    ("changeling", 16, 5, 16),
    ("skinwalker", 16, 6, 16),
    ("phalanx", 4, 2, 4),
    ("vanguard", 18, 9, 20),
    ("siege_ram", 8, 4, 8),
    ("shield_wall", 4, 2, 4),
    ("typhoon", 24, 9, 24),
    ("soothsayer", 17, 9, 21),
    ("wisp", 8, 3, 8),
    ("regent", 27, 21, 35),
    ("aurochs", 18, 15, 22),
    ("warhorse", 12, 4, 12),
    ("sapper", 8, 3, 8),
    // Roadmap 24: chu shogi. The lion reaches the 24 squares within two steps, by its jumps; the
    // second step after a first one is in lion.rs.
    ("lion", 24, 8, 24),
    ("crown_prince", 8, 3, 8),
    ("horned_falcon", 25, 16, 33),
    ("soaring_eagle", 24, 16, 31),
    // Roadmap 41: they go to one side; how they take and promote round the ring is in round.rs.
    ("circular_pawn_right", 1, 1, 1),
    ("circular_pawn_left", 1, 0, 1),
    // Roadmap 45: two steps out of its camp, the first two ranks; see races.rs.
    ("horde_pawn", 1, 2, 1),
];

#[test]
fn every_imported_piece_moves_as_counted_on_an_empty_board() {
    for (id, d4, a1, f6) in EMPTY_BOARD {
        assert_eq!(reach(id, 8, 8, "d4"), d4, "{id} from d4");
        assert_eq!(reach(id, 8, 8, "a1"), a1, "{id} from a1");
        assert_eq!(reach(id, 10, 10, "f6"), f6, "{id} from f6 on 10x10");
    }
}

#[test]
fn every_shipped_piece_has_a_movement_test() {
    let elsewhere = [
        // movegen.rs
        "pawn",
        "knight",
        "bishop",
        "rook",
        "queen",
        "king",
        "dragon",
        "mage",
        "scout",
        // zone pieces, below
        "general",
        "advisor",
        "elephant",
        "soldier",
        "kingdom_general",
        // janggi.rs
        "palace_general",
        "palace_guard",
        "palace_chariot",
        "palace_cannon",
        "palace_soldier",
    ];
    for def in piece_defs() {
        let listed = EMPTY_BOARD.iter().filter(|(id, ..)| *id == def.id).count();
        let named = usize::from(elsewhere.contains(&def.id.as_str()));
        assert_eq!(listed + named, 1, "'{}' must be tested exactly once", def.id);
        // Every piece can be built into a variant that defines the zones pieces may name.
        solo(&def.id, 9, 10);
    }
}

#[test]
fn xiangqi_opening_and_perft() {
    let variant = variant("xiangqi");
    let state = GameState::new(&variant);
    // Known values for xiangqi: 44, 1920, 79666 (and 3290240 at depth 4, see docs/dev/testing.md).
    assert_eq!(perft(&variant, &state, 1), 44);
    assert_eq!(perft(&variant, &state, 2), 1920);
    assert_eq!(perft(&variant, &state, 3), 79_666);
    // The horse on b1 cannot go to d2: its leg, c1, holds the elephant.
    assert_eq!(targets(&variant, &state.board, "b1"), ["a3", "c3"]);
    assert_eq!(targets(&variant, &state.board, "c1"), ["a3", "e3"]);
    // Xiangqi has no castling, no double step, no promotion: no move carries extra data.
    assert!(
        state
            .legal_moves(&variant)
            .iter()
            .all(|mv| mv.promotion.is_none() && mv.action.is_none())
    );
}

#[test]
fn the_cannon_captures_over_exactly_one_piece() {
    let variant = variant("xiangqi");
    let mut state = GameState::new(&variant);
    // b3: four quiet squares up to the black cannon on b8, which is the screen for b10.
    let moves = moves_of(&variant, &state, "b3");
    assert!(moves.contains(&"b3b7".to_string()) && moves.contains(&"b3b10".to_string()));
    assert!(!moves.contains(&"b3b8".to_string()) && !moves.contains(&"b3b9".to_string()));
    let event = state.apply(&variant, &mv("b3b10")).unwrap();
    assert_eq!(variant.kind(event.captured.unwrap().kind).id, "horse");

    // With two pieces in the way there is no capture; with none there is none either.
    let board = position(
        &variant,
        &[
            ("d4", Color::White, "cannon"),
            ("d6", Color::White, "soldier"),
            ("d7", Color::Black, "soldier"),
            ("d9", Color::Black, "chariot"),
            ("h4", Color::Black, "horse"),
        ],
    );
    let reached = targets(&variant, &board, "d4");
    assert!(reached.contains(&"d5".to_string()) && reached.contains(&"d7".to_string()));
    assert!(!reached.contains(&"d6".to_string()) && !reached.contains(&"d9".to_string()));
    assert!(reached.contains(&"g4".to_string()) && !reached.contains(&"h4".to_string()));
}

#[test]
fn hoppers_need_a_screen() {
    let variant = solo("grasshopper", 8, 8);
    let hopper = variant.kind_by_id("grasshopper").unwrap();
    let king = variant.kind_by_id("king").unwrap();
    let mut board = Board::empty(8, 8);
    board.set(sq("d4"), Some(Piece::new(Color::White, hopper)));
    board.set(sq("d6"), Some(Piece::new(Color::White, king)));
    board.set(sq("f4"), Some(Piece::new(Color::Black, king)));
    board.set(sq("g4"), Some(Piece::new(Color::Black, king)));
    board.set(sq("b2"), Some(Piece::new(Color::Black, king)));
    board.set(sq("a1"), Some(Piece::new(Color::White, king)));
    // Over d6 onto d7; over f4 onto g4, capturing; not over b2, because a1 holds a friend.
    assert_eq!(targets(&variant, &board, "d4"), ["d7", "g4"]);

    // The janggi cannon also needs the screen to move, and keeps going behind it.
    let variant = solo("janggi_cannon", 8, 8);
    let cannon = variant.kind_by_id("janggi_cannon").unwrap();
    let king = variant.kind_by_id("king").unwrap();
    let mut board = Board::empty(8, 8);
    board.set(sq("d4"), Some(Piece::new(Color::White, cannon)));
    board.set(sq("d6"), Some(Piece::new(Color::Black, king)));
    assert_eq!(targets(&variant, &board, "d4"), ["d7", "d8"]);
    board.set(sq("d8"), Some(Piece::new(Color::Black, king)));
    assert_eq!(targets(&variant, &board, "d4"), ["d7", "d8"], "d8 is now a capture");
    board.set(sq("d7"), Some(Piece::new(Color::White, king)));
    assert!(
        targets(&variant, &board, "d4").is_empty(),
        "a friend right behind the screen"
    );
}

#[test]
fn lame_leapers_are_blocked_on_their_way() {
    let variant = variant("xiangqi");
    let white = Color::White;
    // Horse on e5, a piece on e6: the two jumps that start by going up are gone.
    let board = position(&variant, &[("e5", white, "horse"), ("e6", Color::Black, "soldier")]);
    assert_eq!(targets(&variant, &board, "e5"), ["c4", "c6", "d3", "f3", "g4", "g6"]);
    // The elephant's eye, and the river: from e3 it reaches c5 and g5 only when d4 and f4 are free.
    let board = position(&variant, &[("e3", white, "elephant"), ("d4", white, "soldier")]);
    assert_eq!(targets(&variant, &board, "e3"), ["c1", "g1", "g5"]);
    let board = position(&variant, &[("g5", white, "elephant")]);
    assert_eq!(
        targets(&variant, &board, "g5"),
        ["e3", "i3"],
        "e7 and i7 are across the river"
    );
    // Black's elephant mirrors it: it stays on ranks 6 to 10.
    let board = position(&variant, &[("g6", Color::Black, "elephant")]);
    assert_eq!(targets(&variant, &board, "g6"), ["e8", "i8"]);
}

#[test]
fn the_palace_and_the_river() {
    let variant = variant("xiangqi");
    let (white, black) = (Color::White, Color::Black);
    let board = position(&variant, &[("e1", white, "general")]);
    assert_eq!(targets(&variant, &board, "e1"), ["d1", "e2", "f1"]);
    let board = position(&variant, &[("f3", white, "general")]);
    assert_eq!(targets(&variant, &board, "f3"), ["e3", "f2"]);
    let board = position(&variant, &[("e9", black, "general")]);
    assert_eq!(targets(&variant, &board, "e9"), ["d9", "e10", "e8", "f9"]);
    let board = position(&variant, &[("e2", white, "advisor")]);
    assert_eq!(targets(&variant, &board, "e2"), ["d1", "d3", "f1", "f3"]);
    let board = position(&variant, &[("d1", white, "advisor")]);
    assert_eq!(targets(&variant, &board, "d1"), ["e2"]);

    // A soldier only steps sideways once it has crossed the river.
    let board = position(&variant, &[("e5", white, "soldier")]);
    assert_eq!(targets(&variant, &board, "e5"), ["e6"]);
    let board = position(&variant, &[("e6", white, "soldier")]);
    assert_eq!(targets(&variant, &board, "e6"), ["d6", "e7", "f6"]);
    let board = position(&variant, &[("e10", white, "soldier")]);
    assert_eq!(targets(&variant, &board, "e10"), ["d10", "f10"]);
    let board = position(&variant, &[("e6", black, "soldier")]);
    assert_eq!(targets(&variant, &board, "e6"), ["e5"]);
    let board = position(&variant, &[("e5", black, "soldier")]);
    assert_eq!(targets(&variant, &board, "e5"), ["d5", "e4", "f5"]);
}

#[test]
fn generals_may_not_face_each_other() {
    // The horse on e5 is all that stands between the generals: it is pinned, whatever it does.
    let setup = ["4g4", "9", "9", "9", "9", "4H4", "9", "9", "9", "4G4"];
    let variant = variant_with_setup("xiangqi", &setup);
    let state = GameState::new(&variant);
    assert!(!state.in_check(&variant));
    assert!(moves_of(&variant, &state, "e5").is_empty());
    assert_eq!(moves_of(&variant, &state, "e1"), ["e1d1", "e1e2", "e1f1"]);

    // A general may not step onto the open file of the other one.
    let setup = ["4g4", "9", "9", "9", "9", "9", "9", "9", "9", "3G5"];
    let variant = variant_with_setup("xiangqi", &setup);
    let mut state = GameState::new(&variant);
    assert_eq!(moves_of(&variant, &state, "d1"), ["d1d2"]);
    assert!(state.apply(&variant, &mv("d1e1")).is_err());

    // Where the royal piece is captured instead of mated, facing generals lose the game at once.
    let mut def = variant_def("xiangqi-fog");
    def.setup = ["4g4", "9", "9", "9", "9", "9", "9", "9", "9", "4G4"]
        .map(String::from)
        .to_vec();
    let variant = build(&def);
    let mut state = GameState::new(&variant);
    assert!(state.legal_moves(&variant).contains(&mv("e1e10")));
    state.apply(&variant, &mv("e1e10")).unwrap();
    assert_eq!(
        state.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::RoyalCaptured
        })
    );
    // The flying capture only ever takes a general: with a soldier in the way, or as the target,
    // nothing happens.
    def.setup = ["3g5", "9", "9", "9", "9", "9", "4s4", "9", "9", "4G4"]
        .map(String::from)
        .to_vec();
    let variant = build(&def);
    let state = GameState::new(&variant);
    assert_eq!(moves_of(&variant, &state, "e1"), ["e1d1", "e1e2", "e1f1"]);
}

#[test]
fn shogi_lite_opening_and_perft() {
    let variant = variant("shogi-lite");
    let state = GameState::new(&variant);
    // Known values for shogi; drops only matter from depth 5 on.
    assert_eq!(perft(&variant, &state, 1), 30);
    assert_eq!(perft(&variant, &state, 2), 900);
    assert_eq!(perft(&variant, &state, 3), 25_470);
}

#[test]
fn promotion_in_a_zone_is_a_choice() {
    let setup = ["4k4", "9", "9", "3S5", "9", "3s5", "9", "9", "4K4"];
    let variant = variant_with_setup("shogi-lite", &setup);
    let mut state = GameState::new(&variant);
    // The silver on d6 enters the zone (ranks 7 to 9) with its three forward moves.
    assert_eq!(
        moves_of(&variant, &state, "d6"),
        [
            "d6c5",
            "d6c7",
            "d6c7=gold",
            "d6d7",
            "d6d7=gold",
            "d6e5",
            "d6e7",
            "d6e7=gold"
        ]
    );
    play(&variant, &mut state, &["d6d7"]);
    assert_eq!(variant.kind(state.board.get(sq("d7")).unwrap().kind).id, "silver");
    // Black's zone is the mirror image: ranks 1 to 3.
    assert_eq!(
        moves_of(&variant, &state, "d4"),
        [
            "d4c3",
            "d4c3=gold",
            "d4c5",
            "d4d3",
            "d4d3=gold",
            "d4e3",
            "d4e3=gold",
            "d4e5"
        ]
    );
    play(&variant, &mut state, &["d4d3=gold"]);
    assert_eq!(variant.kind(state.board.get(sq("d3")).unwrap().kind).id, "gold");
    // Leaving the zone may promote too.
    assert!(moves_of(&variant, &state, "d7").contains(&"d7c6=gold".to_string()));
    // A gold does not promote, and a promotion outside the zone is refused.
    assert!(moves_of(&variant, &state, "d3").iter().all(|mv| !mv.contains('=')));
    assert!(state.apply(&variant, &mv("d7d8=silver")).is_err());
    play(&variant, &mut state, &["d7c6=gold", "d3d2"]);
    assert!(state.apply(&variant, &mv("c6c7=gold")).is_err(), "a gold stays a gold");
}

#[test]
fn capablanca_opening_and_perft() {
    let variant = variant("capablanca");
    let state = GameState::new(&variant);
    // Known values for Capablanca chess (docs/dev/testing.md).
    assert_eq!(perft(&variant, &state, 1), 28);
    assert_eq!(perft(&variant, &state, 2), 784);
    assert_eq!(perft(&variant, &state, 3), 25_228);
    // Castling on the 10-file board: the king goes three squares towards the rook.
    let setup = ["r3k4r", "10", "10", "10", "10", "10", "10", "R3K4R"];
    let variant = variant_with_setup("capablanca", &setup);
    let state = GameState::new(&variant);
    let king = moves_of(&variant, &state, "e1");
    assert_eq!(
        king.iter().filter(|mv| ["e1c1", "e1g1"].contains(&mv.as_str())).count(),
        2
    );
}

#[test]
fn imported_pieces_keep_the_fog_rules() {
    // In xiangqi-fog each side sees what it can reach: the cannons look over their screens.
    let variant = variant("xiangqi-fog");
    let state = GameState::new(&variant);
    let view = chess_core::view_for(&variant, &state, Color::White);
    assert_eq!(view.legal_moves.len(), 44);
    assert_eq!(view.legal_moves, state.legal_moves(&variant));
    // b10 is seen by the cannon on b3 (and captured there): the horse is visible.
    assert_eq!(
        common::cell(&view, "b10"),
        &chess_core::ViewCell::Piece {
            color: Color::Black,
            kind: "horse".to_string(),
            hidden: false
        }
    );
    // The black cannon on b8 is only a screen: the cannon cannot capture it and does not see it.
    assert_eq!(common::cell(&view, "b8"), &chess_core::ViewCell::Fog);
    assert_eq!(common::cell(&view, "e10"), &chess_core::ViewCell::Fog);
}
