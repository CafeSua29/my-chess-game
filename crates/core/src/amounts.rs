//! How much of its map a game has (roadmap 36): the players may ask for more or less of what the
//! rules of a mode lay, tile by tile, or for none of a kind. Everybody still gets as much as
//! everybody else, and what does not fit is left out for all of them alike.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::compose::{ModeDef, MoreMap, TileNeed};
use crate::tile::TileDef;

/// What the share of a kind of terrain may be, in percent of the usual one: none, little, the
/// usual, much.
pub const TERRAIN_AMOUNTS: [u32; 4] = [0, 50, 100, 200];
/// Most copies of an object, and most pairs of portals, for each player.
pub const MOST_OF_A_KIND: u32 = 3;
/// How many places the portals that move may go round (roadmap 40).
pub const PORTAL_STOPS: [u32; 4] = [2, 3, 4, 6];
/// After how many plies they may move on (roadmap 40).
pub const PORTAL_EVERY: [u32; 5] = [4, 6, 10, 16, 24];

/// How much of each thing the rules of a game lay on its map; what is not named comes as usual.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MapChoices {
    /// Tile id -> its share of the terrain, in percent of the usual one: one of
    /// [`TERRAIN_AMOUNTS`].
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<BTreeMap<String, u32>>", optional))]
    pub terrain: BTreeMap<String, u32>,
    /// Tile id -> how many of this object every player gets, at most [`MOST_OF_A_KIND`]; one is
    /// usual.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<BTreeMap<String, u32>>", optional))]
    pub objects: BTreeMap<String, u32>,
    /// Pairs of portals for each player, at most [`MOST_OF_A_KIND`].
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub portals: Option<u32>,
    /// How many places the portals go round, one of [`PORTAL_STOPS`]; only for a game whose portals
    /// move (roadmap 40).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub portal_stops: Option<u32>,
    /// After how many plies they move on, one of [`PORTAL_EVERY`]; the same.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub portal_every: Option<u32>,
}

impl MapChoices {
    pub fn is_empty(&self) -> bool {
        *self == MapChoices::default()
    }

    fn of_terrain(&self, id: &str) -> u32 {
        self.terrain.get(id).copied().unwrap_or(100)
    }

    fn of_object(&self, id: &str) -> u32 {
        self.objects.get(id).copied().unwrap_or(1)
    }

    fn of_portals(&self, mode: &ModeDef) -> u32 {
        self.portals.unwrap_or(u32::from(mode.portals))
    }

    /// The same without what is only the usual amount in a game of `mode`.
    pub fn trimmed(&self, mode: &ModeDef) -> MapChoices {
        let but = |amounts: &BTreeMap<String, u32>, usual: u32| {
            amounts
                .iter()
                .filter(|&(_, &amount)| amount != usual)
                .map(|(id, &amount)| (id.clone(), amount))
                .collect()
        };
        MapChoices {
            terrain: but(&self.terrain, 100),
            objects: but(&self.objects, 1),
            portals: self.portals.filter(|&pairs| pairs != u32::from(mode.portals)),
            portal_stops: self.portal_stops.filter(|&stops| stops != u32::from(mode.portal_stops)),
            portal_every: self.portal_every.filter(|&every| every != mode.portal_every),
        }
    }

