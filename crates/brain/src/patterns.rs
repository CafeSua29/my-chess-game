//! The mates of xiangqi that have a name (roadmap 49), told from the last position alone. They are the
//! themes of its puzzles: `chess-cli puzzles` writes them down, and a test holds the files against this.

use chess_core::{GameState, Move, Variant};

/// Ids of the patterns, in the order they are told.
pub const PATTERNS: [&str; 14] = [
    "horse_cannon",
    "double_cannon",
    "smothered",
    "iron_bolt",
    "heaven_earth",
    "double_chariot",
    "trough_horse",
    "corner_horse",
    "angler_horse",
    "high_horse",
    "discovered_horse",
    "two_soldiers",
    "face_to_face",
    "stalemate",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    General,
    Advisor,
    Elephant,
    Horse,
    Chariot,
    Cannon,
    Soldier,
}

/// A point as the winner sees it: the file, and the rank from its own side. The lost general stands on
/// ranks 7 to 9.
type Point = (i8, i8);

const FILES: i8 = 9;
const RANKS: i8 = 10;
/// The middle file, and the last rank.
const MIDDLE: i8 = 4;
const LAST: i8 = 9;

/// The pieces on the points, each with whether it is the winner's.
#[derive(Clone)]
struct Points([Option<(Kind, bool)>; 90]);

impl Points {
    fn place((file, rank): Point) -> Option<usize> {
        let inside = (0..FILES).contains(&file) && (0..RANKS).contains(&rank);
        inside.then(|| usize::try_from(rank * FILES + file).unwrap_or(0))
    }

    fn get(&self, point: Point) -> Option<(Kind, bool)> {
        Self::place(point).and_then(|place| self.0[place])
    }

    fn set(&mut self, point: Point, piece: Option<(Kind, bool)>) {
        if let Some(place) = Self::place(point) {
            self.0[place] = piece;
        }
    }

    /// The points of the winner's pieces of `kind`.
    fn own(&self, kind: Kind) -> impl Iterator<Item = Point> + '_ {
        (0..RANKS)
            .flat_map(|rank| (0..FILES).map(move |file| (file, rank)))
            .filter(move |&point| self.get(point) == Some((kind, true)))
    }

    /// The points strictly between two on one line; `None` when they are on none.
    fn between(from: Point, to: Point) -> Option<Vec<Point>> {
        if from == to || (from.0 != to.0 && from.1 != to.1) {
            return None;
        }
        let step = ((to.0 - from.0).signum(), (to.1 - from.1).signum());
        let mut out = Vec::new();
        let mut at = (from.0 + step.0, from.1 + step.1);
        while at != to {
            out.push(at);
            at = (at.0 + step.0, at.1 + step.1);
        }
        Some(out)
    }

    /// What stands between two points on one line.
    fn screens(&self, from: Point, to: Point) -> Option<Vec<Point>> {
        let mut between = Self::between(from, to)?;
        between.retain(|&point| self.get(point).is_some());
        Some(between)
    }

    /// Whether the winner's piece at `from` attacks `to`.
    fn hits(&self, from: Point, to: Point) -> bool {
        let Some((kind, true)) = self.get(from) else {
            return false;
        };
        let (files, ranks) = (to.0 - from.0, to.1 - from.1);
        match kind {
            Kind::Chariot => self.screens(from, to).is_some_and(|screens| screens.is_empty()),
            Kind::Cannon => self.screens(from, to).is_some_and(|screens| screens.len() == 1),
            Kind::General => files == 0 && self.screens(from, to).is_some_and(|screens| screens.is_empty()),
            Kind::Horse => {
                let leg = match (files.abs(), ranks.abs()) {
                    (2, 1) => (from.0 + files / 2, from.1),
                    (1, 2) => (from.0, from.1 + ranks / 2),
                    _ => return false,
                };
                self.get(leg).is_none()
            }
            // Sideways only beyond the river.
            Kind::Soldier => (files, ranks) == (0, 1) || (from.1 >= RANKS / 2 && files.abs() == 1 && ranks == 0),
            // They never come near the other palace.
            Kind::Advisor | Kind::Elephant => false,
        }
    }

    /// The winner's pieces that attack `to`.
    fn attackers(&self, to: Point) -> Vec<Point> {
        (0..RANKS)
            .flat_map(|rank| (0..FILES).map(move |file| (file, rank)))
            .filter(|&from| self.hits(from, to))
            .collect()
    }
}

