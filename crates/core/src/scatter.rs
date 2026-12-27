//! Terrain drawn for each game of a variant written by hand (`[scatter]`, roadmap 33): the tiles go
//! on plain squares anywhere on the board (roadmap 34, see [`crate::lay`]), from the seed of the
//! game. The same seed always gives the same map. Before roadmap 34 they went on the squares between
//! the two armies, the half of each side the mirror image of the other's.
//!
//! Since roadmap 37 any number of players may play on it, on a board of any shape: every player gets
//! the same amount on the squares closest to their own royal pieces. The squares that a terrain
//! event changes and those where a portal ever opens stay plain.
//!
//! Since roadmap 40 the portals, the places they go round and the squares that change during the game
//! are drawn as well. When the tiles change stays in the file: it is the same in every game.

use serde::Deserialize;

use crate::board::Board;
use crate::compose::named_pairs;
use crate::error::CoreError;
use crate::lay::{self, Floor, Grid, Laid, Load, Standing};
use crate::movegen;
use crate::piece::PieceDef;
use crate::players::{Geometry, slice};
use crate::rng::Rng;
use crate::tile::{PLAIN_TILE, TileDef};
use crate::types::{Color, Square};
use crate::variant::{EventDef, PortalCycleDef, VOID_TILE, Variant, VariantDef};

/// Most of the free squares of a player that `[scatter] percent` may cover.
pub const MAX_SCATTER_PERCENT: u8 = 40;
/// Most pairs of portals for each player, and places they go round.
pub const MAX_SCATTER_PORTALS: u8 = 4;
pub const MAX_SCATTER_STOPS: u8 = 6;
/// Most squares of each player that one entry of `[[scatter.events]]` changes.
pub const MAX_SCATTER_CHANGES: u8 = 8;
/// How many maps are drawn before one through whose portals a piece can be taken at once is refused.
const PORTAL_TRIES: u64 = 32;
/// Mixed into the seed for the maps after the first.
const PORTAL_STREAM: u64 = 0x504F_5254_414C_5321;

/// The `[scatter]` table of a variant file.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScatterDef {
    /// Tiles drawn one by one, as many as `percent` of the free squares: with two players on a
    /// board of squares those between the armies, otherwise every empty square.
    #[serde(default)]
    pub terrain: Vec<String>,
    /// How many squares of terrain there are, in percent of the free squares.
    #[serde(default)]
    pub percent: u8,
    /// Tiles of which each player gets one on their part of the board, laid before the terrain.
    #[serde(default)]
    pub objects: Vec<String>,
    /// Pairs of two-way portals for each player, anywhere on the board (roadmap 40).
    #[serde(default)]
    pub portals: u8,
    /// How many places the portals of the game go round, the first one included, and after how many
    /// plies they move on: both or neither.
    #[serde(default)]
    pub portal_stops: u8,
    #[serde(default)]
    pub portal_every: u32,
    /// Squares that change during the game (roadmap 40).
    #[serde(default)]
    pub events: Vec<ScatterEvent>,
}

/// One `[[scatter.events]]` table: plain squares, drawn for each game, that turn into something at a
/// ply the file says.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScatterEvent {
    /// What they turn into.
    pub tile: String,
    /// How many squares of each player.
    pub count: u8,
    /// Once, at this ply; or again every so many plies, the first time at `first` (`every` without it).
    #[serde(default)]
    pub at_ply: Option<u32>,
    #[serde(default)]
    pub every: Option<u32>,
    #[serde(default)]
    pub first: Option<u32>,
    /// They turn plain again after this many plies. 0: they stay.
    #[serde(default)]
    pub lasts: u32,
}

impl ScatterDef {
    /// Whether something of the map moves or changes, which no game before roadmap 40 has.
    fn is_restless(&self) -> bool {
        self.portals > 0 || !self.events.is_empty()
    }

