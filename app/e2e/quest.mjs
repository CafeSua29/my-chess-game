// UI test of roadmap 51: the adventure. The ways to play and the armies, the units to choose before a
// run, its map, the army set out before a battle, a battle with a potion used in it, a life lost, a
// run given up and the record it leaves. Roadmap 57: what is locked and what opens it, three units
// merged, the square a potion flashes on. Roadmap 60: ten more modes, perks bought with shards, the
// missions of the day, past runs, a level with its curses, a stake raised, the table of a league and
// an army that fights by itself. Roadmap 63: a tonic drunk on the way, a puzzle of the run with a
// wrong move and its solution, a mark bought for a unit, and a trial. Roadmap 67: a shop that shows
// other wares and buys a potion, a medal pinned on a unit, what an enemy forbids, a way round a
// battle, and the collection.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/quest.mjs
import fs from 'node:fs';
import path from 'node:path';
import { appDir, launchApp, outDir, rerunUnderXvfb } from './launch.mjs';
import { writeBattle, writeWay } from './quest-way.mjs';

const TIMEOUT_MS = 420_000;
/** For the two short visits of roadmap 63, each. */
const VISIT_MS = 120_000;
const shotsDir = path.join(outDir, 'quest');
const TRIALS_PROFILE = 'profile-quest-trials';
const MEDALS_PROFILE = 'profile-quest-medals';
/** The file the host keeps the run of `profile` in. */
const keptRun = (profile) => path.join(outDir, profile, 'saves', 'quest.json');

const MODES = [
  ...['tower', 'sprint', 'mist', 'ironman', 'endless', 'bossrush', 'draft', 'siege', 'daily', 'clans'],
  // Roadmap 60.
  ...['blitz', 'melee', 'grand', 'squad', 'auto', 'chaos', 'league', 'gamble', 'weekly', 'gauntlet'],
];
/** What a new player has not opened yet (roadmap 57, 60). */
const LOCKED_MODE = 'ironman';
const LOCKED_MODES = [LOCKED_MODE, 'gauntlet'];
const LOCKED_ARMIES = ['rabble', 'caravan'];
/** The modes that are played to their end only: one has none, the other ends with its last round. */
const ONE_LENGTH = ['endless', 'league'];
/** The seed of every run begun here: the same enemies and grounds each time. A run of chance now
 * and then meets a boss under whose rule the first potion has no square (capturing is forced). */
const SEED = 2027;

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  for (const profile of ['profile-quest', TRIALS_PROFILE, MEDALS_PROFILE]) {
    fs.rmSync(path.join(outDir, profile), { recursive: true, force: true });
  }
  await visit('profile-quest', TIMEOUT_MS, scenario);
  await visit(TRIALS_PROFILE, VISIT_MS, beginTower);
  // Which step of a way is what is drawn from the seed: a puzzle, a shop and a trial are written on
  // its first three floors, with gold for the shop and a tonic in the pack.
  writeWay(keptRun(TRIALS_PROFILE), ['puzzle', 'shop', 'trial'], {
    gold: 300,
    potions: ['liquid_gold'],
  });
  await visit(TRIALS_PROFILE, VISIT_MS, roadmap63);
  // Roadmap 67: a shop and then a battle, with gold for the shop and a potion to sell there.
  await visit(MEDALS_PROFILE, VISIT_MS, beginTower);
  writeWay(keptRun(MEDALS_PROFILE), ['shop', 'battle'], { gold: 400, potions: ['lightning'] });
  await visit(MEDALS_PROFILE, VISIT_MS, medalShop);
  // An enemy that forbids something is met at an elite step, and one battle in four has a way
  // round it: both are written on the battle the run stands before.
  writeBattle(keptRun(MEDALS_PROFILE), { foe: 'rust_monks', detour: 'gold_vein' });
  await visit(MEDALS_PROFILE, VISIT_MS, detourAndCollection);
}

