// UI test of roadmap 45: duck chess, a queen given away, byoyomi and a pause, moves typed and
// confirmed, the unfinished game taken up again, two bots watched, the game played through, a mistake
// tried again, a lesson, the sets of pieces and a picture of the board; roadmap 64: the help in the fog
// (squares under attack, the reach of an enemy piece, what a move would show, ghosts) and the
// question before a move that leaves the king to be taken.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/play.mjs
import fs from 'node:fs';
import path from 'node:path';
import { launchApp, openPage, outDir, rerunUnderXvfb, showStep, openSettings, unfold } from './launch.mjs';

const TIMEOUT_MS = 200_000;
const shotsDir = path.join(outDir, 'play');

function check(condition, message) {
  if (!condition) throw new Error(message);
}

/** Positions of roadmap 64, as games saved against the random bot with White to move: in the fog
 * the pawns on e4 and d5 see each other; on the open board a bishop on g4 looks at e2. */
function writeSaves(dir) {
  const games = [
    ['Trong sương', 1_797_100_000, 'fog', ['e2e4', 'd7d5']],
    ['Hở Vua', 1_797_100_001, 'open', ['e2e4', 'd7d5', 'a2a3', 'c8g4']],
  ];
  fs.mkdirSync(dir, { recursive: true });
  for (const [name, savedAt, variant, moves] of games) {
    const save = {
      format: 'fog-chess-save',
      version: 1,
      name,
      saved_at: savedAt,
      variant,
      human: 'White',
      bot: 'random',
      level: 4,
      seed: 1,
      moves,
    };
    fs.writeFileSync(path.join(dir, `save-${savedAt}.json`), JSON.stringify(save, null, 2));
  }
}

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.rmSync(path.join(outDir, 'profile-play'), { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  writeSaves(path.join(outDir, 'profile-play', 'saves'));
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
    await openPage(page, 'play');
    if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
    await page.click(`[data-game="${game}"]`);
    await page.waitForSelector('[data-setup-step="level"]');
    if (name !== 'level') {
      await showStep(page, name);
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

  await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });

  // Roadmap 65: who opens the game for the first time says how well they play, once.
  check((await count('[data-welcome]')) === 1, 'first visit: the home page asks how well one plays');
  await shot('00-welcome.png');
  await page.click('[data-welcome-answer="good"]');
  await page.waitForSelector('.setup.wizard');
  await page.click('[data-nav="home"]');
  await page.waitForSelector('[data-menu="games"]');
  check((await count('[data-welcome]')) === 0, 'first visit: the card is gone once answered');
  step('first visit: the card on the home page, answered and gone');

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
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, {
    timeout: 30_000,
  });
  await settled();
  check((await count('.board .square.tile-duck')) === 1, 'duck: there is one duck');
  check(
    (await page.locator('.move-list .move').first().textContent())?.includes('🦆e2'),
    'duck: the move list says where it went',
  );
  await shot('03-duck.png');
  // The card of the pawn that stood on e2 does not say that it stands on the duck there now.
  await page.keyboard.press('Home');
  await page.waitForFunction(() => document.querySelector('.stage [data-square="e2"] .piece') !== null);
  await page.mouse.move(5, 5);
  await page.hover('.stage [data-square="e2"]');
  await page.waitForSelector('.piece-inspector');
  await page.keyboard.press('ArrowRight');
  await page.waitForSelector('.stage [data-square="e2"].tile-duck');
  check(
    (await count('.piece-inspector [data-ground="duck"]')) === 0 ||
      (await count('.piece-inspector .inspector-lines')) === 0,
    'duck: no piece stands on the duck',
  );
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
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, {
    timeout: 30_000,
  });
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
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 4, null, {
    timeout: 60_000,
  });
  await settled();
  // The bot at the other table is asked for a knight, and not to lose its queen.
  check(
    (await count('[data-partner-panel="Red"] [data-call="wants"] button')) === 5,
    'bughouse: every piece but the king can be asked for',
  );
  await page.click('[data-call="wants"] [data-kind="knight"]');
  await page.click('[data-call="keep"] [data-kind="queen"]');
  await page.waitForFunction(
    () => document.querySelectorAll('[data-partner-panel] [aria-pressed="true"]').length === 2,
  );
  await press('d2');
  await press('d4');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 8, null, {
    timeout: 60_000,
  });
  await settled();
  check(
    (await count('[data-call="keep"] [data-kind="queen"][aria-pressed="true"]')) === 1,
    'bughouse: the call stands until it is taken back',
  );
  await shot('02d-bughouse.png');
  await page.click('[data-call="keep"] [data-kind="queen"]');
  await page.waitForFunction(() => document.querySelectorAll('[data-call="keep"] [aria-pressed="true"]').length === 0);
  step('bughouse: two moves of each of the four, and a call to the partner');

  // ---------- a handicap, byoyomi, a pause ----------
  await openStep('chess');
  await unfold(page, 'details.advanced:not(.seat-bots)');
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
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, {
    timeout: 30_000,
  });
  await settled();
  check((await count('[data-periods]')) === 2, 'byoyomi: the periods beside both clocks');
  await page.click('button.pause-game');
  await page.waitForSelector('.pause-cover');
  await shot('05-paused.png');
  await page.click('button.resume-game');
  await page.waitForSelector('.pause-cover', { state: 'detached' });
  step('a game against a bot without its queen, with byoyomi, paused and taken up again');

  // ---------- typing and confirming a move ----------
  await openSettings(page, 'play');
  for (const name of ['typeMoves', 'confirmMoves']) await setting(name);
  await openPage(page, 'play');
  await page.fill('input[name="typed-move"]', 'Kd5');
  await page.keyboard.press('Enter');
  await page.waitForSelector('[data-typed-fault]');
  await page.fill('input[name="typed-move"]', 'Nf3');
  await page.keyboard.press('Enter');
  await page.waitForSelector('[data-confirm-move]');
  await shot('06-confirm.png');
  await page.click('button.confirm-no');
  check(
    (await count('[data-confirm-move]')) === 0 && (await stands('g1')) === 1,
    'confirming: the move was not played',
  );
  await press('g1');
  await press('f3');
  await page.click('button.confirm-yes');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 4, null, {
    timeout: 30_000,
  });
  await settled();
  check((await stands('f3')) === 1, 'confirming: the knight went to f3');
  await openSettings(page, 'play');
  for (const name of ['typeMoves', 'confirmMoves']) await setting(name);
  step('a move typed, asked about, dropped, and played after a yes');

  // ---------- the unfinished game ----------
  await page.reload();
  await page.waitForSelector('[data-menu="resume"]', { timeout: 30_000 });
  await shot('07-home.png');
  await page.click('[data-menu="resume"]');
  await page.waitForSelector('.stage .board');
  await settled();
  // The queen given away is counted, not looked for on d8: the bot has no seed here, and one game in
  // twelve its king steps there.
  check(
    (await moves()) === 4 &&
      (await stands('f3')) === 1 &&
      (await count('.stage [data-square] .piece[data-kind="queen"]')) === 1,
    'unfinished: the game is where it was left',
  );
  check((await count('.opening-name')) === 0, 'unfinished: a game with a handicap has no opening of the books');
  step('the unfinished game waited in the menu, handicap and all');

  // ---------- a picture of the board ----------
  // A stand-in clipboard, not the real one.
  await app.evaluate(({ clipboard }) => {
    clipboard.write = async (items) => {
      globalThis.copiedImage = (await (await items[0].getType('image/png')).arrayBuffer()).byteLength;
    };
  });
  await unfold(page, 'details.game-tools');
  await page.click('button.copy-image');
  await page.waitForSelector('.notice:has-text("ảnh")');
  const bytes = await app.evaluate(() => globalThis.copiedImage);
  check(bytes > 5_000, `picture: ${bytes} bytes`);
  step(`a picture of the board: ${Math.round(bytes / 1024)} kB of PNG`);

  // ---------- sets of pieces ----------
  for (const [index, set] of ['flat', 'wood', 'shapes', 'letters', 'classic'].entries()) {
    await openSettings(page, 'board');
    await page.click(`[data-piece-set="${set}"]`);
    if (index === 0) await shot('08-settings.png');
    await openPage(page, 'play');
    check((await count(`.app[data-pieces="${set}"]`)) === 1, `pieces: the set ${set}`);
    if (set !== 'classic') await shot(`09-pieces-${set}.png`);
    check(
      (await count('.stage .piece.lettered')) > 0 === (set === 'letters'),
      `pieces: letters only in their own set, not in ${set}`,
    );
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
  check(
    (await count('button.resign')) === 0 && (await count('button.takeback')) === 0,
    'watching: nothing to resign or take back',
  );
  await page.click('[data-watch-speed="fast"]');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length >= 4, null, {
    timeout: 30_000,
  });
  await page.click('button.watch-play');
  await page.waitForSelector('[data-watch-bots="paused"]');
  await settled();
  const before = await moves();
  await page.click('button.watch-step');
  await page.waitForFunction((had) => document.querySelectorAll('.move-list .move').length === had + 1, before, {
    timeout: 30_000,
  });
  await page.click('[data-watch-from="Black"]');
  await page.waitForSelector('[data-watch-from="White"]');
  await shot('11-watching.png');
  step(`two bots: ${before} moves watched, one more on its own, the board seen from the other side`);

  // ---------- a mistake tried again, the game played through ----------
  await openPage(page, 'saves');
  await page.click('.import-game');
  await page.fill('textarea[name="import-text"]', '1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6 4. Qxf7# 1-0');
  await page.click('button.import-start');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 7, null, {
    timeout: 30_000,
  });
  if ((await count('.end-dialog button.end-close')) === 1) await page.click('.end-dialog button.end-close');
  await page.click('button.review-play');
  await page.waitForSelector('button.review-play.active');
  await page.waitForFunction(() => !document.querySelector('button.review-play.active'), null, { timeout: 30_000 });
  await page.click('button.analyze-game');
  await page.waitForSelector('.analysis-panel[data-analysis="done"]', { timeout: 60_000 });
  // Roadmap 65: how well each part of the game was played, and a step to the turn that decided it.
  check((await count('tr.review-phase[data-phase="opening"]')) === 1, 'review: the opening has an accuracy of its own');
  await page.click('button.review-key-back');
  await page.waitForSelector('.review-note[data-review="6"]');
  await shot('12a-review-keys.png');
  await page.click('button.retry-mistakes');
  await page.waitForSelector('[data-retry="find"]');
  await shot('12-retry.png');
  await page.click('button.retry-show');
  await page.waitForSelector('[data-retry="shown"]');
  await page.click('button.retry-exit');
  await page.waitForSelector('[data-retry]', { state: 'detached' });
  step('a game played through by itself, then a mistake of it to try again');

  // ---------- a lesson ----------
  await openPage(page, 'lessons');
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

  // ---------- help in the fog (roadmap 64): all of it from what the player sees ----------
  const load = async (name, variant) => {
    await openPage(page, 'saves');
    await page.locator('.save-item', { hasText: name }).locator('button.load-save').click();
    await page.waitForSelector(`.board[data-variant="${variant}"]`, { state: 'visible', timeout: 20_000 });
    await settled();
  };
  await load('Trong sương', 'fog');
  check((await count('.stage [data-square="d5"] .piece.black')) === 1, 'fog aids: the pawn on d5 is in sight');
  await page.keyboard.press('x');
  await page.waitForSelector('.board .aid-danger', { timeout: 10_000 });
  check(
    (await count('.board .aid-danger')) === 2 && (await count('.stage [data-square="e4"] .aid-danger')) === 1,
    `fog aids: the pawn in sight attacks c4 and e4, found ${await count('.board .aid-danger')} squares`,
  );
  check((await count('.aid-danger-note[data-aid-danger="2"]')) === 1, 'fog aids: the note counts the squares');
  await unfold(page, 'details.game-tools');
  check((await count('.game-tools .aid-danger-toggle[aria-pressed="true"]')) === 1, 'fog aids: the tool is on');
  await page.click('.stage [data-square="d5"]');
  await page.waitForSelector('.board .aid-reach', { timeout: 10_000 });
  check(
    (await count('.board .aid-reach')) === 2 && (await count('.stage [data-square="d4"] .aid-reach')) === 1,
    'fog aids: a press on the enemy pawn shows its step and its capture',
  );
  check((await count('.aid-reach-note[data-aid-reach="d5"]')) === 1, 'fog aids: the note names the pawn');
  await page.keyboard.press('Escape');
  await page.waitForSelector('.board .aid-reach', { state: 'detached' });
  check((await count('.modal-backdrop')) === 0, 'fog aids: Esc put the reach away and opened no menu');
  await page.click('.stage [data-square="e4"]');
  await page.hover('.stage [data-square="e5"]');
  await page.waitForSelector('.board .aid-gain', { timeout: 10_000 });
  check(
    (await count('.stage [data-square="e6"] .aid-gain')) === 1 &&
      (await count('.stage [data-square="d5"] .aid-loss')) === 1,
    'fog aids: the pawn on e5 would see e6 and lose sight of the pawn on d5',
  );
  await shot('15-fog-aids.png');
  await page.click('.stage [data-square="e5"]');
  await page.waitForSelector('.stage [data-square="d5"] .aid-ghost[data-ghost="pawn"]', { timeout: 20_000 });
  await settled();
  check((await count('.stage [data-square="d5"].fog')) === 1, 'fog aids: d5 is in the fog again');
  check(
    (await page.locator('[data-aid-news="vanished"]').textContent()).includes('d5'),
    'fog aids: the news tell of the pawn the fog took back',
  );
  check((await count('.board .aid-gain, .board .aid-loss')) === 0, 'fog aids: the preview went with the move');
  await page.waitForTimeout(800); // the fog comes down over d5
  await shot('16-fog-ghost.png');
  await page.keyboard.press('x');
  await page.waitForSelector('.aid-danger-note', { state: 'detached' });
  step('fog: squares under attack (X), the reach of an enemy piece, what a move would show, a ghost on d5');
  // Where taking the king wins, a move that leaves it to a piece in sight is asked about.
  await load('Hở Vua', 'open');
  await page.click('.stage [data-square="e1"]');
  await page.click('.stage [data-square="e2"]');
  await page.waitForSelector('.confirm-move[data-exposed]', { timeout: 10_000 });
  check(
    (await page.locator('.confirm-move .notice').textContent()).includes('g4'),
    'king exposed: the question names the bishop on g4',
  );
  check((await count('.stage [data-square="g4"] .highlight.mark-red')) === 1, 'king exposed: the bishop is marked');
  check((await count('.stage [data-square="e1"] .piece.white')) === 1, 'king exposed: nothing was played yet');
  await shot('17-king-exposed.png');
  await page.click('.confirm-move .confirm-no');
  await page.waitForSelector('.confirm-move', { state: 'detached' });
  await page.click('.stage [data-square="g1"]');
  await page.click('.stage [data-square="f3"]');
  await page.waitForSelector('.stage [data-square="f3"].last-mine', { timeout: 20_000 });
  await settled();
  step('a king about to step into the reach of a bishop in sight: asked first, a safe move goes at once');

  // ---------- roadmap 65: a word at a check, confetti at a win, what the bot says ----------
  const importGame = async (text, side) => {
    await openPage(page, 'saves');
    await page.click('.import-game');
    await page.fill('textarea[name="import-text"]', text);
    await page.click(`.import-dialog [data-side="${side}"]`);
    await page.click('button.import-start');
    await page.waitForFunction(() => !document.querySelector('.import-dialog'), null, { timeout: 30_000 });
  };
  await importGame('1. e4 d5 2. Bb5+ *', 'Black');
  await page.waitForSelector('.stage .check-banner[data-check="3"]', { state: 'attached', timeout: 30_000 });
  await page.waitForSelector('.stage .speech[data-speech="White"]');
  await shot('44-check.png');
  await importGame('1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6 *', 'White');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 6, null, {
    timeout: 30_000,
  });
  await press('h5');
  await press('f7');
  await page.waitForSelector('.end-dialog', { timeout: 20_000 });
  check((await count('.stage .confetti span')) > 0, 'a win: confetti falls over the board');
  check((await count('.stage .check-banner')) === 0, 'a win: mate is not announced as a check');
  // The first pieces start above the board: the picture is taken once they are on their way.
  await page.waitForTimeout(900);
  await shot('45-win.png');
  step('the check announced across the board, the bot saying so, and confetti for a mate');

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
