//! Map tiles: what lies under the pieces. A tile says which pieces may stand on it and which may
//! travel across it; everything else about the map (portals, zones, events) lives in the variant.

use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::types::is_piece_id;

/// The id of the ordinary square. It needs no file and is always tile 0 of a variant.
pub const PLAIN_TILE: &str = "plain";

/// Who a tile lets in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Access {
    #[default]
    All,
    None,
    /// Only pieces that carry one of the listed tags.
    Tags,
}

/// A tile as declared in `data/tiles/<id>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileDef {
    pub id: String,
    pub name: String,
    /// English name for the English interface; empty when `name` serves both languages.
    #[serde(default)]
    pub name_en: String,
    /// The character used in a variant's `map` rows: one visible ASCII character that is neither
    /// a letter nor a digit.
    pub symbol: String,
    /// Who may end a move on this tile.
    #[serde(default)]
    pub enter: Access,
    #[serde(default)]
    pub enter_tags: Vec<String>,
    /// Who may travel across this tile without stopping (sliders, hoppers, the legs of a lame
    /// leap). Plain leaps jump and never ask.
    #[serde(default)]
    pub pass: Access,
    #[serde(default)]
    pub pass_tags: Vec<String>,
    /// A bomb: the first piece to end a move here sets it off. Every piece within this many king
    /// steps is destroyed, the piece that came included (except `bomb_proof` pieces), and the
    /// tile becomes a plain square. 0: not a bomb.
    #[serde(default)]
    pub explodes: u8,
    /// Pieces carrying one of these tags may end a move here even when `enter` keeps them out,
    /// and doing so breaks the tile: it becomes a plain square. They still cannot travel across.
    #[serde(default)]
    pub broken_by: Vec<String>,
    /// Under fog, a piece of yours standing here sees every square within this many king steps
    /// (a watchtower). 0: no extra sight.
    #[serde(default)]
    pub sight: u8,
    /// A non-royal piece standing here is concealed from the opponent, as if in ambush, unless
    /// one of their pieces detects it (a forest). Needs fog.
    #[serde(default)]
    pub conceals: bool,
    /// A non-royal piece standing here cannot be captured by a move. Explosions still kill it.
    #[serde(default)]
    pub sanctuary: bool,
    /// A piece standing here only moves to the squares next to it (mud).
    #[serde(default)]
    pub slows: bool,
    /// `[file, rank]` step, each -1, 0 or 1: at the end of a side's turn, its pieces standing here
    /// move one step this way when the square there is free and they may stand on it (a current).
    /// Absolute: the same for both sides.
    #[serde(default)]
    pub drift: Option<[i8; 2]>,
    /// Piece id: the first non-royal piece to end a move here turns into this kind, and the tile
    /// becomes a plain square (a treasure). The variant must have the piece.
    #[serde(default)]
    pub transforms_to: String,
    /// A piece ending a move here flips every tile of the map that has `flips_to` (a lever).
    #[serde(default)]
    pub switch: bool,
    /// Tile id: what this tile turns into when a piece ends a move on a `switch` tile (a gate
    /// that opens, and the open gate that closes again). The variant must have that tile.
    #[serde(default)]
    pub flips_to: String,
    /// A trap: the first non-royal piece to end a move here is lost (unless it is `bomb_proof`), and
    /// the tile becomes a plain square. Royal pieces do not set it off. Roadmap 24.
    #[serde(default)]
    pub fatal: bool,
    /// Tile id (`"plain"` for the ordinary square): what this tile turns into as soon as a piece ends
    /// a move on it (soft ground that gives way). A piece that may not stand on the new tile is
    /// pushed off like after a terrain event. The variant must have that tile. Roadmap 24.
    #[serde(default)]
    pub trodden_to: String,
    /// Tile id (`"plain"` for the ordinary square): what this tile turns into when the piece standing
    /// on it leaves by its own move (thin ice). The variant must have that tile. Roadmap 24.
    #[serde(default)]
    pub crumbles_to: String,
}