/// The patterns the game was won with: `end` is the position after `last`, the winner's last move.
/// Empty for other games than xiangqi, and for a mate without a name.
pub fn mate_patterns(variant: &Variant, end: &GameState, last: &Move) -> Vec<&'static str> {
    let loser = end.to_move;
    let turned = loser == chess_core::Color::White;
    let point = |file: u8, rank: u8| -> Option<Point> {
        let (file, rank) = (i8::try_from(file).ok()?, i8::try_from(rank).ok()?);
        Some((file, if turned { LAST - rank } else { rank }))
    };
    let mut board = Points([None; 90]);
    let mut king = None;
    if (variant.width, variant.height) != (9, 10) {
        return Vec::new();
    }
    for (square, piece) in end.board.pieces() {
        let kind = match variant.kind(piece.kind).id.as_str() {
            "general" => Kind::General,
            "advisor" => Kind::Advisor,
            "elephant" => Kind::Elephant,
            "horse" => Kind::Horse,
            "chariot" => Kind::Chariot,
            "cannon" => Kind::Cannon,
            "soldier" => Kind::Soldier,
            _ => return Vec::new(),
        };
        let Some(at) = point(square.file, square.rank) else {
            return Vec::new();
        };
        board.set(at, Some((kind, piece.color != loser)));
        if kind == Kind::General && piece.color == loser {
            king = Some(at);
        }
    }
    let (Some(king), Some(from), Some(to)) = (
        king,
        point(last.from.file, last.from.rank),
        point(last.to.file, last.to.rank),
    ) else {
        return Vec::new();
    };
    let checkers = board.attackers(king);
    if checkers.is_empty() {
        return vec!["stalemate"];
    }
    let is = |at: &Point, kind: Kind| board.get(*at) == Some((kind, true));

    // The points the general could step to if the winner did not attack them, with who does.
    let escapes: Vec<Vec<Point>> = [(0, 1), (0, -1), (1, 0), (-1, 0)]
        .into_iter()
        .map(|(files, ranks)| (king.0 + files, king.1 + ranks))
        .filter(|&(file, rank)| (3..=5).contains(&file) && (7..=LAST).contains(&rank))
        .filter(|&step| board.get(step).is_none_or(|(_, own)| own))
        .map(|step| {
            let mut after = board.clone();
            after.set(king, None);
            after.set(step, Some((Kind::General, false)));
            after.attackers(step)
        })
        .collect();
    // Without this piece the general would have a way out, or it gives the check.
    let holds = |at: Point| checkers.contains(&at) || escapes.iter().any(|attackers| attackers == &[at]);

    let mut found: Vec<&'static str> = Vec::new();
    let mut add = |name: &'static str, is_so: bool| {
        if is_so {
            found.push(name);
        }
    };
    // A cannon, and what it jumps to give the check.
    let over: Vec<(Option<(Kind, bool)>, Point)> = checkers
        .iter()
        .filter(|at| is(at, Kind::Cannon))
        .filter_map(|&at| board.screens(at, king)?.first().copied())
        .map(|screen| (board.get(screen), screen))
        .collect();
    let away = |(file, rank): Point| (file - king.0).abs() + (rank - king.1).abs();
    add(
        "horse_cannon",
        over.iter()
            .any(|&(piece, screen)| piece == Some((Kind::Horse, true)) && away(screen) == 2),
    );
    add(
        "double_cannon",
        over.iter().any(|&(piece, _)| piece == Some((Kind::Cannon, true))),
    );
    add(
        "smothered",
        over.iter().any(|&(piece, screen)| {
            matches!(piece, Some((Kind::Advisor | Kind::Elephant, false))) && away(screen) == 1
        }),
    );
    let home = king == (MIDDLE, LAST);
    let cannons: Vec<Point> = board.own(Kind::Cannon).collect();
    let central = cannons.iter().any(|&(file, rank)| file == MIDDLE && rank < king.1);
    add(
        "iron_bolt",
        home && central
            && checkers.iter().any(|&(file, rank)| {
                (file - MIDDLE).abs() == 1
                    && rank == LAST
                    && (is(&(file, rank), Kind::Chariot) || is(&(file, rank), Kind::Soldier))
            }),
    );
    add(
        "heaven_earth",
        home && central && cannons.iter().any(|&(file, rank)| file != MIDDLE && rank == LAST),
    );
    let chariots: Vec<Point> = board.own(Kind::Chariot).collect();
    add(
        "double_chariot",
        chariots.len() == 2 && chariots.iter().any(|at| checkers.contains(at)) && chariots.iter().all(|&at| holds(at)),
    );
    let horse_at = |file: i8, rank: i8| {
        [MIDDLE - file, MIDDLE + file]
            .into_iter()
            .any(|file| is(&(file, rank), Kind::Horse) && holds((file, rank)))
    };
    add("trough_horse", horse_at(2, 8));
    add("corner_horse", horse_at(1, 7));
    add("angler_horse", horse_at(2, 7));
    add("high_horse", horse_at(2, 6));
    // The horse steps out of the way of its chariot.
    add(
        "discovered_horse",
        is(&to, Kind::Horse)
            && checkers.iter().any(|&at| {
                is(&at, Kind::Chariot) && Points::between(at, king).is_some_and(|between| between.contains(&from))
            }),
    );
    add(
        "two_soldiers",
        [MIDDLE - 1, MIDDLE + 1]
            .into_iter()
            .all(|file| is(&(file, 8), Kind::Soldier)),
    );
    add("face_to_face", board.own(Kind::General).any(holds));
    found
}
