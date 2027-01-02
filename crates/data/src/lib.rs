//! Reads `data/pieces/*.toml`, `data/tiles/*.toml`, `data/variants/*.toml`, `data/modes/*.toml`,
//! `data/boards/*.toml` and `data/puzzles/*.toml` into a validated [`Catalog`].
//! This is the only place that touches the file system for game data; `chess-core` stays pure.

use std::borrow::Cow;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use chess_core::{
    BoardDef, BoardInfo, COMBINE, Choices, CoreError, Guests, MapChoices, ModeClash, ModeDef, ModeInfo, ModeLayer,
    Muster, PLAIN_TILE, PieceDef, Sources, TileDef, TraitDef, Variant, VariantDef, VariantSummary, compose_game,
    flipped, muster, placeable,
};

mod lessons;
mod puzzles;
mod quest;
mod study;
mod traits;

pub use lessons::{LESSON_GROUPS, Lesson, LessonGoal, LessonStep};
pub use puzzles::Puzzle;
pub use study::{ENDGAME_THEMES, Endgame, Opening};

/// Seeds every mode is composed with on every board when the catalog loads, so that a broken mode
/// shows up at once rather than in the one game that draws the bad map.
const CHECK_SEEDS: [u64; 1] = [0];
/// Seeds the maps of `[scatter]` are drawn for when the data is loaded.
const SCATTER_SEEDS: [u64; 4] = [0, 1, 2, u64::MAX];

/// A game mode of roadmap 14 that roadmap 18 turned into a choice of parts, kept for the games
/// saved with it: a saved game is composed again from its mode, so the mode must give the same
/// map as it did then.
struct LegacyMode {
    id: &'static str,
    /// The parts it is made of now.
    parts: &'static str,
    /// Its own share of terrain, which differs from what its parts add up to.
    terrain_percent: u8,
}

/// `chaos` had 20% terrain; its parts add up to 35% (terrain 25%, forest 10%).
const LEGACY_MODES: [LegacyMode; 1] = [LegacyMode {
    id: "chaos",
    parts: "custom+fog+ambush+terrain+forest+objects",
    terrain_percent: 20,
}];

/// The variants of Cờ Tư Lệnh, whose sea lay on White's left until roadmap 38. Games saved before
/// that are played on the board of today turned back ([`Choices::legacy_sea`]).
const TURNED: [&str; 4] = [
    "commander-chess",
    "commander-fog",
    "commander-total",
    "commander-total-fog",
];

/// Environment variable that points at the data directory.
pub const DATA_DIR_ENV: &str = "CHESS_DATA_DIR";