impl TileDef {
    /// Parses and validates one tile file.
    pub fn from_toml(text: &str) -> Result<TileDef, CoreError> {
        let def: TileDef = toml::from_str(text).map_err(|error| CoreError::parse("tile", error.to_string()))?;
        def.validate()?;
        Ok(def)
    }

    /// The symbol as a character. Meaningful once [`TileDef::validate`] has passed.
    pub fn symbol_char(&self) -> char {
        self.symbol.chars().next().unwrap_or('?')
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        let fail = |message: String| Err(CoreError::InvalidData(format!("tile '{}': {message}", self.id)));
        if !is_piece_id(&self.id) {
            return fail("id must be non-empty and use only a-z, 0-9 and _".to_string());
        }
        if self.id == PLAIN_TILE {
            return fail(format!(
                "'{PLAIN_TILE}' is the built-in ordinary square and cannot be redefined"
            ));
        }
        if self.name.trim().is_empty() {
            return fail("name must not be empty".to_string());
        }
        let mut symbol = self.symbol.chars();
        let symbol_ok = matches!(
            (symbol.next(), symbol.next()),
            (Some(c), None) if c.is_ascii_graphic() && !c.is_ascii_alphanumeric()
        );
        if !symbol_ok {
            return fail(format!(
                "symbol '{}' must be exactly one ASCII character that is not a letter, a digit or a space",
                self.symbol
            ));
        }
        if self.symbol == "." {
            return fail("symbol '.' is reserved for the plain square".to_string());
        }
        if self.explodes > crate::types::MAX_BOARD_SIZE {
            return fail(format!(
                "explodes = {} is larger than the largest board ({})",
                self.explodes,
                crate::types::MAX_BOARD_SIZE
            ));
        }
        if self.explodes > 0 && self.enter == Access::None {
            return fail("a bomb no piece may enter can never go off: let some pieces enter".to_string());
        }
        for (index, tag) in self.broken_by.iter().enumerate() {
            if !is_piece_id(tag) {
                return fail(format!("broken_by entry '{tag}' must use only a-z, 0-9 and _"));
            }
            if self.broken_by[..index].contains(tag) {
                return fail(format!("broken_by lists '{tag}' more than once"));
            }
        }
        if !self.broken_by.is_empty() && self.explodes > 0 {
            return fail("a bomb cannot also be broken: it goes off".to_string());
        }
        if self.sight > crate::types::MAX_BOARD_SIZE {
            return fail(format!(
                "sight = {} is larger than the largest board ({})",
                self.sight,
                crate::types::MAX_BOARD_SIZE
            ));
        }
        if let Some([file, rank]) = self.drift
            && (!(-1..=1).contains(&file) || !(-1..=1).contains(&rank) || (file, rank) == (0, 0))
        {
            return fail("drift must be one king step: [file, rank], each -1, 0 or 1, not [0, 0]".to_string());
        }
        if !self.transforms_to.is_empty() && !is_piece_id(&self.transforms_to) {
            return fail(format!(
                "transforms_to '{}' is not a valid piece id",
                self.transforms_to
            ));
        }
        if !self.flips_to.is_empty() {
            if !is_piece_id(&self.flips_to) {
                return fail(format!("flips_to '{}' is not a valid tile id", self.flips_to));
            }
            if self.flips_to == self.id || self.flips_to == PLAIN_TILE {
                return fail("flips_to must name another tile, not this one or the plain square".to_string());
            }
        }
        for (label, target) in [("trodden_to", &self.trodden_to), ("crumbles_to", &self.crumbles_to)] {
            if target.is_empty() {
                continue;
            }
            if !is_piece_id(target) {
                return fail(format!("{label} '{target}' is not a valid tile id"));
            }
            if *target == self.id {
                return fail(format!("{label} must name another tile, not this one"));
            }
        }
        // A tile does one thing when a piece ends a move on it.
        let triggers = [
            (self.explodes > 0, "explodes"),
            (!self.broken_by.is_empty(), "broken_by"),
            (!self.transforms_to.is_empty(), "transforms_to"),
            (self.switch, "switch"),
            (self.fatal, "fatal"),
            (!self.trodden_to.is_empty(), "trodden_to"),
        ];
        let mut set = triggers.iter().filter(|(on, _)| *on).map(|(_, name)| *name);
        if let (Some(first), Some(second)) = (set.next(), set.next()) {
            return fail(format!("{first} and {second} cannot be combined on one tile"));
        }
        if self.switch && !self.flips_to.is_empty() {
            return fail("a switch cannot flip itself: give flips_to to other tiles".to_string());
        }
        if self.explodes > 0
            && (self.sight > 0
                || self.conceals
                || self.sanctuary
                || self.slows
                || self.drift.is_some()
                || !self.crumbles_to.is_empty())
        {
            return fail("a bomb goes off under the first piece to stop on it: it takes no other effect".to_string());
        }
        let standing = [
            (self.sight > 0, "sight"),
            (self.conceals, "conceals"),
            (self.sanctuary, "sanctuary"),
            (self.slows, "slows"),
            (self.drift.is_some(), "drift"),
            (!self.transforms_to.is_empty(), "transforms_to"),
            (self.switch, "switch"),
            (self.fatal, "fatal"),
            (!self.trodden_to.is_empty(), "trodden_to"),
            (!self.crumbles_to.is_empty(), "crumbles_to"),
        ];
        if self.enter == Access::None
            && let Some((_, what)) = standing.iter().find(|(on, _)| *on)
        {
            return fail(format!(
                "{what} needs pieces to stand on the tile, but enter = \"none\""
            ));
        }
        for (label, access, tags) in [
            ("enter", self.enter, &self.enter_tags),
            ("pass", self.pass, &self.pass_tags),
        ] {
            match (access, tags.is_empty()) {
                (Access::Tags, true) => {
                    return fail(format!("{label} = \"tags\" needs a non-empty {label}_tags list"));
                }
                (Access::All | Access::None, false) => {
                    return fail(format!("{label}_tags is only read when {label} = \"tags\""));
                }
                _ => {}
            }
            for (index, tag) in tags.iter().enumerate() {
                if !is_piece_id(tag) {
                    return fail(format!("{label}_tags entry '{tag}' must use only a-z, 0-9 and _"));
                }
                if tags[..index].contains(tag) {
                    return fail(format!("{label}_tags lists '{tag}' more than once"));
                }
            }
        }
        Ok(())
    }
}

