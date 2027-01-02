use serde::{Deserialize, Serialize};

use crate::choices::piece_cost;
use crate::error::CoreError;
use crate::types::is_piece_id;

/// How a rule moves the piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum MoveKind {
    /// Jumps straight to the target square.
    Leap,
    /// Repeats the vector until blocked. Any piece blocks.
    Slide,
    /// Travels along the vector to the first piece (the screen), jumps it, and lands beyond:
    /// the cannon of xiangqi. `max` limits the steps beyond the screen.
    Hop,
    /// Jumps to the square the vector names, then slides on from there in the directions
    /// `turn` gives, always away from where it started (the griffon: one diagonal step, then
    /// like a rook). The first square counts as step one for `min` and `max`; it must be free
    /// for the piece to go on.
    Bent,
    /// Goes straight to any square it may stand on, except portal ends. Takes no vectors. With
    /// `mode = "move"` it goes to empty squares; under fog it may also go to a square it cannot see
    /// and then takes the enemy piece standing there, unless that piece is royal, `warded` or only
    /// royal pieces may take it: then the move is blocked and the piece revealed. With
    /// `mode = "capture"` it takes an enemy piece it sees anywhere (on a square of its own colour
    /// with `same_color`), never a `warded` one, nor one it may not take by any rule (a royal one
    /// when it `spares_royal`, an `only_royal_captures` one). Teleports give no vision.
    Teleport,
    /// One step at a time along the vectors, at most `max` steps, every square on the way empty;
    /// it may stop (or capture) on any square it reaches. Without `turn` every step may take any
    /// vector; with `turn = "fan"` the first step sets a direction and every later step goes on
    /// along it, straight or one file aside.
    Path,
    /// While the piece stands on the edge of the board: slides along the edge in either direction,
    /// round the corners, until something stops it. Takes no vectors.
    Edge,
    /// Changes places with any other piece of its own side. Takes no vectors; `mode = "move"`.
    Swap,
    /// Captures like a draughts man, and only captures (`mode = "capture"`): travels along the
    /// vector over empty squares it may cross to the first piece, at most `max` steps away (0: any
    /// distance), and when that piece is an enemy one it may take, jumps over it onto the square
    /// right behind, which must be empty, and removes it. The player names the landing square.
    Jump,
}

/// Whose moves a copying piece borrows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Copies {
    /// The piece the opponent moved last, when the copying side saw that move. Otherwise (no
    /// move yet, or one it did not see) the piece uses its own rules.
    LastEnemyMover,
    /// Every kind of enemy piece the copying side can see. With none in sight the piece uses its
    /// own rules.
    EnemyKinds,
    /// The chameleon (roadmap 21): it takes an enemy piece only the way that piece moves, for
    /// every enemy kind in sight, and otherwise moves with its own rules.
    Victims,
}

/// Where a bent rule goes on after its first leg, or how a path rule steps on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Turn {
    /// Bent: along the files and ranks the first leg points to: after `[1, 1]` right or up.
    Orthogonal,
    /// Bent: along the diagonals the first leg points to: after `[1, 0]` right-up or right-down.
    Diagonal,
    /// Path: every step after the first goes the way the first one went, straight on or one file
    /// (or rank) aside: after `[0, 1]` up, up-left or up-right.
    Fan,
}

impl Turn {
    /// The directions a bent piece goes on in after a first leg of `(df, dr)`: one or two of them.
    pub fn steps(self, df: i8, dr: i8) -> [Option<(i8, i8)>; 2] {
        let (sf, sr) = (df.signum(), dr.signum());
        match self {
            Turn::Orthogonal => [(sf != 0).then_some((sf, 0)), (sr != 0).then_some((0, sr))],
            Turn::Diagonal => match (sf, sr) {
                (0, 0) => [None, None],
                (_, 0) => [Some((sf, 1)), Some((sf, -1))],
                (0, _) => [Some((1, sr)), Some((-1, sr))],
                _ => [Some((sf, sr)), None],
            },
            Turn::Fan => [None, None],
        }
    }

    /// For `Fan`: the steps that may follow a first step of `(df, dr)`: the same step, and the
    /// same step moved one square to either side (across the direction of travel).
    pub fn fan(df: i8, dr: i8) -> [(i8, i8); 3] {
        // The side direction is the step turned by 90 degrees, reduced to a unit.
        let (side_f, side_r) = (-dr.signum(), df.signum());
        [
            (df, dr),
            (df.saturating_add(side_f), dr.saturating_add(side_r)),
            (df.saturating_sub(side_f), dr.saturating_sub(side_r)),
        ]
    }
}

/// How the listed vectors are multiplied out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Symmetry {
    #[default]
    #[serde(rename = "none")]
    None,
    /// `(f, r)` and `(-f, r)`.
    #[serde(rename = "mirror")]
    Mirror,
    /// The four 90-degree rotations.
    #[serde(rename = "rotate4")]
    Rotate4,
    /// Rotations and reflections.
    #[serde(rename = "all8")]
    All8,
}

impl Symmetry {
    /// Expands `vectors` under this symmetry. Duplicates are dropped, keeping the first occurrence.
    pub fn expand(self, vectors: &[[i8; 2]]) -> Vec<[i8; 2]> {
        let mut out: Vec<[i8; 2]> = Vec::new();
        let mut push = |vector: [i8; 2]| {
            if !out.contains(&vector) {
                out.push(vector);
            }
        };
        for &[f, r] in vectors {
            // Negation saturates so that -128 cannot overflow; such vectors never land on a board anyway.
            let (nf, nr) = (f.saturating_neg(), r.saturating_neg());
            match self {
                Symmetry::None => push([f, r]),
                Symmetry::Mirror => {
                    push([f, r]);
                    push([nf, r]);
                }
                Symmetry::Rotate4 => {
                    for vector in [[f, r], [nr, f], [nf, nr], [r, nf]] {
                        push(vector);
                    }
                }
                Symmetry::All8 => {
                    for vector in [[f, r], [nr, f], [nf, nr], [r, nf], [nf, r], [nr, nf], [f, nr], [r, f]] {
                        push(vector);
                    }
                }
            }
        }
        out
    }
}

