//! A variant as a section of Fairy-Stockfish's `variants.ini`, or the reasons it cannot be one.
//!
//! The engine only knows some of what our variants can do. Everything it cannot express exactly is
//! refused with a reason (in Vietnamese: the reasons reach the UI); nothing is approximated.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use chess_core::{
    Color, CompiledRule, CountingRules, DropRules, KindId, MoveKind, MoveMode, PieceKind, PointsCount, Square, Variant,
    WinCondition,
};

use crate::betza::{self, CAPTURE, Direction, Moves, QUIET};

/// Largest board of the "largeboard" build of Fairy-Stockfish 14.
pub const MAX_FILES: u8 = 12;
pub const MAX_RANKS: u8 = 10;
/// Custom piece slots of Fairy-Stockfish 14.
const CUSTOM_PIECES: usize = 26;

/// Built-in pieces that we may reuse when the moves match, as `(name, Betza)`. Pieces with rules
/// of their own in the engine (pawn, soldier, king, janggi cannon, banner, breakthrough, immobile,
/// clobber) are left out, and so are the pawn and soldier, which are matched by pattern instead.
const BUILT_IN: &[(&str, &str)] = &[
    ("knight", "N"),
    ("bishop", "B"),
    ("rook", "R"),
    ("queen", "Q"),
    ("fers", "F"),
    ("alfil", "A"),
    ("fersAlfil", "FA"),
    ("silver", "FfW"),
    ("aiwok", "RNF"),
    ("bers", "RF"),
    ("archbishop", "BN"),
    ("chancellor", "RN"),
    ("amazon", "QN"),
    ("knibis", "mNcB"),
    ("biskni", "mBcN"),
    ("kniroo", "mNcR"),
    ("rookni", "mRcN"),
    ("shogiPawn", "fW"),
    ("lance", "fR"),
    ("shogiKnight", "fN"),
    ("gold", "WfF"),
    ("dragonHorse", "BW"),
    ("cannon", "mRcpR"),
    ("horse", "nN"),
    ("elephant", "nA"),
    ("janggiElephant", "nZ"),
    ("wazir", "W"),
    ("commoner", "K"),
    ("centaur", "KN"),
];

/// How a promotion of one kind is written in UCI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromotionStyle {
    None,
    /// The engine's pawn: the letter of the new piece follows the move (`e7e8q`).
    Pawn,
    /// Shogi style, a single target: `+` follows the move.
    Shogi,
}

/// Castling as the engine sees it, for writing the castling field of a FEN.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Castling {
    pub king: KindId,
    pub partner: KindId,
    /// White's rank, counted from 0; Black uses the mirror rank.
    pub rank: u8,
    /// Where the king starts; any file of the rank under `fischer`.
    pub king_file: u8,
    /// As in Chess960, written as the king taking its partner (`UCI_Chess960`).
    pub fischer: bool,
}

/// A variant translated for Fairy-Stockfish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsfVariant {
    /// Name of the section, `fc-<variant id>`, or of the engine's own variant when `builtin`.
    pub name: String,
    /// The section, ready to be written into a `variants.ini`; empty when `builtin`.
    pub ini: String,
    /// The engine plays it as one of its own variants (janggi): nothing to load, only to select.
    pub builtin: bool,
    /// Lowercase letter of each kind, indexed by [`KindId`].
    pub(crate) letters: Vec<char>,
    pub(crate) promotion: Vec<PromotionStyle>,
    pub(crate) castling: Option<Castling>,
    pub(crate) width: u8,
    pub(crate) height: u8,
}

impl FsfVariant {
    /// Whether the engine has to be told that it castles as in Chess960 (`UCI_Chess960`).
    pub fn is_chess960(&self) -> bool {
        self.castling.is_some_and(|castling| castling.fischer)
    }

    /// The lowercase letter the engine uses for `kind`.
    pub fn letter(&self, kind: KindId) -> char {
        self.letters[usize::from(kind.0)]
    }

    pub fn promotion_style(&self, kind: KindId) -> PromotionStyle {
        self.promotion[usize::from(kind.0)]
    }
}

/// What a kind turns into for the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Shape {
    /// The engine's chess pawn; `double_step` is the two-square first move.
    Pawn { double_step: bool },
    /// The engine's xiangqi soldier, which also steps sideways from `rank` (1-based) on.
    Soldier { rank: u8 },
    /// Any other piece.
    Plain,
}

struct Analysis {
    moves: Moves,
    shape: Shape,
    /// The zone every move must end in.
    region: Option<usize>,
    /// The xiangqi rule that the two generals may not face each other.
    flying: bool,
}

fn is_flying_general(rule: &CompiledRule) -> bool {
    let mut vectors = rule.vectors.clone();
    vectors.sort_unstable();
    rule.kind == MoveKind::Slide
        && vectors == [(0, -1), (0, 1)]
        && rule.mode == MoveMode::Capture
        && rule.royal_only
        && rule.max == 0
        && rule.min <= 1
        && !rule.only_unmoved
        && rule.from_zone.is_none()
        && rule.to_zone.is_none()
}

fn is_double_step(rule: &CompiledRule) -> bool {
    rule.kind == MoveKind::Slide
        && rule.vectors == [(0, 1)]
        && rule.mode == MoveMode::Move
        && rule.max == 2
        && rule.min <= 1
        && rule.only_unmoved
        && !rule.royal_only
        && rule.from_zone.is_none()
        && rule.to_zone.is_none()
}

fn is_soldier_side_step(rule: &CompiledRule) -> bool {
    let mut vectors = rule.vectors.clone();
    vectors.sort_unstable();
    rule.kind == MoveKind::Leap
        && vectors == [(-1, 0), (1, 0)]
        && rule.mode == MoveMode::Both
        && !rule.lame
        && !rule.only_unmoved
        && !rule.royal_only
        && rule.from_zone.is_some()
        && rule.to_zone.is_none()
}

/// The 1-based rank `r` when `zone` is, for White, exactly the ranks from `r` to the top.
fn rank_zone(variant: &Variant, zone: usize) -> Option<u8> {
    let first =
        (0..variant.height).find(|&rank| variant.in_zone(zone, chess_core::Color::White, Square::new(0, rank)))?;
    let exact = (0..variant.height).all(|rank| {
        (0..variant.width)
            .all(|file| variant.in_zone(zone, chess_core::Color::White, Square::new(file, rank)) == (rank >= first))
    });
    exact.then_some(first + 1)
}

/// How many steps along `(df, dr)` fit on the board: a slide at least this long is unlimited.
fn longest_ride(variant: &Variant, (df, dr): Direction) -> u8 {
    let step = df.unsigned_abs().max(dr.unsigned_abs()).max(1);
    (variant.width.max(variant.height) - 1) / step
}

/// Adds the moves of `rule` to `moves`.
fn add_rule(variant: &Variant, rule: &CompiledRule, moves: &mut Moves) -> Result<(), String> {
    let modalities: &[usize] = match rule.mode {
        MoveMode::Both => &[QUIET, CAPTURE],
        MoveMode::Move => &[QUIET],
        MoveMode::Capture => &[CAPTURE],
    };
    match rule.kind {
        MoveKind::Bent => return Err("đi gấp khúc (bent)".to_string()),
        MoveKind::Teleport => return Err("dịch chuyển (teleport)".to_string()),
        MoveKind::Path => return Err("đi từng ô qua ô trống (path)".to_string()),
        MoveKind::Edge => return Err("chạy dọc mép bàn (edge)".to_string()),
        MoveKind::Swap => return Err("đổi chỗ với quân mình (swap)".to_string()),
        MoveKind::Jump => return Err("ăn kiểu cờ đam, nhảy qua quân bị ăn (jump)".to_string()),
        MoveKind::Leap | MoveKind::Slide | MoveKind::Hop => {}
    }
    for &direction in &rule.vectors {
        let (df, dr) = direction;
        let single = df.abs() <= 1 && dr.abs() <= 1;
        match rule.kind {
            MoveKind::Leap => {
                // A lame one-square leap has no path to block.
                let distance = if rule.lame && !single { -1 } else { 0 };
                // The engine blocks only the lame knight (nN), alfil (nA) and zebra (nZ); any
                // other lame atom it would quietly leave without moves.
                let shape = (
                    df.unsigned_abs().min(dr.unsigned_abs()),
                    df.unsigned_abs().max(dr.unsigned_abs()),
                );
                if distance == -1 && !matches!(shape, (1, 2) | (2, 2) | (2, 3)) {
                    return Err(format!(
                        "nhảy bị cản chân ({}, {}): Fairy-Stockfish chỉ cản chân được Mã, Tượng và Tượng janggi",
                        shape.0, shape.1
                    ));
                }
                for &m in modalities {
                    moves.steps[m].insert(direction, distance);
                }
            }
            MoveKind::Slide => {
                let longest = longest_ride(variant, direction);
                if rule.max == 1 || longest <= 1 {
                    for &m in modalities {
                        moves.steps[m].insert(direction, 0);
                    }
                    continue;
                }
                let range = if rule.max == 0 || rule.max >= longest {
                    0
                } else {
                    i32::from(rule.max)
                };
                for &m in modalities {
                    let entry = moves.slider[m].entry(direction).or_insert(range);
                    // Two rides along one direction: the longer one wins (0 is unlimited).
                    if *entry != 0 && (range == 0 || range > *entry) {
                        *entry = range;
                    }
                }
            }
            MoveKind::Hop => {
                let range = match rule.max {
                    0 => 0,
                    1 => 1,
                    other => return Err(format!("nhảy qua ngòi rồi đi tối đa {other} ô")),
                };
                for &m in modalities {
                    let entry = moves.hopper[m].entry(direction).or_insert(range);
                    // A cannon reaches every square a grasshopper does.
                    if range == 0 {
                        *entry = 0;
                    }
                }
            }
            MoveKind::Bent | MoveKind::Teleport | MoveKind::Path | MoveKind::Edge | MoveKind::Swap | MoveKind::Jump => {
                unreachable!("refused before the loop")
            }
        }
    }
    Ok(())
}

