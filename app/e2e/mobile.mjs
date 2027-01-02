// The apps for phones without a phone (roadmap 59): their page in a window of this computer with the
// screen and the fingers of one (phone/launch.mjs). Every page is looked at on four screens for anything
// that sticks out, and so are a puzzle and a trial of a run of the adventure; a game is played by touch
// and the back button pressed; the account outlives the app; a phone and a computer meet in a room. The app itself runs on Android in android.mjs.
// Needs "vite build" output in app/out/mobile, "electron-vite build" output in app/out and a debug
// chess-host; "npm run e2e" does all three.
// Usage: node app/e2e/mobile.mjs
import fs from 'node:fs';
import path from 'node:path';
import { startBroker } from './broker.mjs';
import { launchApp, openPage, outDir, rerunUnderXvfb } from './launch.mjs';
import { SCREENS, launchPhone } from './phone/launch.mjs';
import { writeWay } from './quest-way.mjs';

const TIMEOUT_MS = 150_000;
const shotsDir = path.join(outDir, 'mobile');
const PAGES = [
  ...['home', 'games', 'play', 'online', 'ladder', 'saves', 'quest', 'learn', 'lessons', 'puzzles', 'practice'],
  ...['study', 'library', 'guide', 'stats', 'settings'],
];
/** What lasts between the runs of the adventure, each on a tab of its page (roadmap 60, 67). */
const QUEST_TABS = ['perks', 'missions', 'history', 'collection'];
/** The boards that are hard to fit: tall, for four, two side by side, with full hands, of three parts. */
const GAMES = ['xiangqi', 'four-players', 'bughouse', 'shogi', 'kingdoms'];

function check(condition, message) {
  if (!condition) throw new Error(message);
}

const step = (text) => console.log(`✓ ${text}`);

/** Opens a phone with its own profile and hands it to `scenario` with what every part needs. */
async function onPhone(name, options, scenario) {
  const phone = await launchPhone(name, options);
  const { page } = phone;
  const errors = [];
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(String(error)));
  const shot = (file) => phone.picture(path.join(shotsDir, `${file}.png`));
  try {
    await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
    const result = await scenario({ ...phone, shot, count: (selector) => page.locator(selector).count() });
    check(errors.length === 0, `${name}: errors in the console: ${errors.join(' | ')}`);
    return result;
  } catch (error) {
    await shot(`failed-${name}`).catch(() => {});
    throw error;
  } finally {
    await phone.close();
  }
}

/** What reaches over the edges of the screen and is not inside of something that scrolls or cuts it off. */
const sticksOut = (page) =>
  page.evaluate(() => {
    const cut = (element) => {
      for (let up = element.parentElement; up && !up.matches('.app, .page, .panel'); up = up.parentElement) {
        if (getComputedStyle(up).overflowX !== 'visible' && up.getBoundingClientRect().right <= innerWidth + 1)
          return true;
      }
      return false;
    };
    return [...document.querySelectorAll('#root *')]
      .filter((element) => {
        const box = element.getBoundingClientRect();
        return box.width > 0 && box.height > 0 && (box.right > innerWidth + 1 || box.left < -1) && !cut(element);
      })
      .slice(0, 5)
      .map((element) => `${element.tagName.toLowerCase()}.${element.getAttribute('class')}`);
  });

/** Starts the kind of chess `game` as it comes, against the bot given. */
async function startGame({ page, tap, count }, game, bot) {
  await openPage(page, 'play', tap);
  if ((await count('[data-tab="setup"]')) > 0) await tap('[data-tab="setup"]');
  await tap('button[data-step="game"]');
  await tap(`[data-game="${game}"]`);
  await page.waitForSelector('[data-setup-step="level"]');
  if (bot) await page.selectOption('select[name="bot"]', bot);
  await tap('button.start-game');
  await page.waitForSelector('.stage .board');
  await page.waitForSelector('.setup.wizard', { state: 'detached' });
}

// ---------- every page on every screen ----------

async function screens() {
  await onPhone('mobile-screens', { screen: SCREENS.small }, async (phone) => {
    const { page, tap, show, shot } = phone;
    const looked = async (name) => {
      const out = await sticksOut(page);
      check(out.length === 0, `${name}: sticks out of the screen: ${out.join(', ')}`);
      await shot(name);
    };
    for (const [screen, size] of Object.entries(SCREENS)) {
      await show(size);
      for (const id of PAGES) {
        await openPage(page, id, tap);
        await page.waitForSelector(`.page[data-page="${id}"]`);
        await looked(`${screen}-${id}`);
      }
      await tap('[data-nav="quest"]');
      for (const tab of QUEST_TABS) {
        await tap(`[data-quest-tab="${tab}"]`);
        await looked(`${screen}-quest-${tab}`);
      }
    }
    // A run of a league: the widest thing the adventure draws, its table.
    await show(SCREENS.small);
    await tap('[data-quest-tab="modes"]');
    await tap('[data-quest-mode="league"]');
    await tap('.quest-begin');
    await page.waitForSelector('.quest-league-table');
    await looked('small-quest-league');
    step(`${PAGES.length} pages and the adventure on ${Object.keys(SCREENS).length} screens: nothing sticks out`);
    for (const game of GAMES) {
      await show(SCREENS.small);
      await startGame(phone, game);
      for (const screen of ['small', 'lying']) {
        await show(SCREENS[screen]);
        await looked(`${screen}-game-${game}`);
        const board = await page.locator('.stage .board').boundingBox();
        check(
          board.y >= 0 && board.y + board.height <= SCREENS[screen].height,
          `${screen}, ${game}: the board is not whole in sight`,
        );
      }
    }
    step(`boards of ${GAMES.join(', ')}: whole in sight, standing and lying`);
  });
}

