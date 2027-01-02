//! Races and classes (roadmap 52), as in auto-battlers: every piece belongs to a race and a class,
//! and an army that starts with enough different pieces of one gets the bonuses of its tiers.
//!
//! What an army adds up to is settled before the first move and never changes: the starting army of
//! every side is public even under fog, while a count of the pieces still alive would tell a player
//! what died out of their sight. A bonus is a change to the kind of piece somebody starts with, so
//! a game with bonuses is a game with other pieces: [`add_synergy`] writes them into the
//! definition of a composed game ([`VariantDef::made`]) and nothing else in the rules, the views
//! or the bots has to know.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::choices::piece_cost;
use crate::compose::{Sources, join_losses, name_all, spare_letters};
use crate::error::CoreError;
use crate::ground::{Ground, is_troop};
use crate::items::ItemEffect;
use crate::piece::{MoveRule, PieceDef};
use crate::players::Geometry;
use crate::tile::PLAIN_TILE;
use crate::types::is_piece_id;
use crate::variant::{VariantDef, lower, upper};

/// What stands between the id of a piece and what was made of it: `knight__s0`. No file uses it.
pub const MADE_SEPARATOR: &str = "__";

/// The most tiers a race or a class may have.
const MAX_TIERS: usize = 6;

/// The piece of the files the piece `id` was made from, in any number of steps; `id` itself for one
/// of the files.
pub fn base_id(id: &str) -> &str {
    id.split_once(MADE_SEPARATOR).map_or(id, |(base, _)| base)
}

/// The letter players know `piece` by in a game with the letters `symbols`: that of the piece of the
/// files it was made from.
pub(crate) fn letter_of(symbols: &BTreeMap<String, String>, piece: &PieceDef) -> char {
    symbols
        .get(base_id(&piece.id))
        .and_then(|text| text.chars().next())
        .unwrap_or_else(|| piece.symbol_char())
}

/// The two ways the pieces are sorted; a piece has one of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TraitAxis {
    /// Tộc: where it comes from.
    Race,
    /// Hệ: how it fights.
    Class,
}

/// Who gets the bonus of a tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recipients {
    /// The pieces of the race or class.
    #[default]
    Members,
    /// Every piece of the army.
    Army,
}

/// Changes to a piece. What does not fit the piece (a move for one that never moves, a second move
/// for one that has several) is left out, the rest stays.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Boon {
    /// Added to how far the piece sees around itself under fog.
    pub sight: u8,
    /// Added to the distance at which it notices pieces in ambush.
    pub detect: u8,
    pub bomb_proof: bool,
    pub warded: bool,
    pub kills_captor: bool,
    /// The piece blows up when it dies, this many king steps wide.
    pub explodes: u8,
    pub respawns: bool,
    pub moves_again: bool,
    pub converts: bool,
    pub returns: bool,
    pub approaches: bool,
    /// What follows (roadmap 67) are skills of a piece as its file names them. The pieces of its
    /// side this many king steps around it cannot be taken: the other ones, then the royal ones.
    pub guards: u8,
    pub shields: u8,
    pub paralyzes: bool,
    pub withdraws: bool,
    pub pinches: bool,
    pub mirrors: bool,
    pub perishes: bool,
    /// The moves it may make in one turn, where that is more than it has.
    pub steps: u8,
    /// Id of the piece whose moves its neighbours may make.
    pub grants: String,
    /// Id of the piece it comes back as when it dies, once; `"self"`: the piece it is without any
    /// bonus.
    pub revives_as: String,
    /// Tags it gains (`flying` crosses rocks).
    pub tags: Vec<String>,
    /// Rules it gains.
    pub moves: Vec<MoveRule>,
    /// The piece also moves like this one.
    pub moves_of: String,
    /// What it gains besides once it has taken a piece, for the rest of the game.
    pub after_capture: Option<Box<Boon>>,
    /// What all this adds to its worth in the eyes of the bots, in hundredths of a pawn.
    pub value: u32,
}

/// `Boon::revives_as` for the piece itself.
const ITSELF: &str = "self";