/// Combinations that Fairy-Stockfish 14 gets wrong when it adds up the moves of one piece: it
/// looks rides and hops up line by line (both directions of a rank, of a file, all diagonals at
/// once) and only then keeps the squares some part of the piece reaches on an empty board.
fn check_engine_limits(moves: &Moves) -> Result<(), String> {
    let line = |(df, dr): Direction| match (df.abs(), dr.abs()) {
        (1, 0) => Some(0),
        (0, 1) => Some(1),
        (1, 1) => Some(2),
        (1, 2) | (2, 1) => Some(3),
        _ => None,
    };
    for m in [QUIET, CAPTURE] {
        for group in 0..4 {
            let sliders: BTreeMap<Direction, i32> = moves.slider[m]
                .iter()
                .filter(|(direction, _)| line(**direction) == Some(group))
                .map(|(direction, range)| (*direction, *range))
                .collect();
            let hoppers: Vec<Direction> = moves.hopper[m]
                .keys()
                .filter(|direction| line(**direction) == Some(group))
                .copied()
                .collect();
            if !sliders.is_empty() && !hoppers.is_empty() {
                let same_lines = sliders.len() == hoppers.len() && hoppers.iter().all(|d| sliders.get(d) == Some(&0));
                if !same_lines {
                    return Err(
                        "vừa trượt vừa nhảy qua ngòi trên cùng một trục mà không giống nhau ở mọi hướng".to_string(),
                    );
                }
            }
        }
        let lame = |shape: (i8, i8)| {
            moves.steps[m]
                .iter()
                .any(|(&(df, dr), &distance)| distance == -1 && (df.abs(), dr.abs()) == shape)
        };
        let diagonal_hops = moves.hopper[m].keys().any(|&direction| line(direction) == Some(2));
        if lame((2, 2)) && diagonal_hops {
            return Err("vừa nhảy bị cản chân theo đường chéo vừa nhảy qua ngòi theo đường chéo".to_string());
        }
        let nightrides = moves.slider[m].keys().any(|&direction| line(direction) == Some(3));
        if (lame((1, 2)) || lame((2, 1))) && nightrides {
            return Err("vừa là Mã bị cản chân vừa trượt kiểu Nightrider".to_string());
        }
    }
    Ok(())
}

fn abilities(kind: &PieceKind) -> Vec<&'static str> {
    let mut found = Vec::new();
    if kind.becomes.is_some() {
        found.push("becomes");
    }
    if kind.promotes_on_capture.is_some() {
        found.push("promotes_on_capture");
    }
    if kind.only_royal_captures {
        found.push("only_royal_captures");
    }
    if kind.infects {
        found.push("infects");
    }
    if kind.moves_again {
        found.push("moves_again");
    }
    if kind.steps > 1 {
        found.push("steps");
    }
    if kind.copies.is_some() {
        found.push("copies");
    }
    // `warded` (safe from teleport captures) and `bomb_proof` (safe from bombs) are left out on
    // purpose: a variant Fairy-Stockfish can play has no teleport and no map (both are refused), so
    // there they change nothing.
    let flags = [
        (kind.immobile, "immobile"),
        (kind.spares_royal, "spares_royal"),
        (kind.respawns, "respawns"),
        (kind.revives_as.is_some(), "revives_as"),
        (kind.mirrors, "mirrors"),
        (kind.returns, "returns"),
        (kind.leaves.is_some(), "leaves"),
        (kind.leaves_tile.is_some(), "leaves_tile"),
        (kind.kills_captor, "kills_captor"),
        (kind.explodes > 0, "explodes"),
        (kind.grants.is_some(), "grants"),
        (kind.freezes, "freezes"),
        (kind.shields > 0, "shields"),
        (kind.stealth, "stealth"),
        (kind.withdraws, "withdraws"),
        (kind.pinches, "pinches"),
        (kind.paralyzes, "paralyzes"),
        (kind.guards > 0, "guards"),
        (kind.converts, "converts"),
        (kind.perishes, "perishes"),
        (kind.approaches, "approaches"),
        (kind.coordinates, "coordinates"),
        (kind.pushes, "pushes"),
        (kind.cloaks, "cloaks"),
        (kind.carries > 0, "carries"),
        (kind.flak != [0, 0], "flak"),
        (kind.airborne, "airborne"),
        (kind.hero.is_some(), "hero"),
        (kind.prey.iter().any(|&takes| !takes), "prey"),
    ];
    found.extend(flags.into_iter().filter(|(set, _)| *set).map(|(_, name)| name));
    found
}

/// Reads the rules of one kind. `royal_in_checkmate` allows the flying-general rule.
fn analyse(variant: &Variant, kind: &PieceKind, royal_in_checkmate: bool) -> Result<Analysis, String> {
    let found = abilities(kind);
    if !found.is_empty() {
        return Err(format!("có kỹ năng mà Fairy-Stockfish không có ({})", found.join(", ")));
    }
    let mut moves = Moves::default();
    let mut flying = false;
    let mut double_step = false;
    let mut side_step_zone = None;
    let mut regions = Vec::new();
    for rule in &kind.rules {
        if royal_in_checkmate && is_flying_general(rule) {
            flying = true;
            continue;
        }
        if is_double_step(rule) {
            double_step = true;
            continue;
        }
        if is_soldier_side_step(rule) {
            side_step_zone = rule.from_zone;
            regions.push(rule.to_zone);
            continue;
        }
        if rule.royal_only {
            return Err("có nước chỉ dùng để ăn quân royal".to_string());
        }
        if rule.remote.is_some() {
            return Err("có nước bắn từ chỗ đứng (remote)".to_string());
        }
        if (!rule.targets.is_empty() || !rule.blocked_by.is_empty()) && rule.shuns.is_empty() {
            return Err("có nước chỉ ăn hay chỉ bị chặn bởi một số loại quân (targets, blocked_by)".to_string());
        }
        if rule.again.is_some() {
            return Err("đi hai bước trong một lượt và ăn được cả hai lần, như Lion (again)".to_string());
        }
        if !rule.shuns.is_empty() {
            return Err("nhảy qua quân nhưng tránh một số loại quân (shuns)".to_string());
        }
        if rule.only_unmoved {
            return Err("có nước chỉ đi được khi chưa đi lần nào".to_string());
        }
        if rule.from_zone.is_some() {
            return Err("có nước chỉ đi được khi đứng trong một vùng".to_string());
        }
        if rule.min > 1 {
            return Err("có nước trượt phải đi tối thiểu nhiều ô (min)".to_string());
        }
        regions.push(rule.to_zone);
        add_rule(variant, rule, &mut moves)?;
    }
    regions.dedup();
    let region = match regions.as_slice() {
        [] => None,
        [one] => *one,
        _ => return Err("chỉ một phần nước đi bị giới hạn trong vùng".to_string()),
    };

    let pawn_moves = moves == betza::from_betza("fmWfceF") && side_step_zone.is_none();
    if double_step && !pawn_moves {
        return Err("đi 2 ô ở nước đầu mà không đi như tốt cờ vua".to_string());
    }
    // The engine's pawn is only used where it is needed (two-square step, several promotion
    // choices) or harmless (promotion on the last rank, which it must take). With optional
    // promotion, Fairy-Stockfish 14 pushes a pawn standing on the last rank off a board lower
    // than its 10 ranks; other pieces promote shogi style, which has no such problem.
    let optional = kind.promotes_in.is_some() || kind.promotes_to.is_empty();
    let needs_pawn = double_step || kind.promotes_to.len() > 1;
    let shape = if pawn_moves && (needs_pawn || !optional) {
        if double_step && !kind.en_passant {
            return Err("tốt đi 2 ô ở nước đầu mà không bị bắt qua đường".to_string());
        }
        if optional && variant.height < MAX_RANKS {
            return Err(format!(
                "tốt của Fairy-Stockfish phong cấp tùy chọn chỉ đúng trên bàn {MAX_RANKS} hàng"
            ));
        }
        Shape::Pawn { double_step }
    } else if let Some(zone) = side_step_zone {
        if moves != betza::from_betza("fW") {
            return Err("đi ngang trong một vùng mà không đi như tốt cờ tướng".to_string());
        }
        let rank =
            rank_zone(variant, zone).ok_or("tốt cờ tướng đi ngang trong vùng không phải trọn các hàng phía trên")?;
        Shape::Soldier { rank }
    } else {
        Shape::Plain
    };

    if moves.mirrored() != moves {
        return Err("cách đi không đối xứng trái-phải (Fairy-Stockfish xoay bàn 180 độ cho bên Đen)".to_string());
    }
    if moves.is_empty() && shape == Shape::Plain {
        return Err("không có nước đi nào".to_string());
    }
    check_engine_limits(&moves)?;
    Ok(Analysis {
        moves,
        shape,
        region,
        flying,
    })
}