/// A tile resolved inside a variant. Tile 0 is always the plain square.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileKind {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub symbol: char,
    pub enter: Access,
    pub enter_tags: Vec<String>,
    pub pass: Access,
    pub pass_tags: Vec<String>,
    /// Radius of the explosion when a piece lands here; 0 for tiles that are not bombs.
    pub explodes: u8,
    /// Tags of the pieces that may break this tile by ending a move on it.
    pub broken_by: Vec<String>,
    /// Extra sight of the pieces standing here; see [`TileDef::sight`].
    pub sight: u8,
    /// Non-royal pieces standing here are concealed from the opponent.
    pub conceals: bool,
    /// Non-royal pieces standing here cannot be captured by a move.
    pub sanctuary: bool,
    /// Pieces standing here only move one king step.
    pub slows: bool,
    /// Where the pieces standing here drift at the end of their side's turn.
    pub drift: Option<(i8, i8)>,
    /// The kind a non-royal piece ending a move here turns into (the tile then becomes plain).
    /// Resolved by the variant.
    pub transforms_to: Option<crate::board::KindId>,
    /// Ending a move here flips the tiles that have `flips_to`.
    pub switch: bool,
    /// What this tile turns into when a switch is pressed: a tile index of the variant.
    pub flips_to: Option<u8>,
    /// A trap: a non-royal piece that ends a move here is lost, and the tile becomes plain.
    pub fatal: bool,
    /// What this tile turns into when a piece ends a move on it: a tile index of the variant.
    pub trodden_to: Option<u8>,
    /// What this tile turns into when the piece on it leaves: a tile index of the variant.
    pub crumbles_to: Option<u8>,
    /// The tile this one lies over (roadmap 30, `VariantDef::over`): a tile index of the variant.
    pub under: Option<u8>,
}