// ---------- the steps of the adventure that draw a board or a card of their own ----------

/** A puzzle and a trial of a run (roadmap 63) on the smallest screen. */
async function trials() {
  const name = 'mobile-trials';
  await onPhone(name, { screen: SCREENS.small }, async ({ page, tap }) => {
    await openPage(page, 'quest', tap);
    await tap('[data-quest-mode="tower"]');
    await tap('.quest-begin');
    await page.waitForSelector('.quest-stage[data-stage="path"]');
  });
  // Which step of a way is what is drawn from its seed: the first two floors are written by hand.
  writeWay(path.join(outDir, name, 'saves', 'quest.json'), ['puzzle', 'trial']);
  await onPhone(name, { screen: SCREENS.small }, async ({ page, tap, shot }) => {
    const looked = async (file) => {
      const out = await sticksOut(page);
      check(out.length === 0, `${file}: sticks out of the screen: ${out.join(', ')}`);
      await shot(file);
    };
    await openPage(page, 'quest', tap);
    await tap('.quest-node.next');
    await page.waitForSelector('.quest-puzzle-board .board');
    await looked('small-quest-puzzle');
    // A board taller than wide (xiangqi) must not lie over the words under it.
    const board = await page.locator('.quest-puzzle-board .board').boundingBox();
    const story = await page.locator('.quest-puzzle-story').boundingBox();
    check(board.y + board.height <= story.y + 1, 'the board of the puzzle lies over its story');
    await tap('[data-puzzle-skip]');
    await page.waitForSelector('.quest-stage[data-stage="path"]');
    await tap('.quest-node.next');
    await page.waitForSelector('.quest-trial[data-trial]');
    await looked('small-quest-trial');
  });
  step('a puzzle and a trial of the adventure on the smallest screen: nothing sticks out');
}

// ---------- played by touch ----------

async function touches() {
  const moves = (page, wanted) =>
    page.waitForFunction((made) => document.querySelectorAll('.move-list .move').length >= made, wanted, {
      timeout: 30_000,
    });
  await onPhone('mobile-touch', {}, async (phone) => {
    const { page, tap, drag, hold, shot, count } = phone;
    const back = () => page.evaluate(() => window.phone.tell('App', 'backButton', { canGoBack: false }));
    await startGame(phone, 'fog', 'random');
    await tap('.stage [data-square="e2"]');
    await page.waitForSelector('.stage [data-square="e2"].selected');
    await tap('.stage [data-square="e4"]');
    await moves(page, 2);
    await page.waitForSelector('.status:not([data-waiting])');
    await drag('.stage [data-square="b1"]', '.stage [data-square="c3"]');
    await moves(page, 4);
    check((await count('.stage [data-square="c3"] .piece')) === 1, 'the knight went where the finger let go of it');
    step('a move by two taps and one by dragging, each answered by the bot');

    // The back button is the Esc key: what is open closes, then the menu comes.
    await hold('.stage [data-square="g1"]', 900);
    await page.waitForSelector('.piece-modal-body');
    check((await sticksOut(page)).length === 0, 'the card of a piece fits the screen');
    await shot('touch-piece');
    await back();
    await page.waitForSelector('.piece-modal-body', { state: 'detached' });
    await back();
    await page.waitForSelector('.game-menu');
    check((await count('.window-modes')) === 0, 'a phone has no window to arrange');
    await shot('touch-menu');
    await tap('.menu-save');
    await page.waitForSelector('.menu-save:disabled');
    await back();
    await page.waitForSelector('.game-menu', { state: 'detached' });
    step('held a piece for its card; the back button closed it, opened the menu and closed that');

    await tap('[data-nav="settings"]');
    await tap('.settings [data-lang="en"]');
    await page.waitForSelector('.panel-title:has-text("Settings")');
    await tap('.settings [data-lang="vi"]');
    // Its account is a file of the app; nothing answers here, and it is made all the same.
    await openPage(page, 'ladder', tap);
    await page.fill('input[name="account-name"]', 'An');
    await tap('button.create-account');
    await page.waitForSelector('.ladder-me:has-text("An")');
    await shot('touch-account');
    // What a computer would download is handed to the phone to send or to keep.
    await openPage(page, 'study', tap);
    await tap('.opening-list button.primary');
    await tap('.study-export button:has-text("PGN") >> nth=1');
    await page.waitForFunction(() => window.phone.shared.length === 1);
    const { name, type, data } = await page.evaluate(() => window.phone.shared[0]);
    check(name.endsWith('.pgn') && type === 'application/x-chess-pgn', `shared ${name} as ${type}`);
    check(Buffer.from(data, 'base64').toString('utf8').includes('[Event '), 'the shared file is the PGN');
    step('language, account, a PGN given to the system to share');

    await back();
    await tap('.menu-leave');
    await page.waitForFunction(() => window.phone.left);
  });
  // The next start of the app.
  await onPhone('mobile-touch', {}, async ({ page, tap, count, shot }) => {
    // The file goes away under the app: what it says about it is in sight, below a menu longer than the screen.
    const file = path.join(outDir, 'mobile-touch', 'saves', 'autosave.json');
    await page.waitForSelector('[data-menu="resume"]');
    fs.renameSync(file, `${file}.away`);
    await tap('[data-menu="resume"]');
    const message = await page.waitForSelector('.page > .error');
    const { y, height } = await message.boundingBox();
    const foot = await page.locator('.rail').evaluate((rail) => rail.getBoundingClientRect().top);
    check(y > 0 && y + height <= foot, `the error is out of sight: ${y} to ${y + height}, the bar is at ${foot}`);
    fs.renameSync(`${file}.away`, file);
    await tap('[data-menu="resume"]');
    await page.waitForSelector('.stage .board');
    await openPage(page, 'saves', tap);
    check((await count('.saves li')) >= 1, 'the saved game is there');
    await openPage(page, 'ladder', tap);
    await page.waitForSelector('.ladder-me:has-text("An")');
    await shot('touch-again');
  });
  step(
    'left the app by its menu; the next start has the account, the saved game and the one left open; an error is in sight',
  );
}