#[derive(Debug)]
pub enum DataError {
    /// A file or directory could not be read.
    Io { path: PathBuf, message: String },
    /// A file was read but its content is invalid.
    Invalid { path: PathBuf, error: CoreError },
    /// The files are individually fine but the catalog as a whole is not.
    Catalog(String),
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataError::Io { path, message } => write!(f, "cannot read {}: {message}", path.display()),
            DataError::Invalid { path, error } => write!(f, "{}: {error}", path.display()),
            DataError::Catalog(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for DataError {}

/// Every piece and variant found in a data directory, already validated.
#[derive(Debug, Clone)]
pub struct Catalog {
    dir: PathBuf,
    pieces: Vec<PieceDef>,
    tiles: Vec<TileDef>,
    variants: Vec<Variant>,
    /// What the variants were built from, for the boards based on them (roadmap 28).
    defs: Vec<VariantDef>,
    /// Game modes, by `order`.
    modes: Vec<ModeDef>,
    /// Boards for the modes, smallest first; those of other games than chess last.
    boards: Vec<BoardDef>,
    /// The modes and the boards of other games that go together, by id: whether they do depends on
    /// the rules of the game, so it is found out by trying.
    based: Vec<(String, String)>,
    /// Positions to win in a few moves, by variant.
    puzzles: Vec<Puzzle>,
    openings: Vec<Opening>,
    endgames: Vec<Endgame>,
    lessons: Vec<Lesson>,
    /// The variants of [`TURNED`] as they were, with what they were built from.
    old_sea: Vec<(VariantDef, Variant)>,
    /// The variants with rules they had not before roadmap 43 (Byzantine chess), without them.
    old_round: Vec<(VariantDef, Variant)>,
    /// The pieces of other games that fight beside those of Cờ Tư Lệnh.
    guests: Guests,
    /// Round boards take the pieces they took before roadmap 43.
    old_rounds: bool,
    /// What the runs of the PvE modes are played with (roadmap 51).
    quest: chess_quest::QuestData,
    /// The races, then the classes, of the pieces (roadmap 52).
    traits: Vec<TraitDef>,
}

/// Draws the terrain of a variant with a `[scatter]` table from the seed of a game.
type DrawMap = fn(&VariantDef, &[PieceDef], &[TileDef], u64) -> Result<Variant, CoreError>;

impl Catalog {
    /// Loads and validates every file under `dir`. Files are read in file-name order.
    pub fn load(dir: &Path) -> Result<Catalog, DataError> {
        let mut pieces = Vec::new();
        for path in toml_files(&dir.join("pieces"))? {
            let piece = PieceDef::from_toml(&read(&path)?).map_err(|error| invalid(&path, error))?;
            let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
            if piece.id != stem {
                return Err(DataError::Catalog(format!(
                    "{}: declares id '{}', but the id must match the file name '{stem}'",
                    path.display(),
                    piece.id
                )));
            }
            pieces.push(piece);
        }

        // Map tiles are optional: a data directory without `tiles/` simply has none.
        let mut tiles = Vec::new();
        let tiles_dir = dir.join("tiles");
        if tiles_dir.is_dir() {
            for path in toml_files(&tiles_dir)? {
                let tile = TileDef::from_toml(&read(&path)?).map_err(|error| invalid(&path, error))?;
                let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
                if tile.id != stem {
                    return Err(DataError::Catalog(format!(
                        "{}: declares id '{}', but the id must match the file name '{stem}'",
                        path.display(),
                        tile.id
                    )));
                }
                // A tag nobody carries is almost certainly a typo, and would silently close the tile.
                for tag in tile.enter_tags.iter().chain(&tile.pass_tags).chain(&tile.broken_by) {
                    if !pieces.iter().any(|piece| piece.tags.contains(tag)) {
                        return Err(DataError::Catalog(format!(
                            "{}: refers to the tag '{tag}', which no piece declares",
                            path.display()
                        )));
                    }
                }
                // The piece a treasure turns into must exist, even when no variant uses the tile.
                if !tile.transforms_to.is_empty() && !pieces.iter().any(|piece| piece.id == tile.transforms_to) {
                    return Err(DataError::Catalog(format!(
                        "{}: turns pieces into '{}', which is not a piece",
                        path.display(),
                        tile.transforms_to
                    )));
                }
                tiles.push(tile);
            }
        }
        let traits = traits::load(&dir.join("traits"), &dir.join("pieces"), &pieces)?;

        // References between files are checked once all of them are read: a typo would otherwise
        // only show up in the variant that uses the tile or the piece.
        for tile in &tiles {
            for (what, target) in [
                ("flips to", &tile.flips_to),
                ("turns, when a piece stops on it, into", &tile.trodden_to),
                ("turns, when the piece on it leaves, into", &tile.crumbles_to),
            ] {
                if !target.is_empty() && target != PLAIN_TILE && !tiles.iter().any(|other| other.id == *target) {
                    return Err(DataError::Catalog(format!(
                        "{}: {what} '{target}', which is not a tile",
                        tiles_dir.join(format!("{}.toml", tile.id)).display()
                    )));
                }
            }
        }
        for piece in &pieces {
            // A variant may leave out what a piece could take, so only the catalog can tell a typo.
            if let Some(prey) = piece
                .prey
                .iter()
                .find(|&id| !pieces.iter().any(|other| other.id == *id))
            {
                return Err(DataError::Catalog(format!(
                    "{}: has '{prey}' as prey, which is not a piece",
                    dir.join("pieces").join(format!("{}.toml", piece.id)).display()
                )));
            }
            if !piece.leaves_tile.is_empty() && !tiles.iter().any(|tile| tile.id == piece.leaves_tile) {
                return Err(DataError::Catalog(format!(
                    "{}: leaves the tile '{}', which is not in {}",
                    dir.join("pieces").join(format!("{}.toml", piece.id)).display(),
                    piece.leaves_tile,
                    tiles_dir.display()
                )));
            }
        }

        let mut variants: Vec<Variant> = Vec::new();
        let mut defs: Vec<VariantDef> = Vec::new();
        for path in toml_files(&dir.join("variants"))? {
            let def = VariantDef::from_toml(&read(&path)?).map_err(|error| invalid(&path, error))?;
            let variant = Variant::build(&def, &pieces, &tiles).map_err(|error| invalid(&path, error))?;
            // A map drawn for each game must come out right for any seed (roadmap 33).
            if variant.scatter {
                for seed in SCATTER_SEEDS {
                    chess_core::scatter::scattered(&def, &pieces, &tiles, seed)
                        .map_err(|error| invalid(&path, error))?;
                }
            }
            if variants.iter().any(|other| other.id == variant.id) {
                return Err(DataError::Catalog(format!(
                    "{}: variant id '{}' is already used by another file",
                    path.display(),
                    variant.id
                )));
            }
            variants.push(variant);
            defs.push(def);
        }
        if variants.is_empty() {
            return Err(DataError::Catalog(format!(
                "{}: no variant files found",
                dir.join("variants").display()
            )));
        }

        // Modes and boards (roadmap 14) are optional: without them only the variants are offered.
        let mut modes: Vec<ModeDef> = Vec::new();
        let modes_dir = dir.join("modes");
        if modes_dir.is_dir() {
            for path in toml_files(&modes_dir)? {
                let mode = ModeDef::from_toml(&read(&path)?).map_err(|error| invalid(&path, error))?;
                check_stem(&path, &mode.id)?;
                modes.push(mode);
            }
        }
        modes.sort_by(|a, b| {
            (a.layer == ModeLayer::Rule, a.order, &a.id).cmp(&(b.layer == ModeLayer::Rule, b.order, &b.id))
        });
        if !modes.is_empty() && !modes.iter().any(|mode| mode.layer == ModeLayer::Army) {
            return Err(DataError::Catalog(format!(
                "{}: there are rules but no army to play them with",
                modes_dir.display()
            )));
        }
        let mut boards: Vec<BoardDef> = Vec::new();
        let boards_dir = dir.join("boards");
        if boards_dir.is_dir() {
            for path in toml_files(&boards_dir)? {
                let board = BoardDef::from_toml(&read(&path)?).map_err(|error| invalid(&path, error))?;
                check_stem(&path, &board.id)?;
                boards.push(board);
            }
        }
        // Two players first, then more; within a count rectangles, then crosses, then hexagons. The
        // boards of other games come last.
        boards.sort_by_key(|board| {
            (
                !board.base.is_empty(),
                board.player_count(),
                board.shape,
                u16::from(board.width) * u16::from(board.height),
                board.id.clone(),
            )
        });
        if !modes.is_empty() && boards.is_empty() {
            return Err(DataError::Catalog(format!(
                "{}: there are modes but no boards to play them on",
                boards_dir.display()
            )));
        }
        // Each army alone, with each rule, and with as many rules at once as go together (taken
        // in list order, then in reverse, skipping a rule that clashes with one already taken),
        // on every board of chess it fits. Then all the armies mixed (roadmap 24), the same way.
        let rules: Vec<&ModeDef> = modes.iter().filter(|mode| mode.layer == ModeLayer::Rule).collect();
        let armies: Vec<&ModeDef> = modes.iter().filter(|mode| mode.layer == ModeLayer::Army).collect();
        let sources = Sources {
            pieces: &pieces,
            tiles: &tiles,
            variants: &defs,
            guests: Guests::All,
            old_rounds: false,
            traits: &traits,
        };
        let based = playable_on_based(&armies, &rules, &boards, &sources)?;
        let mut checks: Vec<(ModeDef, &BoardDef)> = Vec::new();
        let mut line_ups: Vec<Vec<&ModeDef>> = armies.iter().map(|army| vec![*army]).collect();
        if armies.len() > 1 {
            line_ups.push(armies);
        }
        for line_up in line_ups {
            let with = |rule: &'_ ModeDef| -> bool {
                rule.suits(&line_up) && line_up.iter().all(|army| army.clash(rule).is_none())
            };
            let mut choices: Vec<Vec<&ModeDef>> = vec![line_up.clone()];
            choices.extend(rules.iter().filter(|rule| with(rule)).map(|rule| {
                let mut parts = line_up.clone();
                parts.push(rule);
                parts
            }));
            if rules.len() > 1 {
                for order in [rules.clone(), rules.iter().rev().copied().collect()] {
                    let mut all: Vec<&ModeDef> = line_up.clone();
                    for rule in order {
                        if rule.suits(&line_up) && all.iter().all(|part| part.clash(rule).is_none()) {
                            all.push(rule);
                        }
                    }
                    choices.push(all);
                }
            }
            for parts in choices {
                let mode = ModeDef::combine(&parts)
                    .map_err(|error| DataError::Catalog(format!("{}: {error}", modes_dir.display())))?;
                let fits = |board: &&BoardDef| board.base.is_empty() && mode.supports(board).is_ok();
                checks.extend(boards.iter().filter(fits).map(|board| (mode.clone(), board)));
            }
        }
        for checked in side_by_side(&checks, |(mode, board)| {
            for seed in CHECK_SEEDS {
                let plain = Sources {
                    variants: &[],
                    ..sources
                };
                compose_game(mode, board, &plain, seed, &Choices::default()).map_err(|error| {
                    DataError::Catalog(format!(
                        "{}: '{}' cannot be played on the board '{}' (seed {seed}): {error}",
                        modes_dir.display(),
                        mode.id,
                        board.id
                    ))
                })?;
            }
            Ok::<(), DataError>(())
        }) {
            checked?;
        }

        let puzzles = puzzles::load(&dir.join("puzzles"), &variants)?;
        let lessons = lessons::load(&dir.join("lessons"), &variants)?;
        let openings = study::openings(&dir.join("openings"), &variants)?;
        let endgames = study::endgames(&dir.join("endgames"), &variants)?;

        let mut old_sea: Vec<(VariantDef, Variant)> = Vec::new();
        for def in defs.iter().filter(|def| TURNED.contains(&def.id.as_str())) {
            let turned = flipped(def)
                .and_then(|old| Variant::build(&old, &pieces, &tiles).map(|variant| (old, variant)))
                .map_err(|error| DataError::Catalog(format!("the old board of '{}': {error}", def.id)))?;
            old_sea.push(turned);
        }
        let mut old_round: Vec<(VariantDef, Variant)> = Vec::new();
        for def in defs.iter().filter(|def| def.bare_king || !def.blocked_pair.is_empty()) {
            let old = VariantDef {
                bare_king: false,
                blocked_pair: Vec::new(),
                ..def.clone()
            };
            let variant = Variant::build(&old, &pieces, &tiles)
                .map_err(|error| DataError::Catalog(format!("the old rules of '{}': {error}", def.id)))?;
            old_round.push((old, variant));
        }

        let quest = quest::load(&dir.join("quest"), &pieces, &tiles)?;
        let catalog = Catalog {
            dir: dir.to_path_buf(),
            pieces,
            tiles,
            variants,
            defs,
            modes,
            boards,
            based,
            puzzles,
            openings,
            endgames,
            lessons,
            old_sea,
            old_round,
            guests: Guests::All,
            old_rounds: false,
            quest,
            traits,
        };
        // What the runs refer to in the catalog itself: modes, boards, pieces every arena takes.
        if catalog.has_quest() {
            catalog
                .quest_world()
                .and_then(|_| quest::check_puzzles(&catalog.quest, &catalog.puzzles))
                .map_err(|error| DataError::Catalog(format!("{}: {error}", dir.join("quest").display())))?;
        }
        Ok(catalog)
    }

    /// Whether this data directory has runs to play (roadmap 51).
    pub fn has_quest(&self) -> bool {
        !self.quest.modes.is_empty()
    }

    /// What the runs are played with, as `data/quest/` declares it.
    pub fn quest(&self) -> &chess_quest::QuestData {
        &self.quest
    }

    /// The runs with the modes, boards and pieces of this catalog they are played with.
    pub fn quest_world(&self) -> Result<chess_quest::World<'_>, String> {
        if !self.has_quest() {
            return Err("this data directory has no runs to play".to_string());
        }
        chess_quest::World::new(&self.quest, self.sources(), &self.boards, &self.modes, &|id| {
            self.mode(id)
        })
    }