    fn check_portals(&self) -> Result<(), String> {
        if self.portals > MAX_SCATTER_PORTALS {
            return Err(format!(
                "[scatter] portals = {} is above {MAX_SCATTER_PORTALS}",
                self.portals
            ));
        }
        if (self.portal_stops > 0) != (self.portal_every > 0) || self.portal_stops == 1 {
            return Err("[scatter] portal_stops (2 or more) and portal_every go together".to_string());
        }
        if self.portal_stops > MAX_SCATTER_STOPS {
            return Err(format!(
                "[scatter] portal_stops = {} is above {MAX_SCATTER_STOPS}",
                self.portal_stops
            ));
        }
        if self.portal_stops > 0 && self.portals == 0 {
            return Err("[scatter] portal_stops needs portals to move".to_string());
        }
        Ok(())
    }
}

impl ScatterEvent {
    fn check(&self) -> Result<(), String> {
        let fail = |what: &str| Err(format!("[[scatter.events]] of '{}': {what}", self.tile));
        if self.count == 0 || self.count > MAX_SCATTER_CHANGES {
            return fail(&format!("count must be between 1 and {MAX_SCATTER_CHANGES}"));
        }
        if self.at_ply.is_some() == self.every.is_some() {
            return fail("needs at_ply or every, one of them");
        }
        if self.first.is_some() && self.every.is_none() {
            return fail("first only goes with every");
        }
        if [self.at_ply, self.every, self.first].contains(&Some(0)) {
            return fail("at_ply, every and first must be at least 1");
        }
        if self.every.is_some_and(|every| self.lasts >= every) {
            return fail("lasts must be less than every, or the squares would never be plain again");
        }
        Ok(())
    }

    /// The events of a game where these are the squares.
    fn written(&self, squares: &[Square]) -> Vec<EventDef> {
        let event = |after: u32, tile: &str| EventDef {
            at_ply: self.at_ply.map(|at| at.saturating_add(after)),
            every: self.every,
            first: self
                .every
                .map(|every| self.first.unwrap_or(every).saturating_add(after)),
            set: squares
                .iter()
                .map(|square| [square.to_string(), tile.to_string()])
                .collect(),
        };
        let mut events = vec![event(0, &self.tile)];
        if self.lasts > 0 {
            events.push(event(self.lasts, PLAIN_TILE));
        }
        events
    }
}

/// Checks a `[scatter]` table before any map is drawn.
pub(crate) fn check(rules: &ScatterDef, tiles: &[TileDef]) -> Result<(), String> {
    rules.check_portals()?;
    if rules.terrain.is_empty() && rules.objects.is_empty() && !rules.is_restless() {
        return Err("[scatter] lays nothing: name terrain, objects, portals or events".to_string());
    }
    rules.events.iter().try_for_each(ScatterEvent::check)?;
    if rules.terrain.is_empty() != (rules.percent == 0) {
        return Err("[scatter] terrain and percent go together".to_string());
    }
    if rules.percent > MAX_SCATTER_PERCENT {
        return Err(format!(
            "[scatter] percent = {} is above {MAX_SCATTER_PERCENT}",
            rules.percent
        ));
    }
    let changes = rules.events.iter().map(|event| &event.tile);
    for id in rules.terrain.iter().chain(&rules.objects).chain(changes) {
        let tile = tiles
            .iter()
            .find(|tile| &tile.id == id)
            .ok_or_else(|| format!("[scatter] names the tile '{id}', which does not exist"))?;
        if tile.id == VOID_TILE {
            return Err("[scatter] cannot lay 'void': a hole is the shape of the board".to_string());
        }
        if tile.drift.is_some() {
            return Err(format!(
                "[scatter] cannot lay '{id}': it carries pieces one way, toward one of the sides"
            ));
        }
    }
    let deadly = |id: &str| {
        tiles
            .iter()
            .any(|tile| tile.id == id && (tile.explodes > 0 || tile.fatal))
    };
    if let Some(event) = rules.events.iter().find(|event| deadly(&event.tile)) {
        return Err(format!(
            "[[scatter.events]] of '{}': bombs and traps are only there from the start",
            event.tile
        ));
    }
    Ok(())
}

