// UI test of roadmap 49: the study room for chess, books gone over day by day, why a move is wrong,
// files of other xiangqi programs, the filters of the records, a book from a position, the long run of
// endings, moves before the game, help for a whole game, and how pieces and blindfold chess look.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/learn.mjs
import fs from 'node:fs';
import path from 'node:path';
import { launchApp, openPage, outDir, rerunUnderXvfb, openSettings, unfold } from './launch.mjs';

const TIMEOUT_MS = 240_000;
const shotsDir = path.join(outDir, 'learn');

const GAMES = `[Event "Giải thử"]
[Red "Nguyễn Văn Đỏ"]
[Black "Trần Đen"]
[Date "2025.03.02"]
[Result "1-0"]

1. P2-5 M8.7 2. M2.3 X9-8 1-0

[Event "Giải thử"]
[Red "Trần Đen"]
[Black "Nguyễn Văn Đỏ"]
[Date "2021.03.02"]
[Result "1-0"]

1. P2-5 M8.7 2. M2.3 M2.3 1-0
`;

/** A game as XQStudio writes it: the cannon to the centre, the horse, the horse, the chariot. */
function xqfFile() {
  const start =
    'a1 b1 c1 d1 e1 f1 g1 h1 i1 b3 h3 a4 c4 e4 g4 i4 a10 b10 c10 d10 e10 f10 g10 h10 i10 b8 h8 a7 c7 e7 g7 i7'.split(
      ' ',
    );
  const point = (square) => (square.charCodeAt(0) - 97) * 10 + Number(square.slice(1)) - 1;
  const head = Buffer.alloc(0x400);
  head.write('XQ\n', 0, 'latin1');
  start.forEach((square, index) => head.writeUInt8(point(square), 0x10 + index));
  head.writeUInt8(1, 0x33);
  const field = (at, text) => {
    head.writeUInt8(text.length, at);
    head.write(text, at + 1, 'latin1');
  };
  field(0x50, 'From a file');
  field(0x130, 'Red Player');
  const moves = ['a1 a1', 'h3 e3', 'h10 g8', 'h1 g3', 'i10 h10'].map((move) => move.split(' '));
  const body = moves.map(([from, to], index) =>
    Buffer.from([point(from) + 0x18, point(to) + 0x20, index < moves.length - 1 ? 0xf0 : 0, 0, 0, 0, 0, 0]),
  );
  return Buffer.concat([head, ...body]);
}

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  fs.rmSync(path.join(outDir, 'profile-learn'), { recursive: true, force: true });
  const app = await launchApp('profile-learn');
  let timer;
  try {
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
    });
    await Promise.race([scenario(app.electron), timeout]);
  } catch (error) {
    const page = app.electron.windows()[0];
    await page?.screenshot({ path: path.join(shotsDir, 'failed.png'), timeout: 5_000 }).catch(() => {});
    throw error;
  } finally {
    clearTimeout(timer);
    await app.close();
  }
}