    /// Checks the amounts against what the rules of a game lay: every amount is one that is offered
    /// and of something `mode` lays, and each of `parts`, the rules it is made of, still lays
    /// something: a rule that does nothing is left out instead.
    pub fn check(&self, mode: &ModeDef, parts: &[&ModeDef], tiles: &[TileDef]) -> Result<(), String> {
        for (id, amount) in &self.terrain {
            if !mode.terrain.contains(id) {
                return Err(format!("the rules of this game lay no terrain '{id}'"));
            }
            if !TERRAIN_AMOUNTS.contains(amount) {
                return Err(format!(
                    "'{id}' may have {TERRAIN_AMOUNTS:?} percent of its usual share, not {amount}"
                ));
            }
        }
        for (id, amount) in &self.objects {
            if !mode.objects.contains(id) {
                return Err(format!("the rules of this game lay no object '{id}'"));
            }
            if *amount > MOST_OF_A_KIND {
                return Err(format!("a side gets at most {MOST_OF_A_KIND} of '{id}', not {amount}"));
            }
        }
        if let Some(pairs) = self.portals {
            if mode.portals == 0 {
                return Err("the rules of this game have no portals".to_string());
            }
            if pairs > MOST_OF_A_KIND {
                return Err(format!(
                    "a side gets at most {MOST_OF_A_KIND} pairs of portals, not {pairs}"
                ));
            }
        }
        let schedule = [
            ("places", self.portal_stops, &PORTAL_STOPS[..]),
            ("plies between their moves", self.portal_every, &PORTAL_EVERY[..]),
        ];
        for (what, chosen, offered) in schedule {
            let Some(number) = chosen else { continue };
            if mode.portal_stops < 2 {
                return Err(format!(
                    "the portals of this game stay where they are: it has no {what}"
                ));
            }
            if !offered.contains(&number) {
                return Err(format!("the portals may have {offered:?} {what}, not {number}"));
            }
        }
        let needs = |id: &String| {
            tiles
                .iter()
                .find(|tile| tile.id == *id)
                .map_or(TileNeed::Nothing, TileNeed::of)
        };
        for part in parts {
            // A tile that does nothing in this game is not laid anyway (a watchtower without the fog).
            let laid = |id: &String| needs(id) != TileNeed::Fog || mode.fog;
            let lays = |part: &ModeDef, map: &MapChoices| {
                part.river
                    || part.terrain.iter().any(|id| map.of_terrain(id) > 0 && laid(id))
                    || part.objects.iter().any(|id| map.of_object(id) > 0 && laid(id))
                    || (part.portals > 0 && map.portals != Some(0))
            };
            if lays(part, &MapChoices::default()) && !lays(part, self) {
                return Err(format!(
                    "nothing of '{}' is left on the map: leave the rule out instead",
                    part.id
                ));
            }
            if part.portal_stops > 1 && self.portals == Some(0) {
                return Err(format!("'{}' moves portals: it needs a pair at least", part.id));
            }
        }
        // A lever without gates does nothing, and neither do gates that nobody can move.
        let left = |map: &MapChoices, need: TileNeed| {
            mode.terrain
                .iter()
                .any(|id| map.of_terrain(id) > 0 && needs(id) == need)
                || mode.objects.iter().any(|id| map.of_object(id) > 0 && needs(id) == need)
        };
        let complete = |map: &MapChoices| left(map, TileNeed::Flipped) == left(map, TileNeed::Lever);
        if complete(&MapChoices::default()) && !complete(self) {
            return Err("levers and gates need each other on the map".to_string());
        }
        Ok(())
    }

    /// `mode` with these amounts of everything on its map.
    pub(crate) fn laid_by(&self, mode: &ModeDef, tiles: &[TileDef]) -> Result<ModeDef, String> {
        self.check(mode, &[mode], tiles)?;
        let shares: Vec<(&String, u32)> = mode.terrain.iter().map(|id| (id, self.of_terrain(id))).collect();
        let sum: u32 = shares.iter().map(|(_, share)| share).sum();
        // A kind is listed as often as its share says: one is drawn from the list for each square.
        let unit = shares.iter().fold(0, |unit, &(_, share)| gcd(unit, share)).max(1);
        let terrain: Vec<String> = shares
            .iter()
            .flat_map(|&(id, share)| (0..share / unit).map(move |_| id.clone()))
            .collect();
        let usual = 100 * u32::try_from(shares.len()).unwrap_or(u32::MAX).max(1);
        let percent = match sum {
            0 => 0,
            _ => (u32::from(mode.terrain_percent) * sum / usual).clamp(1, 50),
        };
        let more = (1..MOST_OF_A_KIND)
            .flat_map(|copy| mode.objects.iter().filter(move |id| self.of_object(id) > copy))
            .cloned()
            .collect();
        let pairs = self.of_portals(mode);
        let usual_pairs = u32::from(mode.portals);
        let (told, told_en) = self.told(mode, tiles);
        Ok(ModeDef {
            terrain,
            terrain_percent: u8::try_from(percent).unwrap_or(50),
            objects: mode
                .objects
                .iter()
                .filter(|id| self.of_object(id) > 0)
                .cloned()
                .collect(),
            portals: u8::try_from(pairs.min(usual_pairs)).unwrap_or(mode.portals),
            portal_stops: self
                .portal_stops
                .and_then(|stops| u8::try_from(stops).ok())
                .unwrap_or(mode.portal_stops),
            portal_every: self.portal_every.unwrap_or(mode.portal_every),
            more: MoreMap {
                objects: more,
                portals: u8::try_from(pairs.saturating_sub(usual_pairs)).unwrap_or(0),
                told,
                told_en,
            },
            ..mode.clone()
        })
    }

