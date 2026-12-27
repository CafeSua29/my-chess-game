//! Where a game puts its map (roadmap 34): every tile and every end of a portal falls on a square
//! of its own, drawn at random anywhere on the board, without an image for the other side.
//!
//! What stands in the way of a piece, holds it or kills it only goes on squares that are empty at
//! the start, and never next to a royal piece. A portal, and a tile that changes nothing for the
//! piece standing on it (a forest, a watchtower…), may also lie under a piece of the starting
//! armies. Every player has one of each object and an equal share of the terrain on their own part
//! of the board, each on a square of its own; portals go anywhere.

use crate::players::{Geometry, grid_apart};
use crate::rng::Rng;
use crate::tile::{Access, TileDef};
use crate::types::Square;

/// Closest two ends of a portal come to each other, in king steps, when there is a choice.
const PORTAL_REACH: u8 = 3;

/// The squares of a board before anything is laid.
#[derive(Debug, Clone, Default)]
pub(crate) struct Floor {
    /// Empty at the start: anything may lie there.
    pub empty: Vec<Square>,
    /// Under a piece of a starting army: only what changes nothing for that piece.
    pub under: Vec<Square>,
    /// Next to a royal piece: nothing that blocks, holds or kills.
    pub near_royal: Vec<Square>,
    /// The part of the board that is each player's.
    pub homes: Vec<Vec<Square>>,
    pub grid: Grid,
}

/// The grid of a board, which says how far apart two squares are.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Grid {
    pub geometry: Geometry,
    pub width: u8,
    pub height: u8,
}

impl Grid {
    pub(crate) fn apart(self, a: Square, b: Square) -> u8 {
        grid_apart(self.geometry, a, b, self.width, self.height)
    }

    /// The squares within a king step of `centers`, those included.
    pub(crate) fn around(self, centers: &[Square]) -> Vec<Square> {
        (0..self.height)
            .flat_map(|rank| (0..self.width).map(move |file| Square::new(file, rank)))
            .filter(|&square| centers.iter().any(|&center| self.apart(square, center) <= 1))
            .collect()
    }
}

/// What the rules of a game lay.
#[derive(Debug, Clone, Default)]
pub(crate) struct Load<'a> {
    /// Every player gets one of each, when there is room.
    pub objects: Vec<&'a TileDef>,
    /// Kinds of terrain, drawn square by square.
    pub terrain: Vec<&'a TileDef>,
    /// How many squares of terrain.
    pub count: usize,
    /// Pairs of portals for each player.
    pub portals: usize,
    /// More objects, one for every player from each entry, and more pairs of portals for each: the
    /// amounts the players asked for (roadmap 36). They are laid after the usual ones, only when
    /// everybody can have theirs.
    pub more: Vec<&'a TileDef>,
    pub more_portals: usize,
    /// How many places the portals go round after the first.
    pub stops: usize,
    /// How many squares of each player change during the game, for each event (roadmap 40).
    pub events: Vec<usize>,
}

/// A map drawn by [`lay`].
#[derive(Debug, Clone, Default)]
pub(crate) struct Laid<'a> {
    pub tiles: Vec<(Square, &'a str)>,
    pub portals: Vec<(Square, Square)>,
    pub stops: Vec<Vec<(Square, Square)>>,
    /// The squares of each event: empty at the start, and plain until it happens.
    pub events: Vec<Vec<Square>>,
}

/// Whether `tile` may lie under a piece at the start: it neither keeps pieces out nor stops them,
/// and does nothing to the one standing there.
fn is_gentle(tile: &TileDef) -> bool {
    tile.enter == Access::All
        && tile.pass == Access::All
        && tile.explodes == 0
        && tile.broken_by.is_empty()
        && !tile.slows
        && tile.drift.is_none()
        && tile.transforms_to.is_empty()
        && !tile.switch
        && tile.flips_to.is_empty()
        && !tile.fatal
}