async function scenario(app) {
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
  const settled = () => page.waitForSelector('.status:not([data-waiting])', { timeout: 60_000 });
  const stands = (square) => count(`.stage [data-square="${square}"] .piece`);
  const play = async (board, from, to) => {
    await page.click(`${board} [data-square="${from}"]`);
    await page.waitForSelector(`${board} [data-square="${from}"].selected`);
    await page.click(`${board} [data-square="${to}"]`);
  };
  const explorer = '.study-explorer';
  await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
  page.setDefaultTimeout(15_000);

  // ---------- the openings of chess ----------
  await openPage(page, 'study');
  await page.click('[data-study-kind="standard"]');
  await page.waitForFunction(() => document.querySelectorAll('[data-opening-card]').length >= 120);
  await page.fill('[name="opening-search"]', 'phong thu sicilia');
  await page.waitForFunction(() => {
    const found = document.querySelectorAll('[data-opening-card]').length;
    return found >= 1 && found < 40;
  });
  await shot('01-chess-openings.png');
  await page.locator('[data-opening-show]').first().click();
  await page.waitForSelector(`${explorer} .board .piece`);
  check((await count(`${explorer} .board .square`)) === 64, 'chess: the board of the study room has 64 squares');
  await page.click('[data-study-keep]');
  const name = await page.inputValue('[name="study-name"]');
  step(`found an opening of chess by its name and kept it: ${name}`);

  // ---------- a wrong answer comes again the same day ----------
  await page.click('[data-study-train="White"]');
  const train = '.study-train';
  await page.waitForSelector(`${train} .board .square.movable`);
  await play(train, 'a2', 'a3');
  await page.waitForSelector(`${train}[data-train="left"]`);
  await page.click('.study-back');
  await page.click('.study-back');
  await page.click('[data-study-tab="books"]');
  await page.click('[data-book-review]');
  const review = '.study-review';
  await page.waitForSelector(`${review}[data-review="asked"] .board .square.movable`);
  await play(review, 'a2', 'a3');
  await page.waitForSelector(`${review}[data-review="wrong"]`);
  await page.click('[data-why-button]');
  await page.waitForSelector('[data-why="told"]', { timeout: 60_000 });
  const why = await text('[data-why="told"]');
  await shot('02-review.png');
  await page.click('[data-review-next]');
  await page.waitForSelector(`${review}[data-review="asked"]`);
  await page.click('.study-back');
  await page.waitForSelector('[data-docs="1"]');
  step(`went over the book and was told what is wrong: "${why}"`);

  // ---------- a book from a position ----------
  await page.click('[data-book-position]');
  await page.waitForSelector('.position-editor');
  await page.fill('[name="study-fen"]', 'nonsense');
  await page.click('[data-study-fen]');
  await page.waitForSelector('.study-position .error');
  await page.fill('[name="study-fen"]', '4k3/8/8/8/8/8/8/4K2R w K - 0 1');
  await page.click('[data-study-fen]');
  await page.waitForSelector('.position-editor[data-position-pieces="3"]');
  await shot('03-position.png');
  await page.click('[data-study-position-start]');
  await page.waitForSelector(`${explorer} .board .piece`);
  check((await count(`${explorer} .board .piece`)) === 3, 'position: the book starts from it');
  await play(explorer, 'e1', 'g1');
  await page.waitForSelector(`${explorer}[data-study-depth="1"]`);
  check((await text('.study-tree')).includes('O-O'), 'position: king and rook at home may castle');
  await page.click('.study-back');
  step('wrote a book from a position given as a FEN');

  // ---------- files of other programs, and the filters ----------
  await page.click('[data-study-kind="xiangqi"]');
  await page.click('[data-study-tab="games"]');
  await page.click('[data-study-import]');
  await page.setInputFiles('[name="study-file"]', {
    name: 'game.xqf',
    mimeType: 'application/octet-stream',
    buffer: xqfFile(),
  });
  await page.waitForSelector('[data-docs="1"]');
  check((await text('.doc-open')).includes('From a file'), 'files: the game of the XQF file has its name');
  await page.click('[data-study-import]');
  await page.fill('[name="study-import"]', GAMES);
  await page.click('[data-study-import-run]');
  await page.waitForSelector('[data-docs="3"]');
  await page.click('details.library summary');
  await page.fill('[name="library-player"]', 'Nguyễn Văn Đỏ');
  await page.waitForSelector('[data-docs="2"]');
  await page.waitForSelector('[data-library-games="2"]');
  await shot('04-library.png');
  await page.selectOption('[name="library-side"]', 'White');
  await page.waitForSelector('[data-docs="1"]');
  await page.click('[data-library-clear]');
  await page.waitForSelector('[data-docs="3"]');
  step('read a game out of an XQF file and looked at the games of one player');

  // ---------- the long run of endings ----------
  await openPage(page, 'practice');
  await page.waitForSelector('[data-endgame-run="none"]');
  await page.click('[data-run-next]');
  await page.waitForSelector('.stage .board .piece', { timeout: 30_000 });
  await settled();
  await page.click('button.hint-move');
  await page.waitForSelector('.hint-note', { timeout: 60_000 });
  await openPage(page, 'practice');
  await page.waitForSelector('[data-endgame-run="9"]');
  await page.locator('.endgame-run').scrollIntoViewIfNeeded();
  await shot('05-long-run.png');
  step('began the long run of endings; a hint cost one of the strength');

  // ---------- moves before the game ----------
  const openLevel = async (game) => {
    await openPage(page, 'play');
    if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
    await page.click(`[data-game="${game}"]`);
    await page.waitForSelector('[data-setup-step="level"]');
  };
  await openLevel('xiangqi');
  await page.selectOption('select[name="bot"]', 'random');
  await page.click('.setup button[data-color="White"]');
  check(
    (await text('.setup button[data-color="White"]')).includes('Đỏ'),
    'xiangqi: the side that begins is called red',
  );
  await unfold(page, 'details.advanced:not(.seat-bots)');
  await page.selectOption('select[name="handicap"]', 'tempo*2');
  await page.click('[data-handicap-by="them"]');
  await page.click('button.start-game');
  const tempo = '.tempo-dialog';
  await page.waitForSelector(`${tempo}[data-tempo-left="2"] .board .square.movable`);
  check(await page.locator('button.tempo-start').isDisabled(), 'moves before the game: not before they are made');
  // The cannon could take the horse behind the river, but not yet.
  await page.click(`${tempo} [data-square="h3"]`);
  await page.waitForSelector(`${tempo} [data-square="h3"].selected`);
  check(
    (await count(`${tempo} [data-square="h10"].capture`)) === 0 &&
      (await count(`${tempo} [data-square="h6"].target`)) === 0,
    'moves before the game: nothing beyond the river',
  );
  await page.click(`${tempo} [data-square="e3"]`);
  await page.waitForSelector(`${tempo}[data-tempo-left="1"]`);
  await page.click('button.tempo-back');
  await page.waitForSelector(`${tempo}[data-tempo-left="2"]`);
  await play(tempo, 'h3', 'e3');
  await page.waitForSelector(`${tempo}[data-tempo-left="1"] .board .square.movable`);
  await play(tempo, 'h1', 'g3');
  await page.waitForSelector(`${tempo}[data-tempo-left="0"]`);
  await shot('06-tempo.png');
  await page.click('button.tempo-start');
  await page.waitForSelector(tempo, { state: 'detached', timeout: 30_000 });
  await page.waitForSelector('.stage .board');
  await settled();
  check(
    (await stands('e3')) === 1 && (await stands('g3')) === 1 && (await stands('h3')) === 0,
    'moves before the game: both stand',
  );
  check(
    (await count('.move-list .move')) === 0 && (await count('.stage .square.movable')) > 0,
    'moves before the game: then red begins',
  );
  step('red made two moves before the game against a bot');

  // ---------- help for a whole game ----------
  await unfold(page, 'details.game-tools');
  await page.click('[data-help="hints"]');
  await page.waitForSelector('.hint-note', { timeout: 60_000 });
  await page.click('[data-help="plays"]');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length >= 4, undefined, {
    timeout: 60_000,
  });
  await page.click('[data-help="none"]');
  await settled();
  await shot('07-help.png');
  step('the computer played some moves for the player');

  // ---------- how the pieces look ----------
  await openSettings(page, 'sound');
  await page.click('[data-setting="music"] [data-choice="strings"]');
  await page.waitForSelector('[data-setting="musicVolume"]');
  await page.click('[data-settings-section="play"]');
  await page.click('[data-setting="blindLevel"] [data-choice="kinds"]');
  await page.click('[data-settings-section="board"]');
  await page.locator('[data-setting="pieceSize"] input').fill('80');
  await page.click('[data-setting="letterWeight"] [data-choice="heavy"]');
  await page.click('[data-setting="hintColour"] [data-choice="blue"]');
  await shot('08-settings.png');
  await openPage(page, 'play');
  await page.waitForSelector('.app[data-letters="heavy"][data-hint-colour="blue"] .stage .board .piece');
  await shot('09-small-pieces.png');
  const wide = () =>
    page.evaluate(
      () =>
        document.querySelector('.stage .board .square .piece').getBoundingClientRect().width /
        document.querySelector('.stage .board .square').getBoundingClientRect().width,
    );
  const small = await wide();
  check(small > 0.5 && small < 0.75, `settings: the pieces are drawn smaller, found ${small}`);
  // The easiest blindfold: which piece it is cannot be seen, whose it is can.
  await page
    .locator('.stage .board')
    .focus()
    .catch(() => {});
  await page.keyboard.press('b');
  await page.waitForSelector('.app[data-blindfold="kinds"]');
  const seen = await page.evaluate(() => {
    const [mine, theirs] = ['white', 'black'].map((side) =>
      document.querySelector(`.stage .board .square .piece.${side}`),
    );
    const told = (piece) =>
      [
        getComputedStyle(piece).color,
        piece.firstElementChild ? getComputedStyle(piece.firstElementChild).visibility : 'hidden',
      ].join(' ');
    return {
      mine: told(mine),
      theirs: told(theirs),
      backs: [mine, theirs].map((piece) => getComputedStyle(piece).backgroundImage),
    };
  });
  check(
    seen.mine === 'rgba(0, 0, 0, 0) hidden' && seen.theirs === seen.mine,
    `blindfold: no letters, found ${JSON.stringify(seen)}`,
  );
  check(seen.backs[0] !== seen.backs[1], 'blindfold: the sides can be told apart');
  await shot('10-blindfold-kinds.png');
  await openSettings(page, 'play');
  await page.click('[data-setting="blindLevel"] [data-choice="sides"]');
  await page.click('[data-settings-section="sound"]');
  await page.click('[data-setting="music"] [data-choice="none"]');
  await openPage(page, 'play');
  await page.waitForSelector('.app[data-blindfold="sides"]');
  const backs = await page.evaluate(() =>
    ['white', 'black'].map(
      (side) => getComputedStyle(document.querySelector(`.stage .board .square .piece.${side}`)).backgroundImage,
    ),
  );
  check(backs[0] === backs[1], 'blindfold: the harder level shows no side');
  await shot('11-blindfold-sides.png');
  step('changed the size and the letters of the pieces, and tried two kinds of blindfold chess');

  // ---------- roadmap 65: the last move, the wheel, focus mode, the list of keys ----------
  await page.keyboard.press('b');
  await page.waitForSelector('.app:not([data-blindfold])');
  check((await count('.stage .square.last-mine')) > 0, 'last move: its squares are coloured to begin with');
  await openSettings(page, 'board');
  await page.click('[data-setting="showLastMove"] input');
  await page.click('[data-setting="flightSpeed"] [data-choice="slow"]');
  await page.waitForSelector('[data-setting="flightSpeed"] [data-choice="slow"].active');
  await shot('12-board-settings.png');
  await openPage(page, 'play');
  await page.waitForSelector('.stage .board .piece');
  check(
    (await count('.stage .square:is(.last-mine, .last-opponent, .check)')) === 0,
    'last move: no square is coloured once that is switched off',
  );
  const played = await count('.move-list .move');
  await page.locator('.stage .board-frame').hover();
  await page.mouse.wheel(0, -100);
  await page.waitForSelector(`.review-note[data-review="${played - 1}"]`);
  await page.mouse.wheel(0, 100);
  await page.waitForFunction(() => !document.querySelector('.review-note'));
  step('switched the colours of the last move off, and went back a move and on with the mouse wheel');

  await page.keyboard.press('z');
  await page.waitForSelector('.app[data-focus]');
  check(
    !(await page.locator('.rail').isVisible()) && !(await page.locator('.move-list').isVisible()),
    'focus mode: neither the rail nor the move list',
  );
  check(
    (await page.locator('.stage .player-bar').first().isVisible()) && (await count('.stage .board .piece')) > 0,
    'focus mode: the board and the players stay',
  );
  await shot('13-focus.png');
  await page.keyboard.press('Escape');
  await page.waitForSelector('.app:not([data-focus])');
  check((await count('.modal-backdrop')) === 0, 'focus mode: Esc leaves it without opening the menu');
  await page.keyboard.press('?');
  await page.waitForSelector('.shortcuts-dialog kbd');
  await shot('14-keys.png');
  await page.keyboard.press('z');
  check((await count('.app[data-focus]')) === 0, 'list of keys: no key goes through to the game under it');
  await page.keyboard.press('Escape');
  await page.waitForSelector('.shortcuts-dialog', { state: 'detached' });
  check((await count('.modal-backdrop')) === 0, 'list of keys: Esc closes it and nothing else opens');
  step('hid everything but the board with Z, and opened the list of keys with ?');

  check(errors.length === 0, `no errors in the console, found:\n${errors.join('\n')}`);
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('UI test of learning passed.'),
    (error) => {
      console.error(`✗ ${error.message}`);
      process.exitCode = 1;
    },
  );
}