/** Opens the app on `profile`, does `body` in it within `limit` milliseconds, and closes it. */
async function visit(profile, limit, body) {
  const app = await launchApp(profile);
  let timer;
  try {
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${limit / 1000}s`)), limit);
    });
    await Promise.race([inWindow(app.electron, body), timeout]);
  } catch (error) {
    const page = app.electron.windows()[0];
    await page?.screenshot({ path: path.join(shotsDir, 'failed.png'), timeout: 5_000 }).catch(() => {});
    throw error;
  } finally {
    clearTimeout(timer);
    await app.close();
  }
}

/** Does `body` with the window of the app and what every part of this test asks of it. */
async function inWindow(app, body) {
  const page = await app.firstWindow();
  const errors = [];
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(String(error)));
  const step = (text) => console.log(`✓ ${text}`);
  const shot = async (name) => {
    const file = path.join(shotsDir, name);
    await page.screenshot({ path: file });
    console.log(`  screenshot: ${path.relative(process.cwd(), file)}`);
  };
  const count = (selector) => page.locator(selector).count();
  const text = (selector) => page.locator(selector).first().innerText();
  const attribute = (selector, name) => page.locator(selector).first().getAttribute(name);
  const settled = () => page.waitForSelector('.status:not([data-waiting])', { timeout: 60_000 });
  const stage = (at) => page.waitForSelector(`.quest-stage[data-stage="${at}"]`);
  const lives = async () => Number(await attribute('.quest-lives', 'data-lives'));

  // The page draws the seed of a run as one number of chance: here it is always the same one.
  await page.evaluate((seed) => {
    const draw = crypto.getRandomValues.bind(crypto);
    crypto.getRandomValues = (array) =>
      array instanceof Uint32Array && array.length === 1 ? array.fill(seed) : draw(array);
  }, SEED);

  await body({ page, step, shot, count, text, attribute, settled, stage, lives });
  check(errors.length === 0, `no errors in the console, found:\n${errors.join('\n')}`);
}

async function scenario({ page, step, shot, count, text, attribute, settled, stage, lives }) {
  // The menu leads to the adventure: twenty ways to play, no run yet.
  await page.waitForSelector('.menu-card[data-menu="quest"]');
  await page.click('.menu-card[data-menu="quest"]');
  await page.waitForSelector('.quest-page[data-quest="start"]');
  const modes = await page
    .locator('[data-quest-mode]')
    .evaluateAll((cards) => cards.map((card) => card.dataset.questMode));
  check(
    JSON.stringify(modes) === JSON.stringify(MODES),
    `the ways to play are ${MODES.join(', ')}, found ${modes.join(', ')}`,
  );
  check((await count('[data-nav="quest"].active')) === 1, 'the rail shows the adventure as the page that is open');
  check(
    (await count('.quest-warband')) === 6,
    `the tower is open to six armies, found ${await count('.quest-warband')}`,
  );
  await page.waitForSelector('.quest-warband-unit .piece, .quest-warband-unit svg');
  // Roadmap 57: what is not open yet is shown with what opens it, and cannot be chosen.
  const locked = await page
    .locator('[data-locked]')
    .evaluateAll((cards) => cards.map((card) => card.dataset.questMode ?? card.dataset.warband));
  check(
    JSON.stringify(locked) === JSON.stringify([...LOCKED_MODES, ...LOCKED_ARMIES]),
    `a new player finds ${LOCKED_MODES.join(', ')} and ${LOCKED_ARMIES.join(', ')} locked, found ${locked.join(', ')}`,
  );
  check(
    (await count('[data-locked]:disabled .quest-lock-note')) === locked.length,
    'everything locked says what opens it and cannot be chosen',
  );
  check(
    (await text(`[data-quest-mode="${LOCKED_MODE}"] .quest-lock-note`)).includes('(0/1)'),
    `the locked mode says how far the player is, found ${await text(`[data-quest-mode="${LOCKED_MODE}"] .quest-lock-note`)}`,
  );
  await shot('01-start.png');
  // The draft has armies of its own: a leader and little else.
  await page.click('[data-quest-mode="draft"]');
  await page.waitForSelector('.quest-setup[data-setup="draft"]');
  check(
    (await count('.quest-warband')) === 3,
    `the draft is open to three armies, found ${await count('.quest-warband')}`,
  );
  step('opened the adventure from the menu: twenty ways to play, each with its armies, four things locked');

  // Boss rush with the conclave: three units to choose first, then a treasure, then the first boss.
  await page.click('[data-quest-mode="bossrush"]');
  await page.click('[data-warband="conclave"]');
  // Roadmap 64: a run may be begun from a seed typed in; what is no number of 32 bits begins none.
  await page.fill('input[name="quest-seed"]', '12x');
  check((await count('.quest-begin[disabled]')) === 1, 'a seed that is no number begins no run');
  await page.fill('input[name="quest-seed"]', String(SEED));
  await shot('02-bossrush.png');
  await page.click('.quest-begin');
  await page.waitForSelector('.quest-page[data-quest="run"]');
  check((await count(`.quest-seed[data-quest-seed="${SEED}"]`)) === 1, 'the run shows the seed it was begun from');
  await stage('reward');
  check((await lives()) === 3, `a boss rush starts with three lives, found ${await lives()}`);
  check(
    (await count('.quest-group')) === 3,
    `three units are chosen before the run, found ${await count('.quest-group')} groups`,
  );
  check((await count('.quest-item[data-item-kind="potion"]')) === 2, 'the conclave carries two potions');
  // Every unit says its race and class (roadmap 52), and the army what it adds up to.
  check(
    (await count('.quest-loot[data-loot="unit"] .quest-loot-traits')) ===
      (await count('.quest-loot[data-loot="unit"]')),
    'every unit offered tells its race and class',
  );
  check((await count('[data-quest-traits] .trait-row')) > 0, 'the races and classes of the army are told');
  const before = await count('.quest-slot.held');
  await shot('03-draft.png');
  for (let group = 0; group < 2; group += 1) {
    await page.click(`.quest-group[data-group="${group}"] .quest-loot:not(.gone)`);
    await page.waitForSelector(`.quest-group[data-group="${group}"].taken`);
  }
  // Once every group gave something the run goes on by itself.
  await page.click('.quest-group[data-group="2"] .quest-loot:not(.gone)');
  await stage('path');
  check(
    (await count('.quest-slot.held')) === before + 3,
    `three units joined the army of ${before}, found ${await count('.quest-slot.held')}`,
  );
  check(
    (await count('.quest-map.line .quest-node')) === 12,
    `the boss rush has twelve steps, found ${await count('.quest-map.line .quest-node')}`,
  );
  check((await count('.quest-node.next')) === 1, 'one step may be taken');
  await shot('04-map.png');
  step('began a boss rush: chose three units and saw the way ahead');

  // The treasure is a relic to take; then the boss bars the way.
  await page.click('.quest-node.next');
  await stage('reward');
  await page.waitForSelector('.quest-loot[data-loot="relic"]');
  await shot('05-treasure.png');
  await page.click('.quest-loot[data-loot="relic"]:not(.gone)');
  await stage('path');
  check((await count('.quest-item[data-item-kind="relic"]')) === 1, 'the relic of the treasure is carried');
  await page.click('.quest-node.next');
  await stage('battle');
  check((await attribute('.quest-stage', 'data-battle')) === 'boss', 'the second step of a boss rush is a boss');
  check((await count('.quest-enemy-piece')) > 0, 'the kinds of pieces of the enemy are shown');
  // The relic of the treasure may have given a life.
  const alive = await lives();
  step('took the relic of the treasure and came to the first boss');

  // Before the battle the army is set out: a unit goes to a free square of the two ranks.
  const from = await attribute('.quest-slot.held:not(.leader)', 'data-slot');
  const unit = await attribute(`.quest-slot[data-slot="${from}"]`, 'data-unit');
  const to = await attribute('.quest-slot:not(.held)', 'data-slot');
  await page.click(`.quest-slot[data-slot="${from}"]`);
  await page.waitForSelector(`.quest-slot[data-slot="${from}"].picked`);
  await page.waitForSelector('.quest-unit[data-picked]');
  await page.click(`.quest-slot[data-slot="${to}"]`);
  await page.waitForSelector(`.quest-slot[data-slot="${to}"].held[data-unit="${unit}"]`);
  check((await count(`.quest-slot[data-slot="${from}"].held`)) === 0, `the unit left ${from}`);
  await shot('06-before-battle.png');
  step(`set the army out: moved a unit from ${from} to ${to}`);

  // The battle is a game on the board, with the unit where it was put and the potions at hand.
  await page.click('.quest-fight');
  await page.waitForSelector('.stage .board[data-variant]:visible');
  await page.waitForSelector('.quest-return[data-quest-battle]');
  await settled();
  check((await count(`.stage [data-square="${to}"] .piece`)) === 1, `the unit stands on ${to} in the battle`);
  // The two of the conclave; a relic may lend more.
  const carried = await page
    .locator('.satchel .satchel-item')
    .evaluateAll((items) => items.reduce((sum, item) => sum + Number(item.dataset.count), 0));
  check(
    carried >= 2 &&
      (await count('.satchel-item[data-item="rock_wall"]')) === 1 &&
      (await count('.satchel-item[data-item="lightning"]')) === 1,
    `the potions of the run are at hand, found ${carried}`,
  );
  // No help and no game of its own: the takeback only where a relic gives one.
  for (const gone of ['.save-game', '.hint-move', '.open-setup', '.analyze-game', '.open-sandbox']) {
    check((await count(`${gone}:visible`)) === 0, `a battle of a run has no ${gone}`);
  }
  check((await count('.trait-bar [data-army-of]')) === 2, 'the tiers of both armies are told beside the board');
  await shot('07-battle.png');

  // A potion is taken out, then used on one of the squares the host offers: the turn is over.
  // Its square flashes (roadmap 57); the bot may answer within a frame, so the flash is watched for.
  await page.evaluate(() => {
    window.flashes = [];
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          if (node instanceof HTMLElement && node.classList.contains('item-flash')) {
            window.flashes.push(`${node.className}@${node.parentElement?.dataset.square}`);
          }
        }
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
  await page.click('.satchel-item[data-item="rock_wall"]');
  await page.waitForSelector('.satchel-item[data-item="rock_wall"].active');
  await page.waitForSelector('.stage .square.target');
  await shot('08-potion-squares.png');
  const wall = await attribute('.stage .square.target', 'data-square');
  await page.click(`.stage [data-square="${wall}"]`);
  await page.waitForSelector(`.stage [data-square="${wall}"].tile-rock`);
  await page.waitForFunction(
    (before) =>
      [...document.querySelectorAll('.satchel .satchel-item')].reduce(
        (sum, item) => sum + Number(item.dataset.count),
        0,
      ) ===
      before - 1,
    carried,
  );
  await settled();
  check((await count('.satchel-item[data-item="lightning"]')) === 1, 'the other potion is still there');
  check(
    (await text('.move-list')).includes(`@${wall}`),
    `the list of moves has the potion in it, found ${await text('.move-list')}`,
  );
  const flashes = await page.evaluate(() => window.flashes);
  check(
    flashes.includes(`item-flash item-flash-tile@${wall}`),
    `the square of the potion flashed, found ${flashes.join(', ') || 'nothing'}`,
  );
  await shot('09-potion-used.png');
  step(`used the rock wall on ${wall}: it took the turn, and the square flashed`);

  // Leaving and coming back goes on with the same battle.
  await page.click('.quest-return button');
  await stage('battle');
  check((await count('.quest-discard')) === 0, 'nothing is thrown away while the battle is fought');
  await page.click('.quest-fight');
  await page.waitForSelector('.stage .board[data-variant]:visible');
  await page.waitForSelector(`.stage [data-square="${wall}"].tile-rock`);
  await settled();
  step('left the battle and came back to it as it stood');

  // Giving the battle up costs a life, and the boss still bars the way.
  await page.click('button.resign');
  await page.click('button.resign');
  await page.waitForSelector('.end-dialog');
  await page.waitForSelector('.end-dialog .end-news');
  check(
    (await count('.end-dialog .end-new')) === 0 && (await count('.end-dialog .end-again')) === 0,
    'a battle is not played again from the dialog',
  );
  await shot('10-battle-lost.png');
  await page.click('.end-dialog .end-quest');
  await stage('battle');
  check((await lives()) === alive - 1, `a lost battle costs one of ${alive} lives, found ${await lives()}`);
  check((await count('.quest-item[data-item-kind="potion"]')) === 1, 'the potion used in the lost battle is gone');
  check((await count('.quest-notes li')) > 0, 'the run says what happened');
  await shot('11-after-defeat.png');
  step('resigned the battle: one life less, and the boss waits again');

  // A run given up is over, and counted.
  await page.click('[data-abandon="ask"]');
  await page.click('[data-abandon="yes"]');
  await stage('over');
  check((await attribute('.quest-stage', 'data-won')) === 'false', 'a run given up is lost');
  await shot('12-over.png');
  await page.click('.quest-new');
  await page.waitForSelector('.quest-page[data-quest="start"]');
  check((await count('[data-quest-mode="bossrush"] small')) === 1, 'the boss rush shows its record');
  check((await count('[data-record="endless"]')) === 0, 'no run without end was played yet');
  step('gave the run up: it is over, and the page of the ways to play shows its record');

  // A tower has a map of ways that branch; it is kept when the app goes elsewhere.
  await page.click('[data-quest-mode="sprint"]');
  await page.click('[data-warband="guard"]');
  await page.click('.quest-begin');
  await stage('path');
  check((await count('.quest-map.branch .quest-node')) > 5, 'the raid has a map of ways');
  check((await count('.quest-map.branch .quest-ways line')) > 4, 'the ways are drawn');
  check((await lives()) === 2, `a raid has two lives, found ${await lives()}`);
  await shot('13-branch-map.png');
  await page.click('[data-nav="home"]');
  await page.click('.menu-card[data-menu="quest"]');
  await stage('path');
  check((await count('.quest-map.branch')) === 1, 'the run is still there after a look at the menu');
  // In English.
  await page.click('[data-lang="en"]');
  await page.waitForFunction(() => document.querySelector('.quest-stage h2')?.textContent?.includes('Choose'));
  await shot('14-english.png');
  await page.click('[data-lang="vi"]');
  step('began a raid: a map of branching ways, kept while the app shows other pages');

  // Roadmap 55: every mode with a last act can be played without one, with records of its own.
  await page.click('[data-abandon="ask"]');
  await page.click('[data-abandon="yes"]');
  await stage('over');
  await page.click('.quest-new');
  await page.waitForSelector('.quest-page[data-quest="start"]');
  for (const mode of MODES.filter((id) => !LOCKED_MODES.includes(id))) {
    await page.click(`[data-quest-mode="${mode}"]`);
    await page.waitForSelector(`.quest-setup[data-setup="${mode}"]`);
    const lengths = await count('[data-length]');
    check(lengths === (ONE_LENGTH.includes(mode) ? 0 : 2), `${mode} offers ${lengths} lengths`);
    // A run of the calendar takes no level (roadmap 60).
    const levels = await count('.quest-levels');
    check(levels === (['daily', 'weekly'].includes(mode) ? 0 : 1), `${mode} offers ${levels} rows of levels`);
  }
  await page.click('[data-quest-mode="siege"]');
  check((await attribute('[data-length="acts"]', 'aria-checked')) === 'true', 'a run has its last act unless asked');
  await page.click('[data-length="endless"]');
  await page.waitForSelector('[data-length="endless"].active');
  await page.locator('[data-length="endless"]').scrollIntoViewIfNeeded();
  await shot('15-endless-choice.png');
  await page.click('.quest-begin');
  await stage('path');
  check((await attribute('.quest-bar', 'data-endless')) === 'true', 'the run has no last act');
  check((await text('.quest-bar h1')).includes('Vô tận'), `the run says so, found ${await text('.quest-bar h1')}`);
  await page.click('.quest-node.next');
  await stage('battle');
  await shot('16-endless-run.png');
  await page.click('[data-abandon="ask"]');
  await page.click('[data-abandon="yes"]');
  await stage('over');
  await shot('17-endless-over.png');
  await page.click('.quest-new');
  await page.waitForSelector('[data-quest-mode="siege"] [data-record="endless"]');
  check((await count('[data-quest-mode="siege"] small')) === 1, 'the last stand has a record without end only');
  check((await count('[data-record="endless"]')) === 1, 'the other modes have none');
  await shot('18-endless-record.png');
  step('played the last stand without end: chosen before the run, told on its page, a record of its own');

  // Roadmap 57: in the clans three units of a kind merge into a stronger one.
  await page.click('[data-quest-mode="clans"]');
  await page.waitForSelector('.quest-setup[data-setup="clans"]');
  check((await count('.quest-setup [data-merges]')) === 1, 'the clans say that units merge');
  await page.click('[data-warband="guard"]');
  await page.click('.quest-begin');
  await stage('reward');
  await page.waitForSelector('.quest-merge[data-merge="pawn"]');
  const army = await count('.quest-slot.held');
  await page.locator('.quest-merges').scrollIntoViewIfNeeded();
  await shot('19-merge.png');
  await page.click('.quest-merge[data-merge="pawn"]');
  await page.waitForFunction((before) => document.querySelectorAll('.quest-slot.held').length === before - 2, army);
  check((await count('.quest-slot[data-unit="pawn"]')) === 1, 'three of the four pawns became one unit');
  check((await count('.quest-merge[data-merge="pawn"]')) === 0, 'one pawn alone merges with nothing');
  check((await count('.quest-notes li')) > 0, 'the run says what the pawns became');
  await shot('20-merged.png');
  await page.click('[data-abandon="ask"]');
  await page.click('[data-abandon="yes"]');
  await stage('over');
  check((await count('.quest-continue')) === 0, 'a run that was lost does not go on');
  step('merged three pawns of the clans into one stronger unit');

  await roadmap60({ page, step, shot, count, attribute, stage, settled });

  // What the player did opens what was locked: a tower and a raid won, twelve steps on the way.
  await page.evaluate(() => {
    const records = JSON.parse(localStorage.getItem('fog-chess.quest') ?? '{}');
    const won = { best: 500, runs: 1, wins: 1, far: 12 };
    records.modes = { ...records.modes, tower: won, sprint: won };
    localStorage.setItem('fog-chess.quest', JSON.stringify(records));
  });
  await page.click('[data-nav="home"]');
  await page.click('.menu-card[data-menu="quest"]');
  await page.click('.quest-new');
  await page.waitForSelector('.quest-page[data-quest="start"]');
  const still = await page
    .locator('[data-locked]')
    .evaluateAll((cards) => cards.map((card) => card.dataset.questMode ?? card.dataset.warband));
  check(
    JSON.stringify(still) === JSON.stringify(['caravan']),
    `a tower and a raid won and ten steps open all but the caravan, found ${still.join(', ')}`,
  );
  await page.click(`[data-quest-mode="${LOCKED_MODE}"]`);
  await page.waitForSelector(`.quest-setup[data-setup="${LOCKED_MODE}"]`);
  await shot('21-unlocked.png');
  // The achievements of the adventure are on the page of the player.
  await page.click('[data-nav="home"]');
  await page.click('[data-nav="stats"]');
  await page.waitForSelector('[data-achievement="quest-win"].earned');
  check(
    (await count('[data-achievement^="quest-"], [data-achievement^="clan-"]')) === 8,
    'eight achievements of the adventure',
  );
  check((await count('[data-achievement="quest-bosses"].earned')) === 0, 'no ten bosses were beaten');
  await page.locator('[data-achievement="clan-many"]').scrollIntoViewIfNeeded();
  await shot('22-achievements.png');
  step('opened the locked mode with a tower won, and found the achievements of the adventure');
}

/** Roadmap 63, first visit: a run of the tower, left before its first step. */
async function beginTower({ page, stage }) {
  await page.click('.menu-card[data-menu="quest"]');
  await page.click('[data-quest-mode="tower"]');
  await page.click('[data-warband="guard"]');
  await page.click('.quest-begin');
  await stage('path');
}

/** The moves of the solver in the solution of the puzzle `id`, as `{ from, to, promotion }`. */
function solutionOf(id) {
  const dir = path.join(appDir, '..', 'data', 'puzzles');
  for (const name of fs.readdirSync(dir)) {
    const found = fs
      .readFileSync(path.join(dir, name), 'utf8')
      .match(new RegExp(`^id = "${id}"\\n(?:(?!\\[\\[).*\\n)*?moves = "([^"]*)"`, 'm'));
    if (!found) continue;
    return found[1]
      .split(' ')
      .filter((_, index) => index % 2 === 0)
      .map((move) => {
        const [, from, to, promotion] = move.match(/^([a-z]\d+)([a-z]\d+)(?:=(\w+))?$/);
        return { from, to, promotion };
      });
  }
  throw new Error(`no puzzle ${id} in ${dir}`);
}