/// Whether `tile` does something in a game: one that only lets pieces see further is nothing
/// without the fog.
pub(crate) fn has_a_use(tile: &TileDef, fog: bool) -> bool {
    fog || tile.sight == 0
        || !is_gentle(tile)
        || tile.conceals
        || tile.sanctuary
        || !tile.trodden_to.is_empty()
        || !tile.crumbles_to.is_empty()
}

/// The squares left while a map is drawn.
struct Left<'f> {
    floor: &'f Floor,
    empty: Vec<Square>,
    under: Vec<Square>,
    /// Empty squares that stay plain when there is a choice: a third, for the pieces to move on.
    plain: usize,
}

impl Left<'_> {
    fn new(floor: &Floor) -> Left<'_> {
        Left {
            floor,
            empty: floor.empty.clone(),
            under: floor.under.clone(),
            plain: floor.empty.len().div_ceil(3),
        }
    }

    /// Whether `number` more things may go on the empty squares; the first of each thing goes there
    /// anyhow.
    fn has_room(&self, number: usize) -> bool {
        self.empty.len() >= self.plain + number
    }

    fn open(&self, gentle: bool) -> Vec<Square> {
        if gentle {
            self.empty.iter().chain(&self.under).copied().collect()
        } else {
            self.empty
                .iter()
                .copied()
                .filter(|square| !self.floor.near_royal.contains(square))
                .collect()
        }
    }

    fn remove(&mut self, square: Square) {
        self.empty.retain(|&other| other != square);
        self.under.retain(|&other| other != square);
    }

    /// A square for a tile, on the part of the board of player `home` when there is one left.
    fn take(&mut self, gentle: bool, home: usize, rng: &mut Rng) -> Option<Square> {
        let mut open = self.open(gentle);
        if let Some(home) = self.floor.homes.get(home)
            && open.iter().any(|square| home.contains(square))
        {
            open.retain(|square| home.contains(square));
        }
        if open.is_empty() {
            return None;
        }
        let square = open[rng.index(open.len())];
        self.remove(square);
        Some(square)
    }

    /// Two squares for the ends of a portal.
    fn join(&mut self, rng: &mut Rng) -> Option<(Square, Square)> {
        let open = self.open(true);
        let apart = |a: Square, b: Square| self.floor.grid.apart(a, b);
        for reach in (2..=PORTAL_REACH).rev() {
            let starts: Vec<Square> = open
                .iter()
                .copied()
                .filter(|&a| open.iter().any(|&b| apart(a, b) >= reach))
                .collect();
            if starts.is_empty() {
                continue;
            }
            let a = starts[rng.index(starts.len())];
            let ends: Vec<Square> = open.iter().copied().filter(|&b| apart(a, b) >= reach).collect();
            let b = ends[rng.index(ends.len())];
            self.remove(a);
            self.remove(b);
            return Some((a, b));
        }
        None
    }
}