/// One piece type declared in the section.
struct Declared {
    /// `pawn`, `king`, `customPiece3`...
    name: String,
    letter: char,
    /// Betza for custom pieces.
    betza: Option<String>,
}

fn capitalized(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
        .unwrap_or_default()
}

fn region_squares(variant: &Variant, zone: usize, color: chess_core::Color) -> String {
    let mut squares = Vec::new();
    for rank in 0..variant.height {
        for file in 0..variant.width {
            let square = Square::new(file, rank);
            if variant.in_zone(zone, color, square) {
                squares.push(square.to_string());
            }
        }
    }
    squares.join(" ")
}

/// The pieces of the engine's own janggi: our id, the engine's letter, and what the piece counts for
/// when the points decide the game.
const JANGGI: [(&str, char, u32); 7] = [
    ("palace_general", 'k', 0),
    ("palace_guard", 'a', 3),
    ("janggi_elephant", 'b', 3),
    ("horse", 'n', 5),
    ("palace_chariot", 'r', 13),
    ("palace_cannon", 'c', 7),
    ("palace_soldier", 'p', 2),
];

/// The palaces of White and Black in the engine's janggi, and the points their diagonals join.
const JANGGI_PALACES: [&str; 2] = ["d1 e1 f1 d2 e2 f2 d3 e3 f3", "d8 e8 f8 d9 e9 f9 d10 e10 f10"];
const JANGGI_LINES: &str = "d1 f1 e2 d3 f3 d8 f8 e9 d10 f10";

/// True when `variant` is janggi as the engine has it built in: these pieces on a 9x10 board with
/// its palaces, passing, bikjang, and the pieces kept deciding a game that would be drawn, Black
/// getting 1.5 on top. Passing, bikjang and that count cannot be written in a `variants.ini`, so
/// the engine plays such a variant under its own name.
fn is_janggi(variant: &Variant) -> bool {
    let kinds = variant.kinds();
    let janggi_piece = |kind: &PieceKind| JANGGI.iter().find(|(id, ..)| *id == kind.id);
    let zone = |id: &str, color: Color| {
        variant
            .zones()
            .iter()
            .position(|zone| zone.id == id)
            .map(|zone| region_squares(variant, zone, color))
    };
    let points = variant.points.as_ref().is_some_and(|points| {
        points.counts == PointsCount::Kept
            && points.second_tenths == 15
            && points.bonus == 0
            && kinds
                .iter()
                .zip(&points.values)
                .all(|(kind, value)| janggi_piece(kind).is_some_and(|(_, _, worth)| worth == value))
    });
    variant.width == 9
        && variant.height == 10
        && variant.players().len() == 2
        && variant.win == WinCondition::Checkmate
        && variant.pass
        && variant.bikjang
        && points
        && kinds.len() == JANGGI.len()
        && kinds.iter().all(|kind| janggi_piece(kind).is_some())
        && [Color::White, Color::Black]
            .into_iter()
            .zip(JANGGI_PALACES)
            .all(|(color, palace)| {
                zone("palace", color).as_deref() == Some(palace)
                    && zone("palace_lines", color).as_deref() == Some(JANGGI_LINES)
            })
}

/// The engine's own janggi for a variant that [`is_janggi`].
fn builtin_janggi(variant: &Variant) -> FsfVariant {
    let kinds = variant.kinds();
    FsfVariant {
        name: "janggi".to_string(),
        ini: String::new(),
        builtin: true,
        letters: kinds
            .iter()
            .map(|kind| {
                JANGGI
                    .iter()
                    .find(|(id, ..)| *id == kind.id)
                    .map_or('?', |(_, letter, _)| *letter)
            })
            .collect(),
        promotion: vec![PromotionStyle::None; kinds.len()],
        castling: None,
        width: variant.width,
        height: variant.height,
    }
}

/// The names the engine gives racing kings and horde, which it has built in (roadmap 45): no check
/// for anybody, a last move for Black, and a side without a king are more than its ini can say.
const RACING_KINGS: &str = "racingkings";
const HORDE: &str = "horde";

/// Which of its own variants without a king to mate on both sides the engine plays `variant` as:
/// the usual pieces on a board of chess, and exactly the rules of that game.
fn builtin_race_or_horde(variant: &Variant) -> Option<&'static str> {
    let ids: std::collections::BTreeSet<&str> = variant.kinds().iter().map(|kind| kind.id.as_str()).collect();
    let made_of = |list: &[&str]| ids == list.iter().copied().collect();
    let zone = |id: &str| variant.zones().iter().position(|zone| zone.id == id);
    let chess = variant.width == 8
        && variant.height == 8
        && variant.players().len() == 2
        && variant.win == WinCondition::Checkmate
        && !variant.stalemate_loses
        && !variant.stalemate_wins
        && variant.drops.is_none()
        && variant.checks_to_win == 0;
    if !chess {
        return None;
    }
    let race = variant.no_checks
        && variant.kingless.is_none()
        && made_of(&["knight", "bishop", "rook", "queen", "king"])
        && variant.goal().is_some_and(|goal| {
            goal.reply
                && variant
                    .kinds()
                    .iter()
                    .zip(&goal.kinds)
                    .all(|(kind, counts)| kind.royal == *counts)
                && [Color::White, Color::Black]
                    .into_iter()
                    .all(|color| region_squares(variant, goal.zone, color) == "a8 b8 c8 d8 e8 f8 g8 h8")
        });
    let horde = variant.kingless == Some(Color::White)
        && !variant.no_checks
        && variant.goal().is_none()
        && made_of(&["pawn", "horde_pawn", "knight", "bishop", "rook", "queen", "king"])
        && zone("camp").is_some_and(|zone| {
            region_squares(variant, zone, Color::White) == "a1 b1 c1 d1 e1 f1 g1 h1 a2 b2 c2 d2 e2 f2 g2 h2"
        })
        && zone("second").is_some_and(|zone| region_squares(variant, zone, Color::White) == "a2 b2 c2 d2 e2 f2 g2 h2");
    if race {
        Some(RACING_KINGS)
    } else if horde {
        Some(HORDE)
    } else {
        None
    }
}