/** Roadmap 63, second visit: the tonic, the puzzle, the mark of the shop and the trial of that way. */
async function roadmap63({ page, step, shot, count, text, attribute, settled, stage, lives }) {
  const gold = async () => Number(await attribute('.quest-gold', 'data-gold'));
  const goldIs = (amount) =>
    page.waitForFunction((want) => Number(document.querySelector('.quest-gold')?.dataset.gold) === want, amount);
  await page.click('.menu-card[data-menu="quest"]');
  await stage('path');
  check(
    (await count('.quest-node.next[data-node="puzzle"]')) === 3 && (await count('.quest-node[data-node="trial"]')) > 0,
    'the way shows its puzzles and its trials',
  );
  // A tonic is drunk on the way: it is no potion of a battle.
  const purse = await gold();
  await page.click('[data-drink="liquid_gold"]');
  await goldIs(purse + 40);
  check((await count('.quest-item[data-item-kind="potion"]')) === 0, 'the tonic that was drunk is gone');
  await shot('40-new-steps.png');
  step('found puzzles and trials on the way, and drank a tonic for forty gold');

  // The puzzle: one wrong move is forgiven, then it is solved.
  await page.click('.quest-node.next');
  await stage('puzzle');
  await page.waitForSelector('.quest-stage[data-quest-puzzle] .quest-puzzle-board .board');
  const board = await page.locator('.quest-puzzle-board .board').boundingBox();
  check(board.width > 250 && board.height > 250, `the puzzle has a board to play on, found ${JSON.stringify(board)}`);
  const moves = solutionOf(await attribute('.quest-stage', 'data-quest-puzzle'));
  const square = (name) => `.quest-puzzle-board [data-square="${name}"]`;
  await shot('41-puzzle.png');
  // Some move that is not the first of the solution.
  const pieces = await page
    .locator('.quest-puzzle-board .board .piece')
    .evaluateAll((found) => found.map((piece) => piece.closest('[data-square]').dataset.square));
  for (const from of pieces) {
    await page.click(square(from));
    const to = await page.evaluate(
      (avoid) =>
        [...document.querySelectorAll('.quest-puzzle-board .square.target, .quest-puzzle-board .square.capture')]
          .map((found) => found.dataset.square)
          .find((name) => name !== avoid),
      moves[0].to,
    );
    if (!to) continue;
    await page.click(square(to));
    const choice = page.locator('.quest-puzzle-board [data-promotion]').first();
    if ((await choice.count()) > 0) await choice.click();
    break;
  }
  await page.waitForSelector('[data-puzzle-tries="0"]');
  check((await count('.quest-stage[data-stage="puzzle"]')) === 1, 'one wrong move leaves the puzzle open');
  for (const mv of moves) {
    const story = await text('.quest-puzzle-story');
    await page.click(square(mv.from));
    await page.waitForSelector(`${square(mv.from)}.selected`);
    await page.click(square(mv.to));
    if (mv.promotion) await page.click(`.quest-puzzle-board [data-promotion="${mv.promotion}"]`).catch(() => {});
    await page.waitForFunction((was) => document.querySelector('.quest-puzzle-story')?.textContent !== was, story, {
      timeout: 20_000,
    });
  }
  await page.waitForSelector('[data-quest-puzzle-state="solved"]');
  await shot('42-puzzle-solved.png');
  const before = await gold();
  await page.click('.quest-stage .quest-next');
  await stage('reward');
  check((await gold()) > before, `a solved puzzle pays gold, found ${await gold()} after ${before}`);
  await page.click('.quest-loot:not(.gone)');
  await stage('path');
  step(`played a wrong move of the puzzle, then its ${moves.length} right ones: gold and a potion`);

  // The shop sells a mark: it is engraved on the unit that is chosen, one it gives something to.
  await page.click('.quest-node.next');
  await stage('shop');
  check((await count('.quest-loot[data-loot="mark"]')) === 1, 'the shop sells one mark');
  await shot('43-shop.png');
  const slots = await page.locator('.quest-slot.held').evaluateAll((held) => held.map((slot) => slot.dataset.slot));
  for (const slot of slots) {
    await page.click('.quest-loot[data-loot="mark"]');
    await page.waitForSelector('.quest-choosing');
    check((await count('.quest-slot.offered')) === slots.length, 'every unit may bear a mark, the leader too');
    await page.click(`.quest-slot[data-slot="${slot}"]`);
    await page.waitForSelector('.quest-engraving, .quest-page > .error');
    if ((await count('.quest-engraving')) > 0) break;
  }
  check((await count('.quest-slot .quest-engraving')) === 1, 'one unit bears the mark that was bought');
  await page.click('.quest-slot:has(.quest-engraving)');
  await page.waitForSelector('.quest-unit [data-unit-mark]');
  await shot('44-mark.png');
  await page.click('.quest-stage .quest-next');
  await stage('path');
  step('bought a mark in the shop and had it engraved on a unit');

  // The trial: a battle with a goal and a limit of turns, which costs no life when it is not met.
  await page.click('.quest-node.next');
  await stage('battle');
  check((await attribute('.quest-stage', 'data-battle')) === 'trial', 'the third step of this way is a trial');
  check((await text('.quest-stage h2')).startsWith('Thử thách'), 'the page calls a trial a trial');
  await page.waitForSelector('.quest-trial[data-trial] [data-trial-goal]');
  const turns = Number(await attribute('[data-trial-turns]', 'data-trial-turns'));
  check(turns > 0, `a trial has a limit of turns, found ${turns}`);
  check((await count('.quest-stage [data-deadline]')) === 0, 'a trial is not won by taking the leader in time');
  const alive = await lives();
  await page.locator('.quest-trial').scrollIntoViewIfNeeded();
  await shot('45-trial.png');
  await page.click('.quest-fight');
  await page.waitForSelector('.stage .board[data-variant]:visible');
  await page.waitForSelector('.quest-return-trial');
  check(
    (await text('.quest-return-trial b')).includes(`1/${turns}`),
    `the board tells the trial and its turns, found ${await text('.quest-return-trial')}`,
  );
  await settled();
  await shot('46-trial-battle.png');
  await page.click('button.resign');
  await page.click('button.resign');
  await page.waitForSelector('.end-dialog .end-news');
  await page.click('.end-dialog .end-quest');
  await stage('path');
  check((await lives()) === alive, `a trial that is not met costs no life, found ${await lives()} of ${alive}`);
  check((await count('.quest-notes li')) > 0, 'the run says what came of the trial');
  step(`came to a trial of ${turns} turns, gave it up, and went on with every life`);
}

