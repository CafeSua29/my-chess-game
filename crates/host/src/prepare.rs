//! What is chosen before a game of a mode (roadmap 28): bans, armies built within a budget, a
//! position set up by hand. The UI says what it wants ([`Preparation`]); here that becomes the
//! exact pieces of the game ([`Choices`]), which are what a save keeps: a random army is drawn once
//! and stays what it was even when the pieces or their costs change later.

use chess_core::{
    ARMY_BUDGETS, ArmySlot, COLORS, Choices, DEFAULT_BUDGET, FRONT_COST, GameState, Ground, MapChoices, Muster, Rng,
    Variant, check_start, copy_limit, piece_cost, position_start,
};
use chess_data::Catalog;

use crate::import;
use crate::protocol::{ArmyRules, ArmySource, PoolPiece, Preparation};

/// Most pieces banned from one game.
pub const MAX_BANS: usize = 24;
/// What a budget may be, in percent of the ordinary army.
const BUDGETS: std::ops::RangeInclusive<u32> = 50..=200;
/// Mixed into the seed of the game for the armies the host draws.
const ARMY_STREAM: u64 = 0x4152_4D59_2121_2121;
/// How often random armies are drawn again when a side could take the king with the first move.
const ATTEMPTS: u64 = 16;

/// The rules for building an army of `mode` on `board`, as the UI needs them.
pub fn rules(catalog: &Catalog, mode: &str, board: &str, budget: Option<u32>) -> Result<ArmyRules, String> {
    let muster = muster(catalog, mode, board, budget)?;
    let def = catalog.mode(mode)?;
    let builds = def.takes_armies();
    let size = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    Ok(ArmyRules {
        budget: muster.budget,
        budgets: ARMY_BUDGETS.to_vec(),
        home: slots(&muster),
        squares: muster.squares.clone(),
        royal_squares: muster.royal_squares(),
        front: muster.front.clone(),
        front_cost: FRONT_COST,
        max_pieces: size(muster.home.len()),
        max_bans: size(MAX_BANS),
        pool: muster
            .pool
            .iter()
            .map(|piece| PoolPiece {
                id: piece.id.clone(),
                cost: piece_cost(piece),
                limit: copy_limit(piece_cost(piece)).map(|limit| {
                    let own = muster.home.iter().filter(|(_, other)| other.id == piece.id).count();
                    size(limit.max(own))
                }),
                may_ban: muster.may_ban(&piece.id),
            })
            .collect(),
        builds,
        placeable: if builds {
            catalog.placeable(mode, board).unwrap_or_default()
        } else {
            Vec::new()
        },
        traits: if def.synergy {
            let ground = catalog
                .board(board)
                .map_or(Ground::Square, |board| catalog.sources().ground(board));
            catalog.traits().iter().map(|def| def.info_on(ground)).collect()
        } else {
            Vec::new()
        },
    })
}

fn muster<'a>(catalog: &'a Catalog, mode: &str, board: &str, budget: Option<u32>) -> Result<Muster<'a>, String> {
    let budget = budget.unwrap_or(DEFAULT_BUDGET);
    if !BUDGETS.contains(&budget) {
        return Err(format!(
            "the budget must be between {}% and {}%",
            BUDGETS.start(),
            BUDGETS.end()
        ));
    }
    catalog.muster(mode, board, budget)
}

fn slots(muster: &Muster) -> Vec<ArmySlot> {
    muster
        .home
        .iter()
        .map(|&(square, piece)| ArmySlot {
            square,
            piece: piece.id.clone(),
        })
        .collect()
}

fn check_bans(muster: &Muster, bans: &[String]) -> Result<(), String> {
    if bans.len() > MAX_BANS {
        return Err(format!("{} pieces are banned, at most {MAX_BANS} allowed", bans.len()));
    }
    for (index, id) in bans.iter().enumerate() {
        if bans[..index].contains(id) {
            return Err(format!("'{id}' is banned twice"));
        }
        if !muster.may_ban(id) {
            return Err(format!("'{id}' cannot be banned"));
        }
    }
    Ok(())
}

/// An army drawn within the budget, without the banned pieces.
pub fn draw(
    catalog: &Catalog,
    mode: &str,
    board: &str,
    budget: Option<u32>,
    bans: &[String],
    seed: u32,
) -> Result<Vec<ArmySlot>, String> {
    let muster = muster(catalog, mode, board, budget)?;
    check_bans(&muster, bans)?;
    Ok(muster.draw(bans, &mut Rng::new(u64::from(seed) ^ ARMY_STREAM)))
}

/// Checks an army somebody brings to a room (roadmap 31) against the rules of the game and the
/// bans; an empty one brings nothing.
pub fn check_army(
    catalog: &Catalog,
    mode: &str,
    board: &str,
    budget: Option<u32>,
    bans: &[String],
    army: &[ArmySlot],
) -> Result<(), String> {
    if army.is_empty() {
        return Ok(());
    }
    if !catalog.mode(mode)?.takes_armies() {
        return Err("this mode draws its pieces itself: nobody brings an army".to_string());
    }
    let muster = muster(catalog, mode, board, budget)?;
    check_bans(&muster, bans)?;
    muster.check(army, bans).map_err(|error| error.to_string())
}

/// Checks that `piece` may be banned after `bans` (roadmap 31).
pub fn check_ban(
    catalog: &Catalog,
    mode: &str,
    board: &str,
    budget: Option<u32>,
    bans: &[String],
    piece: &str,
) -> Result<(), String> {
    let muster = muster(catalog, mode, board, budget)?;
    let mut all = bans.to_vec();
    all.push(piece.to_string());
    check_bans(&muster, &all)
}

