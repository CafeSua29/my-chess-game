// UI test of roadmap 28: the kinds of chess one click away, an army built by the player, the ban
// phase, a position set up by hand, why a piece cannot be taken, two random armies, playing again
// from the end dialog, puzzles, practice, the statistics, a clock of one's own and blindfold chess.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/club.mjs
import fs from 'node:fs';
import path from 'node:path';
import { hasFsf } from '../../scripts/lib/fsf.mjs';
import { launchApp, openPage, outDir, rerunUnderXvfb, showStep, unfold } from './launch.mjs';

const TIMEOUT_MS = 240_000;
const shotsDir = path.join(outDir, 'club');

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.rmSync(path.join(outDir, 'profile-club'), { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  const app = await launchApp('profile-club');
  let timer;
  try {
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
    });
    await Promise.race([scenario(app.electron), timeout]);
  } finally {
    clearTimeout(timer);
    await app.close();
  }
}

async function scenario(app) {
  const page = await app.firstWindow();
  const consoleErrors = [];
  page.on('console', (message) => {
    if (message.type() === 'error') consoleErrors.push(message.text());
  });
  page.on('pageerror', (error) => consoleErrors.push(String(error)));
  const step = (text) => console.log(`✓ ${text}`);
  const shot = async (name) => {
    const file = path.join(shotsDir, name);
    await page.screenshot({ path: file });
    console.log(`  screenshot: ${path.relative(process.cwd(), file)}`);
  };
  const count = (selector) => page.locator(selector).count();
  /** Asks the host of the window directly: only for what changes nothing. */
  const ask = (request) => page.evaluate((req) => window.chess.request(req), request);
  const settled = () => page.waitForSelector('.status:not([data-waiting])', { timeout: 60_000 });

  /** The first step of the setup, whether or not a game is on the board. */
  const openGames = async () => {
    await openPage(page, 'play');
    if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
  };
  /** Picks a kind of chess, then goes to another step of its setup. */
  const openStep = async (game, name) => {
    await openGames();
    await page.click(`[data-game="${game}"]`);
    await page.waitForSelector('[data-setup-step="level"]');
    if (name) {
      await showStep(page, name);
      await page.waitForSelector(`[data-setup-step="${name}"]`);
    }
  };
  const start = async ({ bot = 'random', level, color = 'White', clock = 'none' } = {}) => {
    if ((await count('[data-setup-step="level"]')) === 0) await page.click('button[data-step="level"]');
    await page.selectOption('select[name="bot"]', bot);
    if (level) await page.click(`button[data-level="${level}"]`);
    await page.click(`.setup button[data-color="${color}"]`);
    if (clock) await page.selectOption('select[name="clock"]', clock);
    await page.click('button.start-game');
  };
  const onBoard = async () => {
    await page.waitForSelector('.setup.wizard', { state: 'detached', timeout: 30_000 });
    await page.waitForSelector('.stage .board');
    await settled();
  };
  const press = (square) => page.click(`.stage [data-square="${square}"]`);
  const move = async (from, to) => {
    await press(from);
    await page.waitForSelector(`.stage [data-square="${from}"].selected`);
    await press(to);
    await page.waitForSelector(`.stage [data-square="${to}"].last-mine`, { timeout: 20_000 });
    await settled();
  };
  const resign = async () => {
    await page.click('button.resign');
    await page.click('button.resign.danger');
    await page.waitForSelector('.end-dialog');
  };
  /** The kinds of the pieces of one side on the board, by square. */
  const piecesOf = (color) =>
    page.evaluate((side) => {
      const out = {};
      for (const piece of document.querySelectorAll(`.stage .board .piece.${side}`))
        out[piece.closest('[data-square]').dataset.square] = piece.dataset.kind;
      return out;
    }, color.toLowerCase());

  await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });

  // ---------- an army of one's own ----------
  await openStep('chess', 'prepare');
  await page.click('[data-prepare-kind="army"]');
  await page.waitForSelector('[data-army-cost]');
  await page.click('[data-army-tool="ordinary"]');
  const usual = Number(await page.locator('[data-army-cost]').getAttribute('data-army-cost'));
  check(usual > 0, 'army: the ordinary army costs something');
  // The queen's square gets a pricier piece than the points allow, then a random army fits again.
  await page.click('[data-army-tool="clear"]');
  check(
    Number(await page.locator('[data-army-cost]').getAttribute('data-army-cost')) < usual,
    'army: clearing gives the points back',
  );
  await page.click('[data-army-tool="random"]');
  await page.waitForFunction(
    (before) => Number(document.querySelector('[data-army-cost]')?.getAttribute('data-army-cost')) > before / 2,
    usual,
  );
  check((await count('[data-fault]')) === 0, 'army: the random army keeps to the rules');
  await shot('01-army.png');
  const built = await page.evaluate(() => {
    const out = {};
    for (const piece of document.querySelectorAll('.builder .board .piece'))
      out[piece.closest('[data-square]').dataset.square] = piece.dataset.kind;
    return out;
  });
  check(Object.keys(built).length >= 8, `army: pieces on the board of the builder, found ${Object.keys(built).length}`);
  await page.click('[data-others="same"]');
  await start();
  await onBoard();
  const mine = await piecesOf('White');
  const theirs = await piecesOf('Black');
  check(
    JSON.stringify(Object.entries(mine).sort()) === JSON.stringify(Object.entries(built).sort()),
    'army: the army that was built stands on the board',
  );
  const kinds = (side) => Object.values(side).sort().join(' ');
  check(kinds(mine) === kinds(theirs), 'army: the bot brings the same one');
  step('built an army within the points, and the bot brought the same');
  await shot('02-army-game.png');

  // ---------- two random armies ----------
  await openStep('random-armies');
  await start();
  await onBoard();
  check(
    kinds(await piecesOf('White')) !== kinds(await piecesOf('Black')),
    'random armies: the two sides are different',
  );
  await shot('03-random-armies.png');
  step('random armies: each side drew its own');

  // ---------- an army of one race (roadmap 52) ----------
  await openGames();
  await page.click('[data-games-custom]');
  await page.waitForSelector('[data-setup-step="army"]');
  if (!(await page.locator('.army-list [data-army="custom"] input').isChecked()))
    await page.click('.army-list [data-army="custom"]');
  for (const card of await page.locator('.army-list [data-army]:not([data-army="custom"])').all()) {
    if (await card.locator('input').isChecked()) await card.click();
  }
  // The random armies of the step before drew one for each side.
  await page.click('[data-army-sides="same"]');
  await page.click('button.setup-next');
  for (const card of await page.locator('.rule-card[data-rule]:not([data-rule="synergy"])').all()) {
    const box = card.locator('input');
    if ((await box.count()) > 0 && (await box.isChecked()) && (await box.isEnabled())) await card.click();
  }
  if (!(await page.locator('[data-rule="synergy"] input').isChecked())) await page.click('[data-rule="synergy"]');
  await page.click('button.setup-next');
  if ((await count('[data-count-field="sides"]')) > 0)
    await page.click('[data-count-field="sides"] [data-count-value="2"]');
  await page.click('[data-count-field="people"] [data-count-value="1"]');
  await page.click('button.setup-next');
  await page.click('button[data-board="square-8"]');
  await page.waitForSelector('[data-setup-step="prepare"]');
  await page.click('[data-prepare-kind="army"]');
  await page.waitForSelector('[data-army-cost]');
  await page.click('[data-army-tool="clear"]');
  const enlist = async (piece, square) => {
    await page.click(`[data-palette="${piece}"]`);
    await page.click(`.builder [data-square="${square}"]`);
    await page.click(`[data-palette="${piece}"]`);
  };
  await enlist('kirin', 'a1');
  await enlist('gecko', 'b1');
  await enlist('flying_dragon', 'c1');
  const dragons = '.builder-traits [data-trait="dragon"]';
  await page.waitForSelector(`${dragons}[data-count="3"][data-reached="2"]`);
  check(
    (await count('[data-palette="wyrmling"] .trait-lifts')) === 1,
    'traits: a fourth dragon is told to reach the next tier',
  );
  check((await count('[data-palette="gecko"] .trait-lifts')) === 0, 'traits: a second gecko adds nothing');
  await enlist('wyrmling', 'd1');
  await page.waitForSelector(`${dragons}[data-count="4"][data-reached="3"]`);
  await page.locator(dragons).scrollIntoViewIfNeeded();
  await shot('03b-dragon-army.png');
  await start();
  await onBoard();
  check(
    (await count('.trait-bar [data-army-of="White"] [data-trait="dragon"][data-reached="3"]')) === 1,
    'traits: the game counts the army as the builder did',
  );
  await shot('03c-dragon-game.png');
  step('an army of four dragons: the tiers counted while it was built, and the same in the game');

  // ---------- bans ----------
  await openStep('chess', 'prepare');
  await page.click('[data-prepare-kind="army"]');
  await page.click('[data-army-tool="ordinary"]');
  await page.click('[data-bans="1"]');
  await start();
  await page.waitForSelector('[data-draft="banning"]');
  // The player bans their own queen: the army has to change.
  await page.click('[data-palette="queen"]');
  await shot('04-ban.png');
  await page.click('[data-draft-ban]');
  await page.waitForSelector('[data-draft="done"]', { timeout: 30_000 });
  check((await count('[data-banned="queen"]')) === 1, 'bans: the queen is banned');
  check((await count('[data-banned]')) === 2, 'bans: the bot banned a piece as well');
  check(await page.locator('[data-draft-start]').isDisabled(), 'bans: no game with a banned piece in the army');
  await page.click('[data-army-tool="swap"]');
  await page.waitForSelector('[data-draft-start]:not([disabled])');
  await shot('05-ban-swapped.png');
  await page.click('[data-draft-start]');
  await onBoard();
  check(
    !Object.values(await piecesOf('White')).includes('queen') &&
      !Object.values(await piecesOf('Black')).includes('queen'),
    'bans: no queen in the game',
  );
  await unfold(page, 'details.game-tools');
  await page.click('button.show-start');
  await page.waitForSelector('.start-modal .board');
  await page.click('.start-modal .end-close');
  step('ban phase: the queen banned, swapped in the army, gone from the game');

  // ---------- a position, and why a piece cannot be taken ----------
  await openStep('chess', 'prepare');
  await page.click('[data-prepare-kind="position"]');
  await page.click('[data-position-tool="clear"]');
  const place = async (color, piece, square) => {
    await page.click(`[data-position-color="${color}"]`);
    await page.fill('.palette input', piece);
    await page.click(`[data-palette="${piece}"]`);
    await page.click(`.position-editor [data-square="${square}"]`);
    // Put down again, for the next one to be picked up.
    await page.click(`[data-palette="${piece}"]`);
  };
  await page.click('[data-position-check]');
  await page.waitForSelector('[data-position-valid="false"]');
  await place('White', 'king', 'a1');
  await place('White', 'wolf', 'd4');
  await place('Black', 'king', 'h8');
  await place('Black', 'wolf', 'd5');
  await place('Black', 'guardian', 'e6');
  await page.click('[data-position-check]');
  await page.waitForSelector('[data-position-valid="true"]');
  check((await count('[data-position-pieces="5"]')) === 1, 'position: five pieces on the board');
  await shot('06-position.png');
  await start();
  await onBoard();
  check(
    Object.keys(await piecesOf('White')).length === 2 && Object.keys(await piecesOf('Black')).length === 3,
    'position: the game starts from it',
  );
  await press('d4');
  await page.waitForSelector('.stage [data-square="d4"].selected');
  check((await count('.stage [data-square="d5"].capture')) === 0, 'wolf: the guarded wolf cannot be taken');
  await press('d5');
  await page.waitForSelector('[data-obstacle]');
  const why = (await page.locator('[data-obstacle]').textContent()) ?? '';
  check(why.includes('không ăn được'), `wolf: the board says why, found "${why}"`);
  await shot('07-guarded-wolf.png');
  step('a position set up by hand; the board says that the guardian keeps the wolf');

  // ---------- xiangqi with one click, against the engine when it is there ----------
  await openStep('xiangqi');
  const engine = (await count('select[name="bot"] option[value="fsf"]:not([disabled])')) > 0;
  await page.selectOption('select[name="bot"]', engine ? 'fsf' : 'alphabeta');
  check((await count('.level-face')) === 6, 'levels: a character for every level');
  await shot('08-xiangqi-level.png');
  await start({ bot: engine ? 'fsf' : 'alphabeta', level: 5, clock: null });
  await onBoard();
  await move('b3', 'e3');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, undefined, {
    timeout: 30_000,
  });
  check(
    (await page.locator('.board.points .point-lines .line-palace').count()) === 4,
    'xiangqi: the board of lines, with the diagonals of the palaces',
  );
  check(
    (await page.locator('[data-square="e10"] .token').textContent()) === '將' &&
      (await page.locator('[data-square="e1"] .token').textContent()) === '帥',
    'xiangqi: each side writes its general its own way',
  );
  await shot('09-xiangqi.png');
  step(`xiangqi against ${engine ? 'the engine at its best' : 'alphabeta (no engine installed)'}: it answered`);

  // ---------- a clock of one's own, the opening, the end of a game, playing again ----------
  await openStep('chess');
  await page.selectOption('select[name="clock"]', 'custom');
  await page.fill('input[name="clock-minutes"]', '7');
  await page.fill('input[name="clock-seconds"]', '4');
  await start({ bot: 'greedy', clock: null });
  await onBoard();
  await move('e2', 'e4');
  check(
    ((await page.locator('[data-clock="Black"]').textContent()) ?? '').startsWith('7:0'),
    'clock: seven minutes and an increment',
  );
  check((await count('[data-opening]')) === 1, 'opening: the first move has a name');
  await page.keyboard.press('b');
  await page.waitForSelector('.app[data-blindfold]');
  check(!(await page.locator('.stage .board .piece').first().isVisible()), 'blindfold: no piece is drawn');
  await shot('10-blindfold.png');
  await page.keyboard.press('b');
  await page.waitForSelector('.app:not([data-blindfold])');
  await resign();
  check((await count('.end-news')) === 1, 'end: the new rating');
  await shot('11-end.png');
  await page.click('button.end-swap');
  await page.waitForFunction(
    () => document.querySelector('.stage .board .square')?.getAttribute('data-square') === 'h1',
    undefined,
    { timeout: 30_000 },
  );
  await settled();
  await resign();
  await page.click('button.end-again');
  await page.waitForSelector('.end-dialog', { state: 'detached' });
  await settled();
  check(
    (await page.locator('.stage .board .square').first().getAttribute('data-square')) === 'h1',
    'again: the same side as before',
  );
  // The question before a resignation stays up three seconds from its own click: one that was
  // answered in the game before leaves no timer behind to take it away early.
  await page.clock.install();
  const now = () => page.evaluate(() => Date.now());
  const answered = await now();
  await resign();
  await page.click('button.end-again');
  await page.waitForSelector('.end-dialog', { state: 'detached' });
  await settled();
  await page.click('button.resign');
  await page.waitForSelector('button.resign.danger');
  await page.clock.fastForward(Math.max(0, 3050 - ((await now()) - answered)));
  check((await count('button.resign.danger')) === 1, 'resign: the question of this game is still up');
  step('custom clock, opening name, blindfold, rating after the game, playing again from both sides');

  // ---------- puzzles ----------
  await openPage(page, 'puzzles');
  await page.waitForSelector('[data-puzzle-state="solving"]', { timeout: 20_000 });
  await shot('12-puzzle.png');
  /** Plays `mv` on the board of the puzzle and waits until the page says something new about it. */
  const onTrial = async (mv) => {
    const story = await page.locator('.puzzle-story').textContent();
    const text = (square) => `${String.fromCharCode(97 + square.file)}${square.rank + 1}`;
    if (mv.action === 'drop') {
      await page.click(`.trial-board .hand-piece.usable[data-held="${mv.promotion}"]`);
    } else if (mv.action !== 'duck') {
      await page.click(`.trial-board [data-square="${text(mv.from)}"]`);
      await page.waitForSelector(`.trial-board [data-square="${text(mv.from)}"].selected`);
    }
    await page.click(`.trial-board [data-square="${text(mv.to)}"]`);
    if (mv.action !== 'drop' && mv.promotion)
      await page.click(`.trial-board [data-promotion="${mv.promotion}"]`).catch(() => {});
    await page.waitForFunction((was) => document.querySelector('.puzzle-story')?.textContent !== was, story, {
      timeout: 20_000,
    });
  };
  const solve = async () => {
    const before = await page.locator('[data-puzzle]').getAttribute('data-puzzle');
    for (let guard = 0; guard < 8; guard += 1) {
      if ((await page.locator('[data-puzzle]').getAttribute('data-puzzle-state')) === 'solved') return before;
      const best = await ask({ type: 'PuzzleHint' });
      check(best.type === 'Best' && best.mv, `puzzles: a move to play, got ${JSON.stringify(best).slice(0, 200)}`);
      await onTrial(best.mv);
    }
    return before;
  };
  await solve();
  await page.waitForSelector('[data-puzzle-state="solved"]');
  const rating = Number(await page.locator('[data-puzzle-rating]').getAttribute('data-puzzle-rating'));
  check(rating > 800, `puzzles: solving one raises the rating, found ${rating}`);
  await shot('13-puzzle-solved.png');
  await page.click('[data-puzzle-next]');
  await page.waitForSelector('[data-puzzle-state="solving"]');
  await page.click('[data-puzzle-hint-button]');
  await page.waitForSelector('[data-puzzle-hint="piece"]');
  await page.click('[data-puzzle-hint-button]');
  await page.waitForSelector('[data-puzzle-hint="move"]');
  await page.waitForFunction(
    (was) => Number(document.querySelector('[data-puzzle-rating]')?.getAttribute('data-puzzle-rating')) < was,
    rating,
  );
  await page.selectOption('select[name="puzzle-variant"]', 'xiangqi');
  await page.waitForSelector('.trial-board .board[data-variant="xiangqi"]');
  await shot('14-puzzle-xiangqi.png');
  // Roadmap 46: in duck chess the king is taken, and a turn ends with the duck. The puzzles for
  // beginners take the king at once: only a better player meets one in which the duck is placed.
  await page.evaluate(() => {
    const progress = JSON.parse(localStorage.getItem('fog-chess.progress'));
    progress.puzzles.rating.value = 1400;
    localStorage.setItem('fog-chess.progress', JSON.stringify(progress));
  });
  await page.reload();
  await openPage(page, 'puzzles');
  await page.waitForSelector('[data-puzzle-state="solving"]', { timeout: 20_000 });
  await page.selectOption('select[name="puzzle-variant"]', 'duck');
  await page.waitForSelector('.trial-board .board[data-variant="duck"]');
  let steps = 0;
  for (; (await page.locator('[data-puzzle]').getAttribute('data-puzzle-state')) !== 'solved'; steps += 1) {
    check(steps < 8, 'puzzles: a duck puzzle without an end');
    const { mv } = await ask({ type: 'PuzzleHint' });
    if (mv.action === 'duck') await shot('14b-puzzle-duck.png');
    await onTrial(mv);
  }
  check(steps === 3, `puzzles: a move, the duck, the king taken; ${steps} steps`);
  await page.selectOption('select[name="puzzle-variant"]', 'horde');
  await page.waitForSelector('.trial-board .board[data-variant="horde"]');
  await page.waitForSelector('[data-puzzle-state="solving"]');
  await solve();
  await page.waitForSelector('[data-puzzle-state="solved"]');
  await shot('14c-puzzle-horde.png');
  // Roadmap 48: one takes what the partner mates with, and the player moves for both of them.
  await page.selectOption('select[name="puzzle-variant"]', 'bughouse');
  await page.waitForSelector('.trial-board .board[data-variant="bughouse"]');
  await page.selectOption('select[name="puzzle-theme"]', 'partner');
  await page.waitForSelector('[data-puzzle-themes~="partner"][data-puzzle-state="solving"]');
  check((await count('.trial-hand.tables')) === 2, 'puzzles: the hands of all four players of bughouse');
  const taking = (await ask({ type: 'PuzzleHint' })).mv;
  check(!taking.action, `puzzles: the first of the two takes a piece, got ${JSON.stringify(taking)}`);
  await onTrial(taking);
  await shot('14d-puzzle-bughouse.png');
  const dropped = (await ask({ type: 'PuzzleHint' })).mv;
  check(dropped.action === 'drop', `puzzles: the partner drops it, got ${JSON.stringify(dropped)}`);
  await onTrial(dropped);
  await page.waitForSelector('[data-puzzle-state="solved"]');
  await page.selectOption('select[name="puzzle-variant"]', 'banqi');
  await page.waitForSelector('.trial-board .board[data-variant="banqi"]');
  await page.waitForSelector('[data-puzzle-state="solving"]');
  await solve();
  await page.waitForSelector('[data-puzzle-state="solved"]');
  await shot('14e-puzzle-banqi.png');
  await page.click('[data-puzzle-tab="daily"]');
  await page.waitForSelector('[data-puzzle-mode="daily"][data-puzzle-state="solving"]');
  // Roadmap 65: five hearts a day, one for each look at the answer and for each wrong move.
  await page.waitForSelector('.daily-hearts[data-hearts="5"]');
  await page.click('[data-puzzle-hint-button]');
  await page.waitForSelector('.daily-hearts[data-hearts="4"]');
  await solve();
  await page.waitForSelector('[data-puzzle-state="solved"]');
  await page.waitForSelector('.daily[data-daily="solved"]');
  check((await count('.daily-day.today[data-day-state="solved"]')) === 1, 'daily: the day is marked in the month');
  check((await count('select[name="daily-game"] option')) === 2, 'daily: chess and xiangqi each have a puzzle');
  await shot('14f-puzzle-daily.png');
  step(
    'puzzles: solved, hinted at, xiangqi, duck chess in steps, the horde, both partners of bughouse, banqi, the puzzle of the day',
  );

  // Roadmap 65: what the rated puzzles say, and the one that went wrong to solve again.
  await page.click('[data-puzzle-tab="report"]');
  await page.waitForSelector('.puzzle-report[data-missed="1"]');
  check((await count('.report-themes tbody tr')) > 0, 'report: the themes met so far are listed');
  await shot('14g-puzzle-report.png');
  await page.click('[data-puzzle-retry]');
  await page.waitForSelector('[data-puzzle-mode="report"][data-puzzle-state="solving"]');
  await solve();
  await page.waitForSelector('.puzzle-report[data-missed="0"]');
  check(await page.locator('[data-puzzle-retry]').isDisabled(), 'report: nothing is left to solve again');
  step('puzzles: a heart of the day lost to a hint, and the puzzle that went wrong solved again');

  await page.click('[data-puzzle-tab="rush"]');
  await page.click('[data-rush-start="3"]');
  await page.waitForSelector('[data-rush="running"]');
  await page.waitForSelector('[data-puzzle-state="solving"]');
  /** Plays some move of the puzzle that is not its solution. */
  const blunder = async () => {
    const best = await ask({ type: 'PuzzleHint' });
    const right = `${String.fromCharCode(97 + best.mv.to.file)}${best.mv.to.rank + 1}`;
    for (const square of await page.evaluate(() =>
      [...document.querySelectorAll('.trial-board .board .piece')].map(
        (piece) => piece.closest('[data-square]').dataset.square,
      ),
    )) {
      await page.click(`.trial-board [data-square="${square}"]`);
      const target = await page.evaluate(
        (avoid) =>
          [...document.querySelectorAll('.trial-board .square.target, .trial-board .square.capture')]
            .map((found) => found.dataset.square)
            .find((name) => name !== avoid),
        right,
      );
      if (!target) continue;
      await page.click(`.trial-board [data-square="${target}"]`);
      const choice = page.locator('.trial-board [data-promotion]').first();
      if ((await choice.count()) > 0) await choice.click();
      return;
    }
    throw new Error('rush: no wrong move found');
  };
  for (let strike = 1; strike <= 3; strike += 1) {
    const id = await page.locator('[data-puzzle]').getAttribute('data-puzzle');
    await blunder();
    if (strike === 3) break;
    await page.waitForFunction((was) => document.querySelectorAll('.rush-strikes .used').length === was, strike);
    await page.waitForFunction(
      (was) =>
        document.querySelector('[data-puzzle]')?.getAttribute('data-puzzle') !== was &&
        document.querySelector('[data-puzzle-state="solving"]'),
      id,
      { timeout: 20_000 },
    );
    await page.waitForTimeout(100);
  }
  await page.waitForSelector('[data-rush="over"]', { timeout: 20_000 });
  await shot('15-rush.png');
  step('puzzle rush: three mistakes end it');

  // Roadmap 65: a streak has no clock, lets one puzzle go, and ends at the first mistake.
  /** Waits until another puzzle than `was` is on the board. */
  const anotherPuzzle = (was) =>
    page.waitForFunction(
      (id) =>
        document.querySelector('[data-puzzle]')?.getAttribute('data-puzzle') !== id &&
        document.querySelector('[data-puzzle-state="solving"]'),
      was,
      { timeout: 20_000 },
    );
  const onBoardNow = () => page.locator('[data-puzzle]').getAttribute('data-puzzle');
  await page.click('[data-rush-start="streak"]');
  await page.waitForSelector('[data-rush="running"]');
  await page.waitForSelector('[data-puzzle-state="solving"]');
  check(
    (await count('.rush-clock')) === 0 && (await count('.rush-strikes span')) === 1,
    'streak: no clock, and one mistake is the end',
  );
  const skipped = await onBoardNow();
  await page.click('[data-rush-skip]');
  await anotherPuzzle(skipped);
  check((await count('[data-rush-skip]')) === 0, 'streak: one puzzle may be skipped, not two');
  const kept = await onBoardNow();
  for (let guard = 0; (await page.locator('.rush-score strong').textContent()) !== '1'; guard += 1) {
    check(guard < 8, 'streak: a puzzle without an end');
    await onTrial((await ask({ type: 'PuzzleHint' })).mv);
  }
  await anotherPuzzle(kept);
  await page.waitForTimeout(100);
  await blunder();
  await page.waitForSelector('[data-rush="over"]', { timeout: 20_000 });
  check(
    (await page.locator('.rush-score strong').textContent()) === '1',
    'streak: the skipped puzzle counts for nothing',
  );
  await shot('15a-streak.png');
  step('puzzle streak: one skipped, one solved, over at the first mistake');

  // ---------- practice ----------
  await openPage(page, 'practice');
  check((await count('[data-drill]')) >= 13, 'practice: the endings are listed');
  await page.click('[data-trainer-start]');
  for (let found = 0; found < 5; found += 1) {
    const target = await page.locator('[data-trainer-target]').getAttribute('data-trainer-target');
    await page.click(`[data-trainer-square="${target}"]`);
    await page.waitForFunction(
      (was) => document.querySelector('[data-trainer-target]')?.getAttribute('data-trainer-target') !== was,
      target,
    );
  }
  check(
    ((await page.locator('.trainer-side').textContent()) ?? '').includes('5 ô đúng'),
    'practice: five squares found',
  );
  await shot('16-practice.png');
  await page.click('[data-drill="two-rooks"]');
  await page.waitForSelector('.stage .board');
  await settled();
  check(Object.keys(await piecesOf('White')).length === 3, 'practice: the ending is on the board');
  await resign();
  check(
    ((await page.locator('.end-news').textContent()) ?? '').includes('Hai Xe'),
    'practice: the ending was not completed',
  );
  await page.click('button.end-again');
  await page.waitForSelector('.end-dialog', { state: 'detached' });
  step('practice: names of squares, and an ending to play out and to try again');

  // ---------- statistics ----------
  await page.click('[data-nav="stats"]');
  check(
    (await page.locator('[data-stats]').getAttribute('data-stats')) === '1',
    'statistics: the game with moves counts, those resigned at once do not',
  );
  check((await count('.achievements .earned')) === 0, 'statistics: nothing was won yet');
  check((await count('[data-chart="rating"]')) === 1, 'statistics: the rating of chess');
  // Roadmap 65: the longest run of wins, the days played in a row, and the games listed by a filter.
  check(
    (await count('.tile[data-tile="best-streak"]')) === 1 && (await count('.tile[data-tile="days"]')) === 1,
    'statistics: the longest run of wins and the days in a row',
  );
  const listed = await page.locator('ul.history').getAttribute('data-listed');
  await page.selectOption('select[name="history-result"]', 'win');
  // A list without a row has no height: it is there, and not to be seen.
  await page.waitForSelector('ul.history[data-listed="0"]', { state: 'attached' });
  await page.selectOption('select[name="history-result"]', '');
  await page.waitForSelector(`ul.history[data-listed="${listed}"]`);
  await page.selectOption('select[name="history-opponent"]', 'online');
  await page.waitForSelector('ul.history[data-listed="0"]', { state: 'attached' });
  await page.selectOption('select[name="history-opponent"]', '');
  await shot('17-stats.png');
  await page.click('[data-history-open]');
  await page.waitForSelector('.stage .board');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length >= 2);
  await page.click('button.analyze-game');
  await page.waitForSelector('.analysis-panel[data-analysis="done"]', { timeout: 60_000 });
  check((await count('.eval-bar')) === 1, 'review: the bar beside the board');
  // Roadmap 40: chess is judged by Fairy-Stockfish, where it is installed; by Stockfish where that is.
  if (hasFsf()) check((await count('.analysis-panel .analysis-by')) === 1, 'review: the engine that judged is named');
  await shot('18-review.png');
  await unfold(page, 'details.game-tools');
  await page.click('button.copy-fen');
  await page.waitForSelector('.notice:has-text("FEN")');
  step('statistics: the game listed, opened again, reviewed, and copied as FEN');

  // ---------- the bots measured against a person (roadmap 41) ----------
  await page.click('[data-nav="stats"]');
  check((await count('[data-measured]')) === 0, 'measuring: games from before the rating was given do not count');
  await page.fill('input[name="human-rating"]', '99');
  check((await page.locator('[data-human]').getAttribute('data-human')) === '', 'measuring: 99 is no rating');
  await page.fill('input[name="human-rating"]', '1500');
  await page.selectOption('select[name="human-scale"]', 'fide');
  check(
    (await page.locator('[data-human]').getAttribute('data-human')) === '1500',
    'measuring: the rating of the player',
  );
  await openStep('chess');
  await start({ bot: 'alphabeta', level: 1 });
  await onBoard();
  await move('e2', 'e4');
  await resign();
  await page.click('.end-dialog button.end-close');
  await page.click('[data-nav="stats"]');
  const measured = (await page.locator('[data-measured="alphabeta-1"]').textContent()) ?? '';
  // The bot has won its only game: no rating yet, only that it is hardly 500 points weaker.
  check(
    /> 98\d FIDE/.test(measured) && measured.includes('bot thắng 1'),
    `measuring: a bound after one game, found "${measured}"`,
  );
  await page.locator('[data-human]').scrollIntoViewIfNeeded();
  await shot('18a-stats-human.png');
  step('statistics: a rating given, one rated game, and what it says about the level');

  // ---------- roadmap 65: the level that fits, what the bot says, a word on each move, crowns ----------
  await openStep('chess');
  await page.selectOption('select[name="bot"]', 'alphabeta');
  await page.click('button[data-level="6"]');
  const fit = await page.locator('[data-level-fit]').getAttribute('data-level-fit');
  check(Number(fit) <= 2, `fit: who lost every game is offered an easy level, found ${fit}`);
  await page.click('[data-level-fit]');
  await page.waitForSelector(`button[data-level="${fit}"].active`);
  check(await page.locator('[data-level-fit]').isDisabled(), 'fit: nothing to choose once the level is the one');
  await start({ bot: 'alphabeta' });
  await page.waitForSelector('.stage .speech[data-speech="Black"]');
  await onBoard();
  await unfold(page, 'details.game-tools');
  await page.click('[data-help="feedback"]');
  await move('e2', 'e4');
  await page.waitForSelector('.move-feedback[data-turn="1"]', { timeout: 60_000 });
  const verdict = await page.locator('.move-feedback').getAttribute('data-verdict');
  check(['best', 'good', 'inaccuracy'].includes(verdict), `feedback: e4 is no mistake, found ${verdict}`);
  check((await count('.feedback-takeback')) === 0, 'feedback: nothing to take back after a sound move');
  await shot('19-feedback.png');
  await resign();
  await page.click('.end-dialog button.end-close');
  await page.evaluate(() => {
    const progress = JSON.parse(localStorage.getItem('fog-chess.progress'));
    progress.crowns = { 'alphabeta:1': 2 };
    localStorage.setItem('fog-chess.progress', JSON.stringify(progress));
  });
  await page.reload();
  await openPage(page, 'stats');
  await page.waitForSelector('section[data-crowns="2"]');
  check((await count('.crowns-table td[data-crowns="2"]')) === 1, 'crowns: two of three against the first level');
  await page.locator('.crowns-table').scrollIntoViewIfNeeded();
  await shot('19a-crowns.png');
  await openStep('chess');
  await page.selectOption('select[name="bot"]', 'alphabeta');
  check(
    (await count('button[data-level="1"] .level-crowns[data-crowns="2"]')) === 1,
    'crowns: on the card of the level they were won against',
  );
  await shot('19b-level-crowns.png');
  step('the level that fits the rating, the bot greeting, a word on the move played, crowns kept by level');

  const errors = consoleErrors.filter((text) => !text.includes('Autofill'));
  check(errors.length === 0, `errors in the console:\n${errors.join('\n')}`);
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('OK: club'),
    (error) => {
      console.error(`FAILED: ${error.message}`);
      process.exitCode = 1;
    },
  );
}
