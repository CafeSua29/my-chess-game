// Rated games UI test (roadmap 42): copies of the app on this machine make accounts, find each other
// over two local MQTT brokers (one keeps retained messages and one does not, like the public ones),
// play a game to mate through the relay, and both ratings move. Then a game that one of them leaves,
// a challenge that is declined, a friend asked into a room with odds (roadmap 46), and a challenge
// that is accepted on another page (roadmap 43), the game of
// which goes on though every broker was gone for a moment, and one during which an app is closed:
// it is told of the loss when it starts again. A third copy looks at the leaderboard without an
// account, and then brings the first account back from its backup; at last both leave the leaderboard.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/ladder.mjs [--public]
// --public goes through the public brokers instead (needs the Internet; not part of "npm run e2e").
import fs from 'node:fs';
import path from 'node:path';
import { startBroker } from './broker.mjs';
import { launchApp, openPage, outDir, rerunUnderXvfb } from './launch.mjs';

const TIMEOUT_MS = 400_000;
const PUBLIC = process.argv.includes('--public');

function check(condition, message) {
  if (!condition) throw new Error(message);
}

const step = (text) => console.log(`✓ ${text}`);

async function shot(page, name) {
  const file = path.join(outDir, name);
  await page.screenshot({ path: file });
  console.log(`  screenshot: ${path.relative(process.cwd(), file)}`);
}

async function run() {
  fs.mkdirSync(outDir, { recursive: true });
  for (const name of fs.readdirSync(outDir)) {
    if (name.startsWith('ladder-')) fs.rmSync(path.join(outDir, name), { recursive: true, force: true });
  }
  const brokers = PUBLIC ? [] : [await startBroker(0, { keeps: true }), await startBroker()];
  const env = {
    FOG_CHESS_ICE: 'none',
    ...(PUBLIC ? {} : { FOG_CHESS_SIGNAL_URLS: brokers.map((broker) => broker.url).join(',') }),
  };
  const apps = new Map();
  const errors = [];
  /** Starts the copy with the profile `name`; its console errors are collected. */
  const launch = async (name) => {
    const app = await launchApp(`ladder-${name}`, env);
    apps.set(name, app);
    const page = await app.electron.firstWindow();
    page.on('console', (message) => {
      if (message.type() === 'error') errors.push(`${name}: ${message.text()}`);
    });
    page.on('pageerror', (error) => errors.push(`${name}: ${error}`));
    await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
    return page;
  };
  let timer;
  try {
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
    });
    await Promise.race([scenario({ launch, apps, brokers }), timeout]);
    check(errors.length === 0, `console errors:\n${errors.join('\n')}`);
  } catch (error) {
    for (const [name, app] of apps) {
      const page = await app.electron.firstWindow().catch(() => null);
      if (!page) continue;
      await page.screenshot({ path: path.join(outDir, `ladder-failed-${name}.png`) }).catch(() => {});
      const shown = await page
        .locator('.error, .notice')
        .allTextContents()
        .catch(() => []);
      if (shown.length > 0) console.error(`${name}: ${shown.join(' | ')}`);
    }
    throw error;
  } finally {
    clearTimeout(timer);
    await Promise.all([...apps.values()].map((app) => app.close()));
    await Promise.all(brokers.map((broker) => broker.close()));
  }
}

/** The last piece dropped on `to` shows on the page of who moved. */
async function move(page, from, to) {
  await page.click(`[data-square="${from}"]`);
  await page.waitForSelector(`[data-square="${from}"].selected`);
  await page.click(`[data-square="${to}"]`);
  await page.waitForSelector(`[data-square="${to}"].last-mine`, { timeout: 20_000 });
}

const plies = (page, count) =>
  page.waitForFunction((wanted) => document.querySelectorAll('.move-list .move').length === wanted, count, {
    timeout: 20_000,
  });

async function createAccount(page, name) {
  await openPage(page, 'ladder');
  await page.fill('input[name="account-name"]', name);
  await page.click('button.create-account');
  await page.waitForSelector('[data-search="idle"]');
  return page.locator('.club-page.ladder').getAttribute('data-ladder-account');
}