/// The piece the bot bans next. It is given the pieces of the game and the bans so far, never the
/// army of its opponent.
pub fn ban(
    catalog: &Catalog,
    mode: &str,
    board: &str,
    budget: Option<u32>,
    bans: &[String],
    seed: u32,
) -> Result<Option<String>, String> {
    let muster = muster(catalog, mode, board, budget)?;
    check_bans(&muster, bans)?;
    let turn = u64::try_from(bans.len()).unwrap_or_default();
    let mut rng = Rng::new((u64::from(seed) ^ ARMY_STREAM).wrapping_add(turn));
    Ok(muster.ban(bans, &mut rng).map(str::to_string))
}

/// The amounts of the map `prepare` asks for (roadmap 36), checked, without those that are the usual
/// ones anyway.
fn map(catalog: &Catalog, mode: &str, prepare: &Preparation) -> Result<MapChoices, String> {
    if prepare.map.is_empty() {
        return Ok(MapChoices::default());
    }
    catalog.check_map(mode, &prepare.map)?;
    Ok(prepare.map.trimmed(&catalog.mode(mode)?))
}

/// Works out what `prepare` asks for in a game of `mode` on `board` drawn from `seed`, and checks it
/// against every rule. With `legacy_starts`, for a game from before roadmap 39, nobody looks whether
/// one of three or more armies can take a king at once.
pub fn settle(
    catalog: &Catalog,
    mode: &str,
    board: &str,
    seed: u32,
    prepare: &Preparation,
    legacy_starts: bool,
) -> Result<Choices, String> {
    let map = map(catalog, mode, prepare)?;
    if !prepare.handicap.is_empty() {
        let chosen = prepare.position.is_some() || !prepare.armies.is_empty() || prepare.others.is_some();
        if chosen || !prepare.bans.is_empty() {
            return Err("pieces are left out of an ordinary army, not of one that was chosen".to_string());
        }
        return Ok(Choices {
            map,
            handicap: prepare.handicap.clone(),
            ..Choices::default()
        });
    }
    if let Some(position) = &prepare.position {
        if !prepare.armies.is_empty() || prepare.others.is_some() || !prepare.bans.is_empty() {
            return Err("a position is set up instead of armies and bans, not with them".to_string());
        }
        return Ok(Choices {
            position: Some(position.clone()),
            map,
            ..Choices::default()
        });
    }
    let players = catalog
        .board(board)
        .ok_or_else(|| format!("unknown board '{board}'"))?
        .player_count();
    let players = &COLORS[..usize::from(players)];
    if prepare.armies.is_empty() && prepare.others.is_none() && prepare.bans.is_empty() {
        return Ok(Choices {
            map,
            ..Choices::default()
        });
    }
    let muster = muster(catalog, mode, board, prepare.budget)?;
    let bans = &prepare.bans;
    check_bans(&muster, bans)?;
    for (index, brought) in prepare.armies.iter().enumerate() {
        if !players.contains(&brought.color) {
            return Err(format!("{} does not play in this game", brought.color));
        }
        if prepare.armies[..index].iter().any(|other| other.color == brought.color) {
            return Err(format!("{} brings two armies", brought.color));
        }
        muster.check(&brought.army, bans).map_err(|error| error.to_string())?;
    }
    if prepare.armies.is_empty() && prepare.others.is_none() {
        // Bans alone: the mode draws around them, and the ordinary army gets stand-ins.
        let hit = muster.home.iter().any(|(_, piece)| bans.contains(&piece.id));
        let mode = catalog.mode(mode)?;
        let ordinary = hit && !mode.draws_pieces() && mode.takes_armies();
        return Ok(Choices {
            bans: bans.clone(),
            armies: if ordinary {
                vec![muster.ordinary(bans); players.len()]
            } else {
                Vec::new()
            },
            map,
            ..Choices::default()
        });
    }
    let others = prepare.others.unwrap_or(ArmySource::Same);
    let mut failure = String::new();
    for attempt in 0..ATTEMPTS {
        let mut rng = Rng::new((u64::from(seed) ^ ARMY_STREAM).wrapping_add(attempt));
        let armies = players
            .iter()
            .map(|color| {
                if let Some(brought) = prepare.armies.iter().find(|brought| brought.color == *color) {
                    return brought.army.clone();
                }
                match (others, prepare.armies.first()) {
                    (ArmySource::Random, _) => muster.draw(bans, &mut rng),
                    (ArmySource::Same, Some(brought)) => brought.army.clone(),
                    (ArmySource::Same, None) | (ArmySource::Ordinary, _) => muster.ordinary(bans),
                }
            })
            .collect();
        let choices = Choices {
            bans: bans.clone(),
            armies,
            map: map.clone(),
            ..Choices::default()
        };
        if legacy_starts && players.len() > 2 {
            return Ok(choices);
        }
        let variant = catalog.compose_with(mode, board, u64::from(seed), &choices)?;
        match check_start(&variant, &GameState::new(&variant), true) {
            Ok(()) => return Ok(choices),
            Err(error) => failure = error.to_string(),
        }
        if others != ArmySource::Random {
            break;
        }
    }
    Err(failure)
}

/// The state a game starts from when it is a position set up by hand; `None`: the start of
/// `variant`.
pub fn start(
    catalog: &Catalog,
    mode: &str,
    board: &str,
    seed: u32,
    variant: &Variant,
    choices: &Choices,
) -> Result<Option<GameState>, String> {
    let Some(position) = &choices.position else {
        return Ok(None);
    };
    if variant.facedown {
        return Err(import::NOT_A_DEAL.to_string());
    }
    let usual = catalog.compose(mode, board, u64::from(seed))?;
    position_start(variant, position, &usual)
        .map(Some)
        .map_err(|error| error.to_string())
}