/// Whether `variant` is two tables of chess where a capture goes to the partner: the engine then plays
/// the table of the side to move (roadmap 48). It goes by check and mate where the core takes the king,
/// which is the same game but for the last move; the bot sees to that one ([`crate::Session::choose`]).
fn is_bughouse(variant: &Variant) -> bool {
    let known = ["pawn", "knight", "bishop", "rook", "queen", "king"];
    // Nothing but the gap between the boards.
    let width = usize::from(variant.width);
    let start = variant.initial_board();
    let mut tiles = start.tiles().iter().enumerate();
    let plain = tiles
        .all(|(index, tile)| *tile == 0 || variant.is_hole(Square::new((index % width) as u8, (index / width) as u8)));
    variant.teams
        && variant.win == WinCondition::CaptureRoyal
        && variant.on_its_table(Square::new(0, 0)).1 == 8
        && variant.height == 8
        && plain
        && variant.portals().is_empty()
        && !variant.map_may_change()
        && variant.kinds().iter().all(|kind| known.contains(&kind.id.as_str()))
        && variant.kind_by_id("king").is_some()
        && variant.drops.as_ref().is_some_and(|drops| {
            let pawn = variant.kind_by_id("pawn").map(|kind| usize::from(kind.0));
            let nowhere = |list: &[bool]| !list.contains(&true);
            nowhere(&drops.one_per_file)
                && nowhere(&drops.no_mate)
                && drops
                    .not_first_rank
                    .iter()
                    .enumerate()
                    .all(|(kind, kept_off)| *kept_off == (Some(kind) == pawn))
        })
}

/// The engine's own `name`, a game of chess pieces, for a variant [`builtin_race_or_horde`] or
/// [`is_bughouse`] knows.
fn builtin_chess(variant: &Variant, name: &str) -> FsfVariant {
    let kinds = variant.kinds();
    let king = variant.kind_by_id("king");
    let castling = king.zip(variant.kind_by_id("rook")).filter(|_| name != RACING_KINGS);
    FsfVariant {
        name: name.to_string(),
        ini: String::new(),
        builtin: true,
        letters: kinds
            .iter()
            .map(|kind| match kind.id.as_str() {
                "knight" => 'n',
                "bishop" => 'b',
                "rook" => 'r',
                "queen" => 'q',
                "king" => 'k',
                _ => 'p',
            })
            .collect(),
        promotion: kinds
            .iter()
            .map(|kind| {
                if kind.promotes_to.is_empty() {
                    PromotionStyle::None
                } else {
                    PromotionStyle::Pawn
                }
            })
            .collect(),
        castling: castling.map(|(king, partner)| Castling {
            king,
            partner,
            rank: 0,
            king_file: 4,
            fischer: false,
        }),
        width: variant.on_its_table(Square::new(0, 0)).1,
        height: variant.height,
    }
}

/// The limits of makruk by the moves of the strongest piece, as Fairy-Stockfish has them.
const MAKRUK_COUNTING: [(&str, [u8; 2]); 3] = [("R", [16, 8]), ("FfW", [44, 22]), ("N", [64, 32])];

/// True when the counting rule is exactly the one the engine calls `makruk`.
fn is_makruk_counting(variant: &Variant, counting: &CountingRules) -> bool {
    let named = counting.limits.iter().flatten().count();
    counting.board == 64
        && named == MAKRUK_COUNTING.len()
        && MAKRUK_COUNTING.iter().all(|(betza, limits)| {
            variant.kinds().iter().zip(&counting.limits).any(|(kind, known)| {
                *known == Some(*limits)
                    && analyse(variant, kind, false).is_ok_and(|analysis| analysis.moves == betza::from_betza(betza))
            })
        })
}

/// The lines for `[drops]`, or why these drop rules cannot be written.
fn drop_lines(
    variant: &Variant,
    drops: &DropRules,
    analyses: &[Analysis],
    names: &[(&str, char)],
    promotion_rank: Option<u8>,
) -> Result<Vec<String>, Vec<String>> {
    let mut reasons = Vec::new();
    let kinds = variant.kinds();
    let listed = |list: &[bool]| -> Vec<usize> { (0..kinds.len()).filter(|&index| list[index]).collect() };
    let mut lines = vec![
        "pieceDrops = true".to_string(),
        "capturesToHand = true".to_string(),
        // No drop, and no unpromoted move, to a square the piece could never leave.
        "immobilityIllegal = true".to_string(),
    ];
    let pawn = names.iter().position(|(name, _)| *name == "pawn");
    let first_rank = listed(&drops.not_first_rank);
    for &index in &first_rank {
        if Some(index) != pawn {
            reasons.push(format!(
                "Quân {}: chỉ tốt cờ vua của Fairy-Stockfish bị cấm thả ở hàng 1.",
                kinds[index].id
            ));
        }
    }
    if pawn.is_some() {
        lines.push(format!("firstRankPawnDrops = {}", first_rank.is_empty()));
        if promotion_rank != Some(variant.height) {
            reasons.push("Thả tốt cờ vua khi vùng phong cấp không phải đúng hàng cuối.".to_string());
        }
    }
    match listed(&drops.one_per_file).as_slice() {
        [] => {}
        [one] => lines.push(format!("dropNoDoubled = {}", names[*one].1)),
        _ => reasons.push("Nhiều loại quân bị cấm thả hai quân trên một cột (one_per_file).".to_string()),
    }
    let no_mate = listed(&drops.no_mate);
    for &index in &no_mate {
        if names[index].0 != "shogiPawn" {
            reasons.push(format!(
                "Quân {}: Fairy-Stockfish chỉ cấm chiếu hết bằng cách thả tốt shogi (no_mate).",
                kinds[index].id
            ));
        }
    }
    if !no_mate.is_empty() {
        lines.push("shogiPawnDropMateIllegal = true".to_string());
    }
    if let Some(index) = analyses.iter().position(|analysis| analysis.region.is_some()) {
        reasons.push(format!(
            "Quân {}: vừa bị giới hạn trong một vùng vừa thả được.",
            kinds[index].id
        ));
    }
    if reasons.is_empty() { Ok(lines) } else { Err(reasons) }
}

/// Translates `variant`, or lists every reason it cannot be translated. Xiangqi is played as the
/// engine's own `xiangqi`, which has a network to judge positions with.
pub fn fsf_variant(variant: &Variant) -> Result<FsfVariant, Vec<String>> {
    let written = fsf_section(variant)?;
    if written_as_xiangqi(variant, &written) {
        return Ok(builtin_xiangqi(variant));
    }
    Ok(written)
}

/// Whether `variant` has the rules of xiangqi: these pieces, the palaces, the river and the way of
/// winning. The pieces may start anywhere (a handicap, a position), and a kind none of them has
/// may be missing.
pub fn is_xiangqi(variant: &Variant) -> bool {
    fsf_variant(variant).is_ok_and(|fsf| fsf.builtin && fsf.name == XIANGQI_NAME)
}

/// The pieces of chess: our id, and the words in [`CHESS_RULES`] that speak of the piece alone.
const CHESS: [(&str, &[&str]); 6] = [
    ("pawn", &["pawn", "promotionRank", "promotionPieceTypes"]),
    ("knight", &["knight"]),
    ("bishop", &["bishop"]),
    ("rook", &["rook"]),
    ("queen", &["queen"]),
    ("king", &[]),
];

/// The rules of chess as [`section`] writes them, without the name, the start position and what
/// depends on it: the castling and the rank of the pawn's first step, which [`is_chess`] leaves to
/// whoever writes the position.
const CHESS_RULES: &str = "\
maxFile = 8
maxRank = 8
pawn = p
knight = n
bishop = b
rook = r
queen = q
king = k
doubleStep = true
promotionRank = 8
promotionPieceTypes = qrbn
mandatoryPawnPromotion = true
nMoveRule = 50
nFoldRule = 3
stalemateValue = draw
";

/// Whether `variant` has the rules of chess, the game engines of chess play: these pieces on eight
/// by eight squares, check and mate, a draw by stalemate, by fifty moves and by three repetitions.
/// With [`Variant::fischer_castling`] it is Chess960. The pieces may start anywhere, and a kind none
/// of them has may be missing. Which castling there is, and which pawn may step twice, depends on
/// what has moved: whoever writes a position for an engine of chess looks at that.
pub fn is_chess(variant: &Variant) -> bool {
    let kinds = variant.kinds();
    let known = |kind: &PieceKind| CHESS.iter().any(|(id, _)| *id == kind.id);
    if variant.width != 8 || variant.height != 8 || !kinds.iter().all(known) {
        return false;
    }
    let Ok(written) = section(variant, false) else {
        return false;
    };
    if written.builtin {
        return false;
    }
    let has = |id: &str| kinds.iter().any(|kind| kind.id == id);
    let missing = |word: &str| CHESS.iter().any(|(id, words)| words.contains(&word) && !has(id));
    let placed = |word: &str| word.starts_with("castling") || word.starts_with("doubleStepRank");
    let mut expected = rules(CHESS_RULES);
    expected.retain(|word, _| !missing(word));
    // Without pawns nothing steps twice, and they promote to the kinds there are.
    if !has("pawn") {
        expected.insert("doubleStep", "false");
        expected.insert("mandatoryPawnPromotion", "false");
    }
    let targets: String = [("queen", 'q'), ("rook", 'r'), ("bishop", 'b'), ("knight", 'n')]
        .iter()
        .filter(|(id, _)| has(id))
        .map(|(_, letter)| *letter)
        .collect();
    if let Some(types) = expected.get_mut("promotionPieceTypes") {
        *types = &targets;
    }
    let mut found = rules(&written.ini);
    found.retain(|word, _| !placed(word));
    found == expected
}