    /// What the description of the game says of the amounts that are not the usual ones, in
    /// Vietnamese and in English.
    fn told(&self, mode: &ModeDef, tiles: &[TileDef]) -> (String, String) {
        let own = self.trimmed(mode);
        let names = |id: &String| {
            tiles.iter().find(|tile| tile.id == *id).map_or_else(
                || (id.clone(), id.clone()),
                |tile| {
                    let name_en = if tile.name_en.is_empty() {
                        &tile.name
                    } else {
                        &tile.name_en
                    };
                    (tile.name.clone(), name_en.clone())
                },
            )
        };
        let mut parts: Vec<(String, String)> = Vec::new();
        for (id, share) in &own.terrain {
            let (name, name_en) = names(id);
            let (word, word_en) = match share {
                0 => ("không có", "none"),
                share if *share < 100 => ("ít", "little"),
                _ => ("nhiều", "much"),
            };
            parts.push((format!("{name}: {word}"), format!("{name_en}: {word_en}")));
        }
        for (id, copies) in &own.objects {
            let (name, name_en) = names(id);
            parts.push(match copies {
                0 => (format!("{name}: không có"), format!("{name_en}: none")),
                _ => (
                    format!("{name}: {copies} mỗi bên"),
                    format!("{name_en}: {copies} a side"),
                ),
            });
        }
        if let Some(pairs) = own.portals {
            parts.push(match pairs {
                0 => ("Cổng: không có".to_string(), "Portals: none".to_string()),
                1 => ("Cổng: 1 cặp mỗi bên".to_string(), "Portals: 1 pair a side".to_string()),
                _ => (
                    format!("Cổng: {pairs} cặp mỗi bên"),
                    format!("Portals: {pairs} pairs a side"),
                ),
            });
        }
        if let Some(stops) = own.portal_stops {
            parts.push((
                format!("Cổng đi vòng qua {stops} chỗ"),
                format!("Portals go round {stops} places"),
            ));
        }
        if let Some(every) = own.portal_every {
            parts.push((
                format!("Cổng dời sau mỗi {every} lượt đi"),
                format!("Portals move every {every} moves"),
            ));
        }
        if parts.is_empty() {
            return (String::new(), String::new());
        }
        let join = |text: fn(&(String, String)) -> &str| parts.iter().map(text).collect::<Vec<_>>().join("; ");
        (
            format!("Bản đồ tự chỉnh ({}).", join(|part| &part.0)),
            format!("The map as the players chose it ({}).", join(|part| &part.1)),
        )
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode() -> ModeDef {
        ModeDef::from_toml(
            r#"
id = "test"
layer = "rule"
name = "Test"
description = ""
order = 1
win = "checkmate"
terrain = ["rock", "water", "mud"]
terrain_percent = 24
objects = ["bomb", "treasure"]
portals = 1
"#,
        )
        .expect("a mode")
    }

    fn chosen(text: &str) -> MapChoices {
        toml::from_str(text).expect("map choices")
    }

    #[test]
    fn the_usual_amounts_change_nothing() {
        let same = chosen("portals = 1\n[terrain]\nrock = 100\n[objects]\nbomb = 1");
        assert_eq!(same.laid_by(&mode(), &[]).expect("fits"), mode());
        assert!(same.trimmed(&mode()).is_empty());
    }

    #[test]
    fn a_kind_of_terrain_takes_its_share() {
        let laid = |text: &str| chosen(text).laid_by(&mode(), &[]).expect("fits");
        let one = laid("[terrain]\nrock = 0\nwater = 50");
        assert_eq!(one.terrain, ["water", "mud", "mud"]);
        assert_eq!(one.terrain_percent, 12, "half of the usual 24 percent");
        let much = laid("[terrain]\nrock = 200\nwater = 200\nmud = 200");
        assert_eq!((much.terrain.len(), much.terrain_percent), (3, 48));
        let none = laid("[terrain]\nrock = 0\nwater = 0\nmud = 0");
        assert_eq!((none.terrain.len(), none.terrain_percent), (0, 0));
    }

    #[test]
    fn objects_and_portals_come_in_numbers() {
        let laid = |text: &str| chosen(text).laid_by(&mode(), &[]).expect("fits");
        let more = laid("portals = 3\n[objects]\nbomb = 3\ntreasure = 2");
        assert_eq!(more.objects, ["bomb", "treasure"]);
        assert_eq!(more.more.objects, ["bomb", "treasure", "bomb"]);
        assert_eq!((more.portals, more.more.portals), (1, 2));
        assert_eq!(
            more.more.told,
            "Bản đồ tự chỉnh (bomb: 3 mỗi bên; treasure: 2 mỗi bên; Cổng: 3 cặp mỗi bên)."
        );
        let less = laid("portals = 0\n[objects]\nbomb = 0");
        assert_eq!(less.objects, ["treasure"]);
        assert_eq!((less.portals, less.more.portals), (0, 0));
    }

    #[test]
    fn portals_that_move_keep_another_schedule() {
        let mut wanders = mode();
        (wanders.portal_stops, wanders.portal_every) = (4, 10);
        let usual = chosen("portal_stops = 4\nportal_every = 10");
        assert_eq!(usual.laid_by(&wanders, &[]).expect("fits"), wanders);
        assert!(usual.trimmed(&wanders).is_empty());
        let laid = chosen("portal_stops = 2\nportal_every = 24")
            .laid_by(&wanders, &[])
            .expect("fits");
        assert_eq!((laid.portal_stops, laid.portal_every), (2, 24));
        assert_eq!((laid.portals, laid.terrain_percent), (1, 24), "the rest is as usual");
        assert_eq!(
            laid.more.told,
            "Bản đồ tự chỉnh (Cổng đi vòng qua 2 chỗ; Cổng dời sau mỗi 24 lượt đi)."
        );
        let wrong = |text: &str, mode: &ModeDef| chosen(text).check(mode, &[mode], &[]).expect_err(text);
        assert!(wrong("portal_stops = 5", &wanders).contains("not 5"));
        assert!(wrong("portal_every = 0", &wanders).contains("not 0"));
        assert!(wrong("portal_stops = 2", &mode()).contains("stay where they are"));
        assert!(wrong("portal_every = 10", &mode()).contains("stay where they are"));
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        let wrong = |text: &str| {
            let map = chosen(text);
            map.check(&mode(), &[&mode()], &[]).expect_err(text)
        };
        assert!(wrong("[terrain]\nlava = 50").contains("no terrain 'lava'"));
        assert!(wrong("[terrain]\nrock = 70").contains("percent"));
        assert!(wrong("[objects]\nrock = 1").contains("no object 'rock'"));
        assert!(wrong("[objects]\nbomb = 4").contains("at most 3"));
        assert!(wrong("portals = 4").contains("at most 3 pairs"));
        let nothing = "portals = 0\n[terrain]\nrock = 0\nwater = 0\nmud = 0\n[objects]\nbomb = 0\ntreasure = 0";
        assert!(wrong(nothing).contains("nothing of 'test' is left"));
        let mut wanders = mode();
        wanders.portal_stops = 4;
        let error = chosen("portals = 0")
            .check(&wanders, &[&wanders], &[])
            .expect_err("no portal");
        assert!(error.contains("a pair at least"), "{error}");
        let mut plain = mode();
        plain.portals = 0;
        let error = chosen("portals = 1")
            .check(&plain, &[&plain], &[])
            .expect_err("no portals");
        assert!(error.contains("no portals"), "{error}");
    }
}
