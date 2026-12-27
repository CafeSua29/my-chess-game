//! Piece moves in the Betza notation of Fairy-Stockfish 14.
//!
//! [`Moves`] mirrors how the engine stores a piece (`PieceInfo` in its `piece.cpp`), and
//! [`from_betza`] is a line-by-line port of its parser, quirks included: the parser keeps the
//! range of a limited rider and the "lame" flag from one atom to the next. [`to_betza`] writes
//! atoms in an order where those leftovers never change the meaning, then checks the result by
//! parsing it back.

use std::collections::{BTreeMap, BTreeSet};

/// A direction seen from White: `(file, rank)`.
pub type Direction = (i8, i8);

/// Index of the quiet tables of [`Moves`].
pub const QUIET: usize = 0;
/// Index of the capture tables of [`Moves`].
pub const CAPTURE: usize = 1;

/// The moves of one piece as Fairy-Stockfish stores them: for each modality, directions mapped to
/// a distance. In `steps` (leaps) 0 means a plain leap and -1 a lame one. In `slider` and `hopper`
/// it is the range, 0 meaning unlimited; a hopper with range 1 is a grasshopper.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Moves {
    pub steps: [BTreeMap<Direction, i32>; 2],
    pub slider: [BTreeMap<Direction, i32>; 2],
    pub hopper: [BTreeMap<Direction, i32>; 2],
}

impl Moves {
    pub fn is_empty(&self) -> bool {
        self.tables().iter().all(|table| table.is_empty())
    }

    fn tables(&self) -> [&BTreeMap<Direction, i32>; 6] {
        [
            &self.steps[QUIET],
            &self.steps[CAPTURE],
            &self.slider[QUIET],
            &self.slider[CAPTURE],
            &self.hopper[QUIET],
            &self.hopper[CAPTURE],
        ]
    }

    /// The same moves seen in a mirror (files reversed).
    pub fn mirrored(&self) -> Moves {
        let flip = |table: &BTreeMap<Direction, i32>| {
            table
                .iter()
                .map(|(&(df, dr), &distance)| ((-df, dr), distance))
                .collect::<BTreeMap<_, _>>()
        };
        Moves {
            steps: [flip(&self.steps[QUIET]), flip(&self.steps[CAPTURE])],
            slider: [flip(&self.slider[QUIET]), flip(&self.slider[CAPTURE])],
            hopper: [flip(&self.hopper[QUIET]), flip(&self.hopper[CAPTURE])],
        }
    }
}

const VERTICALS: &str = "fbvh";
const HORIZONTALS: &str = "rlsh";

/// `(first, second)` pairs as in the engine: `first` runs along the rank axis of the first
/// direction, `second` along the file axis.
fn leaper_atoms(c: char) -> Option<&'static [(i8, i8)]> {
    Some(match c {
        'W' => &[(1, 0)],
        'F' => &[(1, 1)],
        'D' => &[(2, 0)],
        'N' => &[(2, 1)],
        'A' => &[(2, 2)],
        'H' => &[(3, 0)],
        'L' | 'C' => &[(3, 1)],
        'J' | 'Z' => &[(3, 2)],
        'G' => &[(3, 3)],
        'K' => &[(1, 0), (1, 1)],
        _ => return None,
    })
}

fn rider_atoms(c: char) -> Option<&'static [(i8, i8)]> {
    Some(match c {
        'R' => &[(1, 0)],
        'B' => &[(1, 1)],
        'Q' => &[(1, 0), (1, 1)],
        _ => return None,
    })
}