impl Boon {
    /// `piece` with these changes on `ground`, those left out that do not fit it. `find` gives the
    /// piece of an id. `after_capture` and `revives_as` change what other pieces the game has: they
    /// are up to [`add_synergy`].
    pub fn given_to<'a>(
        &self,
        piece: &PieceDef,
        ground: Ground,
        find: impl Fn(&str) -> Option<&'a PieceDef>,
    ) -> PieceDef {
        let mut out = piece.clone();
        let mut change = |what: &dyn Fn(&mut PieceDef)| {
            let mut changed = out.clone();
            what(&mut changed);
            if changed.validate().is_ok() && ground.takes(piece, &changed) {
                out = changed;
            }
        };
        change(&|piece| piece.sight = piece.sight.saturating_add(self.sight));
        change(&|piece| piece.detect = piece.detect.saturating_add(self.detect));
        change(&|piece| piece.bomb_proof |= self.bomb_proof);
        change(&|piece| piece.warded |= self.warded);
        change(&|piece| piece.kills_captor |= self.kills_captor);
        change(&|piece| piece.explodes = piece.explodes.max(self.explodes));
        change(&|piece| piece.respawns |= self.respawns);
        change(&|piece| piece.moves_again |= self.moves_again);
        change(&|piece| piece.converts |= self.converts);
        change(&|piece| piece.returns |= self.returns);
        change(&|piece| piece.approaches |= self.approaches);
        change(&|piece| piece.guards = piece.guards.max(self.guards));
        change(&|piece| piece.shields = piece.shields.max(self.shields));
        change(&|piece| piece.paralyzes |= self.paralyzes);
        change(&|piece| piece.withdraws |= self.withdraws);
        change(&|piece| piece.pinches |= self.pinches);
        change(&|piece| piece.mirrors |= self.mirrors);
        change(&|piece| piece.perishes |= self.perishes);
        change(&|piece| piece.steps = piece.steps.max(self.steps));
        change(&|piece| {
            if piece.grants.is_empty() {
                piece.grants.clone_from(&self.grants);
            }
        });
        change(&|piece| {
            for tag in &self.tags {
                if !piece.tags.contains(tag) {
                    piece.tags.push(tag.clone());
                }
            }
        });
        let lent = find(&self.moves_of).map(|lender| lender.moves.as_slice());
        for rule in self.moves.iter().chain(lent.unwrap_or_default()) {
            let rule = ground.taught(piece, rule);
            change(&|piece| {
                if !piece.moves.contains(&rule) {
                    piece.moves.push(rule.clone());
                }
            });
        }
        out.value = out.value.saturating_add(self.value);
        if out.cost > 0 {
            out.cost = out.cost.saturating_add(self.value);
        }
        out
    }

    /// Every piece this names.
    fn names(&self) -> impl Iterator<Item = &str> {
        [self.grants.as_str(), self.revives_as.as_str(), self.moves_of.as_str()]
            .into_iter()
            .filter(|id| !id.is_empty() && *id != ITSELF)
    }

    /// What this brings that no piece can have on `ground`, if anything.
    fn unheard_of(&self, ground: Ground) -> Option<&'static str> {
        let flies = self.tags.iter().any(|tag| tag == "flying");
        match ground {
            Ground::Square | Ground::Hexagon => None,
            Ground::Kingdoms => [
                (self.approaches, "approaches"),
                (self.withdraws, "withdraws"),
                (self.pinches, "pinches"),
            ]
            .into_iter()
            .find_map(|(set, what)| set.then_some(what)),
            Ground::Commander => [
                (self.converts, "converts"),
                (!self.grants.is_empty(), "grants"),
                (self.mirrors, "mirrors"),
                (flies, "the tag 'flying'"),
            ]
            .into_iter()
            .find_map(|(set, what)| set.then_some(what)),
        }
    }

    /// `Err` says what is wrong, on `ground`, with a boon that is no tier of a race or class (what a
    /// relic, a mark or the gear of a run gives, roadmap 63). Nothing makes kinds of pieces for it as
    /// [`add_synergy`] does for a tier, so it has no `after_capture` and no `revives_as`.
    pub fn check_alone<'a>(&self, ground: Ground, find: &dyn Fn(&str) -> Option<&'a PieceDef>) -> Result<(), String> {
        if self.after_capture.is_some() || !self.revives_as.is_empty() {
            return Err(
                "after_capture and revives_as make kinds of their own, which only the tiers of a race or class do"
                    .to_string(),
            );
        }
        self.check(ground, find)
    }

    /// `Err` says what is wrong with it on `ground`. `find` gives the piece of an id.
    fn check<'a>(&self, ground: Ground, find: &dyn Fn(&str) -> Option<&'a PieceDef>) -> Result<(), String> {
        if *self == Boon::default() {
            return Err("the bonus changes nothing".to_string());
        }
        for id in self.names() {
            let Some(piece) = find(id).filter(|piece| !piece.royal) else {
                return Err(format!("the bonus names '{id}', which is no piece, or a royal one"));
            };
            if !ground.has(piece) {
                return Err(format!("the bonus names '{id}', which does not stand on this board"));
            }
        }
        if let Some(what) = self.unheard_of(ground) {
            return Err(format!(
                "the bonus brings {what}, which no piece can have on this board: give it tiers of its own"
            ));
        }
        if self.respawns && !self.revives_as.is_empty() {
            return Err("respawns and revives_as both bring the piece back: pick one".to_string());
        }
        if let Some(more) = &self.after_capture {
            if more.after_capture.is_some() || !more.revives_as.is_empty() {
                return Err("after_capture takes no after_capture and no revives_as of its own".to_string());
            }
            more.check(ground, find)?;
        }
        Ok(())
    }
}