    /// Loads from `explicit` when given, else from `CHESS_DATA_DIR`, else from the nearest `data/`
    /// directory found by [`find_data_dir`].
    pub fn load_default(explicit: Option<&Path>) -> Result<Catalog, DataError> {
        if let Some(dir) = explicit {
            return Catalog::load(dir);
        }
        if let Some(dir) = std::env::var_os(DATA_DIR_ENV).filter(|value| !value.is_empty()) {
            return Catalog::load(Path::new(&dir));
        }
        match find_data_dir() {
            Some(dir) => Catalog::load(&dir),
            None => Err(DataError::Catalog(format!(
                "data directory not found; pass --data <dir> or set {DATA_DIR_ENV}"
            ))),
        }
    }

    /// The directory this catalog was loaded from.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn pieces(&self) -> &[PieceDef] {
        &self.pieces
    }

    pub fn tiles(&self) -> &[TileDef] {
        &self.tiles
    }

    /// The races, then the classes, of the pieces (roadmap 52).
    pub fn traits(&self) -> &[TraitDef] {
        &self.traits
    }

    pub fn variants(&self) -> &[Variant] {
        &self.variants
    }

    pub fn puzzles(&self) -> &[Puzzle] {
        &self.puzzles
    }

    /// The openings that have a name (roadmap 47).
    pub fn openings(&self) -> &[Opening] {
        &self.openings
    }

    /// The endings to practise (roadmap 47), by theme and then from the easiest.
    pub fn endgames(&self) -> &[Endgame] {
        &self.endgames
    }

    /// The variant that `classic` pieces on the board `id` make: the one whose board it is.
    pub fn base_of(&self, id: &str) -> Option<&str> {
        self.board(id)
            .map(|board| board.base.as_str())
            .filter(|base| !base.is_empty())
    }

    /// The lessons for beginners, in the order they are taught (roadmap 45).
    pub fn lessons(&self) -> &[Lesson] {
        &self.lessons
    }

    pub fn variant(&self, id: &str) -> Option<&Variant> {
        self.variants.iter().find(|variant| variant.id == id)
    }

    /// The variant `id` as the game of `seed` plays it: with the terrain of its `[scatter]` drawn
    /// (roadmap 33). The same seed always gives the same map.
    pub fn variant_for(&self, id: &str, seed: u64) -> Result<Variant, String> {
        self.drawn(id, seed, chess_core::scatter::scattered)
    }

    /// The same with the map the games saved before roadmap 34 have.
    pub fn mirrored_variant_for(&self, id: &str, seed: u64) -> Result<Variant, String> {
        self.drawn(id, seed, chess_core::scatter::mirrored)
    }

    fn drawn(&self, id: &str, seed: u64, draw: DrawMap) -> Result<Variant, String> {
        let variant = self.variant(id).ok_or_else(|| format!("unknown variant '{id}'"))?;
        if !variant.scatter {
            return Ok(variant.clone());
        }
        let def = self
            .defs
            .iter()
            .find(|def| def.id == id)
            .ok_or_else(|| format!("unknown variant '{id}'"))?;
        draw(def, &self.pieces, &self.tiles, seed).map_err(|error| error.to_string())
    }

    pub fn summaries(&self) -> Vec<VariantSummary> {
        self.variants.iter().map(Variant::summary).collect()
    }

    pub fn modes(&self) -> &[ModeDef] {
        &self.modes
    }

    pub fn boards(&self) -> &[BoardDef] {
        &self.boards
    }

    /// The modes for the picker, each with the other modes it is not offered with, and why.
    pub fn mode_infos(&self) -> Vec<ModeInfo> {
        self.modes
            .iter()
            .map(|mode| {
                let mut info = mode.info(&self.boards, &self.tiles);
                info.boards.retain(|id| {
                    self.board(id).is_some_and(|board| board.base.is_empty())
                        || self.based.iter().any(|(on, with)| *on == mode.id && with == id)
                });
                let others = || self.modes.iter().filter(|other| other.id != mode.id);
                info.clashes = others()
                    .filter_map(|other| {
                        mode.clash(other).map(|clash| ModeClash {
                            id: other.id.clone(),
                            reason: clash.reason.to_string(),
                            reason_en: clash.reason_en.to_string(),
                        })
                    })
                    .collect();
                info.includes = others()
                    .filter(|other| mode.includes(other))
                    .map(|other| other.id.clone())
                    .collect();
                info
            })
            .collect()
    }

    pub fn board_infos(&self) -> Vec<BoardInfo> {
        self.boards.iter().map(BoardDef::info).collect()
    }

    /// The mode `choice` names (roadmap 18): an army, or several to mix (roadmap 24), and rules
    /// joined by `+` (`custom+fog`, `classic+arcane+fog`), in any order. Without an army it is the
    /// first one (`fog` is `classic+fog`). Armies and rules are put in their list order, so a
    /// choice gives the same game whatever order it names them in. A mode of roadmap 14 (`chaos`)
    /// is still read, and gives the same games as it did then.
    pub fn mode(&self, choice: &str) -> Result<ModeDef, String> {
        let legacy = LEGACY_MODES.iter().find(|legacy| legacy.id == choice);
        let parts = self.mode_parts(legacy.map_or(choice, |legacy| legacy.parts))?;
        let mut mode = ModeDef::combine(&parts).map_err(|error| error.to_string())?;
        if let Some(legacy) = legacy {
            mode.id = legacy.id.to_string();
            mode.terrain_percent = legacy.terrain_percent;
        }
        Ok(mode)
    }

    /// Whether a new game of the mode `choice` is offered (roadmap 34): `Err` says which two of its
    /// parts do not go together, and why. [`Catalog::mode`] refuses fewer of them: a game saved
    /// when they were still offered together loads.
    pub fn check_offered(&self, choice: &str) -> Result<(), String> {
        if LEGACY_MODES.iter().any(|legacy| legacy.id == choice) {
            return Ok(());
        }
        match ModeDef::first_clash(&self.mode_parts(choice)?) {
            None => Ok(()),
            Some((one, other, clash)) => Err(format!(
                "'{}' and '{}' are not played together: {}",
                one.id, other.id, clash.reason_en
            )),
        }
    }

    /// Checks how much of its map a game of the mode `choice` is to have (roadmap 36): every rule of
    /// it still lays something.
    pub fn check_map(&self, choice: &str, map: &MapChoices) -> Result<(), String> {
        map.check(&self.mode(choice)?, &self.mode_parts(choice)?, &self.tiles)
    }

    /// The mode files `choice` names, in list order, with the first army when it names none.
    fn mode_parts(&self, choice: &str) -> Result<Vec<&ModeDef>, String> {
        let mut parts: Vec<&ModeDef> = Vec::new();
        for id in choice.split(COMBINE) {
            let part = self
                .modes
                .iter()
                .find(|entry| entry.id == id)
                .ok_or_else(|| format!("unknown mode '{id}'"))?;
            if parts.iter().any(|other| other.id == part.id) {
                return Err(format!("'{choice}' names '{id}' twice"));
            }
            parts.push(part);
        }
        if !parts.iter().any(|part| part.layer == ModeLayer::Army) {
            let army = self
                .modes
                .iter()
                .find(|mode| mode.layer == ModeLayer::Army)
                .ok_or_else(|| "there is no army to play with".to_string())?;
            parts.push(army);
        }
        // `modes` is in list order: armies, then the rules, each by `order`.
        parts.sort_by_key(|part| self.modes.iter().position(|mode| mode.id == part.id));
        Ok(parts)
    }

    pub fn board(&self, id: &str) -> Option<&BoardDef> {
        self.boards.iter().find(|board| board.id == id)
    }

    /// The files a game is written from.
    pub fn sources(&self) -> Sources<'_> {
        Sources {
            pieces: &self.pieces,
            tiles: &self.tiles,
            variants: &self.defs,
            guests: self.guests,
            old_rounds: self.old_rounds,
            traits: &self.traits,
        }
    }

    /// The variant of a game of the mode `mode` (see [`Catalog::mode`]) on the board `board`,
    /// drawn from `seed`.
    pub fn compose(&self, mode: &str, board: &str, seed: u64) -> Result<Variant, String> {
        self.compose_with(mode, board, seed, &Choices::default())
    }

    /// The same, with what the players chose beforehand: bans, armies, a position (roadmap 28).
    pub fn compose_with(&self, mode: &str, board: &str, seed: u64, choices: &Choices) -> Result<Variant, String> {
        let mode_def = &self.mode(mode)?;
        let board_def = self.board(board).ok_or_else(|| format!("unknown board '{board}'"))?;
        let files = self.for_choices(choices);
        compose_game(mode_def, board_def, &files.sources(), seed, choices).map_err(|error| error.to_string())
    }

    /// The rules for building an army for a game of `mode` on `board` (roadmap 28), with a budget
    /// of `percent` of what the ordinary army costs.
    pub fn muster(&self, mode: &str, board: &str, percent: u32) -> Result<Muster<'_>, String> {
        let board_def = self.board(board).ok_or_else(|| format!("unknown board '{board}'"))?;
        muster(&self.mode(mode)?, board_def, &self.sources(), percent).map_err(|error| error.to_string())
    }
}