/// The name the engine gives xiangqi.
const XIANGQI_NAME: &str = "xiangqi";

/// The pieces of the engine's own xiangqi: our id, the engine's letter, and the words in
/// [`XIANGQI_RULES`] that speak of the piece.
const XIANGQI: [(&str, char, &[&str]); 7] = [
    ("general", 'k', &[]),
    (
        "advisor",
        'a',
        &["fers", "mobilityRegionWhiteFers", "mobilityRegionBlackFers"],
    ),
    (
        "elephant",
        'b',
        &["elephant", "mobilityRegionWhiteElephant", "mobilityRegionBlackElephant"],
    ),
    ("horse", 'n', &["horse"]),
    ("chariot", 'r', &["rook"]),
    ("cannon", 'c', &["cannon"]),
    ("soldier", 'p', &["soldier", "soldierPromotionRank"]),
];

/// The rules of xiangqi as [`fsf_section`] writes them, without the name and the start position. The
/// translation leaves nothing out and refuses what it cannot say, so a variant that comes out the
/// same has the same pieces, palaces, river and way of winning. They are the rules of the engine's
/// own `xiangqi`: the tests compare the moves of the two.
const XIANGQI_RULES: &str = "\
maxFile = 9
maxRank = 10
king = g:W
fers = a
elephant = e
horse = h
rook = r
cannon = c
soldier = s
mobilityRegionWhiteKing = d1 e1 f1 d2 e2 f2 d3 e3 f3
mobilityRegionBlackKing = d8 e8 f8 d9 e9 f9 d10 e10 f10
mobilityRegionWhiteFers = d1 e1 f1 d2 e2 f2 d3 e3 f3
mobilityRegionBlackFers = d8 e8 f8 d9 e9 f9 d10 e10 f10
mobilityRegionWhiteElephant = a1 b1 c1 d1 e1 f1 g1 h1 i1 a2 b2 c2 d2 e2 f2 g2 h2 i2 a3 b3 c3 d3 e3 f3 g3 h3 i3 a4 b4 c4 d4 e4 f4 g4 h4 i4 a5 b5 c5 d5 e5 f5 g5 h5 i5
mobilityRegionBlackElephant = a6 b6 c6 d6 e6 f6 g6 h6 i6 a7 b7 c7 d7 e7 f7 g7 h7 i7 a8 b8 c8 d8 e8 f8 g8 h8 i8 a9 b9 c9 d9 e9 f9 g9 h9 i9 a10 b10 c10 d10 e10 f10 g10 h10 i10
flyingGeneral = true
soldierPromotionRank = 6
doubleStep = false
mandatoryPawnPromotion = false
castling = false
nMoveRule = 50
nFoldRule = 3
perpetualCheckIllegal = true
stalemateValue = loss
";

/// The rules of a section by name, without its name and its start position.
fn rules(ini: &str) -> BTreeMap<&str, &str> {
    ini.lines()
        .filter(|line| !line.starts_with('['))
        .map(|line| line.split_once(" = ").unwrap_or((line, "")))
        .filter(|(word, _)| *word != "startFen")
        .collect()
}

/// Whether `written`, the translation of `variant`, says what [`XIANGQI_RULES`] say.
fn written_as_xiangqi(variant: &Variant, written: &FsfVariant) -> bool {
    let kinds = variant.kinds();
    let known = |kind: &PieceKind| XIANGQI.iter().any(|(id, ..)| *id == kind.id);
    if written.builtin || variant.width != 9 || variant.height != 10 || !kinds.iter().all(known) {
        return false;
    }
    // A game that starts from a position has the kinds of piece that stand there and no others.
    let missing = |word: &str| {
        XIANGQI
            .iter()
            .any(|(id, _, words)| words.contains(&word) && !kinds.iter().any(|kind| kind.id == *id))
    };
    let mut expected = rules(XIANGQI_RULES);
    expected.retain(|word, _| !missing(word));
    rules(&written.ini) == expected
}

/// The engine's own xiangqi for a variant [`written_as_xiangqi`].
fn builtin_xiangqi(variant: &Variant) -> FsfVariant {
    let kinds = variant.kinds();
    FsfVariant {
        name: XIANGQI_NAME.to_string(),
        ini: String::new(),
        builtin: true,
        letters: kinds
            .iter()
            .map(|kind| {
                XIANGQI
                    .iter()
                    .find(|(id, ..)| *id == kind.id)
                    .map_or('?', |(_, letter, _)| *letter)
            })
            .collect(),
        promotion: vec![PromotionStyle::None; kinds.len()],
        castling: None,
        width: variant.width,
        height: variant.height,
    }
}

/// Writes `variant` as a section of the engine's `variants.ini`, or names one of its own variants
/// that no section can say. [`fsf_variant`] is what the engine is given: there xiangqi is its own too.
pub fn fsf_section(variant: &Variant) -> Result<FsfVariant, Vec<String>> {
    section(variant, true)
}