/// How a rule captures without moving (roadmap 23). The shot crosses any kind of tile; the pieces
/// in the way matter as for the move itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Remote {
    /// Only when the piece could not go there: the tile of the target keeps it out, or a tile on the
    /// way (a tank shooting at a ship, a ship shooting inland).
    WhenBarred,
    /// Whenever the player likes: it takes the place of the target or stays where it is (a plane
    /// that drops its bombs and flies home).
    Optional,
}

/// Where a piece may go on after a first step (roadmap 24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Again {
    /// Another step the same rule allows (the lion of chu shogi).
    Any,
    /// Straight on, or back where it came from (the horned falcon, the soaring eagle).
    Line,
}

/// Which target squares a rule accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum MoveMode {
    /// Empty squares and captures.
    #[default]
    Both,
    /// Empty squares only.
    Move,
    /// Captures only.
    Capture,
}

/// One `[[moves]]` table of a piece file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRule {
    pub kind: MoveKind,
    /// `[file, rank]` offsets seen from White. Black negates the rank. Not used by teleport rules.
    #[serde(default)]
    pub vectors: Vec<[i8; 2]>,
    #[serde(default)]
    pub symmetry: Symmetry,
    #[serde(default)]
    pub mode: MoveMode,
    /// Slide and bent: maximum number of steps. Hop: maximum number of steps beyond the screen.
    /// 0 means unlimited.
    #[serde(default)]
    pub max: u8,
    /// Slide and bent: the piece may not stop before this many steps (the squares it passes
    /// must still be free). 0 and 1 mean no minimum.
    #[serde(default)]
    pub min: u8,
    /// Bent only, and required there: where the piece goes on after its first leg.
    #[serde(default)]
    pub turn: Option<Turn>,
    /// Usable only while the piece has never moved.
    #[serde(default)]
    pub only_unmoved: bool,
    /// Leap only: the leap can be blocked. The piece first steps straight along the longer axis,
    /// then diagonally, and every square on the way must be free (the horse and the elephant of
    /// xiangqi).
    #[serde(default)]
    pub lame: bool,
    /// The rule only captures royal pieces (the generals of xiangqi may not face each other).
    #[serde(default)]
    pub royal_only: bool,
    /// Teleport captures only: the target must stand on a square of the same colour as the piece.
    #[serde(default)]
    pub same_color: bool,
    /// Zone the piece must stand in to use this rule; empty means anywhere.
    #[serde(default)]
    pub from_zone: String,
    /// Zone the piece must end in; empty means anywhere.
    #[serde(default)]
    pub to_zone: String,
    /// Jump only: after the piece it jumps, it may land on any empty square further along the
    /// line, and jump more enemy pieces on the way (each followed by an empty square); it takes
    /// every piece it jumps (the long leaper of Ultima, roadmap 21). Needs `max = 0`.
    #[serde(default)]
    pub multi: bool,
    /// Leap and slide captures: the piece may take its target without moving (roadmap 23).
    #[serde(default)]
    pub remote: Option<Remote>,
    /// Leap and slide: the rule only captures pieces carrying one of these tags. Empty: any piece.
    #[serde(default)]
    pub targets: Vec<String>,
    /// Slide only: only pieces carrying one of these tags stand in its way; it passes over the
    /// others (ships sail past the troops on the coast). Empty: every piece does.
    #[serde(default)]
    pub blocked_by: Vec<String>,
    /// Leaps of one square only: the piece may take a second step in the same turn, and capture with
    /// both, or stop after the first (the lion, roadmap 24).
    #[serde(default)]
    pub again: Option<Again>,
    /// Hop only: pieces carrying one of these tags are neither jumped over nor captured (the cannons
    /// of janggi leave each other alone, roadmap 24).
    #[serde(default)]
    pub shuns: Vec<String>,
}