impl Catalog {
    /// The files as the game of `choices` knows them: with the sea of Cờ Tư Lệnh where it was, the
    /// guests that fought on its board, and the pieces and rules of round boards, for a game that old.
    /// Everything about such a game (its variant, its armies, its position) is asked of this catalog.
    pub fn for_choices(&self, choices: &Choices) -> Cow<'_, Catalog> {
        if !choices.legacy_sea && !choices.legacy_guests && !choices.legacy_round {
            return Cow::Borrowed(self);
        }
        let mut old = self.clone();
        if choices.legacy_guests {
            old.guests = Guests::Plain;
        }
        old.old_rounds |= choices.legacy_round;
        let sea = self.old_sea.iter().filter(|_| choices.legacy_sea);
        let round = self.old_round.iter().filter(|_| choices.legacy_round);
        for (def, variant) in sea.chain(round) {
            for own in old.defs.iter_mut().filter(|own| own.id == def.id) {
                own.clone_from(def);
            }
            for own in old.variants.iter_mut().filter(|own| own.id == variant.id) {
                own.clone_from(variant);
            }
        }
        Cow::Owned(old)
    }

    /// Ids of the pieces that may be put on `board` for a position of a game of `mode`.
    pub fn placeable(&self, mode: &str, board: &str) -> Result<Vec<String>, String> {
        let board_def = self.board(board).ok_or_else(|| format!("unknown board '{board}'"))?;
        placeable(&self.mode(mode)?, board_def, &self.sources())
            .map(|pieces| pieces.iter().map(|piece| piece.id.clone()).collect())
            .map_err(|error| error.to_string())
    }
}

