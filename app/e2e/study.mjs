// UI test of roadmap 47: the study room of xiangqi (openings, books, training, the quiz, records,
// guessing moves, a video), the games shipped with the app and the puzzles found in them (roadmap 61),
// endings by theme, puzzles of the middlegame, the mirror, moves written as in Vietnam, and Pikafish and
// Stockfish as bots of their own.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/study.mjs
import fs from 'node:fs';
import path from 'node:path';
import { hasPikafish } from '../../scripts/lib/pikafish.mjs';
import { hasStockfish } from '../../scripts/lib/stockfish.mjs';
import { launchApp, openPage, outDir, rerunUnderXvfb, openSettings, unfold } from './launch.mjs';

const TIMEOUT_MS = 300_000;
const shotsDir = path.join(outDir, 'study');

/** Two games as they are passed around: one in the letters of Vietnam with a variation and notes, one in
 * Chinese numbers and letters. */
const GAMES = `[Event "Giải thử"]
[White "Nguyễn Văn Đỏ"]
[Black "Trần Đen"]
[Date "2025.03.02"]
[Result "1-0"]

1. P2-5 M8.7 2. M2.3 X9-8 (2... P2-6 {Phản cung mã.}) 3. X1-2 M2.3 {Trận hình quen thuộc.} 4. B7.1 B7.1 1-0

[Event "全国赛"]
[White "红方"]
[Black "黑方"]
[Result "0-1"]

1. 炮二平五 马8进7 2. 马二进三 车9平8 0-1
`;

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function withApp(profile, env, limit, scenario) {
  fs.rmSync(path.join(outDir, profile), { recursive: true, force: true });
  const app = await launchApp(profile, env);
  let timer;
  try {
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${limit / 1000}s`)), limit);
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

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  await withApp('profile-study', {}, TIMEOUT_MS, scenario);
  // Without the engine: a folder with nothing in it, so that not even the copy of the repository is used.
  const empty = path.join(outDir, 'no-engine');
  fs.rmSync(empty, { recursive: true, force: true });
  const none = {
    FOG_CHESS_PIKAFISH_DIR: empty,
    FOG_CHESS_PIKAFISH: '',
    FOG_CHESS_STOCKFISH_DIR: path.join(empty, 'stockfish'),
    FOG_CHESS_STOCKFISH: '',
  };
  await withApp('profile-no-engine', none, 60_000, withoutEngine);
}

const step = (text) => console.log(`✓ ${text}`);

/** The window with what goes wrong in it, and helpers. */
async function open(app) {
  const page = await app.firstWindow();
  const errors = [];
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
  page.setDefaultTimeout(15_000);
  return {
    page,
    errors,
    count: (selector) => page.locator(selector).count(),
    text: (selector) => page.locator(selector).first().innerText(),
    shot: async (name) => {
      const file = path.join(shotsDir, name);
      await page.screenshot({ path: file });
      console.log(`  screenshot: ${path.relative(process.cwd(), file)}`);
      const wide = await page.evaluate(() =>
        [...document.querySelectorAll('body *')]
          .filter(
            (element) =>
              element.scrollWidth > element.clientWidth + 1 &&
              ['auto', 'scroll'].includes(getComputedStyle(element).overflowX) &&
              element.checkVisibility(),
          )
          .map((element) => element.className),
      );
      check(wide.length === 0, `${name}: nothing has to be scrolled sideways, found ${wide.join('; ')}`);
    },
  };
}

async function scenario(app) {
  const { page, errors, count, text, shot } = await open(app);
  const pikafish = hasPikafish();
  const stockfish = hasStockfish();
  const judge = pikafish ? 'pikafish' : undefined;
  /** Files the window saves come here, without a dialog. */
  const files = path.join(shotsDir, 'files');
  fs.mkdirSync(files, { recursive: true });
  await app.evaluate(({ session }, folder) => {
    session.defaultSession.on('will-download', (_event, item) => item.setSavePath(`${folder}/${item.getFilename()}`));
  }, files);
  const saved = async (name) => {
    const file = path.join(files, name);
    for (let tries = 0; tries < 100 && !(fs.existsSync(file) && fs.statSync(file).size > 0); tries += 1)
      await page.waitForTimeout(50);
    check(fs.existsSync(file), `the file "${name}" was saved, found ${fs.readdirSync(files).join(', ')}`);
    return fs.readFileSync(file);
  };
  const play = async (board, from, to) => {
    await page.click(`${board} [data-square="${from}"]`);
    await page.waitForSelector(`${board} [data-square="${from}"].selected`);
    await page.click(`${board} [data-square="${to}"]`);
  };
  const explorer = '.study-explorer';
  const depth = async () => Number(await page.locator(explorer).getAttribute('data-study-depth'));

  // ---------- openings with a name ----------
  await openPage(page, 'study');
  await page.waitForSelector('[data-study="openings"] [data-opening-card]');
  const cards = await count('[data-opening-card]');
  check(cards >= 25, `openings: all of them are shown, found ${cards}`);
  const card = page.locator('[data-opening-card]').first();
  const line = await card.locator('.study-line').innerText();
  check(/^[PMXTSBC]\d/.test(line), `openings: moves are written as in Vietnam, found "${line}"`);
  await card.locator('[data-opening-wing]').click();
  check((await card.locator('.study-line').innerText()) !== line, 'openings: the other wing has other moves');
  await card.locator('[data-opening-wing]').click();
  await shot('01-openings.png');
  await card.locator('[data-opening-show]').click();
  await page.waitForSelector(`${explorer} .board .piece`);
  const moves = Number(await page.locator('.study-tree').getAttribute('data-study-moves'));
  await page.keyboard.press('End');
  check((await depth()) === moves, 'explorer: End goes to the last move');
  await page.waitForSelector(`${explorer} [data-opening]`);
  step(`showed an opening of ${moves} moves by its name`);

  // ---------- a book: the engine, notes, marks ----------
  await page.click(`${explorer} [data-study-engine] input`);
  await page.waitForSelector('.engine-lines li:nth-child(5)', { timeout: 30_000 });
  const by = await page.locator('.engine-lines').getAttribute('data-engine-by');
  check(judge === undefined || by === judge, `explorer: Pikafish judges where it is installed, found ${by}`);
  await page.locator('.engine-move').nth(1).click();
  await page.waitForFunction(
    (before) => Number(document.querySelector('.study-tree')?.getAttribute('data-study-moves')) === before + 1,
    moves,
  );
  check((await depth()) === moves + 1, 'explorer: a move of the engine is played and kept');
  await page.click('[data-mark="!?"]');
  await page.fill('[name="study-note"]', 'Phi đao đáng nhớ');
  await page.waitForSelector('.engine-lines li:nth-child(5)', { timeout: 30_000 });
  // The line the engine shows goes into the book whole; its moves have no score yet.
  await page.locator('.engine-add').first().click();
  await page.waitForFunction(
    (before) => Number(document.querySelector('.study-tree')?.getAttribute('data-study-moves')) > before + 2,
    moves,
  );
  check((await depth()) === moves + 1, 'explorer: adding a line of the engine leaves the board where it was');
  await page.click('[data-score-line="start"]');
  await page.waitForSelector('[data-score-line]', { state: 'detached', timeout: 60_000 });
  check((await count(`${explorer} [data-chart="advantage"]`)) === 1, 'explorer: the scores of the line are drawn');
  await shot('02-book.png');
  await page.click('[data-study-keep]');
  await page.fill('[name="study-name"]', 'Sách của tôi');
  await page.click('[data-study-save="pgn"]');
  const pgn = (await saved('Sách của tôi.pgn')).toString('utf8');
  check(
    pgn.includes('{Phi đao đáng nhớ}') && pgn.includes('!?') && pgn.includes('[VariantId "xiangqi"]'),
    `export: the PGN has the note and the mark, found\n${pgn}`,
  );
  await page.click('.study-back');
  await page.click('[data-study-tab="books"]');
  await page.waitForSelector('[data-docs="1"]');
  await page.click('.doc-open');
  await page.waitForSelector(`${explorer} .board .piece`);
  check((await page.inputValue('[name="study-name"]')) === 'Sách của tôi', 'books: the name was kept');
  for (let ply = 0; ply <= moves; ply += 1) await page.keyboard.press('ArrowRight');
  await page.waitForFunction(() => document.querySelector('[name="study-note"]')?.value === 'Phi đao đáng nhớ');
  step('kept an opening as a book with a move of the engine, a note and a mark, and wrote it to a file');

  // ---------- training ----------
  await page.click('[data-study-train="White"]');
  const train = '.study-train';
  await page.waitForSelector(`${train} .board .square.movable`);
  // A move of the book is found by asking for it, any other leaves the book.
  await play(train, 'a1', 'a2');
  await page.waitForSelector(`${train}[data-train="left"]`);
  await page.click('[data-train-show]');
  await page.waitForSelector(`${train}[data-train="shown"]`);
  check(/P2-5|P8-5|P/.test(await text(`${train} .puzzle-story`)), 'training: the move of the book is shown');
  await shot('03-training.png');
  await page.click('.study-back');
  await page.click('.study-back');
  step('left the book in training and was told at once');

  // ---------- the opening quiz ----------
  await page.click('[data-study-tab="quiz"]');
  await page.waitForSelector('.study-quiz .board .square.movable');
  const own = await page.evaluate(() => {
    const board = document.querySelector('.study-quiz .board');
    const squares = [...board.querySelectorAll('.square.movable')].map((square) => square.dataset.square);
    return squares;
  });
  // Any piece that can go somewhere: the soldiers of the edge always can.
  const soldier = own.includes('a4') ? ['a4', 'a5'] : ['a7', 'a6'];
  await play('.study-quiz', soldier[0], soldier[1]);
  await page.waitForSelector('.study-quiz[data-quiz="judged"]', { timeout: 60_000 });
  const points = Number(await page.locator('.study-quiz').getAttribute('data-quiz-points'));
  check(points >= 0 && points <= 100, `quiz: the move got points, found ${points}`);
  check((await count('.study-quiz [data-quiz-opening]')) === 1, 'quiz: the points are kept by opening');
  await shot('04-quiz.png');
  await page.click('[data-quiz-next]');
  await page.waitForSelector('.study-quiz[data-quiz="asked"]');
  step(`answered a question of the opening quiz for ${points} points`);

  // ---------- records ----------
  await page.click('[data-study-tab="games"]');
  await page.click('[data-study-import]');
  await page.fill('[name="study-import"]', GAMES);
  await page.click('[data-study-import-run]');
  await page.waitForSelector('[data-docs="2"]');
  await page.fill('[name="study-search"]', 'nguyen do');
  await page.waitForSelector('[data-docs="1"]');
  await page.click('.doc-open');
  await page.waitForSelector(`${explorer} .board .piece`);
  check((await count('.study-tree .tree-variation')) === 1, 'records: the variation of the game is shown');
  check((await text('.study-tree')).includes('Phản cung mã.'), 'records: its note as well');
  await page.keyboard.press('End');
  check((await depth()) === 8, 'records: the game has its eight moves');
  await shot('05-record.png');
  step('imported two games, one of them in Chinese, and found one by the name of a player');

  // ---------- a video ----------
  await page.click('[data-study-video]');
  await page.waitForSelector('.video-film');
  await page.waitForSelector('.video-film', { state: 'detached', timeout: 60_000 });
  const said = await text('[data-study-notice]');
  const video = await saved('Nguyễn Văn Đỏ – Trần Đen.mp4').catch((error) => {
    throw new Error(`${error.message}; the app said "${said}"`);
  });
  check(video.subarray(4, 8).toString() === 'ftyp', 'video: the file is an MP4');
  check(video.includes('soun'), 'video: it has the sound of the moves');
  // The film is played by a page of its own, inside it: a frame of it can be looked at then.
  const cinema = path.join(shotsDir, 'video.html');
  fs.writeFileSync(
    cinema,
    `<!doctype html><video muted src="data:video/mp4;base64,${video.toString('base64')}"></video>`,
  );
  const played = await app.evaluate(async ({ BrowserWindow }, file) => {
    const window = new BrowserWindow({ show: false });
    try {
      await window.loadFile(file);
      return await window.webContents.executeJavaScript(`new Promise((resolve) => {
        const video = document.querySelector('video');
        const told = () => {
          const canvas = document.createElement('canvas');
          canvas.width = video.videoWidth;
          canvas.height = video.videoHeight;
          if (!video.error) canvas.getContext('2d').drawImage(video, 0, 0);
          resolve({ duration: video.duration, width: video.videoWidth, height: video.videoHeight, error: video.error?.message, frame: canvas.toDataURL('image/png') });
        };
        video.addEventListener('seeked', told);
        video.addEventListener('error', told);
        const last = () => { video.currentTime = video.duration - 0.5; };
        if (video.error) told();
        else if (video.readyState >= 2) last();
        else video.addEventListener('loadeddata', last);
      })`);
    } finally {
      window.destroy();
    }
  }, cinema);
  const { frame, ...film } = played;
  fs.writeFileSync(path.join(shotsDir, 'video-frame.png'), Buffer.from(frame.split(',')[1] ?? '', 'base64'));
  check(
    played.duration === 11 && played.width > 300 && !played.error,
    `video: it plays for eleven seconds, found ${JSON.stringify(film)}`,
  );
  step(`filmed the game: ${played.width}×${played.height}, ${(video.length / 1000).toFixed(0)} kB`);

  // ---------- guessing the moves ----------
  await page.click('[data-study-guess="White"]');
  const guess = '.study-guess';
  await page.waitForSelector(`${guess}[data-guess="asked"]`);
  await play(guess, 'h3', 'e3');
  await page.waitForSelector(`${guess}[data-guess="judged"]`);
  await page.click('[data-guess-next]');
  await page.waitForSelector(`${guess}[data-guess="asked"][data-guess-ply="2"]`);
  await play(guess, 'a4', 'a5');
  await page.waitForSelector(`${guess}[data-guess="judged"][data-guesses="2"]`, { timeout: 60_000 });
  await shot('06-guess.png');
  await page.click('.study-back');
  step('guessed one move of the game and missed another');

  // ---------- playing on against a bot ----------
  await page.keyboard.press('Home');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  check((await depth()) === 2, 'records: the arrow keys step through the game');
  await page.click('[data-study-play]');
  await page.waitForSelector('.stage .board .piece', { timeout: 30_000 });
  await page.waitForSelector('.status:not([data-waiting])', { timeout: 60_000 });
  await page.waitForFunction(
    () => document.querySelectorAll('.stage ~ * .move-list .move[data-turn], .move-list .move[data-turn]').length >= 2,
  );
  check(
    (await text('.move-list .move[data-turn="1"]')).startsWith('P2-5'),
    'game: the moves are written as in Vietnam',
  );
  await unfold(page, 'details.game-tools');
  await page.click('button.keep-game');
  await page.waitForFunction(() => document.querySelector('.notice')?.textContent?.includes('kỳ phổ'));
  await shot('07-play-on.png');
  await openPage(page, 'study');
  await page.click('[data-study-tab="games"]');
  await page.waitForSelector('[data-docs="3"]');
  step('played on from the game against a bot and kept that game as well');

  // ---------- the games shipped with the app ----------
  const shelved = () => page.locator('.doc-list').getAttribute('data-docs').then(Number);
  const shelfOf = (least, most) =>
    page.waitForFunction(
      ([from, to]) => {
        const games = Number(document.querySelector('.doc-list')?.getAttribute('data-docs'));
        return games >= from && games <= to;
      },
      [least, most],
      { timeout: 60_000 },
    );
  let began = Date.now();
  await page.click('[data-study-tab="shelf"]');
  await shelfOf(30_000, 1_000_000);
  const listed = Date.now() - began;
  const shipped = await shelved();
  check((await count('.doc-list > li')) === 60, 'shelf: the list shows its first rows only');
  check((await count('[data-doc-remove]')) === 0, 'shelf: what comes with the app cannot be deleted');
  await page.click('.library > summary');
  check(
    (await count('.library-table [data-library-row*="|"]')) === 10,
    'shelf: the pairs that met most often are told',
  );
  began = Date.now();
  await page.fill('[name="library-player"]', 'ho vinh hoa');
  await shelfOf(300, 5000);
  const filtered = Date.now() - began;
  const hero = await shelved();
  check(
    Number(await page.locator('.library-scores').getAttribute('data-library-games')) === hero,
    'shelf: the score is that of the games found',
  );
  await page.fill('[name="library-event"]', 'dong doi toan quoc');
  await page.selectOption('[name="library-result"]', '1-0');
  await shelfOf(1, hero - 1);
  check((await page.locator('.library').getAttribute('data-library-filters')) === '3', 'shelf: three filters are on');
  await shot('07b-shelf.png');
  const title = await text('.doc-open strong');
  check(title.includes('Hồ Vinh Hoa'), `shelf: the games of Hồ Vinh Hoa are found, the first is "${title}"`);
  await page.click('.doc-open');
  await page.waitForSelector(`${explorer} .board .piece`);
  await page.keyboard.press('End');
  check((await depth()) >= 20, 'shelf: the game can be played through');
  await page.click('[data-study-keep]');
  await page.click('.study-back');
  await shelfOf(1, hero - 1);
  await page.click('[data-study-tab="games"]');
  await page.waitForSelector('[data-docs="4"]');
  check(
    (await page.locator('.doc-open strong', { hasText: title }).count()) === 1,
    'shelf: the game kept is now one of the own games',
  );
  step(
    `listed the ${shipped} games that come with the app in ${listed} ms, found ${hero} of one master in ${filtered} ms and kept one`,
  );

  // The chess games (roadmap 66) tell the rating of their players, the xiangqi games do not.
  check((await count('[name="library-elo"]')) === 0, 'shelf: games without ratings are not asked for one');
  await page.click('[data-study-kind="standard"]');
  await page.click('[data-study-tab="shelf"]');
  await shelfOf(30_000, 1_000_000);
  const masters = await shelved();
  await unfold(page, 'details.library');
  await page.fill('[name="library-player"]', 'carlsen');
  await shelfOf(100, masters - 1);
  const champion = await shelved();
  await page.fill('[name="library-elo"]', '2780');
  await shelfOf(1, champion - 1);
  await shot('07c-shelf-chess.png');
  const pairing = await text('.doc-open strong');
  check(pairing.includes('Carlsen'), `shelf: the games of Carlsen are found, the first is "${pairing}"`);
  await page.click('.doc-open');
  await page.waitForSelector(`${explorer} .board .piece`);
  await page.keyboard.press('End');
  check((await depth()) >= 18, 'shelf: the chess game can be played through');
  await page.click('.study-back');
  await shelfOf(1, champion - 1);
  step(
    `listed ${masters} chess games, ${champion} of Carlsen, ${await shelved()} of them against players rated 2780 or more`,
  );
  await page.click('[data-study-kind="xiangqi"]');

  // ---------- endings by theme ----------
  await openPage(page, 'practice');
  await page.waitForSelector('[data-endgames="288"]');
  await page.click('[data-endgame-theme="chariot"]');
  await page.waitForFunction(() => document.querySelectorAll('.endgame-card').length === 24);
  await shot('08-endings.png');
  await page.click('[data-endgame-next]');
  await page.waitForSelector('.stage .board .piece', { timeout: 30_000 });
  await page.waitForSelector('.status:not([data-waiting])', { timeout: 60_000 });
  check((await count('.stage .board .piece')) < 20, 'endings: the board shows the ending');
  if (pikafish) check((await page.locator('.stage').innerText()).includes('pikafish'), 'endings: Pikafish defends it');
  step('began the ending that suits the player');

  // ---------- puzzles of the middlegame ----------
  await openPage(page, 'puzzles');
  await page.waitForSelector('[data-puzzle]');
  await page.selectOption('[name="puzzle-variant"]', 'xiangqi');
  await page.selectOption('[name="puzzle-kind"]', 'gain');
  await page.waitForFunction(() => document.querySelector('.puzzle-story')?.textContent?.includes('ưu thế'));
  await shot('09-puzzle.png');
  step('was asked for a move that wins an advantage');
  await page.selectOption('[name="puzzle-kind"]', 'mate');
  await page.selectOption('[name="puzzle-theme"]', 'master');
  await page.waitForSelector('[data-puzzle-source]');
  const source = await text('[data-puzzle-source]');
  check(source.includes(' – '), `puzzles: a position of a real game names the players, found "${source}"`);
  await shot('09b-master.png');
  step(`was asked to end a game of masters: ${source}`);

  // ---------- the mirror and the notation ----------
  const corner = () =>
    page.evaluate(() => {
      const board = document.querySelector('.stage .board') ?? document.querySelector('.board');
      const [a, i] = ['a1', 'i1'].map(
        (name) => board.querySelector(`[data-square="${name}"]`).getBoundingClientRect().left,
      );
      return a < i;
    });
  /** What is written along the two edges of the studied board, from left to right. */
  const edges = () =>
    page.evaluate((selector) => {
      const read = (labels) =>
        [...document.querySelectorAll(`${selector} .board ${labels}`)]
          .filter((label) => label.getClientRects().length > 0)
          .map((label) => label.textContent)
          .join('');
      return { near: read('.coord.count:not(.far)'), far: read('.coord.count.far'), letters: read('.coord.file') };
    }, explorer);
  await openSettings(page, 'more');
  await page.waitForSelector('[data-pikafish]');
  check(
    (await page.locator('[data-pikafish]').getAttribute('data-pikafish')) === (pikafish ? 'ready' : 'absent'),
    'settings: whether Pikafish is there',
  );
  check(
    (await page.locator('[data-stockfish]').getAttribute('data-stockfish')) === (stockfish ? 'ready' : 'absent'),
    'settings: whether Stockfish is there',
  );
  await page.click('[data-settings-section="board"]');
  await page.click('[data-setting="mirror"] input');
  await openPage(page, 'study');
  await page.locator('[data-opening-show]').first().click();
  await page.waitForSelector(`${explorer} .board .piece`);
  check(!(await corner()), 'mirror: the a-file is on the right');
  const counted = await edges();
  check(
    counted.near === '123456789' && counted.far === '987654321' && counted.letters === '',
    `mirror: each file keeps its number from the right hand of its player, found ${JSON.stringify(counted)}`,
  );
  await shot('10-mirror.png');
  await openSettings(page, 'board');
  await page.click('[data-setting="mirror"] input');
  await page.click('[data-setting="traditional"] input');
  await openPage(page, 'study');
  const plain = await page.locator('[data-opening-card] .study-line').first().innerText();
  check(
    /[a-i]\d/.test(plain) && plain !== line,
    `notation: the names of the squares are used instead, found "${plain}"`,
  );
  await page.locator('[data-opening-show]').first().click();
  await page.waitForSelector(`${explorer} .board .piece`);
  const lettered = await edges();
  check(
    lettered.near === '' && lettered.far === '' && lettered.letters === 'abcdefghi',
    `notation: the files have their letters again, found ${JSON.stringify(lettered)}`,
  );
  await openSettings(page, 'board');
  await page.click('[data-setting="traditional"] input');
  step('mirrored the board and changed how moves are written');

  // ---------- Pikafish as a bot ----------
  if (pikafish) {
    await openPage(page, 'play');
    await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
    await page.click('[data-game="xiangqi"]');
    await page.waitForSelector('[data-setup-step="level"]');
    await page.selectOption('select[name="bot"]', 'pikafish');
    check((await count('option[value="fsf"]')) >= 1, 'bots: Fairy-Stockfish is still offered');
    await page.click('button[data-level="1"]');
    await shot('11-bot.png');
    await page.click('button.start-game');
    await page.waitForSelector('.setup.wizard', { state: 'detached', timeout: 30_000 });
    await play('.stage', 'h3', 'e3');
    await page.waitForFunction(() => document.querySelectorAll('.move-list .move[data-turn]').length === 2, undefined, {
      timeout: 30_000,
    });
    step('played a move against Pikafish');
  } else {
    console.log('  Pikafish is not here ("npm run setup:pikafish"): the bot was not tried');
  }

  // ---------- Stockfish as a bot ----------
  if (stockfish) {
    await openPage(page, 'play');
    if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
    await page.click('[data-game="chess"]');
    await page.waitForSelector('[data-setup-step="level"]');
    check(
      (await count('select[name="bot"] option[value="stockfish"]:not([disabled])')) === 1,
      'bots: Stockfish plays chess as the menu sets it up',
    );
    check((await count('.stockfish.offer')) === 0, 'Stockfish: nothing is offered once it is here');
    await page.selectOption('select[name="bot"]', 'stockfish');
    check((await count('option[value="fsf"]')) >= 1, 'bots: Fairy-Stockfish is still offered');
    await page.click('button[data-level="1"]');
    await shot('11b-stockfish.png');
    await page.click('button.start-game');
    await page.waitForSelector('.setup.wizard', { state: 'detached', timeout: 30_000 });
    await play('.stage', 'e2', 'e4');
    await page.waitForFunction(() => document.querySelectorAll('.move-list .move[data-turn]').length === 2, undefined, {
      timeout: 30_000,
    });
    step('played a move against Stockfish');
    // It is no bot of another game.
    await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
    await page.click('[data-game="xiangqi"]');
    await page.waitForSelector('[data-setup-step="level"]');
    check(
      (await count('select[name="bot"] option[value="stockfish"]:not([disabled])')) === 0,
      'bots: Stockfish does not play xiangqi',
    );
  } else {
    console.log('  Stockfish is not here ("npm run setup:stockfish"): the bot was not tried');
  }

  check(errors.length === 0, `no errors in the console, found:\n${errors.join('\n')}`);
}

/** The same app without the engine: it says where it comes from, and the bot is not offered. */
async function withoutEngine(app) {
  const { page, errors, count, text, shot } = await open(app);
  await openSettings(page, 'more');
  await page.waitForSelector('[data-pikafish="absent"]');
  check(/GPL/.test(await text('.pikafish-licence')), 'Pikafish: its licence is told before it is downloaded');
  await openPage(page, 'play');
  await page.click('[data-game="xiangqi"]');
  await page.waitForSelector('[data-setup-step="level"]');
  check((await count('select[name="bot"] option[value="pikafish"]')) === 0, 'Pikafish: it is no bot yet');
  await page.waitForSelector('.pikafish.offer [data-pikafish-install]');
  await shot('12-offer.png');
  step('without Pikafish the app offers to get it');

  // Stockfish likewise, for chess: where it is from, how much there is to get, under which licence.
  await openSettings(page, 'more');
  await page.waitForSelector('[data-stockfish="absent"]');
  check(/GPL/.test(await text('.stockfish-licence')), 'Stockfish: its licence is told before it is downloaded');
  check(/8\d MB/.test(await text('.engine-card.stockfish')), 'Stockfish: the card says how much there is to download');
  check((await count('[data-stockfish-install]')) === 1, 'Stockfish: there is a button to get it');
  await openPage(page, 'play');
  if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
  await page.click('button[data-step="game"]');
  await page.click('[data-game="chess"]');
  await page.waitForSelector('[data-setup-step="level"]');
  check((await count('select[name="bot"] option[value="stockfish"]')) === 0, 'Stockfish: it is no bot yet');
  await page.waitForSelector('.stockfish.offer [data-stockfish-install]');
  check((await count('.pikafish.offer')) === 0, 'chess: Pikafish is not offered for it');
  await shot('13-offer-stockfish.png');
  check(errors.length === 0, `no errors in the console, found:\n${errors.join('\n')}`);
  step('without Stockfish the app offers to get it, for chess');
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('UI test of the study room passed.'),
    (error) => {
      console.error(`✗ ${error.message}`);
      process.exitCode = 1;
    },
  );
}