/// A piece as declared in `data/pieces/<id>.toml`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieceDef {
    pub id: String,
    pub name: String,
    /// English name for the English interface; empty when `name` serves both languages.
    #[serde(default)]
    pub name_en: String,
    /// One uppercase ASCII letter. A variant may replace it in its `[symbols]` table.
    pub symbol: String,
    /// What the UI draws on the piece instead of the symbol: one or two characters.
    #[serde(default)]
    pub glyph: String,
    /// Picture the UI draws for the piece (a key of its emblem library, such as `dragon`); empty
    /// lets the UI pick one from the id, the family and the moves.
    #[serde(default)]
    pub icon: String,
    /// Where the piece comes from: `chess`, `xiangqi`, `shogi`, `fairy`, `original`...
    /// Pieces of the `original` family are the special pieces of this game.
    #[serde(default)]
    pub family: String,
    /// Free-form marks that map tiles refer to (`flying` pieces cross rocks).
    #[serde(default)]
    pub tags: Vec<String>,
    /// The race and the class it belongs to (ids of `data/traits/`, roadmap 52): an army with enough
    /// different pieces of one gets its bonuses where [`crate::synergy`] is played. The game itself
    /// never asks for them.
    #[serde(default)]
    pub traits: Vec<String>,
    /// Centipawns; a pawn is 100.
    pub value: u32,
    /// What it costs in an army a player builds (roadmap 28), in hundredths of a pawn, where games
    /// between bots show it to be worth more or less than `value`; 0: `value`.
    #[serde(default)]
    pub cost: u32,
    #[serde(default)]
    pub royal: bool,
    #[serde(default)]
    pub promotes_to: Vec<String>,
    /// Zone in which the piece may promote. Empty: it must promote on the last rank, as a chess
    /// pawn. Set: a move that starts or ends in the zone may promote, and never has to (shogi).
    #[serde(default)]
    pub promotes_in: String,
    /// While unmoved, may castle with an unmoved `castle_partner` on the same rank.
    #[serde(default)]
    pub castling: bool,
    /// May be the other piece of a castling move.
    #[serde(default)]
    pub castle_partner: bool,
    /// Can be captured en passant right after advancing two ranks, and captures that way itself
    /// through its `mode = "capture"` rules.
    #[serde(default)]
    pub en_passant: bool,
    /// With `en_passant`: only a double step that starts in this zone can be captured that way, not
    /// one from elsewhere (the pawns of the horde on the first rank). Empty: any. Roadmap 45.
    #[serde(default)]
    pub en_passant_from: String,
    /// Spells with a target and a cooldown are not implemented: anything here is rejected. The
    /// passive rules below cover the pieces that need more than a way of moving.
    #[serde(default)]
    pub abilities: Vec<toml::Value>,
    /// After each of its moves the piece turns into this kind (an id of the same variant).
    #[serde(default)]
    pub becomes: String,
    /// After a move that captures, the piece turns into this kind.
    #[serde(default)]
    pub promotes_on_capture: String,
    /// Only royal pieces may capture it (explosions and the other ways of dying still kill it).
    #[serde(default)]
    pub only_royal_captures: bool,
    /// A piece that captures it turns into this kind, unless the capturer is royal.
    #[serde(default)]
    pub infects: bool,
    /// After a move that captures, the same piece must move once more in the same turn (once a
    /// turn), unless it has no move left.
    #[serde(default)]
    pub moves_again: bool,
    /// The piece has no move at all (and no rules).
    #[serde(default)]
    pub immobile: bool,
    /// It never captures a royal piece.
    #[serde(default)]
    pub spares_royal: bool,
    /// Teleport captures cannot take it.
    #[serde(default)]
    pub warded: bool,
    /// When it dies it comes back on the first free square of its side's corner.
    #[serde(default)]
    pub respawns: bool,
    /// When it dies it comes back in its side's corner as this kind, which is not itself: once for
    /// every kind on the way (roadmap 52).
    #[serde(default)]
    pub revives_as: String,
    /// After a move that captures, it turns into the kind it took (never a royal kind).
    #[serde(default)]
    pub mirrors: bool,
    /// After a move that captures, it goes back to the square it started from.
    #[serde(default)]
    pub returns: bool,
    /// After each of its moves (swaps aside), a new piece of this kind stands on the square it left.
    #[serde(default)]
    pub leaves: String,
    /// After each of its moves (swaps aside), the square it left becomes this map tile, when it is
    /// a plain square that is not a portal end. The variant must have the tile.
    #[serde(default)]
    pub leaves_tile: String,
    /// The piece that captures it dies too.
    #[serde(default)]
    pub kills_captor: bool,
    /// When it dies it blows up: every piece within this many king steps dies, the piece that
    /// took it included. 0: it does not.
    #[serde(default)]
    pub explodes: u8,
    /// Bombs of the map do not hurt it: it may step on one and survives the blast.
    #[serde(default)]
    pub bomb_proof: bool,
    /// The pieces of its side next to it may also move like this kind.
    #[serde(default)]
    pub grants: String,
    /// The pieces next to it, of either side, cannot move (unless they freeze too).
    #[serde(default)]
    pub freezes: bool,
    /// Royal pieces of its side within this many king steps cannot be captured. 0: none.
    #[serde(default)]
    pub shields: u8,
    /// The enemy never sees it unless one of their pieces stands within its `detect` range: it is
    /// concealed like a piece in a forest. Needs fog (roadmap 20).
    #[serde(default)]
    pub stealth: bool,
    /// A move straight away from an enemy piece standing right behind its starting square (against
    /// the direction of the move) captures that piece (the withdrawer of Ultima).
    #[serde(default)]
    pub withdraws: bool,
    /// After each of its moves, every enemy piece next to it along a file or rank with a piece of
    /// its side right behind is captured (custodian capture, the pincer of Ultima).
    #[serde(default)]
    pub pinches: bool,
    /// The enemy pieces next to it cannot move (the immobilizer of Ultima); its own side is free.
    #[serde(default)]
    pub paralyzes: bool,
    /// Non-royal pieces of its side within this many king steps, itself aside, cannot be captured.
    /// 0: none.
    #[serde(default)]
    pub guards: u8,
    /// After it takes a non-royal piece (one that neither blows up, comes back nor kills its
    /// captor), that piece joins its side on the square it left.
    #[serde(default)]
    pub converts: bool,
    /// After a move that captures, it dies.
    #[serde(default)]
    pub perishes: bool,
    /// After a move along a straight line, the enemy piece right in front of the square it ends on
    /// (one more step the same way) is captured (the advancer of Rococo; roadmap 21).
    #[serde(default)]
    pub approaches: bool,
    /// After each of its moves, the enemy pieces on the two other corners of the rectangle it forms
    /// with a royal piece of its side (its file and that piece's rank, that piece's file and its
    /// rank) are captured (the coordinator of Ultima; roadmap 21).
    #[serde(default)]
    pub coordinates: bool,
    /// A non-royal piece it takes with a move along a straight line is pushed one square further
    /// that way instead of dying, when that square is free and fit for it; otherwise it dies.
    #[serde(default)]
    pub pushes: bool,
    /// The non-royal pieces of its side next to it (itself aside) are concealed from the enemy like
    /// pieces in a forest. Needs fog (roadmap 21).
    #[serde(default)]
    pub cloaks: bool,
    /// Ids of the only pieces it captures (the ranks of banqi, roadmap 46). Empty: any piece.
    #[serde(default)]
    pub prey: Vec<String>,
    /// How many pieces of its side it may have on board (roadmap 23), at most
    /// [`MAX_CARGO`](crate::board::MAX_CARGO), each with one of the tags in `carries_tags`. They
    /// move with it, or leave it one by one, and die with it.
    #[serde(default)]
    pub carries: u8,
    #[serde(default)]
    pub carries_tags: Vec<String>,
    /// Anti-air fire: enemy `airborne` pieces that fly over or land on a square this close to it are
    /// shot down: within so many squares along a file or rank, and along a diagonal. `[0, 0]`: none.
    #[serde(default)]
    pub flak: [u8; 2],
    /// Anti-air fire stops it.
    #[serde(default)]
    pub airborne: bool,
    /// The kind it becomes at the end of a turn of its side in which it attacks the enemy royal
    /// piece, or when it is the last piece its side has besides the royal one.
    #[serde(default)]
    pub hero: String,
    /// Moves the piece may make in one turn, each by its rules; it may stop after any of them,
    /// and captures do not end the turn. 1 is an ordinary piece.
    #[serde(default = "default_steps")]
    pub steps: u8,
    /// The piece moves with the rules of other kinds, see [`Copies`]. Its own rules are what it
    /// falls back on.
    #[serde(default)]
    pub copies: Option<Copies>,
    /// Besides the squares it can move to, the piece sees every square within this many king steps.
    #[serde(default)]
    pub sight: u8,
    /// Distance (in king steps) at which this piece notices enemy pieces in ambush. 0 = never.
    #[serde(default = "default_detect")]
    pub detect: u8,
    #[serde(default)]
    pub moves: Vec<MoveRule>,
}

