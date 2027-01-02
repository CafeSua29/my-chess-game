//! `chess-cli tiers`: what the tiers of the races and classes are worth (roadmaps 52 and 56),
//! measured. An army with just enough different pieces of one plays itself, and only one side gets
//! the bonuses, every pawn of it that is due them included; how often that side wins says how many
//! pawns they are worth.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use chess_core::{
    ArmySlot, BoardDef, Choices, FRONT_COST, GameState, ModeDef, Muster, PieceDef, Rng, Sources, Square, TraitDef,
    Variant, add_synergy_to, check_start, compose_with, piece_cost,
};
use chess_data::Catalog;

use crate::appraise::{Game, Pace, even, play, worth};

pub struct Wanted {
    /// Races and classes; empty: all of them.
    pub traits: Vec<String>,
    /// The army and rules the tiers are tried in, with the custom army.
    pub mode: String,
    pub board: String,
    pub games: u32,
    pub nodes: u64,
    pub seed: u64,
    pub threads: usize,
}

/// What an army may cost, in percent of the ordinary one: those that were built for a race are
/// dearer.
const BUDGET: u32 = 130;
/// Games of one army: every side has the bonuses in turn, from so many openings each.
const OPENINGS_PER_ARMY: u64 = 2;
/// A tier shows in the middle of a game: what comes after a clear lead says nothing more of it.
const DECIDED: i32 = 700;
const LONGEST: u32 = 120;
/// How often an army is drawn before the tier is given up.
const TRIES: u32 = 400;
/// Whoever takes the place of a piece costs about the same: one of so many closest in cost.
const CLOSEST: usize = 5;

type Army<'a> = Vec<(Square, &'a PieceDef)>;

struct Trial<'a> {
    def: &'a TraitDef,
    count: u8,
}

/// The game the tiers are tried in.
struct Field<'a> {
    catalog: &'a Catalog,
    mode: ModeDef,
    board: &'a BoardDef,
    muster: Muster<'a>,
}

/// Prints a line per tier: the race or class, how many pieces, what all its bonuses up to there are
/// worth in hundredths of a pawn with the standard error, the score of the side that has them.
pub fn run(catalog: &Catalog, wanted: &Wanted) -> Result<(), String> {
    if let Some(id) = wanted
        .traits
        .iter()
        .find(|id| !catalog.traits().iter().any(|def| def.id == **id))
    {
        return Err(format!("no race or class '{id}'"));
    }
    // The rule brings its pieces and its way to win; the bonuses are given out here.
    let counted = format!("{}+synergy", wanted.mode);
    let mut mode = catalog.mode(&counted)?;
    mode.synergy = false;
    let field = Field {
        catalog,
        mode,
        board: catalog
            .board(&wanted.board)
            .ok_or_else(|| format!("there is no board '{}'", wanted.board))?,
        muster: catalog.muster(&counted, &wanted.board, BUDGET)?,
    };
    let ground = catalog.sources().ground(field.board);
    let trials: Vec<Trial> = catalog
        .traits()
        .iter()
        .filter(|def| wanted.traits.is_empty() || wanted.traits.contains(&def.id))
        .flat_map(|def| def.tiers_on(ground).iter().map(move |tier| (def, tier.count)))
        .map(|(def, count)| Trial { def, count })
        .collect();
    println!("trait\tcount\tworth\terror\tscore\tgames");
    let next = AtomicUsize::new(0);
    let failed: Mutex<Vec<String>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..wanted.threads.max(1) {
            scope.spawn(|| {
                while let Some(trial) = trials.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match field.measure(trial, wanted) {
                        Ok(line) => println!("{line}"),
                        Err(message) => failed
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                            .push(message),
                    }
                }
            });
        }
    });
    let failed = failed.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("\n"))
    }
}

/// The different pieces of `def` in `army`.
fn kinds<'a>(army: &Army<'a>, def: &TraitDef) -> Vec<&'a PieceDef> {
    let mut kinds: Vec<&PieceDef> = Vec::new();
    for &(_, piece) in army {
        if piece.traits.contains(&def.id) && !kinds.iter().any(|other| other.id == piece.id) {
            kinds.push(piece);
        }
    }
    kinds
}