async function apple() {
  await onPhone('mobile-ios', { system: 'ios' }, async (phone) => {
    const { page, tap, count, shot } = phone;
    check((await count('.quit-game')) === 0, 'an app of iOS does not end itself');
    await startGame(phone, 'chess', 'random');
    await tap('.stage [data-square="e2"]');
    await tap('.stage [data-square="e4"]');
    await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2);
    await tap('[data-nav="settings"]');
    await shot('ios-settings');
  });
  step('as on iOS: no button to leave, a game with the bot');
}

// ---------- a phone and a computer in one room ----------

async function room() {
  const broker = await startBroker();
  const env = { FOG_CHESS_SIGNAL_URLS: broker.url, FOG_CHESS_ICE: 'none' };
  const computer = await launchApp('mobile-computer', env);
  try {
    const host = await computer.electron.firstWindow();
    await host.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
    await openPage(host, 'online');
    await host.fill('input[name="player-name"]', 'An');
    await host.click('.online button[data-army="preset"]');
    await host.selectOption('select[name="online-variant"]', 'fog');
    await host.click('.online button[data-color="White"]');
    await host.click('button.create-room');
    const code = await host.locator('[data-room-code]').getAttribute('data-room-code', { timeout: 30_000 });
    await onPhone('mobile-guest', { env }, async ({ page, tap, count, shot }) => {
      await openPage(page, 'online', tap);
      await page.fill('input[name="player-name"]', 'Bình');
      await page.fill('input[name="room-code"]', code);
      await tap('button.join-room');
      await page.waitForSelector('.board[data-variant="fog"]', { timeout: 60_000 });
      await host.waitForSelector('.board[data-variant="fog"]', { timeout: 20_000 });
      await host.click('[data-square="e2"]');
      await host.click('[data-square="e4"]');
      await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 1);
      check((await page.locator('.move-list .move').first().textContent()) === '?', "the host's move is in the fog");
      await tap('.stage [data-square="e7"]');
      await tap('.stage [data-square="e5"]');
      await host.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2);
      check((await count('.stage .square.fog')) > 0, 'the phone sees its own fog');
      await shot('room-guest');
      await tap('button.leave-room');
      await host.waitForSelector('[data-room-code]', { timeout: 20_000 });
    });
  } finally {
    await computer.close();
    await broker.close();
  }
  step('a phone joined the room of a computer: a move each way, each in its own fog');
}

async function run() {
  for (const name of fs.existsSync(outDir) ? fs.readdirSync(outDir) : []) {
    if (name.startsWith('mobile')) fs.rmSync(path.join(outDir, name), { recursive: true, force: true });
  }
  fs.mkdirSync(shotsDir, { recursive: true });
  let timer;
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
  });
  // Each has its own windows and profiles.
  const parts = Promise.allSettled([screens(), touches(), apple(), room(), trials()]);
  const done = await Promise.race([parts, timeout]).finally(() => clearTimeout(timer));
  const failed = done.filter((part) => part.status === 'rejected');
  for (const { reason } of failed) console.error(reason);
  if (failed.length > 0) throw new Error(`${failed.length} of ${done.length} parts failed`);
  console.log(`screenshots: ${path.relative(process.cwd(), shotsDir)}`);
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('mobile: OK'),
    (error) => {
      console.error(`mobile FAILED: ${error.stack ?? error}`);
      process.exit(1);
    },
  );
}