/// [`fsf_section`]. Not `placed`: where the pieces start is left out of it, so the castling and the
/// pawn's first step are written for a start the engine can say, or not at all, and nothing is
/// refused for them. What comes of that is only good for comparing rules ([`is_chess`]).
fn section(variant: &Variant, placed: bool) -> Result<FsfVariant, Vec<String>> {
    let mut reasons = Vec::new();
    // Passing, bikjang, the lineups and the count of the pieces kept are the engine's own janggi.
    let janggi = is_janggi(variant);
    // So are the four players, the two boards and the hands filled by a partner in bughouse: the engine
    // plays one of the two boards.
    let bughouse = is_bughouse(variant);
    if variant.players().len() > 2 && !bughouse {
        reasons.push(format!(
            "Có {} người chơi: Fairy-Stockfish chỉ chơi cờ hai người.",
            variant.players().len()
        ));
    }
    match variant.geometry() {
        chess_core::Geometry::Square => {}
        chess_core::Geometry::Hex => {
            reasons.push("Bàn lục giác: Fairy-Stockfish chỉ chơi trên bàn ô vuông.".to_string());
        }
        chess_core::Geometry::Kingdoms => {
            reasons.push("Bàn Tam Quốc: Fairy-Stockfish chỉ chơi trên bàn ô vuông liền một mảnh.".to_string());
        }
        chess_core::Geometry::Round => {
            reasons.push("Bàn tròn: Fairy-Stockfish chỉ chơi trên bàn ô vuông.".to_string());
        }
    }
    if variant.annex {
        reasons.push("Có luật thu phục quân (người ăn tướng nhận quân của nước bị hạ).".to_string());
    }
    if variant.fog {
        reasons.push("Có sương mù: Fairy-Stockfish chỉ chơi khi thấy cả bàn.".to_string());
    }
    if variant.ambush.is_some() {
        reasons.push("Có mai phục.".to_string());
    }
    if variant.facedown {
        reasons.push("Có quân úp: Fairy-Stockfish không có quân mà không ai biết là quân gì.".to_string());
    }
    if variant.has_map() && !bughouse {
        reasons.push("Có bản đồ (ô địa hình, cổng hoặc địa hình đổi trong ván).".to_string());
    }
    if let Some(goal) = variant.goal() {
        if goal.kinds.iter().filter(|counts| **counts).count() != 1 {
            reasons.push("Nhiều loại quân được tính khi tới đích ([goal]); Fairy-Stockfish chỉ nhận một.".to_string());
        } else if variant.win != WinCondition::Checkmate {
            reasons.push("Luật tới đích ([goal]) chỉ dịch được khi thắng bằng chiếu hết.".to_string());
        }
    }
    if variant.win == WinCondition::CaptureAll {
        reasons.push("Thắng bằng cách ăn hết quân, không có quân royal (capture_all).".to_string());
    }
    if variant.benedict {
        reasons.push("Không ăn quân, tấn công quân nào thì quân đó đổi phe (benedict).".to_string());
    }
    if variant.max_capture {
        reasons.push("Bắt buộc ăn chuỗi nhiều quân nhất (max_capture).".to_string());
    }
    if variant.drops.is_some() && variant.win != WinCondition::Checkmate && !bughouse {
        reasons.push("Thả quân ([drops]) chỉ dịch được khi thắng bằng chiếu hết.".to_string());
    }
    if let Some(counting) = &variant.counting
        && !is_makruk_counting(variant, counting)
    {
        reasons.push("Bảng đếm nước ([counting]) khác bảng của makruk mà Fairy-Stockfish có sẵn.".to_string());
    }
    if variant.atomic > 0 {
        reasons.push("Ăn quân gây nổ (atomic).".to_string());
    }
    // The engine's `mustCapture` is the same rule (any capture will do), tried on losing chess only.
    if variant.forced_capture && variant.win != WinCondition::LoseAll {
        reasons.push("Bắt buộc ăn (forced_capture) mà không phải cờ ăn hết để thắng (lose_all).".to_string());
    }
    if variant.chain_captures {
        reasons.push("Ăn liên tiếp nhiều quân trong một lượt (chain_captures).".to_string());
    }
    // The engine counts the same kinds for both sides, and here only beside the royal piece's own
    // extinction.
    let start_kinds = |color| {
        variant
            .start_kinds(color)
            .iter()
            .map(|kind| kind.0)
            .collect::<std::collections::BTreeSet<_>>()
    };
    if variant.extinction
        && (variant.win != WinCondition::CaptureRoyal || start_kinds(Color::White) != start_kinds(Color::Black))
    {
        reasons.push(
            "Luật tuyệt chủng (mất hết quân một loại là thua) chỉ dịch được khi thắng bằng ăn quân royal và hai bên có cùng các loại quân lúc đầu."
                .to_string(),
        );
    }
    if variant.has_combined_arms() {
        let units: Vec<&str> = variant
            .kinds()
            .iter()
            .filter(|kind| {
                let special = |rule: &CompiledRule| {
                    rule.remote.is_some() || !rule.targets.is_empty() || !rule.blocked_by.is_empty()
                };
                kind.carries > 0
                    || kind.flak != [0, 0]
                    || kind.airborne
                    || kind.hero.is_some()
                    || kind.rules.iter().any(special)
            })
            .map(|kind| kind.id.as_str())
            .collect();
        reasons.push(format!(
            "Quân chở nhau, bắn từ chỗ đứng, bắn rơi máy bay hay thành anh hùng như trong Cờ Tư Lệnh ({}).",
            units.join(", ")
        ));
    }
    if !variant.losses().is_empty() {
        reasons.push("Mất hết một nhóm quân là thua ([[losses]]).".to_string());
    }
    if variant.points.is_some() && !janggi {
        reasons.push(
            "Ván hòa hay hết lượt thì bên nhiều điểm hơn thắng ([points]): Fairy-Stockfish chỉ tính điểm như vậy trong janggi của nó."
                .to_string(),
        );
    }
    // The lineups only choose the start position, which the FEN of every later one describes.
    if !variant.lineups().is_empty() && !janggi {
        reasons.push("Mỗi bên chọn cách xếp quân trước ván ([[lineups]]): chỉ dịch được trong janggi.".to_string());
    }
    if variant.pass && !janggi {
        reasons.push("Được bỏ lượt (pass): Fairy-Stockfish chỉ cho bỏ lượt trong janggi của nó.".to_string());
    }
    if variant.bikjang && !janggi {
        reasons.push(
            "Hai quân royal đối mặt thì phải tránh, hoặc bỏ lượt để kết thúc ván (bikjang): Fairy-Stockfish chỉ có luật này trong janggi của nó."
                .to_string(),
        );
    }
    if variant.bare_king {
        reasons.push(
            "Chỉ còn Vua là thua (bare_king): Fairy-Stockfish không có luật cho đối thủ một nước cuối để gỡ hòa như ở đây."
                .to_string(),
        );
    }
    if variant.lifted_kinds().next().is_some() {
        reasons.push("Hai Tốt chặn đầu nhau thì đối thủ được nhấc khỏi bàn (blocked_pair).".to_string());
    }
    if variant.trade.is_some() {
        reasons.push("Có quân không được đổi lấy nhau ([trade]).".to_string());
    }
    if variant.promotes_on_entry {
        reasons.push("Chỉ phong cấp khi đi vào vùng phong cấp hoặc ăn quân ở đó ([promotions] on_entry).".to_string());
    }
    if let Some(kind) = variant.kinds().iter().find(|kind| !kind.symbol.is_ascii()) {
        reasons.push(format!(
            "Quân {} có ký hiệu '{}': Fairy-Stockfish chỉ nhận chữ cái không dấu.",
            kind.id, kind.symbol
        ));
    }
    if variant.moves_per_turn > 1 {
        reasons.push(format!("Mỗi lượt đi {} nước.", variant.moves_per_turn));
    }
    if variant.rifle {
        reasons.push("Ăn quân mà không di chuyển (rifle).".to_string());
    }
    if variant.andernach {
        reasons.push("Quân ăn quân thì đổi phe (andernach).".to_string());
    }
    if variant.circe {
        reasons.push("Quân bị ăn sống lại ở ô xuất phát (circe).".to_string());
    }
    if let Some([white, black]) = variant.moves_by_side {
        reasons.push(format!(
            "Trắng đi {white} nước, Đen đi {black} nước mỗi lượt (moves_by_side)."
        ));
    }
    if variant.progressive > 1 {
        reasons.push("Mỗi lượt đi nhiều hơn lượt trước một nước (progressive).".to_string());
    }
    if variant.checks_to_win > 9 {
        reasons.push(format!(
            "Thắng khi chiếu đủ {} lần (checks_to_win); FEN của Fairy-Stockfish chỉ ghi được một chữ số.",
            variant.checks_to_win
        ));
    } else if variant.checks_to_win > 0 && variant.win != WinCondition::Checkmate {
        reasons.push("Thắng khi chiếu đủ số lần (checks_to_win) chỉ dịch được cùng luật chiếu hết.".to_string());
    }
    let race_or_horde = builtin_race_or_horde(variant);
    if variant.duck.is_some() {
        reasons.push("Sau mỗi nước phải dời con vịt (duck).".to_string());
    }
    if variant.has_items() {
        reasons.push("Mỗi bên mang vật phẩm dùng thay cho một nước đi (items).".to_string());
    }
    if variant.teams && !bughouse {
        reasons.push("Hai đội chơi trên hai bàn (tables), quân ăn được vào tay đồng đội.".to_string());
    }
    // Its fifty-move rule is one of the lines below.
    if variant.info().quiet_limit.is_some() {
        reasons.push(format!(
            "Hòa sau {} nước liền không ăn quân (quiet_limit), không phải 100.",
            variant.quiet_limit
        ));
    }
    if race_or_horde.is_none() {
        if variant.no_checks {
            reasons.push(
                "Không được chiếu Vua đối thủ (no_checks): chỉ có trong đua Vua của Fairy-Stockfish.".to_string(),
            );
        }
        if variant.kingless.is_some() {
            reasons
                .push("Một bên không có quân royal (kingless): chỉ có trong bầy Tốt của Fairy-Stockfish.".to_string());
        }
        if variant.goal().is_some_and(|goal| goal.reply) {
            reasons.push("Trắng tới đích thì Đen còn một lượt ([goal] reply).".to_string());
        }
    }
    if variant.stalemate_wins && variant.duck.is_none() {
        reasons.push("Bên tới lượt mà hết nước đi thì thắng (stalemate_wins).".to_string());
    }
    if race_or_horde.is_none() {
        for kind in variant.kinds().iter().filter(|kind| kind.en_passant_from.is_some()) {
            reasons.push(format!(
                "Quân {}: chỉ bị bắt qua đường khi đi từ một vùng (en_passant_from).",
                kind.id
            ));
        }
    }
    if (variant.width > MAX_FILES || variant.height > MAX_RANKS) && !bughouse {
        reasons.push(format!(
            "Bàn {}x{} lớn hơn giới hạn {MAX_FILES}x{MAX_RANKS} của Fairy-Stockfish.",
            variant.width, variant.height
        ));
    }
    if !reasons.is_empty() {
        return Err(reasons);
    }
    if janggi {
        return Ok(builtin_janggi(variant));
    }
    if let Some(name) = race_or_horde {
        return Ok(builtin_chess(variant, name));
    }
    if bughouse {
        // Not its own `bughouse`: there both sides give check with pieces they may yet be sent, as the
        // two boards of real bughouse do not wait for each other. Here the players take turns.
        let name = format!("fc-{}", variant.id);
        return Ok(FsfVariant {
            ini: format!("[{name}:crazyhouse]\ncapturesToHand = false\n"),
            builtin: false,
            ..builtin_chess(variant, &name)
        });
    }

    let kinds = variant.kinds();
    let checkmate = variant.win == WinCondition::Checkmate;
    let royals: Vec<usize> = (0..kinds.len()).filter(|&index| kinds[index].royal).collect();
    // Losing chess has no royal piece at all.
    if royals.len() != 1 && variant.win != WinCondition::LoseAll {
        reasons.push(format!(
            "Có {} loại quân royal; Fairy-Stockfish cần đúng một.",
            royals.len()
        ));
    }
    let royal = royals.first().copied();
    let board = variant.initial_board();
    let count = |kind: usize, color: chess_core::Color| {
        board
            .pieces()
            .filter(|(_, piece)| usize::from(piece.kind.0) == kind && piece.color == color)
            .count()
    };
    if checkmate && let Some(royal) = royal {
        for color in [chess_core::Color::White, chess_core::Color::Black] {
            if count(royal, color) != 1 {
                reasons.push("Luật chiếu hết cần đúng một quân royal mỗi bên.".to_string());
                break;
            }
        }
    }

    // Read every kind.
    let mut analyses = Vec::new();
    for (index, kind) in kinds.iter().enumerate() {
        match analyse(variant, kind, checkmate && Some(index) == royal) {
            Ok(analysis) => analyses.push(analysis),
            Err(reason) => reasons.push(format!("Quân {}: {reason}.", kind.id)),
        }
    }
    if !reasons.is_empty() {
        return Err(reasons);
    }

    // Give every kind a piece type of the engine.
    let mut declared: Vec<Declared> = Vec::new();
    let mut kind_type: Vec<usize> = Vec::new();
    let mut letters: Vec<char> = Vec::new();
    let mut custom = 0;
    let mut pawn_taken = false;
    let mut soldier_rank = None;
    let mut next_custom = |betza: String, letter: char, declared: &mut Vec<Declared>| {
        custom += 1;
        declared.push(Declared {
            name: format!("customPiece{custom}"),
            letter,
            betza: Some(betza),
        });
    };
    for (index, (kind, analysis)) in kinds.iter().zip(&analyses).enumerate() {
        let letter = kind.symbol.to_ascii_lowercase();
        letters.push(letter);
        kind_type.push(declared.len());
        let built_in = |declared: &Vec<Declared>| {
            BUILT_IN
                .iter()
                .find(|(name, betza)| {
                    betza::from_betza(betza) == analysis.moves && !declared.iter().any(|d| d.name == *name)
                })
                .map(|(name, _)| name.to_string())
        };
        let name = if checkmate && Some(index) == royal {
            Some("king".to_string())
        } else {
            match analysis.shape {
                Shape::Pawn { .. } if !pawn_taken => {
                    pawn_taken = true;
                    Some("pawn".to_string())
                }
                Shape::Pawn { double_step: true } => {
                    reasons.push(format!("Quân {}: chỉ một loại tốt được đi 2 ô ở nước đầu.", kind.id));
                    continue;
                }
                Shape::Soldier { rank } if soldier_rank.is_none() => {
                    soldier_rank = Some(rank);
                    Some("soldier".to_string())
                }
                Shape::Soldier { .. } => {
                    reasons.push(format!("Quân {}: chỉ một loại tốt cờ tướng.", kind.id));
                    continue;
                }
                _ => built_in(&declared),
            }
        };
        match name {
            Some(name) => declared.push(Declared {
                name,
                letter,
                betza: None,
            }),
            None => match betza::to_betza(&analysis.moves) {
                Ok(betza) => next_custom(betza, letter, &mut declared),
                Err(reason) => reasons.push(format!("Quân {}: {reason}.", kind.id)),
            },
        }
    }

    // The king moves as its own Betza says (`king = k:W`).
    if checkmate && let Some(royal) = royal {
        let moves = &analyses[royal].moves;
        if *moves != betza::from_betza("K") {
            match betza::to_betza(moves) {
                Ok(betza) => {
                    if let Some(king) = declared.iter_mut().find(|d| d.name == "king") {
                        king.betza = Some(betza);
                    }
                }
                Err(reason) => reasons.push(format!("Quân {}: {reason}.", kinds[royal].id)),
            }
        }
    }
    if custom > CUSTOM_PIECES {
        reasons.push(format!(
            "Cần {custom} quân tự định nghĩa, Fairy-Stockfish chỉ có {CUSTOM_PIECES}."
        ));
    }

    // Promotions share one zone in the engine.
    let mut promotion = vec![PromotionStyle::None; kinds.len()];
    let mut promotion_rank: Option<u8> = None;
    let mut pawn_mandatory = None;
    let mut piece_mandatory = None;
    let mut pawn_targets = String::new();
    let mut promoted_types = Vec::new();
    let mut agree = |rank: u8, reasons: &mut Vec<String>| {
        if promotion_rank.is_some_and(|known| known != rank) {
            reasons.push("Các quân phong cấp ở những vùng khác nhau.".to_string());
        }
        promotion_rank = Some(rank);
    };
    for (index, kind) in kinds.iter().enumerate() {
        if kind.promotes_to.is_empty() {
            continue;
        }
        let zone = match kind.promotes_in {
            None => Some((variant.height, true)),
            Some(zone) => rank_zone(variant, zone).map(|rank| (rank, false)),
        };
        let Some((rank, mandatory)) = zone else {
            reasons.push(format!(
                "Quân {}: vùng phong cấp không phải trọn các hàng phía trên.",
                kind.id
            ));
            continue;
        };
        if kind.royal {
            reasons.push(format!("Quân {}: quân royal phong cấp.", kind.id));
            continue;
        }
        match (
            &analyses[index].shape,
            declared.get(kind_type[index]).map(|d| d.name.as_str()),
        ) {
            (Shape::Pawn { .. }, Some("pawn")) => {
                promotion[index] = PromotionStyle::Pawn;
                pawn_targets = kind
                    .promotes_to
                    .iter()
                    .map(|&target| letters[usize::from(target.0)])
                    .collect();
                pawn_mandatory = Some(mandatory);
                agree(rank, &mut reasons);
            }
            (Shape::Soldier { .. }, _) => {
                reasons.push(format!("Quân {}: tốt cờ tướng phong cấp.", kind.id));
            }
            _ if kind.promotes_to.len() == 1 => {
                if piece_mandatory.is_some_and(|known| known != mandatory) {
                    reasons.push("Quân phong cấp bắt buộc lẫn với quân phong cấp tùy chọn.".to_string());
                }
                piece_mandatory = Some(mandatory);
                promotion[index] = PromotionStyle::Shogi;
                promoted_types.push(format!(
                    "{}:{}",
                    letters[index],
                    letters[usize::from(kind.promotes_to[0].0)]
                ));
                agree(rank, &mut reasons);
            }
            _ => reasons.push(format!(
                "Quân {}: phong thành nhiều loại quân mà không phải tốt.",
                kind.id
            )),
        }
    }

    // Castling: one castling kind with one partner kind.
    let castlers: Vec<usize> = (0..kinds.len()).filter(|&index| kinds[index].castling).collect();
    let partners: Vec<usize> = (0..kinds.len()).filter(|&index| kinds[index].castle_partner).collect();
    let mut castling = None;
    match (castlers.as_slice(), partners.as_slice()) {
        ([], _) | (_, []) => {}
        ([king], [partner]) => {
            let places: Vec<Square> = board
                .pieces()
                .filter(|(_, piece)| usize::from(piece.kind.0) == *king)
                .map(|(square, _)| square)
                .collect();
            let white: Vec<&Square> = places
                .iter()
                .filter(|square| board.get(**square).is_some_and(|p| p.color == chess_core::Color::White))
                .collect();
            let black: Vec<&Square> = places
                .iter()
                .filter(|square| board.get(**square).is_some_and(|p| p.color == chess_core::Color::Black))
                .collect();
            match (white.as_slice(), black.as_slice()) {
                ([w], [b])
                    if w.file == b.file
                        && b.rank == variant.height - 1 - w.rank
                        && (variant.fischer_castling || (w.file >= 2 && w.file + 2 < variant.width)) =>
                {
                    castling = Some(Castling {
                        king: KindId(*king as u16),
                        partner: KindId(*partner as u16),
                        rank: w.rank,
                        king_file: w.file,
                        fischer: variant.fischer_castling,
                    });
                }
                _ if !placed => {}
                _ => reasons
                    .push("Quân nhập thành không đứng ở cùng cột, đối xứng hai bên, đủ chỗ để đi 2 ô.".to_string()),
            }
        }
        _ => reasons.push("Có nhiều loại quân nhập thành hoặc nhiều loại quân đi cùng khi nhập thành.".to_string()),
    }

    // En passant squares have to fit in one digit.
    if let Some(index) = analyses
        .iter()
        .position(|a| a.shape == Shape::Pawn { double_step: true })
    {
        let ranks: Vec<u8> = board
            .pieces()
            .filter(|(_, piece)| usize::from(piece.kind.0) == index)
            // Only two-player variants get this far: every other colour is Black.
            .map(|(square, piece)| match piece.color {
                chess_core::Color::White => square.rank,
                _ => variant.height - 1 - square.rank,
            })
            .collect();
        match ranks.first() {
            Some(&first) if ranks.iter().all(|&rank| rank == first) => {
                if first + 2 > 9 || variant.height - first - 1 > 9 {
                    reasons.push(
                        "Ô bắt tốt qua đường ở hàng 10 trở lên, FEN của Fairy-Stockfish không ghi được.".to_string(),
                    );
                }
            }
            Some(_) if !placed => {}
            Some(_) => reasons.push("Tốt đi 2 ô xuất phát ở nhiều hàng khác nhau.".to_string()),
            None => {}
        }
    }

    let drop_lines = match &variant.drops {
        Some(drops) if reasons.is_empty() => {
            let names: Vec<(&str, char)> = kind_type
                .iter()
                .map(|&index| (declared[index].name.as_str(), declared[index].letter))
                .collect();
            drop_lines(variant, drops, &analyses, &names, promotion_rank).unwrap_or_else(|why| {
                reasons.extend(why);
                Vec::new()
            })
        }
        _ => Vec::new(),
    };

    if !reasons.is_empty() {
        return Err(reasons);
    }

    // Write the section.
    let name = format!("fc-{}", variant.id);
    let mut ini = String::new();
    let mut line = |text: String| {
        ini.push_str(&text);
        ini.push('\n');
    };
    line(format!("[{name}]"));
    line(format!("maxFile = {}", variant.width));
    line(format!("maxRank = {}", variant.height));
    for piece in &declared {
        match &piece.betza {
            Some(betza) => line(format!("{} = {}:{betza}", piece.name, piece.letter)),
            None => line(format!("{} = {}", piece.name, piece.letter)),
        }
    }
    for (index, analysis) in analyses.iter().enumerate() {
        let Some(zone) = analysis.region else {
            continue;
        };
        let piece = &declared[kind_type[index]];
        for (color, label) in [(chess_core::Color::White, "White"), (chess_core::Color::Black, "Black")] {
            line(format!(
                "mobilityRegion{label}{} = {}",
                capitalized(&piece.name),
                region_squares(variant, zone, color)
            ));
        }
    }
    if analyses.iter().any(|a| a.flying) {
        line("flyingGeneral = true".to_string());
    }
    if let Some(rank) = soldier_rank {
        line(format!("soldierPromotionRank = {rank}"));
    }
    match analyses.iter().position(|a| matches!(a.shape, Shape::Pawn { .. })) {
        Some(index) if declared[kind_type[index]].name == "pawn" => {
            let double_step = analyses[index].shape == Shape::Pawn { double_step: true };
            line(format!("doubleStep = {double_step}"));
            if double_step {
                let rank = board
                    .pieces()
                    .find(|(_, piece)| usize::from(piece.kind.0) == index && piece.color == chess_core::Color::White)
                    .map(|(square, _)| square.rank + 1)
                    .unwrap_or(2);
                line(format!("doubleStepRank = {rank}"));
                line(format!("doubleStepRankMin = {rank}"));
            }
        }
        _ => line("doubleStep = false".to_string()),
    }
    if let Some(rank) = promotion_rank {
        line(format!("promotionRank = {rank}"));
    }
    if !pawn_targets.is_empty() {
        line(format!("promotionPieceTypes = {pawn_targets}"));
    }
    line(format!("mandatoryPawnPromotion = {}", pawn_mandatory.unwrap_or(false)));
    if !promoted_types.is_empty() {
        line(format!("promotedPieceType = {}", promoted_types.join(" ")));
        line(format!(
            "mandatoryPiecePromotion = {}",
            piece_mandatory.unwrap_or(false)
        ));
    }
    match castling {
        Some(castling) => {
            let file = |file: u8| char::from(b'a' + file);
            line("castling = true".to_string());
            line(format!("castlingKingPiece = {}", letters[usize::from(castling.king.0)]));
            line(format!(
                "castlingRookPiece = {}",
                letters[usize::from(castling.partner.0)]
            ));
            line(format!("castlingKingFile = {}", file(castling.king_file)));
            let (kingside, queenside) = if castling.fischer {
                (variant.width - 2, 2)
            } else {
                (castling.king_file + 2, castling.king_file - 2)
            };
            line(format!("castlingKingsideFile = {}", file(kingside)));
            line(format!("castlingQueensideFile = {}", file(queenside)));
            line(format!("castlingRank = {}", castling.rank + 1));
        }
        None => line("castling = false".to_string()),
    }
    match variant.win {
        WinCondition::Checkmate => {
            line("nMoveRule = 50".to_string());
            line(format!("nFoldRule = {}", variant.repetition));
            if variant.perpetual.is_some() {
                // Fairy-Stockfish 14 has no rule against chasing a piece (`chase`): the brain keeps
                // from repeating itself instead.
                line("perpetualCheckIllegal = true".to_string());
            }
        }
        WinCondition::CaptureRoyal => {
            let royal = royal.expect("one royal kind was checked above");
            line("extinctionValue = loss".to_string());
            // Under `extinction` every kind a side starts with must survive, not just the royal one.
            let mut extinct = vec![letters[royal]];
            if variant.extinction {
                for kind in variant.start_kinds(chess_core::Color::White) {
                    let letter = letters[usize::from(kind.0)];
                    if !extinct.contains(&letter) {
                        extinct.push(letter);
                    }
                }
            }
            line(format!(
                "extinctionPieceTypes = {}",
                extinct.into_iter().collect::<String>()
            ));
            line("nMoveRule = 0".to_string());
            line(format!("nFoldRule = {}", variant.repetition));
        }
        WinCondition::LoseAll => {
            // The engine's own antichess: losing every piece, or having no move, wins.
            line("extinctionValue = win".to_string());
            line("extinctionPieceTypes = *".to_string());
            line("nMoveRule = 50".to_string());
            line(format!("nFoldRule = {}", variant.repetition));
        }
        WinCondition::CaptureAll => unreachable!("refused above"),
    }
    if variant.forced_capture {
        line("mustCapture = true".to_string());
    }
    for text in drop_lines {
        line(text);
    }
    if let Some(goal) = variant.goal() {
        let kind = goal
            .kinds
            .iter()
            .position(|counts| *counts)
            .expect("exactly one kind was checked above");
        line(format!("flagPiece = {}", letters[kind]));
        for (color, label) in [(chess_core::Color::White, "white"), (chess_core::Color::Black, "black")] {
            line(format!("{label}Flag = {}", region_squares(variant, goal.zone, color)));
        }
    }
    if variant.checks_to_win > 0 {
        line("checkCounting = true".to_string());
    }
    if variant.counting.is_some() {
        line("countingRule = makruk".to_string());
    }
    let stalemate = if variant.win == WinCondition::LoseAll {
        "win"
    } else if variant.stalemate_loses {
        "loss"
    } else {
        "draw"
    };
    line(format!("stalemateValue = {stalemate}"));

    let mut fsf = FsfVariant {
        name,
        ini: String::new(),
        letters,
        promotion,
        castling,
        width: variant.width,
        height: variant.height,
        builtin: false,
    };
    let start = crate::notation::fen(
        &fsf,
        variant,
        &|square| board.get(square).map(|piece| (piece.color, piece.kind, !piece.moved)),
        &crate::notation::Extras::default(),
        chess_core::Color::White,
        None,
        0,
        1,
    );
    let _ = writeln!(ini, "startFen = {start}");
    fsf.ini = ini;
    Ok(fsf)
}