/// Which modes can be played on which boards of other games: `(mode, board)` ids. Every army must
/// go with every such board but the ones of Cờ Tư Lệnh, whose pieces stay as they are (roadmap 30);
/// a rule may not, when it clashes with one of the game (circe with the drops of shogi), and is
/// left out when the game has it already (roadmap 34: a side without a move loses in xiangqi).
fn playable_on_based(
    armies: &[&ModeDef],
    rules: &[&ModeDef],
    boards: &[BoardDef],
    sources: &Sources,
) -> Result<Vec<(String, String)>, DataError> {
    let based: Vec<&BoardDef> = boards.iter().filter(|board| !board.base.is_empty()).collect();
    let pairs = side_by_side(&based, |&board| {
        let mut pairs = Vec::new();
        let play = |parts: &[&ModeDef]| -> Result<(), CoreError> {
            let mode = ModeDef::combine(parts)?;
            compose_game(&mode, board, sources, 0, &Choices::default()).map(drop)
        };
        // Only the classic army goes where the pieces fight with combined arms.
        let keeps_its_pieces = sources.fights_together(board).is_some();
        let mut playable: Vec<&ModeDef> = Vec::new();
        for army in armies {
            match play(&[army]) {
                Ok(()) => {
                    pairs.push((army.id.clone(), board.id.clone()));
                    playable.push(army);
                }
                Err(_) if keeps_its_pieces => {}
                Err(error) => {
                    return Err(DataError::Catalog(format!(
                        "'{}' cannot be played on the board '{}': {error}",
                        army.id, board.id
                    )));
                }
            }
        }
        if playable.is_empty() {
            return Err(DataError::Catalog(format!(
                "no army can be played on the board '{}'",
                board.id
            )));
        }
        let base = sources
            .base(board)
            .map_err(|error| DataError::Catalog(format!("board '{}': {error}", board.id)))?;
        for rule in rules.iter().filter(|rule| base.is_none_or(|base| rule.adds_to(base))) {
            let army = playable
                .iter()
                .find(|army| rule.suits(&[**army]) && army.clash(rule).is_none());
            if army.is_some_and(|army| play(&[army, rule]).is_ok()) {
                pairs.push((rule.id.clone(), board.id.clone()));
            }
        }
        Ok(pairs)
    });
    let pairs: Vec<Vec<(String, String)>> = pairs.into_iter().collect::<Result<_, DataError>>()?;
    Ok(pairs.into_iter().flatten().collect())
}