/// One step of a race or class: so many different pieces, and what they bring.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TierDef {
    /// How many different pieces it takes.
    pub count: u8,
    pub description: String,
    pub description_en: String,
    #[serde(default)]
    pub to: Recipients,
    /// Only pieces that cost at most this get it; 0: all of them.
    #[serde(default)]
    pub max_cost: u32,
    pub boon: Boon,
}

impl TierDef {
    /// Whether it is for a piece that costs what `piece` does.
    pub fn suits(&self, piece: &PieceDef) -> bool {
        self.max_cost == 0 || piece_cost(piece) <= self.max_cost
    }

    fn info(&self) -> TierInfo {
        TierInfo {
            count: self.count,
            description: self.description.clone(),
            description_en: self.description_en.clone(),
        }
    }
}

/// A race or a class as declared in `data/traits/<id>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraitDef {
    pub id: String,
    pub axis: TraitAxis,
    /// Place among those of its axis.
    pub order: u8,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    /// Name of the picture the interface shows.
    pub icon: String,
    /// The fewest pieces first; an army that reaches one has those before it as well.
    pub tiers: Vec<TierDef>,
    /// The tiers on boards of hexagons; none: no piece of it is played there.
    #[serde(default)]
    pub hexagon: Vec<TierDef>,
    /// The tiers on the board of Cờ Tam Quốc; none: `tiers`.
    #[serde(default)]
    pub kingdoms: Vec<TierDef>,
    /// The tiers on the board of Cờ Tư Lệnh; none: `tiers`.
    #[serde(default)]
    pub commander: Vec<TierDef>,
}

impl TraitDef {
    /// Parses one trait file. [`TraitDef::check`] looks at it beside the pieces.
    pub fn from_toml(text: &str) -> Result<TraitDef, CoreError> {
        toml::from_str(text).map_err(|error| CoreError::parse("trait", error.to_string()))
    }

    /// Checks the file against the pieces of the game: `Err` says what is wrong.
    pub fn check(&self, pieces: &[PieceDef]) -> Result<(), CoreError> {
        let fail = |message: String| Err(CoreError::InvalidData(format!("trait '{}': {message}", self.id)));
        if !is_piece_id(&self.id) || !is_piece_id(&self.icon) {
            return fail("id and icon must be non-empty and use only a-z, 0-9 and _".to_string());
        }
        let texts = [&self.name, &self.name_en, &self.description, &self.description_en];
        if texts.iter().any(|text| text.trim().is_empty()) {
            return fail("it needs a name and a description in both languages".to_string());
        }
        if self.tiers.is_empty() {
            return fail(format!("it has no tiers, 1 to {MAX_TIERS} are allowed"));
        }
        let find = |id: &str| pieces.iter().find(|piece| piece.id == id);
        for ground in Ground::ALL {
            if let Err(message) = check_tiers(self.tiers_on(ground), ground, &find) {
                return fail(format!("on the ground '{ground:?}', {message}"));
            }
        }
        Ok(())
    }

    /// The tiers that count on `ground`; none when it has no pieces there.
    pub fn tiers_on(&self, ground: Ground) -> &[TierDef] {
        match ground {
            Ground::Hexagon => &self.hexagon,
            Ground::Kingdoms if !self.kingdoms.is_empty() => &self.kingdoms,
            Ground::Commander if !self.commander.is_empty() => &self.commander,
            Ground::Square | Ground::Kingdoms | Ground::Commander => &self.tiers,
        }
    }

    /// Its description for the piece library: the tiers of a board of squares, and those of the
    /// boards that have their own.
    pub fn info(&self) -> TraitInfo {
        let own = [
            (Ground::Hexagon, &self.hexagon),
            (Ground::Kingdoms, &self.kingdoms),
            (Ground::Commander, &self.commander),
        ];
        TraitInfo {
            elsewhere: own
                .into_iter()
                .filter(|(_, tiers)| !tiers.is_empty())
                .map(|(ground, tiers)| GroundTiers {
                    ground,
                    tiers: tiers.iter().map(TierDef::info).collect(),
                })
                .collect(),
            ..self.info_on(Ground::Square)
        }
    }