/** Waits until both sit at the board of a new game; returns who has which colour, and who hosts. */
async function paired(first, second) {
  for (const page of [first, second])
    await page.waitForSelector('.board[data-variant="standard"] [data-square="e2"]', { timeout: 90_000 });
  const topLeft = await first.locator('.board .square').first().getAttribute('data-square');
  const [white, black] = topLeft === 'a8' ? [first, second] : [second, first];
  const relayed = await first.locator('[data-via="relay"]').count();
  return { white, black, host: relayed ? second : first, guest: relayed ? first : second };
}

const ratingAfter = async (page) => Number(await page.locator('.ladder-result').getAttribute('data-rating-after'));

async function scenario({ launch, apps, brokers }) {
  const [an, binh] = await Promise.all([launch('an'), launch('binh')]);
  const tagOfAn = await createAccount(an, 'An');
  const tagOfBinh = await createAccount(binh, 'Bình');
  check(/^[2-9A-Z]{6}$/.test(tagOfAn) && tagOfAn !== tagOfBinh, `tags: ${tagOfAn}, ${tagOfBinh}`);
  step(`two accounts: An#${tagOfAn}, Bình#${tagOfBinh}`);

  // An looks for two kinds of chess, Bình for one of them.
  await an.click('.pick:has(input[value="xiangqi"])');
  await an.click('button.find-game');
  await an.waitForSelector('[data-search="looking"][data-brokers="2"]', { timeout: 30_000 });
  await an.waitForSelector('[data-nav="games"] [data-searching]');
  await shot(an, 'ladder-01-searching.png');
  await binh.click('button.find-game');
  let game = await paired(an, binh);
  check(
    (await game.guest.locator('[data-via="relay"]').count()) === 1,
    'strangers should reach each other through the relay',
  );
  for (const page of [an, binh]) {
    await page.waitForSelector('.room-rated');
    check((await page.locator('.ask-takeback').count()) === 0, 'no move is taken back in a rated game');
    check((await page.locator('.room-code-box, .watchers').count()) === 0, "the room of a rated game is nobody else's");
  }
  step('both were paired for standard chess, 10+5, through the relay');

  await move(game.white, 'f2', 'f3');
  await plies(game.black, 1);
  await move(game.black, 'e7', 'e5');
  await plies(game.white, 2);
  await shot(game.white, 'ladder-02-playing.png');
  await move(game.white, 'g2', 'g4');
  await plies(game.black, 3);
  await move(game.black, 'd8', 'h4');
  await game.black.waitForSelector('.ladder-result[data-counted="win"]', { timeout: 20_000 });
  await game.white.waitForSelector('.ladder-result[data-counted="loss"]', { timeout: 20_000 });
  const [up, down] = [await ratingAfter(game.black), await ratingAfter(game.white)];
  check(up > 1300 && up - 1200 === 1200 - down, `ratings after the mate: ${up} and ${down}`);
  check(
    (await game.black.locator('.end-rating').textContent()).includes(String(up)),
    'the dialog should tell the new rating',
  );
  check((await game.black.locator('.rematch, .end-rematch').count()) === 0, 'a rated game has no rematch');
  step(`Black mated: ratings ${up} and ${down}`);
  await shot(game.black, 'ladder-03-won.png');

  // Straight on to the next game, which one of them gives up.
  await an.click('.end-next');
  await binh.click('.end-next');
  await an.waitForSelector('.club-page.ladder', { timeout: 20_000 });
  game = await paired(an, binh);
  await move(game.white, 'e2', 'e4');
  await plies(game.black, 1);
  await game.black.click('button.leave-room');
  await game.black.waitForSelector('button.leave-room.danger');
  await game.black.click('button.leave-room');
  await game.white.waitForSelector('.ladder-result[data-counted="win"]', { timeout: 20_000 });
  await game.black.waitForSelector('.room-header', { state: 'detached', timeout: 20_000 });
  step('the one who left the second game lost it');

  // The page of ratings, and the leaderboard as a stranger sees it.
  await openPage(game.black, 'ladder');
  await game.black.click('[data-ladder-tab="games"]');
  await game.black.waitForSelector('.past-games[data-past="2"]');
  await game.black.waitForSelector('.seasons tr[data-season-row$=" standard"]');
  await shot(game.black, 'ladder-04-page.png');
  // A row of the games stays one line, with its buttons and the rating at the end.
  const pastRows = await game.black.locator('.past-games .history li').evaluateAll((all) =>
    all.map((row) => {
      const [text, rating] = ['.history-text', '.past-rating'].map((part) =>
        row.querySelector(part).getBoundingClientRect(),
      );
      return {
        buttons: row.querySelectorAll('button').length,
        inLine: rating.left >= text.right && rating.top < text.bottom && rating.bottom > text.top,
      };
    }),
  );
  check(
    pastRows.some((row) => row.buttons > 0) && pastRows.every((row) => row.inLine),
    `the past games keep to one line each: ${JSON.stringify(pastRows)}`,
  );
  await game.black.click('[data-ladder-tab="board"]');
  await game.black.waitForSelector('.leaderboard[data-board-entries="2"]', { timeout: 30_000 });
  await shot(game.black, 'ladder-04b-board.png');
  const rows = async (page, attribute) =>
    page
      .locator('.leaderboard [data-player]')
      .evaluateAll((all, name) => all.map((row) => row.getAttribute(name)), attribute);
  // A broker first hands out the card the other one left after the first game; the new one follows.
  for (const tag of [tagOfAn, tagOfBinh])
    await game.black.waitForSelector(`.leaderboard [data-player="${tag}"][data-games="2"]`, { timeout: 30_000 });
  check((await rows(game.black, 'data-games')).join() === '2,2', 'both played two games this season');
  await game.black.click('[data-span="last"]');
  await game.black.waitForSelector('.leaderboard[data-board-span="last"][data-board-entries="0"] .board-note');
  await game.black.click('[data-span="all"]');
  await game.black.waitForSelector('.leaderboard[data-board-span="all"][data-board-entries="2"]');
  await game.black.click('[data-span="now"]');
  step('the season: two games each, and nobody on the board of the last one');
  const chi = await launch('chi');
  await openPage(chi, 'ladder');
  await chi.waitForSelector(`[data-player="${tagOfAn}"]`, { timeout: 30_000 });
  await chi.waitForSelector(`[data-player="${tagOfBinh}"]`, { timeout: 30_000 });
  await shot(chi, 'ladder-05-leaderboard.png');
  step('a third copy without an account sees both on the leaderboard');

  // Every broker is gone for a moment in the middle of a game: it goes on.
  await game.white.click('button.leave-room');
  for (const page of [an, binh]) await openPage(page, 'ladder');

  // An asks Bình, who does not want to.
  const challenge = async (page, tag, tempo, picture) => {
    await page.click('[data-ladder-tab="board"]');
    await page.click(`[data-player="${tag}"] .challenge-player`, { timeout: 40_000 });
    await page.waitForSelector(`[data-player="${tag}"] [data-tempo="${tempo}"]`);
    if (picture) await shot(page, picture);
    await page.click(`[data-player="${tag}"] [data-tempo="${tempo}"]`);
  };
  await challenge(an, tagOfBinh, '5+3', 'ladder-08-challenge.png');
  await an.waitForSelector('[data-duel="shown"]', { timeout: 20_000 });
  await binh.waitForSelector(`[data-offer="${tagOfAn}"]`);
  await binh.waitForSelector('[data-challenges="1"]');
  await shot(binh, 'ladder-09-challenged.png');
  await binh.click('.decline-duel');
  await an.waitForSelector('[data-duel-over="declined"]', { timeout: 20_000 });
  check((await binh.locator('.duel-box').count()) === 0, 'nothing is left of a challenge that was declined');
  await an.click('.close-duel');
  step('An challenged Bình, who declined');

  // Friends (roadmap 46): An puts Bình on the list by the code, Bình does the same, and An asks Bình
  // into a room in which An plays without the queen.
  for (const page of [an, binh]) await page.click('[data-ladder-tab="friends"]');
  const code = await binh.locator('input[name="own-friend-code"]').inputValue();
  check(code.startsWith('Bình@'), `friend code: ${code}`);
  await an.fill('input[name="friend-code"]', 'Bình@xyz');
  await an.click('.add-friend-code');
  await an.waitForSelector('.friends .error');
  await an.fill('input[name="friend-code"]', code);
  await an.click('.add-friend-code');
  await an.waitForSelector(`[data-friend="${tagOfBinh}"] [data-here="yes"]`, { timeout: 30_000 });
  await binh.waitForSelector(`[data-greeting="${tagOfAn}"]`, { timeout: 20_000 });
  await shot(binh, 'ladder-11-greeting.png');
  await binh.click('.add-back');
  await binh.waitForSelector(`[data-friend="${tagOfAn}"]`);
  check((await binh.locator('[data-greeting]').count()) === 0, 'who is a friend greets no more');
  await shot(an, 'ladder-12-friends.png');
  await openPage(an, 'online');
  await an.click('.online button[data-army="preset"]');
  await an.selectOption('select[name="online-variant"]', 'standard');
  await an.click('.online button[data-color="White"]');
  await an.selectOption('select[name="online-clock"]', '10+5');
  await an.click('[data-room-odds="me"]');
  await an.selectOption('select[name="room-handicap"]', 'queen');
  await an.selectOption('select[name="room-time-part"]', '2');
  await an.locator('.room-odds-field').scrollIntoViewIfNeeded();
  await shot(an, 'ladder-13-room-odds.png');
  await an.click('button.create-room');
  await an.click(`[data-invite="${tagOfBinh}"] .invite-friend`, { timeout: 40_000 });
  await an.waitForSelector(`[data-invite="${tagOfBinh}"][data-step="shown"]`, { timeout: 20_000 });
  await shot(an, 'ladder-14-inviting.png');
  await binh.waitForSelector(`[data-room-invite="${tagOfAn}"]`);
  await shot(binh, 'ladder-15-invited.png');
  await binh.click('.accept-invite');
  for (const page of [an, binh])
    await page.waitForSelector('.board[data-variant="standard"]:visible', { timeout: 60_000 });
  for (const page of [an, binh]) {
    const queens = await page.evaluate(() =>
      ['d1', 'd8'].map((square) => document.querySelector(`.stage [data-square="${square}"] .piece`) !== null),
    );
    check(queens.join() === 'false,true', `odds: the queens of White and Black: ${queens}`);
    check((await page.locator('[data-clock="White"]').textContent()) === '5:00', 'odds: White has half the time');
    check((await page.locator('.room-odds[data-odds="creator"]').count()) === 1, 'odds: the room says who gives what');
  }
  await shot(binh, 'ladder-16-friends-play.png');
  await binh.click('button.leave-room');
  await an.click('button.leave-room');
  for (const page of [an, binh]) await openPage(page, 'ladder');
  step('An and Bình are friends: asked into a room, An plays without the queen and with half the time');

  // Then the other way round; An takes challenges on every page.
  await an.click('button.manage-account');
  await an.selectOption('select[name="account-reach"]', 'always');
  await an.click('[data-nav="home"]');
  await challenge(binh, tagOfAn, '10+5');
  await an.waitForSelector(`[data-offer="${tagOfBinh}"]`, { timeout: 20_000 });
  await shot(an, 'ladder-10-challenged-elsewhere.png');
  await an.click('.accept-duel');
  game = await paired(an, binh);
  // The app learns that the game began a moment after the board shows, when the start is signed and kept.
  for (const page of [an, binh]) await page.waitForSelector('.duel-box', { state: 'detached', timeout: 5_000 });
  step('Bình challenged An, who accepted on the main menu');
  await move(game.white, 'd2', 'd4');
  await plies(game.black, 1);
  if (brokers.length > 0) {
    const ports = brokers.map((broker) => broker.port);
    await Promise.all(brokers.map((broker) => broker.close()));
    await new Promise((resolve) => setTimeout(resolve, 2000));
    brokers.splice(0, brokers.length, await startBroker(ports[0], { keeps: true }), await startBroker(ports[1]));
    await game.black.waitForFunction(() => !document.querySelector('.reconnect-box'), undefined, { timeout: 90_000 });
    await game.black.click('[data-square="d7"]');
    await game.black.waitForSelector('[data-square="d7"].selected', { timeout: 60_000 });
    await game.black.click('[data-square="d5"]');
    await plies(game.white, 2).catch(async () => plies(game.white, 2));
    step('the game went on after both brokers had been gone');
  }

  // The guest's app is closed in the middle of the game, and started again.
  const leaver = game.guest === an ? 'an' : 'binh';
  const tag = leaver === 'an' ? tagOfAn : tagOfBinh;
  await apps.get(leaver).close();
  const back = await launch(leaver);
  await openPage(back, 'ladder');
  await back.waitForSelector('.ladder-left', { timeout: 20_000 });
  await back.click('[data-ladder-tab="games"]');
  check((await back.locator('.past-games').getAttribute('data-past')) === '3', 'the game that was left counts');
  check(
    (await back.locator('.club-page.ladder').getAttribute('data-ladder-account')) === tag,
    'the same account after a restart',
  );
  await shot(back, 'ladder-06-left.png');
  await (game.guest === an ? binh : an).waitForSelector('.notice.warning', { timeout: 60_000 });
  step('closing the app during a rated game lost it');

  // The account goes to the third copy as a text.
  await back.click('button.manage-account');
  await back.fill('input[name="backup-password"]', 'bí mật 123');
  await back.click('button.make-backup');
  const backup = await back.locator('textarea[name="backup-made"]').inputValue();
  check(backup.startsWith('FOGCHESS1.'), `backup: ${backup.slice(0, 20)}`);
  await shot(back, 'ladder-07-account.png');
  await chi.click('.restore-account summary');
  await chi.fill('textarea[name="backup-text"]', backup);
  await chi.fill('input[name="restore-password"]', 'sai mật khẩu');
  await chi.click('button.restore');
  await chi.waitForSelector('.club-page .error', { timeout: 20_000 });
  await chi.fill('input[name="restore-password"]', 'bí mật 123');
  await chi.click('button.restore');
  await chi.waitForSelector(`.club-page.ladder[data-ladder-account="${tag}"]`, { timeout: 20_000 });
  await chi.click('[data-ladder-tab="games"]');
  await chi.waitForSelector('.past-games[data-past="3"]');
  await chi.click('[data-ladder-tab="board"]');
  step('the backup brought the account and its games to another copy');

  // Both leave the leaderboard (also so that nothing of this test stays on the public brokers).
  const stayed = leaver === 'an' ? binh : an;
  const tagOfStayed = leaver === 'an' ? tagOfBinh : tagOfAn;
  await chi.waitForSelector(`[data-player="${tagOfStayed}"]`, { timeout: 30_000 });
  await openPage(stayed, 'ladder');
  await stayed.click('button.manage-account');
  await stayed.uncheck('input[name="account-listed"]');
  await chi.waitForSelector(`[data-player="${tagOfStayed}"]`, { state: 'detached', timeout: 30_000 });
  await back.uncheck('input[name="account-listed"]');
  // The withdrawal is on its way once the line has been open for a moment.
  await new Promise((resolve) => setTimeout(resolve, 3000));
  step('who does not want to be on the leaderboard is taken off it');
}

if (!rerunUnderXvfb(import.meta.url)) {
  try {
    await run();
    console.log('ladder UI test passed');
  } catch (error) {
    console.error(`ladder UI test failed: ${error.message}`);
    process.exitCode = 1;
  }
}