/// The eight directions of the atom `(first, second)`, each with the modifiers that select it,
/// in the order of `from_betza` in the engine.
fn eight_directions(first: i8, second: i8) -> [(Direction, [&'static str; 7]); 8] {
    let (p, q) = (first, second);
    [
        ((q, p), ["ff", "vv", "rf", "rv", "fh", "rh", "hr"]),
        ((-q, -p), ["bb", "vv", "lb", "lv", "bh", "lh", "hr"]),
        ((p, -q), ["rr", "ss", "br", "bs", "bh", "lh", "hr"]),
        ((-p, q), ["ll", "ss", "fl", "fs", "fh", "rh", "hr"]),
        ((p, q), ["rr", "ss", "fr", "fs", "fh", "rh", "hl"]),
        ((-p, -q), ["ll", "ss", "bl", "bs", "bh", "lh", "hl"]),
        ((q, -p), ["bb", "vv", "rb", "rv", "bh", "rh", "hl"]),
        ((-q, p), ["ff", "vv", "lf", "lv", "fh", "lh", "hl"]),
    ]
}

/// Combines direction modifiers the way the engine does: two letters form one token when they are
/// equal or one is vertical and the other horizontal; a lone letter counts double.
fn combines(c: char, c2: char) -> bool {
    c2 == c
        || (VERTICALS.contains(c) && HORIZONTALS.contains(c2))
        || (HORIZONTALS.contains(c) && VERTICALS.contains(c2))
}

/// The directions that `tokens` select for one atom, as the engine computes them.
fn selected(atoms_len: usize, first: i8, second: i8, tokens: &[[char; 2]]) -> BTreeSet<Direction> {
    // Orthogonal pieces split combined modifiers: `fsW` means forward and sideways.
    let mut directions: Vec<String> = Vec::new();
    for token in tokens {
        if atoms_len == 1 && second == 0 && token[0] != token[1] {
            directions.push([token[0], token[0]].iter().collect());
            directions.push([token[1], token[1]].iter().collect());
        } else {
            directions.push(token.iter().collect());
        }
    }
    eight_directions(first, second)
        .into_iter()
        .filter(|(_, selectors)| directions.is_empty() || selectors.iter().any(|s| directions.iter().any(|d| d == s)))
        .map(|(direction, _)| direction)
        .collect()
}

/// Parses Betza notation exactly like Fairy-Stockfish 14 (`from_betza` in `piece.cpp`).
pub fn from_betza(betza: &str) -> Moves {
    let chars: Vec<char> = betza.chars().collect();
    let mut moves = Moves::default();
    let mut modalities: Vec<usize> = Vec::new();
    let mut hopper = false;
    let mut rider = false;
    let mut lame = false;
    let mut distance: i32 = 0;
    let mut prelim: Vec<[char; 2]> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == 'm' || c == 'c' {
            modalities.push(if c == 'c' { CAPTURE } else { QUIET });
        } else if c == 'p' || c == 'g' {
            hopper = true;
            if c == 'g' {
                distance = 1;
            }
        } else if c == 'n' {
            lame = true;
        } else if VERTICALS.contains(c) || HORIZONTALS.contains(c) {
            if let Some(&c2) = chars.get(i + 1)
                && combines(c, c2)
            {
                prelim.push([c, c2]);
                i += 2;
                continue;
            }
            prelim.push([c, c]);
        } else if let Some(atoms) = rider_atoms(c).or_else(|| leaper_atoms(c)) {
            if rider_atoms(c).is_some() {
                rider = true;
            }
            if let Some(&next) = chars.get(i + 1)
                && (next.is_ascii_digit() || next == c)
            {
                rider = true;
                if let Some(digit) = next.to_digit(10) {
                    distance = digit as i32;
                }
                i += 1;
            }
            if !rider && lame {
                distance = -1;
            }
            if modalities.is_empty() {
                modalities = vec![QUIET, CAPTURE];
            }
            for &(first, second) in atoms {
                let directions = selected(atoms.len(), first, second, &prelim);
                for &modality in &modalities {
                    let table = if hopper {
                        &mut moves.hopper[modality]
                    } else if rider {
                        &mut moves.slider[modality]
                    } else {
                        &mut moves.steps[modality]
                    };
                    for &direction in &directions {
                        table.insert(direction, distance);
                    }
                }
            }
            modalities.clear();
            prelim.clear();
            hopper = false;
            rider = false;
        }
        // Anything else is ignored, as in the engine.
        i += 1;
    }
    moves
}

/// The atom letter and `(first, second)` pair for a direction, if the engine has one.
fn atom_of((df, dr): Direction) -> Option<(char, i8, i8)> {
    let (long, short) = (df.abs().max(dr.abs()), df.abs().min(dr.abs()));
    Some(match (long, short) {
        (1, 0) => ('W', 1, 0),
        (1, 1) => ('F', 1, 1),
        (2, 0) => ('D', 2, 0),
        (2, 1) => ('N', 2, 1),
        (2, 2) => ('A', 2, 2),
        (3, 0) => ('H', 3, 0),
        (3, 1) => ('L', 3, 1),
        (3, 2) => ('Z', 3, 2),
        (3, 3) => ('G', 3, 3),
        _ => return None,
    })
}

/// Every modifier token we may write. `h` is left out: its meaning in the engine is irregular.
fn candidate_tokens() -> Vec<[char; 2]> {
    let letters = ['f', 'b', 'v', 'r', 'l', 's'];
    let mut tokens = Vec::new();
    for c in letters {
        for c2 in letters {
            if combines(c, c2) {
                tokens.push([c, c2]);
            }
        }
    }
    tokens
}

/// Modifier tokens that select exactly `wanted` among the directions of the atom, or `None`.
fn modifiers_for(first: i8, second: i8, wanted: &BTreeSet<Direction>) -> Option<String> {
    let all = selected(1, first, second, &[]);
    if *wanted == all {
        return Some(String::new());
    }
    let usable: Vec<([char; 2], BTreeSet<Direction>)> = candidate_tokens()
        .into_iter()
        .map(|token| (token, selected(1, first, second, &[token])))
        .filter(|(_, picked)| !picked.is_empty() && picked.is_subset(wanted))
        .collect();
    let mut covered: BTreeSet<Direction> = BTreeSet::new();
    let mut text = String::new();
    while covered != *wanted {
        let (token, picked) = usable
            .iter()
            .filter(|(_, picked)| !picked.is_subset(&covered))
            .max_by_key(|(_, picked)| picked.difference(&covered).count())?;
        covered.extend(picked.iter().copied());
        text.extend(token.iter());
    }
    Some(text)
}

/// Writes `moves` in Betza notation that [`from_betza`] reads back to the same moves, or explains
/// why the engine cannot express them.
pub fn to_betza(moves: &Moves) -> Result<String, String> {
    // Groups of directions sharing table, atom, distance and modalities. The order of the groups
    // is what keeps the parser's leftover state harmless (see the module documentation):
    // plain leaps, unlimited rides, unlimited hops, limited rides, grasshoppers, lame leaps.
    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    struct Key {
        order: u8,
        atom: char,
        distance: i32,
        modality: Option<usize>,
    }
    let mut groups: BTreeMap<Key, BTreeSet<Direction>> = BTreeMap::new();
    for (table_index, table) in [&moves.steps, &moves.slider, &moves.hopper].into_iter().enumerate() {
        let directions: BTreeSet<Direction> = table[QUIET].keys().chain(table[CAPTURE].keys()).copied().collect();
        for direction in directions {
            let (atom, _, _) = atom_of(direction).ok_or_else(|| {
                format!(
                    "bước ({}, {}) quá xa so với các nguyên tử Betza",
                    direction.0, direction.1
                )
            })?;
            let quiet = table[QUIET].get(&direction).copied();
            let capture = table[CAPTURE].get(&direction).copied();
            let entries: Vec<(i32, Option<usize>)> = match (quiet, capture) {
                (Some(q), Some(c)) if q == c => vec![(q, None)],
                _ => [(quiet, QUIET), (capture, CAPTURE)]
                    .into_iter()
                    .filter_map(|(distance, modality)| distance.map(|d| (d, Some(modality))))
                    .collect(),
            };
            for (distance, modality) in entries {
                let order = match (table_index, distance) {
                    (0, 0) => 0,
                    (1, 0) => 1,
                    (2, 0) => 2,
                    (1, _) => 3,
                    (2, 1) => 4,
                    (0, -1) => 5,
                    _ => {
                        return Err(format!(
                            "kiểu đi ({table_index}, {distance}) không viết được bằng Betza"
                        ));
                    }
                };
                groups
                    .entry(Key {
                        order,
                        atom,
                        distance,
                        modality,
                    })
                    .or_default()
                    .insert(direction);
            }
        }
    }

    let mut text = String::new();
    for (key, directions) in &groups {
        let (_, first, second) = atom_of(*directions.iter().next().expect("groups are never empty"))
            .expect("atoms were checked when grouping");
        let modifiers = modifiers_for(first, second, directions).ok_or_else(|| {
            format!(
                "không chọn được đúng các hướng {directions:?} của nguyên tử {}",
                key.atom
            )
        })?;
        // Rides and hops on W and F are written R and B.
        let ride_letter = || match key.atom {
            'W' => Ok("R"),
            'F' => Ok("B"),
            'N' if key.order == 1 || key.order == 3 => Ok("N"),
            other => Err(format!(
                "Fairy-Stockfish không có quân trượt hay nhảy qua ngòi theo nguyên tử {other}"
            )),
        };
        let (flag, atom) = match key.order {
            0 => ("", key.atom.to_string()),
            // Nightriders are written NN; R and B ride on their own.
            1 => (
                "",
                if key.atom == 'N' {
                    "NN".to_string()
                } else {
                    ride_letter()?.to_string()
                },
            ),
            3 if (1..=9).contains(&key.distance) => ("", format!("{}{}", ride_letter()?, key.distance)),
            3 => return Err(format!("tầm trượt {} quá dài để viết bằng một chữ số", key.distance)),
            2 => ("p", ride_letter()?.to_string()),
            4 => ("g", ride_letter()?.to_string()),
            _ => ("n", key.atom.to_string()),
        };
        let mut token = String::new();
        match key.modality {
            Some(QUIET) => token.push('m'),
            Some(_) => token.push('c'),
            None => {}
        }
        token.push_str(flag);
        token.push_str(&modifiers);
        token.push_str(&atom);
        // An atom letter right after the same letter would read as a rider (`N` then `NN`):
        // spelling out both modalities keeps them apart.
        if token.chars().next() == text.chars().last() {
            text.push_str("mc");
        }
        text.push_str(&token);
    }

    let parsed = from_betza(&text);
    if parsed != *moves {
        return Err(format!("Betza '{text}' không đọc lại đúng cách đi"));
    }
    Ok(text)
}