/// The variant of `def` with its `[scatter]` drawn from `seed`: the map of one game. A variant
/// without `[scatter]` is built as it is.
pub fn scattered(def: &VariantDef, pieces: &[PieceDef], tiles: &[TileDef], seed: u64) -> Result<Variant, CoreError> {
    draw(def, pieces, tiles, seed, false)
}

/// The same with the map as it was drawn before roadmap 34, each half the image of the other, for
/// the games saved then.
pub fn mirrored(def: &VariantDef, pieces: &[PieceDef], tiles: &[TileDef], seed: u64) -> Result<Variant, CoreError> {
    draw(def, pieces, tiles, seed, true)
}

fn draw(
    def: &VariantDef,
    pieces: &[PieceDef],
    tiles: &[TileDef],
    seed: u64,
    mirrored: bool,
) -> Result<Variant, CoreError> {
    let Some(rules) = &def.scatter else {
        return Variant::build(def, pieces, tiles);
    };
    let fail = |message: String| CoreError::InvalidData(format!("variant '{}': [scatter] {message}", def.id));
    let mut drawn = def.clone();
    drawn.scatter = None;
    if rules.portals > 0 && def.portal_cycle.is_some() {
        return Err(fail("portals do not go with a [portal_cycle] of the file".to_string()));
    }
    if rules.portal_stops > 0 && !def.portals.is_empty() {
        return Err(fail(
            "portal_stops would move the portals of the file as well".to_string(),
        ));
    }
    let plain = Variant::build(&drawn, pieces, tiles)?;
    let board = plain.initial_board();
    let height = def.height;
    // Two armies that face each other across a rectangle, as before roadmap 37.
    let facing = plain.players().len() == 2 && plain.geometry() == Geometry::Square;
    let kept = kept_plain(&plain);
    let usable = |square: Square| board.tile(square) == 0 && !kept.contains(&square);
    let tile = |id: &str| -> Result<&TileDef, CoreError> {
        tiles
            .iter()
            .find(|tile| tile.id == id)
            .ok_or_else(|| fail(format!("names the tile '{id}', which does not exist")))
    };
    let find = |ids: &[String]| ids.iter().map(|id| tile(id)).collect::<Result<Vec<_>, CoreError>>();
    let load = |count: usize| -> Result<Load, CoreError> {
        Ok(Load {
            objects: find(&rules.objects)?,
            terrain: find(&rules.terrain)?,
            count,
            portals: usize::from(rules.portals),
            stops: usize::from(rules.portal_stops.saturating_sub(1)),
            events: rules.events.iter().map(|event| usize::from(event.count)).collect(),
            ..Load::default()
        })
    };
    let finish = |laid: &Laid| write(&drawn, rules, &plain, &board, laid, pieces, tiles);
    let changing: usize = rules.events.iter().map(|event| usize::from(event.count)).sum();
    let steady = rules.objects.len() + changing;
    if !facing {
        let floor = shared_floor(&plain, &board, &usable).map_err(&fail)?;
        let players = floor.homes.len();
        let free = floor.empty.len() / players;
        let number = share(free, rules.percent);
        if free < steady + number {
            return Err(fail(format!(
                "has {free} free squares for each player, and lays {}",
                steady + number
            )));
        }
        return without_strikes(&floor, &load(players * number)?, seed, &fail, &finish);
    }
    let front = |color: Color| {
        let ranks = board
            .pieces()
            .filter(|(_, piece)| piece.color == color)
            .map(|(square, _)| square.rank);
        if color == Color::White {
            ranks.max()
        } else {
            ranks.min()
        }
    };
    let (Some(white), Some(black)) = (front(Color::White), front(Color::Black)) else {
        return Err(fail("needs pieces of both sides".to_string()));
    };
    let mirror = |square: Square| Square::new(square.file, height - 1 - square.rank);
    let free =
        |square: Square| square.rank > white && square.rank < black && board.get(square).is_none() && usable(square);
    // White's half, without the middle rank of a board of an odd height.
    let mut room: Vec<Square> = board
        .squares()
        .filter(|&square| u16::from(square.rank) * 2 + 1 < u16::from(height))
        .filter(|&square| free(square) && free(mirror(square)))
        .collect();
    let number = share(room.len(), rules.percent);
    if room.len() < steady + number {
        return Err(fail(format!(
            "has {} free squares in each half between the armies, and lays {}",
            room.len(),
            steady + number
        )));
    }
    if mirrored && !rules.is_restless() {
        let mut rng = Rng::new(seed);
        let mut half: Vec<(Square, &str)> = Vec::new();
        for id in &rules.objects {
            half.push((room.remove(rng.index(room.len())), id));
        }
        for _ in 0..number {
            let square = room.remove(rng.index(room.len()));
            half.push((square, &rules.terrain[rng.index(rules.terrain.len())]));
        }
        let tiles = half
            .into_iter()
            .flat_map(|(square, id)| [(square, id), (mirror(square), id)])
            .collect();
        return finish(&Laid {
            tiles,
            ..Laid::default()
        });
    }
    let standing: Vec<Standing> = board
        .pieces()
        .map(|(square, piece)| Standing {
            square,
            royal: plain.kind(piece.kind).royal,
        })
        .collect();
    let floor = Floor::facing(def.width, height, &standing, &usable, true, true);
    without_strikes(&floor, &load(2 * number)?, seed, &fail, &finish)
}