    /// Its description for a game on `ground`: only the tiers that count there.
    pub fn info_on(&self, ground: Ground) -> TraitInfo {
        TraitInfo {
            id: self.id.clone(),
            axis: self.axis,
            name: self.name.clone(),
            name_en: self.name_en.clone(),
            description: self.description.clone(),
            description_en: self.description_en.clone(),
            icon: self.icon.clone(),
            tiers: self.tiers_on(ground).iter().map(TierDef::info).collect(),
            elsewhere: Vec::new(),
        }
    }

    /// How many tiers `count` different pieces reach on `ground`.
    fn reached(&self, ground: Ground, count: usize) -> usize {
        self.tiers_on(ground)
            .iter()
            .take_while(|tier| usize::from(tier.count) <= count)
            .count()
    }
}

/// Checks one ladder of tiers, the one that counts on `ground`: `Err` says what is wrong.
fn check_tiers<'a>(
    tiers: &[TierDef],
    ground: Ground,
    find: &dyn Fn(&str) -> Option<&'a PieceDef>,
) -> Result<(), String> {
    if tiers.len() > MAX_TIERS {
        return Err(format!("it has {} tiers, 1 to {MAX_TIERS} are allowed", tiers.len()));
    }
    let mut last = 0;
    for tier in tiers {
        if tier.count <= last {
            return Err(format!(
                "the tier of {} comes after the one of {last}: the fewest pieces go first",
                tier.count
            ));
        }
        last = tier.count;
        if tier.description.trim().is_empty() || tier.description_en.trim().is_empty() {
            return Err(format!("the tier of {last} needs a description in both languages"));
        }
        tier.boon
            .check(ground, find)
            .map_err(|message| format!("the tier of {last}: {message}"))?;
    }
    Ok(())
}

/// Public description of a race or a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TraitInfo {
    pub id: String,
    pub axis: TraitAxis,
    pub name: String,
    pub name_en: String,
    pub description: String,
    pub description_en: String,
    pub icon: String,
    /// The tiers on the board of the game; in the piece library those on squares.
    pub tiers: Vec<TierInfo>,
    /// The boards with tiers of their own; only in the piece library.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<Vec<GroundTiers>>"))]
    pub elsewhere: Vec<GroundTiers>,
}

/// The tiers of a race or class on one kind of board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GroundTiers {
    pub ground: Ground,
    pub tiers: Vec<TierInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TierInfo {
    /// How many different pieces it takes.
    pub count: u8,
    pub description: String,
    pub description_en: String,
}

/// How many different pieces of a race or class an army has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TraitCount {
    /// The race or class.
    pub id: String,
    /// The different pieces that count, by the ids of their files.
    pub pieces: Vec<String>,
    /// How many of its tiers they reach.
    pub reached: u8,
}

/// The races and classes in a game and what the army of every player adds up to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Synergy {
    /// The races, then the classes, that some army has a piece of.
    pub traits: Vec<TraitInfo>,
    /// The armies in turn order, each with the races and classes it has a piece of, those of the
    /// highest tiers first.
    pub armies: Vec<Vec<TraitCount>>,
}

/// A piece made for one game out of another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadePiece {
    /// The id of the piece it was made from.
    pub of: String,
    pub piece: PieceDef,
}

/// What an army of `pieces` (one entry a piece, in any order) adds up to on `ground`: the races and
/// classes of `traits` it has a piece of, those of the highest tiers first, each with its pieces from
/// the dearest down. Two pieces of one file count once, whatever was made of them.
pub fn count_traits<'a>(
    traits: &[TraitDef],
    ground: Ground,
    pieces: impl IntoIterator<Item = &'a PieceDef>,
) -> Vec<TraitCount> {
    let mut kinds: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    // The dearest first, whatever the order they were given in: that could tell where they stand.
    let mut pieces: Vec<&PieceDef> = pieces.into_iter().collect();
    pieces.sort_by_key(|piece| (!piece.royal, std::cmp::Reverse(piece_cost(piece)), piece.id.as_str()));
    for piece in pieces {
        let base = base_id(&piece.id);
        for id in &piece.traits {
            let counted = kinds.entry(id).or_default();
            if !counted.contains(&base) {
                counted.push(base);
            }
        }
    }
    let mut counts: Vec<TraitCount> = traits
        .iter()
        .filter_map(|def| {
            let pieces = kinds.get(def.id.as_str())?;
            Some(TraitCount {
                id: def.id.clone(),
                pieces: pieces.iter().map(|id| (*id).to_string()).collect(),
                reached: u8::try_from(def.reached(ground, pieces.len())).unwrap_or(u8::MAX),
            })
        })
        .collect();
    counts.sort_by_key(|count| std::cmp::Reverse((count.reached, count.pieces.len())));
    counts
}

