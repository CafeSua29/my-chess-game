// UI test of roadmap 45: duck chess, a queen given away, byoyomi and a pause, moves typed and
// confirmed, the unfinished game taken up again, two bots watched, the game played through, a mistake
// tried again, a lesson, the sets of pieces and a picture of the board.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/play.mjs
import fs from 'node:fs';
import path from 'node:path';
import { launchApp, outDir, rerunUnderXvfb } from './launch.mjs';

const TIMEOUT_MS = 200_000;
const shotsDir = path.join(outDir, 'play');

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.rmSync(path.join(outDir, 'profile-play'), { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  const app = await launchApp('profile-play');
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
  const settled = () => page.waitForSelector('.status:not([data-waiting])', { timeout: 60_000 });
  const stands = (square) => count(`.stage [data-square="${square}"] .piece`);
  const press = (square) => page.click(`.stage [data-square="${square}"]`);
  const moves = () => count('.move-list .move');

  /** Picks a kind of chess, then goes to a step of its setup. */
  const openStep = async (game, name = 'level') => {
    await page.click('[data-nav="play"]');
    if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
    await page.click(`[data-game="${game}"]`);
    await page.waitForSelector('[data-setup-step="level"]');
    if (name !== 'level') {
      await page.click(`button[data-step="${name}"]`);
      await page.waitForSelector(`[data-setup-step="${name}"]`);
    }
  };
  const start = async () => {
    await page.click('button.start-game');
    await page.waitForSelector('.setup.wizard', { state: 'detached', timeout: 30_000 });
    await page.waitForSelector('.stage .board');
    await settled();
  };
  const setting = (name) => page.click(`[data-setting="${name}"]`);

  await page.waitForSelector('[data-menu="lessons"]', { timeout: 30_000 });

  // ---------- duck chess ----------
  await openStep('duck');
  await shot('01-games.png');
  await page.selectOption('select[name="bot"]', 'random');
  await page.click('.setup button[data-color="White"]');
  await start();
  await press('e2');
  await press('e4');
  await page.waitForSelector('.board-frame.placing-duck');
  check((await stands('e4')) === 1, 'duck: the pawn went first');
  check((await count('.stage .square.target')) === 32, 'duck: every empty square may get it');
  await shot('02-placing-the-duck.png');
  await press('e2');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, { timeout: 30_000 });
  await settled();
  check((await count('.board .square.tile-duck')) === 1, 'duck: there is one duck');
  check((await page.locator('.move-list .move').first().textContent())?.includes('🦆e2'), 'duck: the move list says where it went');
  await shot('03-duck.png');
  // The card of the pawn that stood on e2 does not say that it stands on the duck there now.
  await page.keyboard.press('Home');
  await page.waitForFunction(() => document.querySelector('.stage [data-square="e2"] .piece') !== null);
  await page.mouse.move(5, 5);
  await page.hover('.stage [data-square="e2"]');
  await page.waitForSelector('.piece-inspector');
  await page.keyboard.press('ArrowRight');
  await page.waitForSelector('.stage [data-square="e2"].tile-duck');
  check((await count('.piece-inspector [data-ground="duck"]')) === 0 || (await count('.piece-inspector .inspector-lines')) === 0, 'duck: no piece stands on the duck');
  await page.keyboard.press('End');
  step('duck chess: a move, then the duck; the bot moved it on');

  // ---------- half chess: covered pieces ----------
  await openStep('facedown');
  await page.click('button[data-step="game"]');
  await page.click('[data-game-kind="banqi"]');
  await page.waitForSelector('[data-setup-step="level"]');
  await start();
  check((await count('.stage .square.flippable')) === 32, 'banqi: all 32 pieces lie covered');
  await shot('02b-banqi.png');
  await press('d2');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, { timeout: 30_000 });
  await settled();
  check((await count('.stage .square.flippable')) === 30, 'banqi: one turned up by each');
  await page.hover('.stage [data-square="a1"]');
  await page.waitForSelector('.piece-inspector');
  await shot('02c-banqi-turned.png');
  step('banqi: a piece turned up by a press, another one by the bot');

  // ---------- bughouse: two boards, two teams ----------
  await openStep('bughouse');
  await page.selectOption('select[name="bot"]', 'random');
  await start();
  check((await count('.stage .player-row.tables')) === 2, 'bughouse: the players of both boards, above and below');
  await press('e2');
  await press('e4');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 4, null, { timeout: 60_000 });
  await settled();
  // The bot at the other table is asked for a knight, and not to lose its queen.
  check((await count('[data-partner-panel="Red"] [data-call="wants"] button')) === 5, 'bughouse: every piece but the king can be asked for');
  await page.click('[data-call="wants"] [data-kind="knight"]');
  await page.click('[data-call="keep"] [data-kind="queen"]');
  await page.waitForFunction(() => document.querySelectorAll('[data-partner-panel] [aria-pressed="true"]').length === 2);
  await press('d2');
  await press('d4');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 8, null, { timeout: 60_000 });
  await settled();
  check((await count('[data-call="keep"] [data-kind="queen"][aria-pressed="true"]')) === 1, 'bughouse: the call stands until it is taken back');
  await shot('02d-bughouse.png');
  await page.click('[data-call="keep"] [data-kind="queen"]');
  await page.waitForFunction(() => document.querySelectorAll('[data-call="keep"] [aria-pressed="true"]').length === 0);
  step('bughouse: two moves of each of the four, and a call to the partner');

  // ---------- a handicap, byoyomi, a pause ----------
  await openStep('chess');
  await page.selectOption('select[name="handicap"]', 'queen');
  await page.click('[data-handicap-by="them"]');
  await page.selectOption('select[name="clock"]', 'custom');
  await page.selectOption('select[name="clock-kind"]', 'byoyomi');
  await page.fill('input[name="clock-minutes"]', '0');
  await page.fill('input[name="clock-seconds"]', '40');
  await page.fill('input[name="clock-periods"]', '3');
  await shot('04-handicap.png');
  await start();
  check((await stands('d8')) === 0 && (await stands('d1')) === 1, 'handicap: the bot plays without its queen');
  await press('e2');
  await press('e4');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, { timeout: 30_000 });
  await settled();
  check((await count('[data-periods]')) === 2, 'byoyomi: the periods beside both clocks');
  await page.click('button.pause-game');
  await page.waitForSelector('.pause-cover');
  await shot('05-paused.png');
  await page.click('button.resume-game');
  await page.waitForSelector('.pause-cover', { state: 'detached' });
  step('a game against a bot without its queen, with byoyomi, paused and taken up again');

  // ---------- typing and confirming a move ----------
  await page.click('[data-nav="settings"]');
  for (const name of ['typeMoves', 'confirmMoves']) await setting(name);
  await page.click('[data-nav="play"]');
  await page.fill('input[name="typed-move"]', 'Kd5');
  await page.keyboard.press('Enter');
  await page.waitForSelector('[data-typed-fault]');
  await page.fill('input[name="typed-move"]', 'Nf3');
  await page.keyboard.press('Enter');
  await page.waitForSelector('[data-confirm-move]');
  await shot('06-confirm.png');
  await page.click('button.confirm-no');
  check((await count('[data-confirm-move]')) === 0 && (await stands('g1')) === 1, 'confirming: the move was not played');
  await press('g1');
  await press('f3');
  await page.click('button.confirm-yes');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 4, null, { timeout: 30_000 });
  await settled();
  check((await stands('f3')) === 1, 'confirming: the knight went to f3');
  await page.click('[data-nav="settings"]');
  for (const name of ['typeMoves', 'confirmMoves']) await setting(name);
  step('a move typed, asked about, dropped, and played after a yes');

  // ---------- the unfinished game ----------
  await page.reload();
  await page.waitForSelector('[data-menu="resume"]', { timeout: 30_000 });
  await shot('07-home.png');
  await page.click('[data-menu="resume"]');
  await page.waitForSelector('.stage .board');
  await settled();
  check((await moves()) === 4 && (await stands('f3')) === 1 && (await stands('d8')) === 0, 'unfinished: the game is where it was left');
  check((await count('.opening-name')) === 0, 'unfinished: a game with a handicap has no opening of the books');
  step('the unfinished game waited in the menu, handicap and all');

  // ---------- a picture of the board ----------
  // A stand-in clipboard, not the real one.
  await app.evaluate(({ clipboard }) => {
    clipboard.write = async (items) => {
      globalThis.copiedImage = (await (await items[0].getType('image/png')).arrayBuffer()).byteLength;
    };
  });
  await page.click('button.copy-image');
  await page.waitForSelector('.notice:has-text("ảnh")');
  const bytes = await app.evaluate(() => globalThis.copiedImage);
  check(bytes > 5_000, `picture: ${bytes} bytes`);
  step(`a picture of the board: ${Math.round(bytes / 1024)} kB of PNG`);

  // ---------- sets of pieces ----------
  for (const [index, set] of ['flat', 'wood', 'shapes', 'letters', 'classic'].entries()) {
    await page.click('[data-nav="settings"]');
    await page.click(`[data-piece-set="${set}"]`);
    if (index === 0) await shot('08-settings.png');
    await page.click('[data-nav="play"]');
    check((await count(`.app[data-pieces="${set}"]`)) === 1, `pieces: the set ${set}`);
    if (set !== 'classic') await shot(`09-pieces-${set}.png`);
    check((await count('.stage .piece.lettered')) > 0 === (set === 'letters'), `pieces: letters only in their own set, not in ${set}`);
  }
  step('five sets of pieces');

  // ---------- two bots ----------
  await openStep('chess', 'players');
  await page.click('[data-count-field="people"] [data-count-value="0"]');
  await page.click('button[data-step="level"]');
  check((await count('select[name="handicap"]')) === 0, 'two bots: no handicap to give');
  await page.selectOption('select[name="clock"]', 'none');
  await shot('10-two-bots.png');
  await start();
  check((await count('button.resign')) === 0 && (await count('button.takeback')) === 0, 'watching: nothing to resign or take back');
  await page.click('[data-watch-speed="fast"]');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length >= 4, null, { timeout: 30_000 });
  await page.click('button.watch-play');
  await page.waitForSelector('[data-watch-bots="paused"]');
  await settled();
  const before = await moves();
  await page.click('button.watch-step');
  await page.waitForFunction((had) => document.querySelectorAll('.move-list .move').length === had + 1, before, { timeout: 30_000 });
  await page.click('[data-watch-from="Black"]');
  await page.waitForSelector('[data-watch-from="White"]');
  await shot('11-watching.png');
  step(`two bots: ${before} moves watched, one more on its own, the board seen from the other side`);

  // ---------- a mistake tried again, the game played through ----------
  await page.click('[data-nav="home"]');
  await page.click('[data-menu="import"]');
  await page.fill('textarea[name="import-text"]', '1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6 4. Qxf7# 1-0');
  await page.click('button.import-start');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 7, null, { timeout: 30_000 });
  if ((await count('.end-dialog button.end-close')) === 1) await page.click('.end-dialog button.end-close');
  await page.click('button.review-play');
  await page.waitForSelector('button.review-play.active');
  await page.waitForFunction(() => !document.querySelector('button.review-play.active'), null, { timeout: 30_000 });
  await page.click('button.analyze-game');
  await page.waitForSelector('.analysis-panel[data-analysis="done"]', { timeout: 60_000 });
  await page.click('button.retry-mistakes');
  await page.waitForSelector('[data-retry="find"]');
  await shot('12-retry.png');
  await page.click('button.retry-show');
  await page.waitForSelector('[data-retry="shown"]');
  await page.click('button.retry-exit');
  await page.waitForSelector('[data-retry]', { state: 'detached' });
  step('a game played through by itself, then a mistake of it to try again');

  // ---------- a lesson ----------
  await page.click('[data-nav="lessons"]');
  await page.waitForSelector('[data-lesson="rook"]');
  check((await count('[data-lesson]')) >= 25, 'lessons: all of them are listed');
  await shot('13-lessons.png');
  await page.click('[data-lesson="rook"]');
  await page.waitForSelector('[data-lesson-open="rook"][data-lesson-step="1"]');
  const lessonMove = async (from, to) => {
    await page.click(`.trial-board [data-square="${from}"]`);
    await page.click(`.trial-board [data-square="${to}"]`);
  };
  await lessonMove('a1', 'a7');
  await page.waitForSelector('[data-lesson-state="solved"]');
  await page.click('[data-lesson-next]');
  await page.waitForSelector('[data-lesson-step="2"]');
  await shot('14-lesson.png');
  await page.click('[data-lesson-hint]');
  await page.waitForSelector('.trial-board .mark-hint');
  await lessonMove('d4', 'd7');
  await page.waitForFunction(() => document.querySelector('.trial-board [data-square="d7"] .piece'));
  await lessonMove('d7', 'b7');
  await page.waitForSelector('[data-lesson-state="solved"]');
  await page.click('[data-lesson-list]');
  await page.waitForSelector('[data-lesson="rook"]');
  step('a lesson: two steps of the rook, with a hint');

  const errors = consoleErrors.filter((text) => !text.includes('Autofill'));
  check(errors.length === 0, `errors in the console:\n${errors.join('\n')}`);
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('OK: play'),
    (error) => {
      console.error(`FAILED: ${error.message}`);
      process.exitCode = 1;
    },
  );
}