/// `abilities` is the one field whose type has no total equality, and no valid piece has any.
impl Eq for PieceDef {}

fn default_detect() -> u8 {
    1
}

fn default_steps() -> u8 {
    1
}

/// Most moves a piece with `steps` may make in one turn.
pub const MAX_STEPS: u8 = 8;

/// Most steps of a path rule.
pub const MAX_PATH: u8 = 8;

/// The most a piece of another game costs that tanks and aircraft of Cờ Tư Lệnh take on board like a
/// foot soldier (roadmap 37), in hundredths of a pawn.
pub const FOOT_COST: u32 = 350;

impl PieceDef {
    /// The first ability of this piece that only works with `win = "capture_royal"`, if any. Pieces
    /// that act more than once in a turn, or move like other pieces, would need the check rules to
    /// look across the whole turn; deaths that set off more deaths or bring pieces back are only
    /// settled once the move is played.
    pub fn capture_royal_only(&self) -> Option<&'static str> {
        [
            (self.steps > 1, "steps"),
            (self.moves_again, "moves_again"),
            (self.copies.is_some(), "copies"),
            (self.respawns, "respawns"),
            (!self.revives_as.is_empty(), "revives_as"),
            (self.kills_captor, "kills_captor"),
            (self.explodes > 0, "explodes"),
            (self.withdraws, "withdraws"),
            (self.pinches, "pinches"),
            (self.converts, "converts"),
            (self.perishes, "perishes"),
            (self.approaches, "approaches"),
            (self.coordinates, "coordinates"),
            (self.pushes, "pushes"),
            (self.moves.iter().any(|rule| rule.multi), "multi"),
            (self.moves.iter().any(|rule| rule.again.is_some()), "again"),
        ]
        .into_iter()
        .find_map(|(set, what)| set.then_some(what))
        .or_else(|| self.combined_arms())
    }

    /// Whether the piece may move more than once in a turn by itself.
    pub fn moves_twice(&self) -> bool {
        self.steps > 1 || self.moves_again || self.moves.iter().any(|rule| rule.again.is_some())
    }

    /// The first rule of combined arms (roadmap 23) this piece uses, if any. They only go with each
    /// other and with plain moves: see `Variant::build`.
    pub fn combined_arms(&self) -> Option<&'static str> {
        [
            (self.carries > 0, "carries"),
            (self.flak != [0, 0], "flak"),
            (self.airborne, "airborne"),
            (!self.hero.is_empty(), "hero"),
            (self.moves.iter().any(|rule| rule.remote.is_some()), "remote"),
            (self.moves.iter().any(|rule| !rule.targets.is_empty()), "targets"),
            (self.moves.iter().any(|rule| !rule.blocked_by.is_empty()), "blocked_by"),
        ]
        .into_iter()
        .find_map(|(set, what)| set.then_some(what))
    }

    /// The first thing this piece does that a unit of combined arms does not, if any: every skill of
    /// the earlier roadmaps, and every kind of move but plain leaps and slides. A piece of another
    /// game that does any of it goes its own way there ([`PieceDef::has_own_ways`]).
    pub(crate) fn beyond_combined_arms(&self) -> Option<&'static str> {
        let rule = |what: fn(&MoveRule) -> bool| self.moves.iter().any(what);
        [
            (!self.promotes_to.is_empty(), "promotes_to"),
            (self.castling || self.castle_partner, "castling"),
            (self.en_passant, "en_passant"),
            (!self.becomes.is_empty(), "becomes"),
            (!self.promotes_on_capture.is_empty(), "promotes_on_capture"),
            (self.only_royal_captures, "only_royal_captures"),
            (self.infects, "infects"),
            (self.moves_again, "moves_again"),
            (self.steps > 1, "steps"),
            (self.copies.is_some(), "copies"),
            (self.spares_royal, "spares_royal"),
            (self.respawns, "respawns"),
            (!self.revives_as.is_empty(), "revives_as"),
            (self.mirrors, "mirrors"),
            (self.returns, "returns"),
            (!self.leaves.is_empty(), "leaves"),
            (!self.leaves_tile.is_empty(), "leaves_tile"),
            (self.kills_captor, "kills_captor"),
            (self.explodes > 0, "explodes"),
            (self.bomb_proof, "bomb_proof"),
            (!self.grants.is_empty(), "grants"),
            (self.freezes, "freezes"),
            (self.shields > 0, "shields"),
            (self.stealth, "stealth"),
            (self.withdraws, "withdraws"),
            (self.pinches, "pinches"),
            (self.paralyzes, "paralyzes"),
            (self.guards > 0, "guards"),
            (self.converts, "converts"),
            (self.perishes, "perishes"),
            (self.approaches, "approaches"),
            (self.coordinates, "coordinates"),
            (self.pushes, "pushes"),
            (self.cloaks, "cloaks"),
            (!self.prey.is_empty(), "prey"),
            (
                rule(|rule| !matches!(rule.kind, MoveKind::Leap | MoveKind::Slide)),
                "a move rule that is neither a leap nor a slide",
            ),
            (rule(|rule| rule.only_unmoved), "only_unmoved"),
            (rule(|rule| rule.lame), "lame"),
            (rule(|rule| rule.min > 1), "min"),
            (rule(|rule| rule.again.is_some()), "again"),
        ]
        .into_iter()
        .find_map(|(set, what)| set.then_some(what))
    }

    /// This piece as it fights beside the troops of Cờ Tư Lệnh, on the board of that game (roadmap
    /// 37): a piece that flies is an aircraft, which anti-air guns shoot down; any other is a troop
    /// of the mainland, one that swims a ship as well, and a light one goes on board like a foot
    /// soldier. Like every troop it shoots, from where it stands, what it reaches on a square where
    /// it could not stand (a ship at sea). It carries nobody and becomes no hero.
    ///
    /// Since roadmap 40 a piece with ways of its own ([`PieceDef::has_own_ways`]) fights along too.
    /// It never goes on board, and it only shoots like that when nothing happens to it by taking a
    /// piece. Nobody castles or takes en passant there.
    pub fn enlisted(&self) -> PieceDef {
        let own_ways = self.has_own_ways();
        let mut troop = self.clone();
        let is = |tag: &str| self.tags.iter().any(|own| own == tag);
        let arms: &[&str] = if is("flying") {
            troop.airborne = true;
            &["aircraft"]
        } else if is("swimming") {
            &["land", "ship"]
        } else if piece_cost(self) <= FOOT_COST && !own_ways {
            &["land", "foot"]
        } else {
            &["land"]
        };
        for arm in arms {
            if !is(arm) {
                troop.tags.push((*arm).to_string());
            }
        }
        let shoots = !own_ways || !self.changes_by_taking();
        for rule in &mut troop.moves {
            let lands_on_it = !matches!(rule.kind, MoveKind::Jump | MoveKind::Teleport | MoveKind::Swap);
            if shoots && lands_on_it && rule.mode != MoveMode::Move {
                rule.remote = Some(Remote::WhenBarred);
            }
        }
        troop.castle_partner = false;
        troop.en_passant = false;
        troop.en_passant_from.clear();
        troop
    }

    /// Whether the piece moves or does something no unit of combined arms does (a hop, a promotion, a
    /// skill…): beside the troops of Cờ Tư Lệnh it then goes its own way, as in any other game.
    pub(crate) fn has_own_ways(&self) -> bool {
        let plain = PieceDef {
            castle_partner: false,
            en_passant: false,
            ..self.clone()
        };
        plain.beyond_combined_arms().is_some()
    }

    /// Whether something happens to the piece, or its turn goes on, when it takes another.
    fn changes_by_taking(&self) -> bool {
        self.perishes
            || self.moves_again
            || self.steps > 1
            || !self.promotes_on_capture.is_empty()
            || !self.becomes.is_empty()
            || self.moves.iter().any(|rule| rule.again.is_some())
    }

    /// The first thing that keeps the piece from fighting beside the troops of Cờ Tư Lệnh, if any:
    /// skills that would hand its nature to a tank or a ship, or take theirs.
    fn bars_combined_arms(&self) -> Option<&'static str> {
        let flies = self.tags.iter().any(|tag| tag == "flying") && self.has_own_ways();
        [
            (self.royal, "royal"),
            (self.is_hexagonal(), "a hexagonal board"),
            (self.castling, "castling"),
            (self.copies.is_some(), "copies"),
            (!self.grants.is_empty(), "grants"),
            (self.converts, "converts"),
            (self.infects, "infects"),
            (self.mirrors, "mirrors"),
            (!self.leaves_tile.is_empty(), "leaves_tile"),
            // Anti-air guns follow the straight way of an aircraft.
            (flies, "an aircraft with ways of its own"),
        ]
        .into_iter()
        .find_map(|(set, what)| set.then_some(what))
    }

    /// Whether the moves of the piece are steps on a hexagonal board: its family is `hex` or one of
    /// the `hex_…` ones.
    pub(crate) fn is_hexagonal(&self) -> bool {
        self.family.split('_').next() == Some("hex")
    }

    /// Whether the piece may be [`enlisted`](PieceDef::enlisted): one of another game than Cờ Tư
    /// Lệnh, not royal, that moves on squares and has none of the few skills that would change what
    /// a tank or a ship is. What it turns into and leaves behind has to be enlisted as well.
    pub fn may_enlist(&self) -> bool {
        self.combined_arms().is_none() && self.bars_combined_arms().is_none()
    }

    /// Whether the piece could be enlisted before roadmap 40: one that only leaps and slides, without
    /// a skill of its own.
    pub fn is_plain_guest(&self) -> bool {
        self.may_enlist() && !self.has_own_ways()
    }

    /// True when the piece only works in a variant with fog: a stealthy piece hides in it, and a
    /// cloaking one hides its neighbours.
    pub fn needs_fog(&self) -> bool {
        self.stealth || self.cloaks
    }

    /// Parses and validates one piece file.
    pub fn from_toml(text: &str) -> Result<PieceDef, CoreError> {
        let def: PieceDef = toml::from_str(text).map_err(|error| CoreError::parse("piece", error.to_string()))?;
        def.validate()?;
        Ok(def)
    }

    /// The symbol as a character. Meaningful once [`PieceDef::validate`] has passed.
    pub fn symbol_char(&self) -> char {
        self.symbol.chars().next().unwrap_or('?')
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        let fail = |message: String| Err(CoreError::InvalidData(format!("piece '{}': {message}", self.id)));
        if !is_piece_id(&self.id) {
            return fail("id must be non-empty and use only a-z, 0-9 and _".to_string());
        }
        if self.name.trim().is_empty() {
            return fail("name must not be empty".to_string());
        }
        let mut symbol = self.symbol.chars();
        let symbol_ok = matches!((symbol.next(), symbol.next()), (Some(c), None) if c.is_ascii_uppercase());
        if !symbol_ok {
            return fail(format!(
                "symbol '{}' must be exactly one uppercase ASCII letter",
                self.symbol
            ));
        }
        if self.glyph.chars().count() > 2 || self.glyph.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return fail(format!("glyph '{}' must be at most two visible characters", self.glyph));
        }
        if !self.icon.is_empty() && !is_piece_id(&self.icon) {
            return fail(format!("icon '{}' must use only a-z, 0-9 and _", self.icon));
        }
        if !self.family.is_empty() && !is_piece_id(&self.family) {
            return fail(format!("family '{}' must use only a-z, 0-9 and _", self.family));
        }
        let tag_lists = [
            ("tag", &self.tags),
            ("trait", &self.traits),
            ("carries_tags entry", &self.carries_tags),
            ("prey entry", &self.prey),
        ];
        let rule_lists = self.moves.iter().flat_map(|rule| {
            [
                ("targets entry", &rule.targets),
                ("blocked_by entry", &rule.blocked_by),
                ("shuns entry", &rule.shuns),
            ]
        });
        for (label, tags) in tag_lists.into_iter().chain(rule_lists) {
            for (index, tag) in tags.iter().enumerate() {
                if !is_piece_id(tag) {
                    return fail(format!("{label} '{tag}' must be non-empty and use only a-z, 0-9 and _"));
                }
                if tags[..index].contains(tag) {
                    return fail(format!("{label} '{tag}' is listed more than once"));
                }
            }
        }
        if usize::from(self.carries) > crate::board::MAX_CARGO {
            return fail(format!(
                "carries = {} is more than the {} pieces a carrier may have on board",
                self.carries,
                crate::board::MAX_CARGO
            ));
        }
        if (self.carries > 0) == self.carries_tags.is_empty() {
            return fail("carries and carries_tags go together: how many pieces, and which".to_string());
        }
        if self.royal && (self.carries > 0 || !self.hero.is_empty()) {
            return fail("a royal piece carries no pieces and becomes no hero".to_string());
        }
        if self.flak.iter().any(|&range| range > crate::types::MAX_BOARD_SIZE) {
            return fail(format!(
                "flak reaches further than the largest board ({})",
                crate::types::MAX_BOARD_SIZE
            ));
        }
        if !self.en_passant_from.is_empty() {
            if !is_piece_id(&self.en_passant_from) {
                return fail(format!(
                    "en_passant_from '{}' is not a valid zone id",
                    self.en_passant_from
                ));
            }
            if !self.en_passant {
                return fail("en_passant_from is set but en_passant is not".to_string());
            }
        }
        if !self.promotes_in.is_empty() {
            if !is_piece_id(&self.promotes_in) {
                return fail(format!("promotes_in '{}' is not a valid zone id", self.promotes_in));
            }
            if self.promotes_to.is_empty() {
                return fail("promotes_in is set but promotes_to is empty".to_string());
            }
        }
        if !self.abilities.is_empty() {
            return fail(
                "abilities (spells with a target and a cooldown) are not implemented; use becomes, promotes_on_capture, only_royal_captures, infects, moves_again, steps, copies, respawns, revives_as, mirrors, returns, leaves, leaves_tile, kills_captor, explodes, grants, freezes, shields, stealth, withdraws, pinches, paralyzes, guards, converts, perishes, approaches, coordinates, pushes, cloaks, prey, carries, flak, hero or a teleport, path, edge, swap or jump rule (docs/rules/pieces.md)".to_string(),
            );
        }
        for (label, target) in [
            ("becomes", &self.becomes),
            ("promotes_on_capture", &self.promotes_on_capture),
            ("leaves", &self.leaves),
            ("grants", &self.grants),
            ("hero", &self.hero),
            ("revives_as", &self.revives_as),
        ] {
            if !target.is_empty() && !is_piece_id(target) {
                return fail(format!("{label} '{target}' is not a valid piece id"));
            }
        }
        if !self.leaves_tile.is_empty() {
            if !is_piece_id(&self.leaves_tile) {
                return fail(format!("leaves_tile '{}' is not a valid tile id", self.leaves_tile));
            }
            if !self.leaves.is_empty() {
                return fail("leaves and leaves_tile both say what the piece leaves behind: pick one".to_string());
            }
        }
        for (label, target) in [
            ("becomes", &self.becomes),
            ("hero", &self.hero),
            ("revives_as", &self.revives_as),
        ] {
            if *target == self.id {
                return fail(format!("{label} names the piece itself"));
            }
        }
        if self.royal && self.only_royal_captures {
            return fail("a royal piece cannot set only_royal_captures: royal pieces must stay capturable".to_string());
        }
        if self.royal && self.stealth {
            return fail("a royal piece cannot set stealth: royal pieces are never concealed".to_string());
        }
        if self.perishes && (self.steps > 1 || self.moves_again) {
            return fail("a piece that perishes after capturing cannot also set steps or moves_again".to_string());
        }
        if self.royal && self.respawns {
            return fail("a royal piece cannot respawn: a side must be able to lose its royal pieces".to_string());
        }
        if !self.revives_as.is_empty() && (self.royal || self.respawns) {
            return fail(
                "revives_as is for pieces that are not royal, and respawns already brings a piece back".to_string(),
            );
        }
        if self.returns && (self.steps > 1 || self.moves_again) {
            return fail("a piece that returns after capturing cannot also set steps or moves_again".to_string());
        }
        if self.mirrors && !self.promotes_on_capture.is_empty() {
            return fail("mirrors and promotes_on_capture both say what the piece becomes after a capture".to_string());
        }
        if self.explodes > crate::types::MAX_BOARD_SIZE
            || self.shields > crate::types::MAX_BOARD_SIZE
            || self.guards > crate::types::MAX_BOARD_SIZE
        {
            return fail(format!(
                "explodes, shields and guards must not be larger than the largest board ({})",
                crate::types::MAX_BOARD_SIZE
            ));
        }
        if self.spares_royal && self.moves.iter().any(|rule| rule.royal_only) {
            return fail("a piece that spares royal pieces cannot have a royal_only rule".to_string());
        }
        if self.immobile {
            let skills = [
                (!self.moves.is_empty(), "[[moves]] rules"),
                (!self.becomes.is_empty(), "becomes"),
                (!self.leaves.is_empty(), "leaves"),
                (!self.leaves_tile.is_empty(), "leaves_tile"),
                (self.moves_again, "moves_again"),
                (self.steps > 1, "steps"),
                (self.copies.is_some(), "copies"),
                (self.returns, "returns"),
                (self.withdraws, "withdraws"),
                (self.pinches, "pinches"),
                (self.converts, "converts"),
                (self.perishes, "perishes"),
                (self.approaches, "approaches"),
                (self.coordinates, "coordinates"),
                (self.pushes, "pushes"),
            ];
            if let Some((_, what)) = skills.iter().find(|(set, _)| *set) {
                return fail(format!("an immobile piece cannot have {what}"));
            }
        }
        if !(1..=MAX_STEPS).contains(&self.steps) {
            return fail(format!("steps = {} is outside 1..={MAX_STEPS}", self.steps));
        }
        if self.steps > 1 && self.moves_again {
            return fail("steps and moves_again cannot be combined".to_string());
        }
        if self.copies.is_some() && (self.steps > 1 || self.moves_again) {
            return fail("a copying piece cannot also set steps or moves_again".to_string());
        }
        if self.sight > crate::types::MAX_BOARD_SIZE {
            return fail(format!(
                "sight = {} is larger than the largest board ({})",
                self.sight,
                crate::types::MAX_BOARD_SIZE
            ));
        }
        for (index, target) in self.promotes_to.iter().enumerate() {
            if !is_piece_id(target) {
                return fail(format!("promotes_to entry '{target}' is not a valid piece id"));
            }
            if self.promotes_to[..index].contains(target) {
                return fail(format!("promotes_to lists '{target}' more than once"));
            }
        }
        if self.detect > crate::types::MAX_BOARD_SIZE {
            return fail(format!(
                "detect = {} is larger than the largest board ({})",
                self.detect,
                crate::types::MAX_BOARD_SIZE
            ));
        }
        if self.moves.is_empty() && !self.immobile {
            return fail("needs at least one [[moves]] rule, or immobile = true".to_string());
        }
        for (index, rule) in self.moves.iter().enumerate() {
            let number = index + 1;
            if matches!(rule.kind, MoveKind::Teleport | MoveKind::Edge | MoveKind::Swap) {
                // These rules name no squares: they only take a mode and the zone limits.
                let mode = match rule.kind {
                    MoveKind::Teleport if rule.mode == MoveMode::Capture => MoveMode::Capture,
                    MoveKind::Teleport | MoveKind::Swap => MoveMode::Move,
                    _ => rule.mode,
                };
                let plain = MoveRule {
                    kind: rule.kind,
                    vectors: Vec::new(),
                    symmetry: Symmetry::None,
                    mode,
                    max: 0,
                    min: 0,
                    turn: None,
                    only_unmoved: rule.only_unmoved,
                    lame: false,
                    royal_only: false,
                    same_color: rule.same_color && rule.kind == MoveKind::Teleport,
                    from_zone: rule.from_zone.clone(),
                    to_zone: rule.to_zone.clone(),
                    multi: false,
                    remote: None,
                    targets: Vec::new(),
                    blocked_by: Vec::new(),
                    again: None,
                    shuns: Vec::new(),
                };
                if *rule != plain {
                    let modes = match rule.kind {
                        MoveKind::Teleport => "mode = \"move\" or \"capture\"",
                        MoveKind::Swap => "mode = \"move\"",
                        _ => "any mode",
                    };
                    let name = match rule.kind {
                        MoveKind::Teleport => "a teleport",
                        MoveKind::Edge => "an edge",
                        _ => "a swap",
                    };
                    return fail(format!(
                        "move rule {number} is {name} rule: it takes no vectors, symmetry, max, min, turn, lame or royal_only, and needs {modes}"
                    ));
                }
                if rule.same_color && rule.mode != MoveMode::Capture {
                    return fail(format!(
                        "move rule {number} sets same_color, which only applies to teleport captures (mode = \"capture\")"
                    ));
                }
            } else if rule.vectors.is_empty() {
                return fail(format!("move rule {number} needs at least one vector"));
            }
            if rule.same_color && rule.kind != MoveKind::Teleport {
                return fail(format!(
                    "move rule {number} sets same_color but only teleport rules use it"
                ));
            }
            if rule.vectors.contains(&[0, 0]) {
                return fail(format!("move rule {number} contains the null vector [0, 0]"));
            }
            if rule.max != 0 && rule.kind == MoveKind::Leap {
                return fail(format!(
                    "move rule {number} sets max = {} but max only applies to slide, hop, bent, path and jump rules",
                    rule.max
                ));
            }
            if rule.multi && rule.kind != MoveKind::Jump {
                return fail(format!(
                    "move rule {number} sets multi = true but only jump rules jump more than once"
                ));
            }
            if rule.multi && rule.max != 0 {
                return fail(format!(
                    "move rule {number} jumps several pieces (multi = true), which needs max = 0"
                ));
            }
            if rule.kind == MoveKind::Jump && rule.mode != MoveMode::Capture {
                return fail(format!(
                    "move rule {number} is a jump, which only captures: it needs mode = \"capture\""
                ));
            }
            if rule.kind == MoveKind::Path {
                if !(1..=MAX_PATH).contains(&rule.max) {
                    return fail(format!(
                        "move rule {number} is a path and needs max between 1 and {MAX_PATH} (the number of steps)"
                    ));
                }
                if rule.vectors.iter().any(|&[f, r]| f.abs() > 1 || r.abs() > 1) {
                    return fail(format!(
                        "move rule {number} is a path: its vectors must be single king steps"
                    ));
                }
                if rule.turn == Some(Turn::Fan) && rule.vectors.iter().any(|&[f, r]| f != 0 && r != 0) {
                    return fail(format!(
                        "move rule {number} fans out, which needs straight first steps (no diagonal vectors)"
                    ));
                }
            }
            if rule.min != 0 && !matches!(rule.kind, MoveKind::Slide | MoveKind::Bent) {
                return fail(format!(
                    "move rule {number} sets min = {} but min only applies to slide and bent rules",
                    rule.min
                ));
            }
            if rule.max != 0 && rule.min > rule.max {
                return fail(format!(
                    "move rule {number} sets min = {} above max = {}",
                    rule.min, rule.max
                ));
            }
            match (rule.kind, rule.turn) {
                (MoveKind::Bent, None | Some(Turn::Fan)) => {
                    return fail(format!(
                        "move rule {number} is bent and needs turn = \"orthogonal\" or \"diagonal\""
                    ));
                }
                (MoveKind::Path, Some(Turn::Orthogonal | Turn::Diagonal)) => {
                    return fail(format!(
                        "move rule {number} is a path: its only turn is \"fan\" (or none: any step each time)"
                    ));
                }
                (MoveKind::Bent | MoveKind::Path, Some(_)) | (_, None) => {}
                (_, Some(_)) => {
                    return fail(format!(
                        "move rule {number} sets turn but only bent and path rules turn"
                    ));
                }
            }
            if rule.lame && rule.kind != MoveKind::Leap {
                return fail(format!(
                    "move rule {number} sets lame = true but only leap rules can be lame"
                ));
            }
            if rule.royal_only && rule.mode != MoveMode::Capture {
                return fail(format!(
                    "move rule {number} sets royal_only = true and therefore needs mode = \"capture\""
                ));
            }
            let captures = rule.mode != MoveMode::Move && matches!(rule.kind, MoveKind::Leap | MoveKind::Slide);
            for (set, what) in [(rule.remote.is_some(), "remote"), (!rule.targets.is_empty(), "targets")] {
                if set && !captures {
                    return fail(format!(
                        "move rule {number} sets {what}, which only applies to leaps and slides that capture"
                    ));
                }
            }
            if !rule.blocked_by.is_empty() && rule.kind != MoveKind::Slide {
                return fail(format!(
                    "move rule {number} sets blocked_by but only slides have pieces in their way"
                ));
            }
            if !rule.shuns.is_empty() && rule.kind != MoveKind::Hop {
                return fail(format!("move rule {number} sets shuns but only hops jump over a piece"));
            }
            if rule.again.is_some() {
                if rule.kind != MoveKind::Leap || rule.vectors.iter().any(|&[f, r]| f.abs() > 1 || r.abs() > 1) {
                    return fail(format!(
                        "move rule {number} sets again, which only applies to leaps of one square"
                    ));
                }
                let one_move = [
                    (self.steps > 1, "steps"),
                    (self.moves_again, "moves_again"),
                    (self.copies.is_some(), "copies"),
                    (self.returns, "returns"),
                    (self.perishes, "perishes"),
                    (!self.becomes.is_empty(), "becomes"),
                ];
                if let Some((_, what)) = one_move.iter().find(|(set, _)| *set) {
                    return fail(format!(
                        "move rule {number} sets again, which cannot be combined with {what}"
                    ));
                }
            }
            for (label, zone) in [("from_zone", &rule.from_zone), ("to_zone", &rule.to_zone)] {
                if !zone.is_empty() && !is_piece_id(zone) {
                    return fail(format!("move rule {number}: {label} '{zone}' is not a valid zone id"));
                }
            }
        }
        Ok(())
    }
}