/// The bonuses an army that adds up to `counts` has, in the order of the files.
fn tiers_of<'t>(traits: &'t [TraitDef], ground: Ground, counts: &[TraitCount]) -> Vec<(&'t TraitDef, &'t TierDef)> {
    traits
        .iter()
        .filter_map(|def| counts.iter().find(|count| count.id == def.id).map(|count| (def, count)))
        .flat_map(|(def, count)| {
            def.tiers_on(ground)
                .iter()
                .take(usize::from(count.reached))
                .map(move |tier| (def, tier))
        })
        .collect()
}

/// Why a game cannot have races and classes, if it cannot: its rules name pieces, or hide which is
/// which.
fn barred(def: &VariantDef) -> Option<&'static str> {
    [
        (def.win != "capture_royal", "a game not won by taking the royal piece"),
        (
            !def.covered.is_empty(),
            "a board where nobody knows whose pieces lie face down",
        ),
        (def.tables > 1, "two boards"),
        (def.drops.is_some(), "drops"),
        (!def.lineups.is_empty(), "[[lineups]]"),
        (def.promotions.is_some(), "[promotions]"),
        (def.points.is_some(), "[points]"),
        (def.trade.is_some(), "[trade]"),
        (def.counting.is_some(), "[counting]"),
        (!def.blocked_pair.is_empty(), "blocked_pair"),
        (def.goal.as_ref().is_some_and(|goal| !goal.pieces.is_empty()), "[goal]"),
        (def.scatter.is_some(), "[scatter]"),
        (!def.made.is_empty(), "pieces that were made for it already"),
    ]
    .into_iter()
    .find_map(|(set, what)| set.then_some(what))
}

/// The pieces of a game while its bonuses are worked out.
struct Workshop<'a> {
    sources: &'a Sources<'a>,
    ground: Ground,
    made: Vec<MadePiece>,
    /// What was made already: the piece, the bonuses, whether it has taken a piece; and the id.
    known: Vec<(String, Vec<*const TierDef>, bool, String)>,
}

