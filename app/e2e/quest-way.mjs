// The way of a run of the adventure, written by hand: what quest.mjs and mobile.mjs need to stand at
// a step that a way drawn from a seed only sometimes has.
import fs from 'node:fs';

/**
 * Rewrites the run the host keeps in `file`: every step of its first floors becomes what `kinds`
 * names, floor by floor, and the run gets `more` (gold, potions). A way written by hand is as good
 * a run to the host as one it drew; the app must be closed, since the host reads the file once.
 */
export function writeWay(file, kinds, more = {}) {
  const kept = JSON.parse(fs.readFileSync(file, 'utf8'));
  kinds.forEach((kind, floor) => {
    for (const node of kept.run.map[floor]) node.kind = kind;
  });
  Object.assign(kept.run, more);
  fs.writeFileSync(file, JSON.stringify(kept));
}

/**
 * Rewrites the battle the run kept in `file` stands before with `more` (its enemy, the way round
 * it): which enemy is met and which battle has a detour is drawn from the seed too.
 */
export function writeBattle(file, more) {
  const kept = JSON.parse(fs.readFileSync(file, 'utf8'));
  if (kept.run.stage.at !== 'battle') throw new Error(`the run stands at ${kept.run.stage.at}, not before a battle`);
  Object.assign(kept.run.stage, more);
  fs.writeFileSync(file, JSON.stringify(kept));
}
