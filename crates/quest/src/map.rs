//! The way through one act: floors of steps, each joined to steps of the next floor.

use chess_core::Rng;

use crate::data::{Layout, NodeKind, QuestModeDef};
use crate::run::Node;

/// Most steps on one floor of a branching act.
pub const MAX_WIDTH: usize = 4;

/// The floors of an act of `mode`.
pub fn draw(mode: &QuestModeDef, rng: &mut Rng) -> Result<Vec<Vec<Node>>, String> {
    match mode.layout {
        Layout::Line => line(mode),
        Layout::Branch => Ok(branch(mode, rng)),
    }
}

/// One step a floor, as the pattern of the mode lists them.
fn line(mode: &QuestModeDef) -> Result<Vec<Vec<Node>>, String> {
    let steps = mode.steps()?;
    let last = steps.len().saturating_sub(1);
    Ok(steps
        .into_iter()
        .enumerate()
        .map(|(at, step)| {
            vec![Node {
                kind: step.kind,
                next: if at == last { Vec::new() } else { vec![0] },
                foe: step.foe,
            }]
        })
        .collect())
}

/// The floors of `mode`, of two to four steps each, and the boss above them. The first floor is all
/// battles, the last one all camps; in between there is a shop and an elite to be found, and the
/// puzzles and trials of the mode where it has them.
fn branch(mode: &QuestModeDef, rng: &mut Rng) -> Vec<Vec<Node>> {
    let floors = usize::from(mode.floors).max(3);
    let widths: Vec<usize> = (0..floors)
        .map(|floor| if floor == 0 { 3 } else { 2 + rng.index(MAX_WIDTH - 1) })
        .collect();
    let mut map: Vec<Vec<Node>> = Vec::with_capacity(floors + 1);
    for (floor, &width) in widths.iter().enumerate() {
        let mut steps = Vec::with_capacity(width);
        for _ in 0..width {
            let kind = if floor == 0 {
                NodeKind::Battle
            } else if floor == floors - 1 {
                NodeKind::Camp
            } else {
                match rng.below(100) {
                    // They take the first rolls of the plain battles: a mode without them draws
                    // the same way as ever.
                    roll if roll < mode.puzzles => NodeKind::Puzzle,
                    roll if roll < mode.puzzles + mode.trials => NodeKind::Trial,
                    0..=45 => NodeKind::Battle,
                    46..=67 => NodeKind::Event,
                    68..=79 if floor >= 2 => NodeKind::Elite,
                    80..=89 => NodeKind::Shop,
                    90..=94 if floor >= 2 && floor + 2 < floors => NodeKind::Camp,
                    95..=99 => NodeKind::Treasure,
                    _ => NodeKind::Battle,
                }
            };
            steps.push(Node {
                kind,
                next: Vec::new(),
                foe: None,
            });
        }
        map.push(steps);
    }
    // Every way meets a shop and an elite on the floors in between, when it looks for them.
    let middle = 1..floors - 1;
    for (wanted, floor) in [
        (NodeKind::Shop, floors / 2),
        (NodeKind::Elite, (floors / 2 + 1).min(floors - 2)),
    ] {
        let has = middle
            .clone()
            .any(|floor| map[floor].iter().any(|step| step.kind == wanted));
        if !has && middle.contains(&floor) {
            // A short way puts both on one floor: neither takes the place of the other.
            let width = map[floor].len();
            let start = rng.index(width);
            let kept = |step: &Node| matches!(step.kind, NodeKind::Shop | NodeKind::Elite);
            let at = (0..width)
                .map(|turn| (start + turn) % width)
                .find(|at| !kept(&map[floor][*at]))
                .unwrap_or(start);
            map[floor][at].kind = wanted;
        }
    }
    for floor in 0..floors - 1 {
        let (here, there) = (widths[floor], widths[floor + 1]);
        for (at, step) in map[floor].iter_mut().enumerate() {
            // The step straight ahead, and now and then the one beside it.
            let ahead = if here == 1 {
                0
            } else {
                (at * (there - 1) + (here - 1) / 2) / (here - 1)
            };
            let mut next = vec![ahead];
            if rng.below(100) < 45 {
                let beside = if rng.below(2) == 0 {
                    ahead.checked_sub(1)
                } else {
                    Some(ahead + 1)
                };
                next.extend(beside.filter(|beside| *beside < there));
            }
            step.next = next.into_iter().map(|next| u8::try_from(next).unwrap_or(0)).collect();
        }
        // No step is left without a way to it.
        for target in 0..there {
            let wanted = u8::try_from(target).unwrap_or(0);
            if map[floor].iter().any(|step| step.next.contains(&wanted)) {
                continue;
            }
            let nearest = (0..here)
                .min_by_key(|at| (at * there).abs_diff(target * here))
                .unwrap_or(0);
            map[floor][nearest].next.push(wanted);
        }
        for step in &mut map[floor] {
            step.next.sort_unstable();
            step.next.dedup();
        }
    }
    for step in &mut map[floors - 1] {
        step.next = vec![0];
    }
    map.push(vec![Node {
        kind: NodeKind::Boss,
        next: Vec::new(),
        foe: None,
    }]);
    map
}