/// `work` on every one of `items`, shared out among the cores; the results are in the order of the
/// items, so that of several errors the same one is always reported. Checking every rule on every
/// board is most of the time it takes to load the data, which is most of the time the app takes to
/// start.
pub fn side_by_side<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(items.len());
    if threads <= 1 {
        return items.iter().map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, R)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(index) else {
                            return done;
                        };
                        done.push((index, work(item)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            .collect()
    });
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

/// Walks up from the current directory, then from the executable's directory, looking for a
/// `data/` directory that contains `variants/`.
pub fn find_data_dir() -> Option<PathBuf> {
    let mut starts = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        starts.push(exe_dir);
    }
    starts
        .iter()
        .flat_map(|start| start.ancestors())
        .map(|dir| dir.join("data"))
        .find(|dir| dir.join("variants").is_dir())
}

/// A mode or board file must be named after its id.
fn check_stem(path: &Path, id: &str) -> Result<(), DataError> {
    let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if id == stem {
        Ok(())
    } else {
        Err(DataError::Catalog(format!(
            "{}: declares id '{id}', but the id must match the file name '{stem}'",
            path.display()
        )))
    }
}

fn invalid(path: &Path, error: CoreError) -> DataError {
    DataError::Invalid {
        path: path.to_path_buf(),
        error,
    }
}

fn read(path: &Path) -> Result<String, DataError> {
    fs::read_to_string(path).map_err(|error| DataError::Io {
        path: path.to_path_buf(),
        message: error.to_string(),
    })
}

/// The `.toml` files directly inside `dir`, sorted by name without the extension, so that
/// `xiangqi` comes before `xiangqi-fog`.
fn toml_files(dir: &Path) -> Result<Vec<PathBuf>, DataError> {
    let io_error = |error: std::io::Error| DataError::Io {
        path: dir.to_path_buf(),
        message: error.to_string(),
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(io_error)? {
        let path = entry.map_err(io_error)?.path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "toml") {
            files.push(path);
        }
    }
    files.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));
    Ok(files)
}