/** Roadmap 67, second visit: the shop shows other wares, buys a potion and sells a medal. */
async function medalShop({ page, step, shot, count, attribute, stage }) {
  const gold = async () => Number(await attribute('.quest-gold', 'data-gold'));
  const restock = async () => Number(await attribute('[data-restock]', 'data-restock'));
  const wares = () =>
    page.locator('.quest-loot').evaluateAll((cards) => cards.map((card) => card.textContent).join('|'));
  await page.click('.menu-card[data-menu="quest"]');
  await stage('path');
  await page.click('.quest-node.next');
  await stage('shop');

  // Other wares, for a price that grows in the same shop.
  const [shown, price, purse] = [await wares(), await restock(), await gold()];
  check(price > 0, `showing other wares has a price, found ${price}`);
  await page.click('[data-restock]');
  await page.waitForFunction(
    (want) => Number(document.querySelector('.quest-gold')?.dataset.gold) === want,
    purse - price,
  );
  check((await restock()) > price, `other wares cost more each time, found ${await restock()} after ${price}`);
  check((await wares()) !== shown, 'the shop shows other wares');
  // The shop buys a potion.
  const before = await gold();
  await page.click('[data-sell="lightning"]');
  await page.waitForFunction((was) => Number(document.querySelector('.quest-gold')?.dataset.gold) > was, before);
  check((await count('.quest-item[data-item-kind="potion"]')) === 0, 'the potion that was sold is gone');
  await page.locator('.quest-restock').scrollIntoViewIfNeeded();
  await shot('50-restock.png');
  step(`had the shop show other wares for ${price} gold, and sold it a potion for ${(await gold()) - before}`);

  // A medal is pinned on a unit that may fall: every unit but the leader.
  check((await count('.quest-loot[data-loot="medal"]')) === 1, 'the shop sells one medal');
  const soldiers = await page
    .locator('.quest-slot.held:not(.leader)')
    .evaluateAll((held) => held.map((slot) => slot.dataset.slot));
  for (const slot of soldiers) {
    await page.click('.quest-loot[data-loot="medal"]');
    await page.waitForSelector('.quest-choosing');
    check((await count('.quest-slot.offered')) === soldiers.length, 'every unit but the leader may bear a medal');
    await page.click(`.quest-slot[data-slot="${slot}"]`);
    await page.waitForSelector('.quest-medal-mark, .quest-page > .error');
    if ((await count('.quest-medal-mark')) > 0) break;
  }
  check((await count('.quest-slot .quest-medal-mark')) === 1, 'one unit bears the medal that was bought');
  await page.click('.quest-slot:has(.quest-medal-mark)');
  await page.waitForSelector('.quest-unit [data-unit-medal]');
  await shot('51-medal.png');
  await page.click('.quest-stage .quest-next');
  await stage('path');
  await page.click('.quest-node.next');
  await stage('battle');
  check((await count('.quest-bans')) === 0, 'the enemy of a plain battle forbids nothing');
  step('bought a medal in the shop, had it pinned on a unit, and came to a battle');
}