impl<'a> Field<'a> {
    /// The ordinary army with pieces swapped until it has exactly as many different ones of the race
    /// or class as `trial` wants; `None` when that army cannot be brought.
    fn draw(&self, trial: &Trial, rng: &mut Rng) -> Option<Army<'a>> {
        let mut army = self.muster.home.clone();
        let count = usize::from(trial.count);
        let counts = |piece: &PieceDef| piece.traits.contains(&trial.def.id);
        let mut kept = kinds(&army, trial.def);
        while kept.len() > count {
            let out: Vec<&PieceDef> = kept.iter().copied().filter(|piece| !piece.royal).collect();
            let out = *out.get(rng.index(out.len().max(1)))?;
            let mut others: Vec<&PieceDef> = self
                .muster
                .pool
                .iter()
                .copied()
                .filter(|piece| !counts(piece))
                .collect();
            others.sort_by_key(|piece| (piece_cost(piece).abs_diff(piece_cost(out)), &piece.id));
            let stand_in = others[rng.index(others.len().min(CLOSEST))];
            army.iter_mut()
                .filter(|(_, piece)| piece.id == out.id)
                .for_each(|(_, piece)| *piece = stand_in);
            kept = kinds(&army, trial.def);
        }
        while kept.len() < count {
            let new: Vec<&PieceDef> = self
                .muster
                .pool
                .iter()
                .copied()
                .filter(|piece| counts(piece) && !kept.iter().any(|other| other.id == piece.id))
                .collect();
            let piece = *new.get(rng.index(new.len().max(1)))?;
            // Anybody makes room but the last piece of a kind that counts.
            let free: Vec<usize> = (0..army.len())
                .filter(|&at| {
                    let (square, old) = army[at];
                    let alone = army.iter().filter(|(_, other)| other.id == old.id).count() == 1;
                    let fits = !self.muster.in_front(square) || piece_cost(piece) <= FRONT_COST;
                    !old.royal && !(counts(old) && alone) && fits && !self.muster.is_barred(square, &piece.id)
                })
                .collect();
            army[*free.get(rng.index(free.len().max(1)))?].1 = piece;
            kept = kinds(&army, trial.def);
        }
        self.muster.check(&slots(&army), &[]).ok().map(|()| army)
    }

    /// The game of `army` against itself, with the bonuses for the player `favoured` alone; `None`
    /// when it cannot start.
    fn game(&self, army: &Army, def: &TraitDef, favoured: usize) -> Option<Game> {
        let traits = [def.clone()];
        let sources = Sources {
            traits: &traits,
            ..self.catalog.sources()
        };
        let choices = Choices {
            armies: vec![slots(army); self.players()],
            ..Choices::default()
        };
        let mut def = compose_with(&self.mode, self.board, &sources, 1, &choices).ok()?;
        add_synergy_to(&mut def, &sources, |player| player == favoured).ok()?;
        let variant = Variant::build(&def, sources.pieces, sources.tiles).ok()?;
        let start = GameState::new(&variant);
        check_start(&variant, &start, true).ok()?;
        // A bonus is no lead by itself: it has to win something.
        let value = |id: &str| {
            let piece = sources.pieces.iter().find(|piece| piece.id == id);
            piece.map_or(0, |piece| piece.value)
        };
        let gained = variant
            .kinds()
            .iter()
            .map(|kind| i32::try_from(kind.value.saturating_sub(value(kind.source_id()))).unwrap_or(0))
            .collect();
        Some(Game { variant, start, gained })
    }

    fn players(&self) -> usize {
        usize::from(self.board.players.unwrap_or(2))
    }

    fn measure(&self, trial: &Trial, wanted: &Wanted) -> Result<String, String> {
        let mut rng = Rng::new(wanted.seed ^ (u64::from(trial.count) << 32));
        let mut scores: Vec<f64> = Vec::new();
        let pace = Pace {
            nodes: wanted.nodes,
            decided: DECIDED,
            longest: LONGEST,
        };
        for tries in 0..TRIES {
            if u32::try_from(scores.len()).unwrap_or(u32::MAX) >= wanted.games {
                break;
            }
            let Some(army) = self.draw(trial, &mut rng) else {
                continue;
            };
            let games: Option<Vec<Game>> = (0..self.players())
                .map(|favoured| self.game(&army, trial.def, favoured))
                .collect();
            for (favoured, game) in games.into_iter().flatten().enumerate() {
                for opening in 0..OPENINGS_PER_ARMY {
                    let mut opening = Rng::new(wanted.seed + u64::from(tries) * 64 + opening);
                    let side = game.variant.players()[favoured];
                    scores.push(play(&game, pace, &mut opening, side));
                }
            }
        }
        if scores.is_empty() {
            return Err(format!("{} at {}: no army can start", trial.def.id, trial.count));
        }
        let score = scores.iter().sum::<f64>() / scores.len() as f64;
        let (value, error) = worth(&even(&scores, self.players()), 0, 1);
        Ok(format!(
            "{}\t{}\t{value:.0}\t{error:.0}\t{score:.2}\t{}",
            trial.def.id,
            trial.count,
            scores.len()
        ))
    }
}

fn slots(army: &Army) -> Vec<ArmySlot> {
    army.iter()
        .map(|(square, piece)| ArmySlot {
            square: *square,
            piece: piece.id.clone(),
        })
        .collect()
}