/// The first map drawn from `seed` on which nothing can be taken through a portal with the first
/// move. Without portals that is the first map.
fn without_strikes(
    floor: &Floor,
    load: &Load,
    seed: u64,
    fail: &dyn Fn(String) -> CoreError,
    finish: &dyn Fn(&Laid) -> Result<Variant, CoreError>,
) -> Result<Variant, CoreError> {
    for draw in 0..PORTAL_TRIES {
        let stream = if draw == 0 {
            seed
        } else {
            seed ^ PORTAL_STREAM.wrapping_mul(draw)
        };
        let laid = lay::lay(floor, load, &mut Rng::new(stream)).map_err(fail)?;
        let variant = finish(&laid)?;
        if load.portals == 0 || !strikes_through_a_portal(&variant) {
            return Ok(variant);
        }
    }
    Err(fail(format!(
        "drew {PORTAL_TRIES} maps, and through a portal of each a piece can be taken with the first move"
    )))
}

/// Whether anybody can take something through a portal with the first move.
fn strikes_through_a_portal(variant: &Variant) -> bool {
    let board = variant.initial_board();
    variant.players().iter().any(|&color| {
        movegen::candidates_for(variant, &board, None, None, color)
            .iter()
            .any(|candidate| candidate.landing != candidate.to && candidate.takes(&board))
    })
}

/// `percent` of `free` squares, one at least when there is any terrain.
fn share(free: usize, percent: u8) -> usize {
    let number = free * usize::from(percent) / 100;
    if percent > 0 { number.max(1) } else { 0 }
}

/// The squares nothing is drawn on, because the map of the variant changes there during the game:
/// where a terrain event sets a tile, and every end of a portal at every stop.
fn kept_plain(variant: &Variant) -> Vec<Square> {
    let changed = variant
        .events()
        .iter()
        .flat_map(|event| event.set.iter().map(|change| change.square));
    let ends = variant.portal_stops().flatten().flat_map(|portal| [portal.a, portal.b]);
    changed.chain(ends).collect()
}