impl TileKind {
    pub(crate) fn plain() -> TileKind {
        TileKind {
            id: PLAIN_TILE.to_string(),
            name: "Plain".to_string(),
            name_en: String::new(),
            symbol: '.',
            enter: Access::All,
            enter_tags: Vec::new(),
            pass: Access::All,
            pass_tags: Vec::new(),
            explodes: 0,
            broken_by: Vec::new(),
            sight: 0,
            conceals: false,
            sanctuary: false,
            slows: false,
            drift: None,
            transforms_to: None,
            switch: false,
            flips_to: None,
            fatal: false,
            trodden_to: None,
            crumbles_to: None,
            under: None,
        }
    }

    pub(crate) fn from_def(def: &TileDef) -> TileKind {
        TileKind {
            id: def.id.clone(),
            name: def.name.clone(),
            name_en: def.name_en.clone(),
            symbol: def.symbol_char(),
            enter: def.enter,
            enter_tags: def.enter_tags.clone(),
            pass: def.pass,
            pass_tags: def.pass_tags.clone(),
            explodes: def.explodes,
            broken_by: def.broken_by.clone(),
            sight: def.sight,
            conceals: def.conceals,
            sanctuary: def.sanctuary,
            slows: def.slows,
            drift: def.drift.map(|[file, rank]| (file, rank)),
            // Resolved by the variant once it knows its pieces and tiles.
            transforms_to: None,
            switch: def.switch,
            flips_to: None,
            fatal: def.fatal,
            trodden_to: None,
            crumbles_to: None,
            under: None,
        }
    }

    /// Whether a piece with `tags` may end a move here (breaking the tile, if it can break it).
    pub fn lets_in(&self, tags: &[String]) -> bool {
        allows(self.enter, &self.enter_tags, tags) || self.broken_by_tags(tags)
    }

    /// Whether a piece with `tags` breaks this tile when it ends a move here.
    pub fn broken_by_tags(&self, tags: &[String]) -> bool {
        tags.iter().any(|tag| self.broken_by.contains(tag))
    }

    /// Whether the tile does more than let pieces in, let them through or let them see further.
    pub(crate) fn does_something(&self) -> bool {
        self.explodes > 0
            || !self.broken_by.is_empty()
            || self.conceals
            || self.sanctuary
            || self.slows
            || self.drift.is_some()
            || self.transforms_to.is_some()
            || self.switch
            || self.flips_to.is_some()
            || self.fatal
            || self.trodden_to.is_some()
            || self.crumbles_to.is_some()
    }

    /// Whether a piece that ends a move here may die of it: pieces are not pushed, carried or set
    /// down on such a tile, and it is only laid by the map.
    pub fn is_deadly(&self) -> bool {
        self.explodes > 0 || self.fatal
    }

    /// Whether a piece with `tags` may travel across.
    pub fn lets_through(&self, tags: &[String]) -> bool {
        allows(self.pass, &self.pass_tags, tags)
    }
}

impl TileDef {
    /// Whether a piece with `tags` may stand on this tile, as on a square it starts on.
    pub(crate) fn lets_stand(&self, tags: &[String]) -> bool {
        allows(self.enter, &self.enter_tags, tags)
    }
}

fn allows(access: Access, wanted: &[String], tags: &[String]) -> bool {
    match access {
        Access::All => true,
        Access::None => false,
        Access::Tags => tags.iter().any(|tag| wanted.contains(tag)),
    }
}