/// Draws a map: the first of every object and portal, then the ones of the other players and the
/// terrain as far as there is room. `Err` names what found no square at all.
pub(crate) fn lay<'a>(floor: &Floor, load: &Load<'a>, rng: &mut Rng) -> Result<Laid<'a>, String> {
    let players = floor.homes.len().max(1);
    let mut left = Left::new(floor);
    let mut laid = Laid::default();
    // What needs an empty square goes first; who gets the first of a kind is drawn, for boards
    // without room for everybody's.
    let mut objects = load.objects.clone();
    objects.sort_by_key(|tile| is_gentle(tile));
    let first: Vec<usize> = objects.iter().map(|_| rng.index(players)).collect();
    for round in 0..players {
        for (tile, first) in objects.iter().zip(&first) {
            if round > 0 && !left.has_room(1) {
                break;
            }
            match left.take(is_gentle(tile), (first + round) % players, rng) {
                Some(square) => laid.tiles.push((square, &tile.id)),
                None if round == 0 => return Err(format!("no room left on the board for {}", tile.id)),
                None => {}
            }
        }
        for _ in 0..load.portals {
            if round > 0 && !left.has_room(1) {
                break;
            }
            match left.join(rng) {
                Some(pair) => laid.portals.push(pair),
                None if round == 0 => return Err("no room left on the board for a portal".to_string()),
                None => {}
            }
        }
    }
    for &tile in &load.more {
        if !left.has_room(players) {
            break;
        }
        let first = rng.index(players);
        let squares: Vec<Square> = (0..players)
            .map_while(|seat| left.take(is_gentle(tile), (first + seat) % players, rng))
            .collect();
        if squares.len() == players {
            laid.tiles
                .extend(squares.into_iter().map(|square| (square, tile.id.as_str())));
        }
    }
    for _ in 0..load.more_portals * players {
        if !left.has_room(2) {
            break;
        }
        laid.portals.extend(left.join(rng));
    }
    for &each in &load.events {
        let first = rng.index(players);
        let squares: Vec<Square> = (0..each * players)
            .map_while(|number| left.take(false, (first + number) % players, rng))
            .collect();
        if squares.len() < each * players {
            return Err("no room left on the board for what changes during the game".to_string());
        }
        laid.events.push(squares);
    }
    if !load.terrain.is_empty() {
        let first = rng.index(players);
        for number in 0..load.count {
            // As many for everybody: another round only starts with room for all of it.
            let round = if number % players == 0 { players } else { 1 };
            if number > 0 && !left.has_room(round) {
                break;
            }
            let tile = load.terrain[rng.index(load.terrain.len())];
            match left.take(is_gentle(tile), (first + number) % players, rng) {
                Some(square) => laid.tiles.push((square, &tile.id)),
                None if laid.tiles.is_empty() && laid.portals.is_empty() => {
                    return Err(format!("no room left on the board for {}", tile.id));
                }
                None => break,
            }
        }
    }
    // Every stop is drawn afresh from the squares without a tile, now or later.
    for _ in 0..load.stops {
        let mut left = Left::new(floor);
        for &square in laid
            .tiles
            .iter()
            .map(|(square, _)| square)
            .chain(laid.events.iter().flatten())
        {
            left.remove(square);
        }
        let stop: Vec<(Square, Square)> = laid.portals.iter().filter_map(|_| left.join(rng)).collect();
        laid.stops
            .push(if stop.is_empty() { laid.portals.clone() } else { stop });
    }
    Ok(laid)
}

/// The ranks a river runs along, in `dry`, the ranks nothing stands or lies on: two next to each
/// other, or one when fewer than four are dry, a dry rank left on each side when that is possible.
/// `None` without a dry rank.
pub(crate) fn river_ranks(dry: &[u8], rng: &mut Rng) -> Option<Vec<u8>> {
    let is_dry = |rank: u8| dry.contains(&rank);
    if dry.len() < 4 {
        return (!dry.is_empty()).then(|| vec![dry[rng.index(dry.len())]]);
    }
    let pairs: Vec<u8> = dry.iter().copied().filter(|&rank| is_dry(rank + 1)).collect();
    let banks: Vec<u8> = pairs
        .iter()
        .copied()
        .filter(|&rank| rank > 0 && is_dry(rank - 1) && is_dry(rank + 2))
        .collect();
    let choice = if banks.is_empty() { pairs } else { banks };
    if choice.is_empty() {
        return Some(vec![dry[rng.index(dry.len())]]);
    }
    let rank = choice[rng.index(choice.len())];
    Some(vec![rank, rank + 1])
}

/// The files of a river left dry: one for every four files, none next to another.
pub(crate) fn fords(width: u8, rng: &mut Rng) -> Vec<u8> {
    let mut fords: Vec<u8> = Vec::new();
    let mut files: Vec<u8> = (0..width).collect();
    while fords.len() < usize::from((width / 4).max(1)) && !files.is_empty() {
        let file = files.remove(rng.index(files.len()));
        if fords.iter().all(|ford| ford.abs_diff(file) > 1) {
            fords.push(file);
        }
    }
    fords
}

/// A piece at the start, for [`Floor`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Standing {
    pub square: Square,
    pub royal: bool,
}