/** Roadmap 67, third visit: what the enemy forbids, the way round the battle, and the collection. */
async function detourAndCollection({ page, step, shot, count, attribute, stage }) {
  const gold = async () => Number(await attribute('.quest-gold', 'data-gold'));
  await page.click('.menu-card[data-menu="quest"]');
  await stage('battle');
  check(
    (await attribute('.quest-bans', 'data-bans')) === 'gear' && (await count('.quest-bans [data-ban]')) === 1,
    `the enemy forbids gear, found ${await attribute('.quest-bans', 'data-bans')}`,
  );
  await page.waitForSelector('.quest-detour[data-detour="gold_vein"]');
  await page.locator('.quest-detour').scrollIntoViewIfNeeded();
  await shot('52-bans-detour.png');
  const purse = await gold();
  await page.click('[data-take-detour]');
  await stage('path');
  check((await gold()) === purse + 30, `the gold vein pays 30 gold, found ${await gold()} after ${purse}`);
  check((await count('.quest-notes li')) > 0, 'the run says which way it took');
  step('read what the enemy forbids, and passed the battle by on a detour for 30 gold');

  // The collection: what the run showed is met, the rest is dimmed.
  await page.click('[data-abandon="ask"]');
  await page.click('[data-abandon="yes"]');
  await stage('over');
  check((await count('.quest-stage [data-detours]')) === 1, 'the end of the run counts the detour');
  await page.click('.quest-new');
  await page.click('[data-quest-tab="collection"]');
  await page.waitForSelector('.quest-collection');
  const met = async (shelf) => Number(await attribute(`.quest-shelf[data-shelf="${shelf}"]`, 'data-shelf-seen'));
  check((await count('.quest-shelf')) === 6, `the collection has six shelves, found ${await count('.quest-shelf')}`);
  for (const shelf of ['relics', 'potions', 'gear', 'medals', 'foes']) {
    check((await met(shelf)) > 0, `the run showed something of the shelf ${shelf}`);
  }
  check((await count('.quest-item[data-item="rust_monks"][data-seen="true"]')) === 1, 'the enemy that was met is lit');
  check((await count('.quest-shelf .quest-unseen')) > 0, 'what was never met is dimmed');
  await page.locator('.quest-shelf[data-shelf="medals"]').scrollIntoViewIfNeeded();
  await shot('53-collection.png');
  step('found the medal, the enemy and the wares of the shop in the collection');
}