/// Public description of a tile kind, sent to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TileInfo {
    pub id: String,
    pub name: String,
    /// English name; empty when `name` serves both languages.
    pub name_en: String,
    pub symbol: String,
    pub enter: Access,
    pub enter_tags: Vec<String>,
    pub pass: Access,
    pub pass_tags: Vec<String>,
    /// Radius of the explosion when a piece lands here; 0 for tiles that are not bombs.
    pub explodes: u8,
    /// Tags of the pieces that break this tile by ending a move on it.
    pub broken_by: Vec<String>,
    /// Under fog, pieces standing here see every square within this many king steps; 0: none.
    pub sight: u8,
    /// Non-royal pieces standing here are concealed from the opponent unless detected.
    pub conceals: bool,
    /// Non-royal pieces standing here cannot be captured by a move.
    pub sanctuary: bool,
    /// Pieces standing here only move to the squares next to them.
    pub slows: bool,
    /// `[file, rank]`: where pieces standing here drift at the end of their side's turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub drift: Option<[i8; 2]>,
    /// Id of the kind a non-royal piece ending a move here turns into; empty when none.
    pub transforms_to: String,
    /// Ending a move here flips the tiles that have `flips_to`.
    pub switch: bool,
    /// Id of the tile this one turns into when a switch is pressed; empty when none.
    pub flips_to: String,
    /// A trap: the first non-royal piece to end a move here is lost and the tile becomes plain.
    pub fatal: bool,
    /// Id of the tile this one turns into when a piece ends a move on it; empty when none.
    pub trodden_to: String,
    /// Id of the tile this one turns into when the piece on it leaves; empty when none.
    pub crumbles_to: String,
}

/// The ids of the pieces and tiles the effects of a tile refer to; empty when it has none.
#[derive(Debug, Default)]
pub(crate) struct TileTargets {
    pub transforms_to: String,
    pub flips_to: String,
    pub trodden_to: String,
    pub crumbles_to: String,
}

impl TileInfo {
    /// The public description of a tile file, outside any variant (the guide lists every tile).
    pub fn from_def(def: &TileDef) -> TileInfo {
        TileInfo::new(
            &TileKind::from_def(def),
            TileTargets {
                transforms_to: def.transforms_to.clone(),
                flips_to: def.flips_to.clone(),
                trodden_to: def.trodden_to.clone(),
                crumbles_to: def.crumbles_to.clone(),
            },
        )
    }

    /// The public description of `kind`, with the ids its effects refer to resolved by the caller.
    pub(crate) fn new(kind: &TileKind, targets: TileTargets) -> TileInfo {
        TileInfo {
            transforms_to: targets.transforms_to,
            flips_to: targets.flips_to,
            trodden_to: targets.trodden_to,
            crumbles_to: targets.crumbles_to,
            ..TileInfo::from(kind)
        }
    }
}

impl From<&TileKind> for TileInfo {
    fn from(kind: &TileKind) -> TileInfo {
        TileInfo {
            id: kind.id.clone(),
            name: kind.name.clone(),
            name_en: kind.name_en.clone(),
            symbol: kind.symbol.to_string(),
            enter: kind.enter,
            enter_tags: kind.enter_tags.clone(),
            pass: kind.pass,
            pass_tags: kind.pass_tags.clone(),
            explodes: kind.explodes,
            broken_by: kind.broken_by.clone(),
            sight: kind.sight,
            conceals: kind.conceals,
            sanctuary: kind.sanctuary,
            slows: kind.slows,
            drift: kind.drift.map(|(file, rank)| [file, rank]),
            transforms_to: String::new(),
            switch: kind.switch,
            flips_to: String::new(),
            fatal: kind.fatal,
            trodden_to: String::new(),
            crumbles_to: String::new(),
        }
    }
}