impl<'a> Workshop<'a> {
    fn source(&self, id: &str) -> Result<&'a PieceDef, String> {
        self.sources
            .pieces
            .iter()
            .find(|piece| piece.id == id)
            .ok_or_else(|| format!("unknown piece '{id}'"))
    }

    /// The bonuses of `tiers` that go to `piece`.
    fn due<'t>(piece: &PieceDef, tiers: &[(&'t TraitDef, &'t TierDef)]) -> Vec<&'t TierDef> {
        // A leader is counted and gets nothing: taking it has to stay as easy as it was.
        if piece.royal {
            return Vec::new();
        }
        tiers
            .iter()
            .filter(|(def, tier)| tier.to == Recipients::Army || piece.traits.contains(&def.id))
            .filter(|(_, tier)| tier.suits(piece))
            .map(|(_, tier)| *tier)
            .collect()
    }

    /// The id of the piece `id` with the bonuses of `tiers` it is due, made if it was not yet; `id`
    /// when it gets none. `seasoned`: it has taken a piece.
    fn make(&mut self, id: &str, tiers: &[(&TraitDef, &TierDef)], seasoned: bool) -> Result<String, String> {
        let due = Workshop::due(self.source(id)?, tiers);
        self.make_with(id, &due, tiers, seasoned)
    }

    /// The same, with the bonuses `due` whatever the piece `id` is by itself: a hero keeps those of the
    /// soldier it was.
    fn make_with(
        &mut self,
        id: &str,
        due: &[&TierDef],
        tiers: &[(&TraitDef, &TierDef)],
        seasoned: bool,
    ) -> Result<String, String> {
        let source = self.source(id)?;
        let ground = self.ground;
        let key: Vec<*const TierDef> = due.iter().map(|tier| std::ptr::from_ref(*tier)).collect();
        if let Some((.., made)) = self
            .known
            .iter()
            .find(|(of, tiers, taken, _)| of == id && *tiers == key && *taken == seasoned)
        {
            return Ok(made.clone());
        }
        let find = |id: &str| self.sources.pieces.iter().find(|piece| piece.id == id);
        let mut piece = source.clone();
        for tier in due {
            piece = tier.boon.given_to(&piece, ground, find);
        }
        let lessons: Vec<&Boon> = due
            .iter()
            .filter_map(|tier| tier.boon.after_capture.as_deref())
            .collect();
        if seasoned {
            for lesson in &lessons {
                piece = lesson.given_to(&piece, ground, find);
            }
        }
        let number = self.made.iter().filter(|made| made.of == id).count();
        piece.id = format!("{id}{MADE_SEPARATOR}s{number}");
        // The last bonus that brings it back says as what.
        for tier in due.iter().filter(|tier| !tier.boon.revives_as.is_empty()) {
            let mut changed = piece.clone();
            changed.revives_as = if tier.boon.revives_as == ITSELF {
                id.to_string()
            } else {
                tier.boon.revives_as.clone()
            };
            if changed.validate().is_ok() && ground.takes(source, &changed) {
                piece = changed;
            }
        }
        // Another kind it turns into by taking a piece, for as far as the ground is concerned.
        let pupil = PieceDef {
            promotes_on_capture: id.to_string(),
            ..piece.clone()
        };
        let learns = !seasoned
            && ground.takes(source, &pupil)
            && !lessons.is_empty()
            && !piece.immobile
            && !piece.mirrors
            && !piece.perishes
            && piece.promotes_on_capture.is_empty()
            && piece.becomes.is_empty();
        let changed = PieceDef {
            id: source.id.clone(),
            value: source.value,
            cost: source.cost,
            ..piece.clone()
        };
        if changed == *source && !learns {
            self.known.push((id.to_string(), key, seasoned, id.to_string()));
            return Ok(id.to_string());
        }
        // Known before what it turns into is made: two pieces may turn into each other.
        self.known
            .push((id.to_string(), key.clone(), seasoned, piece.id.clone()));
        let place = self.made.len();
        if seasoned {
            piece.name = format!("{} lão luyện", source.name);
            let english = if source.name_en.is_empty() {
                &source.name
            } else {
                &source.name_en
            };
            piece.name_en = format!("Veteran {english}");
        }
        self.made.push(MadePiece {
            of: id.to_string(),
            piece: piece.clone(),
        });
        // The same soldier in another shape keeps what its army gives it; one that promotes is a new
        // piece and does not.
        if !piece.becomes.is_empty() {
            piece.becomes = self.make(&source.becomes, tiers, seasoned)?;
        }
        if !piece.hero.is_empty() {
            piece.hero = self.make_with(&source.hero, due, tiers, seasoned)?;
        }
        if learns {
            piece.promotes_on_capture = self.make(id, tiers, true)?;
        } else if !piece.promotes_on_capture.is_empty() {
            piece.promotes_on_capture = self.make(&source.promotes_on_capture, tiers, seasoned)?;
        }
        piece.validate().map_err(|error| error.to_string())?;
        self.made[place].piece = piece;
        Ok(self.made[place].piece.id.clone())
    }

    /// A piece of the game: one that was made, or one of a file.
    fn piece(&self, id: &str) -> Result<&PieceDef, String> {
        match self.made.iter().find(|made| made.piece.id == id) {
            Some(made) => Ok(&made.piece),
            None => self.source(id).map(|piece| piece as &PieceDef),
        }
    }
}

/// The ground of the composed game `def`.
fn ground_of(def: &VariantDef, sources: &Sources) -> Ground {
    let piece = |id: &String| sources.pieces.iter().find(|piece| piece.id == *id);
    Ground::of(def.geometry, def.pieces.iter().filter_map(piece).any(is_troop))
}

/// Has the rules of `def` that name pieces name what was made of them instead, `ids` being the pieces
/// the game has now: the groups a side may not lose, the pieces an endless chase is judged by.
fn name_again(def: &mut VariantDef, ids: &[String]) {
    let rename = |list: &mut Vec<String>| {
        *list = ids
            .iter()
            .filter(|id| list.iter().any(|old| old == base_id(id)))
            .cloned()
            .collect();
    };
    def.losses.iter_mut().for_each(|group| rename(&mut group.pieces));
    if let Some(rules) = &mut def.perpetual {
        rename(&mut rules.free);
        rename(&mut rules.prized);
    }
}

/// Counts the races and classes of every army of the composed game `def` and gives its pieces the
/// bonuses they reach: the pieces that change are replaced on the board by ones made for this
/// game, and `def.synergy` says what every army adds up to. `Err` when the game has rules that
/// this does not go with.
pub fn add_synergy(def: &mut VariantDef, sources: &Sources) -> Result<(), CoreError> {
    add_synergy_to(def, sources, |_| true)
}