impl Floor {
    /// The floor of a rectangle for two, with `pieces` on it. `usable` says which squares take
    /// anything; `under`: whether something may lie under a piece; `castles`: whether the ranks of
    /// the royal pieces stay clear, so that castling is not disturbed.
    pub(crate) fn facing(
        width: u8,
        height: u8,
        pieces: &[Standing],
        usable: &dyn Fn(Square) -> bool,
        under: bool,
        castles: bool,
    ) -> Floor {
        let royals: Vec<Square> = pieces
            .iter()
            .filter(|standing| standing.royal)
            .map(|standing| standing.square)
            .collect();
        let clear = |square: Square| castles && royals.iter().any(|royal| royal.rank == square.rank);
        let squares = || (0..height).flat_map(move |rank| (0..width).map(move |file| Square::new(file, rank)));
        let taken = |square: Square| pieces.iter().any(|standing| standing.square == square);
        let (occupied, empty): (Vec<Square>, Vec<Square>) = squares()
            .filter(|&square| usable(square) && !clear(square))
            .partition(|&square| taken(square));
        let half = |mine: bool| -> Vec<Square> {
            squares()
                .filter(|square| {
                    let rank = if mine { square.rank } else { height - 1 - square.rank };
                    u16::from(rank) * 2 < u16::from(height)
                })
                .collect()
        };
        let grid = Grid {
            geometry: Geometry::Square,
            width,
            height,
        };
        Floor {
            empty,
            under: if under {
                occupied.into_iter().filter(|square| !royals.contains(square)).collect()
            } else {
                Vec::new()
            },
            near_royal: grid.around(&royals),
            homes: vec![half(true), half(false)],
            grid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(id: &str, more: &str) -> TileDef {
        TileDef::from_toml(&format!("id = \"{id}\"\nname = \"{id}\"\nsymbol = \"#\"\n{more}")).expect("a tile")
    }

    const EIGHT: Grid = Grid {
        geometry: Geometry::Square,
        width: 8,
        height: 8,
    };

    fn floor() -> Floor {
        let squares = |ranks: std::ops::Range<u8>| -> Vec<Square> {
            ranks
                .flat_map(|rank| (0..8).map(move |file| Square::new(file, rank)))
                .collect()
        };
        Floor {
            empty: squares(2..6),
            under: squares(1..2).into_iter().chain(squares(6..7)).collect(),
            near_royal: EIGHT.around(&[Square::new(4, 3)]),
            homes: vec![squares(0..4), squares(4..8)],
            grid: EIGHT,
        }
    }

    #[test]
    fn what_blocks_goes_on_empty_squares_away_from_the_royal_pieces() {
        let floor = floor();
        let rock = tile("rock", "enter = \"none\"\npass = \"none\"");
        let tower = tile("watchtower", "sight = 3");
        let load = Load {
            objects: vec![&tower, &rock],
            terrain: vec![&rock],
            count: 6,
            portals: 1,
            stops: 2,
            ..Load::default()
        };
        let mut under = 0;
        for seed in 0..200 {
            let laid = lay(&floor, &load, &mut Rng::new(seed)).expect("room");
            assert_eq!(laid.tiles.len(), 10, "seed {seed}");
            assert_eq!(laid.portals.len(), 2, "seed {seed}");
            assert_eq!(laid.stops.len(), 2, "seed {seed}");
            let mut seen: Vec<Square> = Vec::new();
            for &(square, id) in &laid.tiles {
                assert!(!seen.contains(&square), "seed {seed}: {square} twice");
                seen.push(square);
                if id == "rock" {
                    assert!(floor.empty.contains(&square), "seed {seed}: {square}");
                    assert!(!floor.near_royal.contains(&square), "seed {seed}: {square}");
                } else {
                    under += usize::from(floor.under.contains(&square));
                }
            }
            // One of each object on each half.
            for home in &floor.homes {
                let towers = laid
                    .tiles
                    .iter()
                    .filter(|(square, id)| *id == "watchtower" && home.contains(square));
                assert_eq!(towers.count(), 1, "seed {seed}");
            }
            for &(a, b) in laid.portals.iter().chain(laid.stops.iter().flatten()) {
                assert!(EIGHT.apart(a, b) >= PORTAL_REACH, "seed {seed}: {a}-{b}");
                assert!(laid.tiles.iter().all(|&(square, _)| square != a && square != b));
            }
        }
        assert!(under > 40, "gentle tiles lie under the armies too: {under} of 400");
    }

    #[test]
    fn a_crowded_board_takes_the_first_of_everything_and_keeps_room_to_move() {
        let rock = tile("rock", "enter = \"none\"\npass = \"none\"");
        let bomb = tile("bomb", "explodes = 1");
        let floor = Floor {
            empty: (0..6).map(|file| Square::new(file, 2)).collect(),
            homes: vec![Vec::new(), Vec::new()],
            ..Floor::default()
        };
        let load = Load {
            objects: vec![&bomb, &rock],
            terrain: vec![&rock],
            count: 6,
            portals: 1,
            ..Load::default()
        };
        for seed in 0..50 {
            let laid = lay(&floor, &load, &mut Rng::new(seed)).expect("room for one of each");
            assert!(laid.tiles.iter().any(|(_, id)| *id == "bomb"), "seed {seed}");
            assert!(laid.tiles.iter().any(|(_, id)| *id == "rock"), "seed {seed}");
            assert_eq!(laid.portals.len(), 1, "seed {seed}");
            assert!(laid.tiles.len() + 2 * laid.portals.len() <= 5, "seed {seed}: {laid:?}");
        }
        let none = Floor {
            homes: vec![Vec::new(), Vec::new()],
            ..Floor::default()
        };
        let error = lay(&none, &load, &mut Rng::new(1)).expect_err("no square at all");
        assert!(error.contains("no room left"), "{error}");
    }

    #[test]
    fn more_of_a_kind_comes_for_every_player_or_for_none() {
        let bomb = tile("bomb", "explodes = 1");
        let floor = floor();
        let load = Load {
            objects: vec![&bomb],
            more: vec![&bomb, &bomb],
            more_portals: 2,
            portals: 1,
            ..Load::default()
        };
        for seed in 0..100 {
            let laid = lay(&floor, &load, &mut Rng::new(seed)).expect("room");
            for home in &floor.homes {
                let bombs = laid.tiles.iter().filter(|(square, _)| home.contains(square)).count();
                assert_eq!(bombs, 3, "seed {seed}");
            }
            assert_eq!(laid.portals.len(), 6, "seed {seed}");
        }
        // Twelve empty squares of which four stay plain: a second bomb for each, no third.
        let crowded = Floor {
            empty: (0..12).map(|file| Square::new(file % 8, file / 8 * 4)).collect(),
            homes: floor.homes.clone(),
            ..Floor::default()
        };
        let rock = tile("rock", "enter = \"none\"\npass = \"none\"");
        let load = Load {
            objects: vec![&bomb, &rock],
            more: vec![&bomb, &rock, &bomb, &rock],
            ..Load::default()
        };
        for seed in 0..100 {
            let laid = lay(&crowded, &load, &mut Rng::new(seed)).expect("room");
            for id in ["bomb", "rock"] {
                let of_it = laid.tiles.iter().filter(|(_, other)| *other == id).count();
                assert_eq!(of_it % 2, 0, "seed {seed}: {of_it} of {id}");
            }
            assert_eq!(laid.tiles.len(), 8, "seed {seed}");
        }
    }

    #[test]
    fn a_river_leaves_its_banks_dry_when_it_can() {
        let mut ranks = std::collections::BTreeSet::new();
        for seed in 0..60 {
            let river = river_ranks(&[2, 3, 4, 5, 6, 7], &mut Rng::new(seed)).expect("a river");
            assert_eq!(river.len(), 2);
            assert_eq!(river[1], river[0] + 1);
            ranks.insert(river[0]);
            let one = river_ranks(&[4, 5], &mut Rng::new(seed)).expect("a river");
            assert_eq!(one.len(), 1);
        }
        assert_eq!(ranks.into_iter().collect::<Vec<_>>(), [3, 4, 5]);
        assert!(river_ranks(&[], &mut Rng::new(1)).is_none());
    }
}
