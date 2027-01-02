//! Bots. A [`Brain`] decides from a [`PlayerView`] only: it never receives the full game state,
//! so it plays under the same fog as a human.

mod alchemist;
mod alphabeta;
pub mod arena;
pub mod belief;
pub mod draw;
mod duck;
pub mod eval;
mod facedown;
pub mod fog;
mod greedy;
pub mod lookout;
pub mod mate;
pub mod partner;
pub mod patterns;
pub mod position;
mod random;
pub mod search;
pub mod seer;
mod sight;

use std::time::Duration;

use chess_core::{Move, PlayerView, Variant};

pub use alchemist::{Alchemist, without_items};
pub use alphabeta::{AlphaBetaBrain, PLAYER_TIME};
pub use greedy::GreedyBrain;
pub use partner::Call;
pub use random::RandomBrain;

pub trait Brain: Send {
    fn id(&self) -> &'static str;

    /// Picks one of `view.legal_moves`, or `None` when there is none.
    fn choose_move(&mut self, variant: &Variant, view: &PlayerView) -> Option<Move>;

    /// Tells the brain that `played` was its move in `view`, without asking it to think. The host
    /// uses it to rebuild what the bot remembers when a saved game is loaded. Brains without a
    /// memory ignore it.
    fn observe(&mut self, _variant: &Variant, _view: &PlayerView, _played: &Move) {}

    /// Where two teams play (roadmap 48): what the partner asks for from now on, until told otherwise.
    /// Brains that do not listen ignore it.
    fn hear(&mut self, _call: &Call) {}

    /// Whether the brain is to be shown the items of its side (roadmap 57). The others get the game
    /// without them: see [`without_items`].
    fn uses_items(&self) -> bool {
        false
    }
}

/// Difficulty levels offered to players: 1 (easiest) to `LEVELS`.
pub const LEVELS: u32 = 5;
/// The hidden top level "Unfair" (roadmap 14): the strongest bot the host has for the variant,
/// and where the fog hides something, a [`seer::Seer`] that sees the whole game. Only the host
/// builds it; see [`seer`].
pub const UNFAIR_LEVEL: u32 = LEVELS + 1;
/// How long `alphabeta` thinks at [`UNFAIR_LEVEL`] on a board without secrets.
pub const UNFAIR_TIME: Duration = Duration::from_millis(3_000);
/// The level the UI starts with: `alphabeta` at [`PLAYER_TIME`], the bot of the earlier versions.
pub const DEFAULT_LEVEL: u32 = 4;

/// How `alphabeta` plays at `level` (clamped to 1..=[`LEVELS`]): its search limits, and out of
/// every thousand moves how many are a random legal move instead.
pub fn alphabeta_level(level: u32) -> (search::Limits, u32) {
    use search::Limits;
    match level.clamp(1, LEVELS) {
        1 => (Limits::nodes(400), 400),
        2 => (Limits::nodes(2_000), 200),
        3 => (Limits::time(Duration::from_millis(150)), 50),
        4 => (Limits::time(PLAYER_TIME), 0),
        _ => (Limits::time(Duration::from_millis(1_500)), 0),
    }
}

/// Every brain as `(id, description)`. Descriptions are shown in the UI, hence Vietnamese.
pub const AVAILABLE: &[(&str, &str)] = &[
    (
        "alphabeta",
        "Alpha-beta: tính trước nhiều nước (độ khó 4 nghĩ nửa giây, độ khó 5 nghĩ 1,5 giây; độ khó thấp tính ít hơn và thỉnh thoảng đi bừa). Trong sương nó nhớ quân địch thấy lần cuối ở đâu, đoán phần bị che nhiều lần rồi chọn nước tốt nhất trên các lần đoán.",
    ),
    (
        "greedy",
        "Tham ăn: ăn quân giá trị cao nhất mà nó nhìn thấy, không tính trước nước nào.",
    ),
    (
        "random",
        "Ngẫu nhiên: chọn bừa một nước hợp lệ. Dùng để làm quen và để kiểm thử.",
    ),
];

/// The descriptions of [`AVAILABLE`] for the English interface, in the same order.
pub const DESCRIPTIONS_EN: &[(&str, &str)] = &[
    (
        "alphabeta",
        "Alpha-beta: thinks several moves ahead (level 4 thinks half a second, level 5 one and a half; lower levels search less and now and then play a random move). Under fog it remembers where it last saw the enemy pieces, guesses the hidden part many times and picks the move that does best over the guesses.",
    ),
    (
        "greedy",
        "Greedy: takes the most valuable piece it can see and never thinks ahead.",
    ),
    (
        "random",
        "Random: plays any legal move. For warming up and for testing.",
    ),
];

/// Creates the brain called `id` at a difficulty level. Only `alphabeta` has levels; the other
/// brains always play the same way.
pub fn create_level(id: &str, seed: u64, level: u32) -> Option<Box<dyn Brain>> {
    match id {
        "alphabeta" => Some(Box::new(AlphaBetaBrain::with_level(seed, level))),
        _ => create(id, seed),
    }
}

/// True when the brain `id` plays differently at each level of [`create_level`].
pub fn has_levels(id: &str) -> bool {
    id == "alphabeta"
}

/// Creates the brain called `id`. The same seed always produces the same play.
pub fn create(id: &str, seed: u64) -> Option<Box<dyn Brain>> {
    match id {
        "random" => Some(Box::new(RandomBrain::new(seed))),
        "greedy" => Some(Box::new(GreedyBrain::new(seed))),
        "alphabeta" => Some(Box::new(AlphaBetaBrain::new(seed))),
        _ => None,
    }
}