/// The same with bonuses for some of the armies only, `counts` by their place in the turn order: what
/// a tier is worth shows when one side alone has it.
pub fn add_synergy_to(
    def: &mut VariantDef,
    sources: &Sources,
    counts: impl Fn(usize) -> bool,
) -> Result<(), CoreError> {
    let id = def.id.clone();
    let fail = |message: String| CoreError::InvalidData(format!("variant '{id}': {message}"));
    if let Some(what) = barred(def) {
        return Err(fail(format!("races and classes do not go with {what}")));
    }
    if sources.traits.is_empty() {
        return Err(fail("there are no races and classes to count".to_string()));
    }
    let ground = ground_of(def, sources);
    let mut workshop = Workshop {
        sources,
        ground,
        made: Vec::new(),
        known: Vec::new(),
    };
    let mut letters: Vec<(char, String)> = Vec::with_capacity(def.pieces.len());
    for id in &def.pieces {
        let own = match def.symbols.get(id).and_then(|text| text.chars().next()) {
            Some(letter) => letter,
            None => workshop.source(id).map_err(&fail)?.symbol_char(),
        };
        letters.push((own, id.clone()));
    }
    let piece_of = |letter: char| -> Result<&String, CoreError> {
        letters
            .iter()
            .find(|(own, _)| *own == upper(letter))
            .map(|(_, id)| id)
            .ok_or_else(|| fail(format!("the setup uses '{letter}', which is no piece of it")))
    };
    let players = usize::from(def.players.unwrap_or(2));
    // On these boards everybody's pieces are written like White's, in capital letters.
    let shared = players > 2 || matches!(def.geometry, Geometry::Hex | Geometry::Round);

    // The letters of every army, with how many stand on the board.
    let mut stands: Vec<Vec<(char, usize)>> = vec![Vec::new(); players];
    let mut stand = |player: usize, letter: char| {
        let letter = upper(letter);
        match stands[player].iter_mut().find(|(own, _)| *own == letter) {
            Some((_, count)) => *count += 1,
            None => stands[player].push((letter, 1)),
        }
    };
    for (player, rows) in std::iter::once(&def.setup).chain(&def.rosters).enumerate() {
        for c in rows.iter().flat_map(|row| row.chars()).filter(|c| c.is_alphabetic()) {
            if shared && def.rosters.is_empty() {
                (0..players).for_each(|player| stand(player, c));
            } else if shared {
                stand(player, c);
            } else {
                stand(usize::from(!c.is_uppercase()), c);
            }
        }
    }

    // What every army adds up to, and the pieces it has instead of its own.
    let mut armies: Vec<Vec<TraitCount>> = Vec::with_capacity(players);
    let mut swaps: Vec<Vec<(char, String)>> = Vec::with_capacity(players);
    let mut numbers: BTreeMap<String, usize> = BTreeMap::new();
    for (player, army) in stands.iter().enumerate() {
        let mut pieces: Vec<&PieceDef> = Vec::with_capacity(army.len());
        for &(letter, _) in army {
            pieces.push(workshop.source(piece_of(letter)?).map_err(&fail)?);
        }
        let traits = if counts(player) { sources.traits } else { &[] };
        let counts = count_traits(traits, ground, pieces);
        let tiers = tiers_of(traits, ground, &counts);
        let mut swap = Vec::with_capacity(army.len());
        for &(letter, count) in army {
            let now = workshop.make(piece_of(letter)?, &tiers, false).map_err(&fail)?;
            *numbers.entry(now.clone()).or_default() += count;
            swap.push((letter, now));
        }
        armies.push(counts);
        swaps.push(swap);
    }

    // The pieces of the game: those on the board, in the order they were listed in, then what they,
    // the tiles and the items bring in.
    let mut ids: Vec<String> = Vec::new();
    for id in &def.pieces {
        let own = workshop
            .made
            .iter()
            .filter(|made| made.of == *id)
            .map(|made| made.piece.id.as_str());
        name_all(
            &mut ids,
            own.chain([id.as_str()]).filter(|id| numbers.contains_key(*id)),
        );
    }
    for tile in &def.tiles {
        let tile = sources.tiles.iter().find(|other| other.id == *tile);
        name_all(&mut ids, tile.map(|tile| tile.transforms_to.as_str()));
    }
    for item in &def.items {
        if let ItemEffect::Summon { piece } | ItemEffect::Transform { piece, .. } | ItemEffect::Hex { piece, .. } =
            &item.effect
        {
            name_all(&mut ids, [piece.as_str()]);
        }
    }
    let mut next = 0;
    while next < ids.len() {
        let piece = workshop.piece(&ids[next]).map_err(&fail)?.clone();
        let named = [
            &piece.becomes,
            &piece.promotes_on_capture,
            &piece.leaves,
            &piece.grants,
            &piece.hero,
            &piece.revives_as,
        ];
        name_all(&mut ids, piece.promotes_to.iter().chain(named).map(String::as_str));
        if !piece.leaves_tile.is_empty() && piece.leaves_tile != PLAIN_TILE {
            name_all(&mut def.tiles, [piece.leaves_tile.as_str()]);
        }
        next += 1;
    }

    // Letters: a royal piece keeps its own first, then whoever there are most of.
    let mut order: Vec<&String> = ids.iter().collect();
    order.sort_by_key(|id| {
        let royal = workshop.piece(id).is_ok_and(|piece| piece.royal);
        (
            !royal,
            std::cmp::Reverse(numbers.get(id.as_str()).copied().unwrap_or(0)),
        )
    });
    let mut given: Vec<(String, char)> = Vec::with_capacity(ids.len());
    let mut symbols: BTreeMap<String, String> = BTreeMap::new();
    let mut letters: BTreeMap<String, char> = BTreeMap::new();
    for id in order {
        let piece = workshop.piece(id).map_err(&fail)?;
        let source = workshop
            .made
            .iter()
            .find(|made| made.piece.id == *id)
            .map_or(id, |made| &made.of);
        let own = def
            .symbols
            .get(source)
            .and_then(|text| text.chars().next())
            .unwrap_or_else(|| piece.symbol_char());
        let taken = |letter: char| given.iter().any(|(_, other)| *other == letter);
        let letter = if taken(own) {
            spare_letters()
                .find(|letter| !taken(*letter))
                .ok_or_else(|| fail("too many kinds of pieces".to_string()))?
        } else {
            own
        };
        if letter != piece.symbol_char() {
            symbols.insert(id.clone(), letter.to_string());
        }
        // Whatever it stands in the setup as, players read the letter they know.
        letters.insert(id.clone(), letter_of(&def.symbols, piece));
        given.push((id.clone(), letter));
    }

    let rewrite = |player: usize, c: char| -> char {
        let small = c.is_lowercase();
        let now = swaps[player]
            .iter()
            .find(|(own, _)| *own == upper(c))
            .and_then(|(_, id)| given.iter().find(|(other, _)| other == id));
        match now {
            Some(&(_, letter)) if small => lower(letter),
            Some(&(_, letter)) => letter,
            None => c,
        }
    };
    let rows = |rows: &[String], owner: &dyn Fn(char) -> usize| -> Vec<String> {
        rows.iter()
            .map(|row| {
                row.chars()
                    .map(|c| if c.is_alphabetic() { rewrite(owner(c), c) } else { c })
                    .collect()
            })
            .collect()
    };
    let setup = rows(&def.setup, &|c| usize::from(!shared && !c.is_uppercase()));
    let mut rosters: Vec<Vec<String>> = def
        .rosters
        .iter()
        .enumerate()
        .map(|(at, own)| rows(own, &|_| at + 1))
        .collect();
    // One setup stood for everybody: no longer when they have different bonuses.
    if shared && rosters.is_empty() && swaps.iter().any(|swap| *swap != swaps[0]) {
        rosters = (1..players).map(|player| rows(&def.setup, &|_| player)).collect();
    }
    let has = |id: &String| armies.iter().flatten().any(|count| count.id == *id);
    let traits = sources
        .traits
        .iter()
        .filter(|def| has(&def.id))
        .map(|def| def.info_on(ground))
        .collect();
    workshop.made.retain(|made| ids.contains(&made.piece.id));
    if ground == Ground::Commander {
        let pieces = ids.iter().map(|id| workshop.piece(id)).collect::<Result<Vec<_>, _>>();
        let mut guests = pieces.map_err(&fail)?;
        guests.retain(|piece| !is_troop(piece));
        def.enlisted = guests.iter().map(|guest| guest.id.clone()).collect();
        // What a tier brings into the game: whoever comes back as another piece.
        guests.retain(|guest| !def.pieces.iter().any(|old| old == base_id(&guest.id)));
        let troops: Vec<PieceDef> = guests.into_iter().map(PieceDef::enlisted).collect();
        join_losses(&mut def.losses, &troops, sources);
    }
    name_again(def, &ids);
    def.setup = setup;
    def.rosters = rosters;
    def.pieces = ids;
    def.symbols = symbols;
    def.letters = letters;
    def.made = workshop.made;
    def.synergy = Some(Synergy { traits, armies });
    Ok(())
}