/// The floor of a board for more than two players, or of hexagons: each square is the part of the
/// board of the player whose royal piece stands closest, or on the board of Cờ Tam Quốc of the
/// kingdom it lies in. There, and on a board of squares, where a king may castle, the ranks of the
/// royal pieces stay clear.
fn shared_floor(variant: &Variant, board: &Board, usable: &dyn Fn(Square) -> bool) -> Result<Floor, String> {
    let players = variant.players();
    let royals: Vec<Vec<Square>> = players
        .iter()
        .map(|&color| {
            board
                .pieces()
                .filter(|(_, piece)| piece.color == color && variant.kind(piece.kind).royal)
                .map(|(square, _)| square)
                .collect()
        })
        .collect();
    if royals.iter().any(Vec::is_empty) {
        return Err("needs a royal piece for every player, to tell whose part of the board a square is".to_string());
    }
    let far = |from: Square, to: &[Square]| to.iter().map(|&to| variant.nearness(from, to)).min().unwrap_or(u8::MAX);
    let half = variant.height / 3;
    let homes: Vec<Vec<Square>> = royals
        .iter()
        .zip(0u8..)
        .map(|(own, player)| {
            board
                .squares()
                .filter(|&square| match variant.geometry() {
                    Geometry::Kingdoms => square.rank / half == player,
                    Geometry::Round => square.file / slice(variant.width, players.len()) == player,
                    Geometry::Square | Geometry::Hex => {
                        royals.iter().all(|other| far(square, own) <= far(square, other))
                    }
                })
                .collect()
        })
        .collect();
    let clear = |square: Square| match variant.geometry() {
        Geometry::Hex => false,
        Geometry::Kingdoms => square.rank % half == 0,
        Geometry::Square | Geometry::Round => players.iter().zip(&royals).any(|(&color, own)| {
            own.iter()
                .any(|&royal| variant.own(color, royal).1 == variant.own(color, square).1)
        }),
    };
    let royals: Vec<Square> = royals.concat();
    let grid = Grid {
        geometry: variant.geometry(),
        width: variant.width,
        height: variant.height,
    };
    let (under, empty): (Vec<Square>, Vec<Square>) = board
        .squares()
        .filter(|&square| usable(square) && !clear(square))
        .partition(|&square| board.get(square).is_some());
    Ok(Floor {
        empty,
        under: under.into_iter().filter(|square| !royals.contains(square)).collect(),
        near_royal: grid.around(&royals),
        homes,
        grid,
    })
}

/// `drawn` with the tiles of `laid` on the map it has, its portals and what changes, built.
fn write(
    drawn: &VariantDef,
    rules: &ScatterDef,
    plain: &Variant,
    board: &Board,
    laid: &Laid,
    pieces: &[PieceDef],
    tiles: &[TileDef],
) -> Result<Variant, CoreError> {
    let mut drawn = drawn.clone();
    let height = drawn.height;
    let mut map: Vec<Vec<char>> = (0..height)
        .rev()
        .map(|rank| {
            (0..drawn.width)
                .map(|file| {
                    let tile = board.tile(Square::new(file, rank));
                    if tile == 0 { '.' } else { plain.tile_kind(tile).symbol }
                })
                .collect()
        })
        .collect();
    let name = |drawn: &mut VariantDef, id: &str| {
        if !drawn.tiles.iter().any(|tile| tile == id) {
            drawn.tiles.push(id.to_string());
        }
    };
    for &(square, id) in &laid.tiles {
        let tile = tiles
            .iter()
            .find(|tile| tile.id == id)
            .ok_or_else(|| CoreError::InvalidData(format!("[scatter] names the tile '{id}', which does not exist")))?;
        map[usize::from(height - 1 - square.rank)][usize::from(square.file)] = tile.symbol_char();
        name(&mut drawn, id);
    }
    drawn.map = map.into_iter().map(|row| row.into_iter().collect()).collect();
    drawn.portals.extend(named_pairs(laid.portals.iter().copied()));
    if !laid.stops.is_empty() {
        drawn.portal_cycle = Some(PortalCycleDef {
            every: rules.portal_every,
            stops: laid
                .stops
                .iter()
                .map(|stop| named_pairs(stop.iter().copied()).collect())
                .collect(),
        });
    }
    for (event, squares) in rules.events.iter().zip(&laid.events) {
        name(&mut drawn, &event.tile);
        drawn.events.extend(event.written(squares));
    }
    Variant::build(&drawn, pieces, tiles)
}