/** Roadmap 60: what lasts between runs, and the new ways to play. Starts and ends at the end of a run. */
async function roadmap60({ page, step, shot, count, attribute, stage, settled }) {
  const giveUp = async () => {
    await page.click('[data-abandon="ask"]');
    await page.click('[data-abandon="yes"]');
    await stage('over');
  };
  const begin = async (mode, warband) => {
    await page.click('.quest-new');
    await page.waitForSelector('.quest-page[data-quest="start"]');
    await page.click(`[data-quest-mode="${mode}"]`);
    await page.waitForSelector(`.quest-setup[data-setup="${mode}"]`);
    if (warband) await page.click(`[data-warband="${warband}"]`);
  };
  /** Leaves the units offered before the run where they are, and takes the first step. */
  const toBattle = async () => {
    if ((await attribute('.quest-page', 'data-stage-at')) === 'reward') {
      await page.click('.quest-next');
      await stage('path');
    }
    await page.click('.quest-node.next');
    await stage('battle');
  };

  // The runs given up so far left a few shards and their lines in the list; a hundred more shards
  // and two levels of the gamble are put there, as a player who won twice would have them.
  await page.evaluate(() => {
    const meta = JSON.parse(localStorage.getItem('fog-chess.quest-meta') ?? '{}');
    meta.shards = 100;
    meta.levels = { ...meta.levels, gamble: 2 };
    localStorage.setItem('fog-chess.quest-meta', JSON.stringify(meta));
  });
  await page.click('[data-nav="home"]');
  await page.click('.menu-card[data-menu="quest"]');
  await page.click('.quest-new');
  await page.waitForSelector('.quest-page[data-quest="start"]');
  check((await attribute('.quest-shards', 'data-shards')) === '100', 'the shards are told on the first page');
  await page.click('[data-quest-tab="perks"]');
  await page.waitForSelector('[data-quest-meta="perks"]');
  check((await count('.quest-perk')) === 10, `ten perks, found ${await count('.quest-perk')}`);
  check((await count('.quest-perk [data-buy]:enabled')) === 5, 'a hundred shards buy one of five perks');
  await page.click('[data-perk="nest_egg"] [data-buy]');
  await page.waitForSelector('[data-perk="nest_egg"][data-owned]');
  check((await attribute('.quest-shards', 'data-shards')) === '60', 'the perk cost forty shards');
  await shot('23-perks.png');
  await page.click('[data-quest-tab="missions"]');
  await page.waitForSelector('[data-quest-meta="missions"]');
  check((await count('.quest-mission')) === 3, `three missions a day, found ${await count('.quest-mission')}`);
  await shot('24-missions.png');
  await page.click('[data-quest-tab="history"]');
  await page.waitForSelector('[data-quest-meta="history"]');
  check((await count('.quest-history tbody tr')) >= 4, 'the runs that ended are listed');
  await shot('25-history.png');
  await page.click('[data-quest-tab="modes"]');
  step('bought a perk with shards, and found the missions of the day and the runs that ended');

  // A level is chosen as far as the mode was won: its curses are told before the run and in it.
  await page.click('[data-quest-mode="gamble"]');
  await page.waitForSelector('.quest-setup[data-setup="gamble"]');
  check((await attribute('.quest-levels', 'data-level-open')) === '2', 'two levels of the gamble are open');
  check((await count('.quest-level:enabled')) === 3, 'the plain run and two levels may be chosen');
  await page.click('[data-level-choice="2"]');
  await page.waitForSelector('.quest-levels[data-level="2"]');
  check((await count('.quest-levels .quest-item')) === 2, 'level two bears two curses');
  check((await count('[data-perks-brought="1"]')) === 1, 'the perk goes along');
  await page.locator('.quest-levels').scrollIntoViewIfNeeded();
  await shot('26-level.png');
  await page.click('[data-warband="guard"]');
  await page.click('.quest-begin');
  await stage('path');
  check((await attribute('.quest-gold', 'data-gold')) === '60', 'the perk gave thirty gold more');
  check((await attribute('[data-curses]', 'data-curses')) === '2', 'the run bears its two curses');
  check((await attribute('[data-perks]', 'data-perks')) === '1', 'and its perk');
  check((await attribute('.quest-heat', 'data-heat')) === '15', 'the curses lift the score by 15%');
  await toBattle();
  check((await attribute('.quest-stake', 'data-stake')) === '0', 'no stake yet');
  await page.click('[data-raise]');
  await page.waitForSelector('.quest-stake[data-stake="1"]');
  await page.click('[data-raise]');
  await page.waitForSelector('.quest-stake[data-stake="2"]');
  check((await count('[data-raise]:disabled')) === 1, 'the stake is raised twice at most');
  await shot('27-stake.png');
  await giveUp();
  check((await count('.quest-over [data-shards]')) === 1, 'the end of a run tells its shards');
  step('began the gamble at level two with a perk, and raised the stake twice');

  // A league: five rivals and the player in a table, a round each fight.
  await begin('league', 'guard');
  check((await count('[data-length]')) === 0, 'a league is played to its last round');
  await page.click('.quest-begin');
  await page.waitForSelector('.quest-league');
  check((await count('.quest-league-table tbody tr')) === 6, 'six teams in the table');
  check((await count('.quest-league-table tr.you')) === 1, 'the player is one of them');
  await page.locator('.quest-league').scrollIntoViewIfNeeded();
  await shot('28-league.png');
  await giveUp();
  step('began a league: the table of the player and five rivals');

  // Rules drawn for a battle, a battle to win in time, an army of five.
  await begin('chaos', 'guard');
  await page.click('.quest-begin');
  await stage('path');
  await toBattle();
  check((await count('.quest-facts [data-twist]')) === 1, 'the battle says which rule it drew');
  await shot('29-twist.png');
  await giveUp();
  await begin('blitz', 'guard');
  await page.click('.quest-begin');
  await stage('path');
  await toBattle();
  check((await attribute('.quest-facts [data-deadline]', 'data-deadline')) === '30', 'thirty turns to win in');
  await giveUp();
  await begin('squad');
  check((await count('.quest-warband')) === 3, 'three squads');
  await page.click('.quest-begin');
  await stage('path');
  check((await attribute('[data-roster-cap]', 'data-roster-cap')) === '5', 'a squad of five');
  check((await count('.quest-slot.held')) === 5, 'and five it has');
  await giveUp();
  step('found the rule of a battle of chaos, the turns of a blitz, the five of a squad');

  // The auto battler: the battle is a game of bots, watched from the side of the player.
  await begin('auto', 'guard');
  await page.click('.quest-begin');
  await stage('reward');
  await toBattle();
  check((await count('.quest-fight[data-auto]')) === 1, 'the battle is one to watch');
  await page.click('.quest-fight');
  await page.waitForSelector('.stage .board[data-variant]:visible');
  await page.waitForSelector('.watch-bots');
  check((await count('.watch-from')) === 0, 'it is not watched from the side of the enemy');
  check((await count('.stage .square.movable')) === 0, 'the player moves nothing');
  check(
    (await page.textContent('.player-bar[data-player="White"] .player-title')).startsWith('Đội quân của bạn'),
    'the army of the player is called so',
  );
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length >= 4, undefined, {
    timeout: 60_000,
  });
  await shot('30-auto-battle.png');
  if ((await count('.watch-play')) === 1 && (await attribute('.watch-bots', 'data-watch-bots')) === 'playing') {
    await page.click('.watch-play');
  }
  await settled();
  await page.click('.quest-return button');
  await page.waitForSelector('.quest-page[data-quest="run"]');
  await giveUp();
  step('watched the army of the auto battler fight by itself');
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('UI test of the adventure passed.'),
    (error) => {
      console.error(`✗ ${error.message}`);
      process.exitCode = 1;
    },
  );
}
