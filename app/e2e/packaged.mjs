// Opens the packaged app (the folder electron-builder leaves next to the artifact) and checks what
// only a package can get wrong: the page loads from the archive, the host starts from the resources
// folder with the data next to it, and Fairy-Stockfish, Stockfish and Pikafish are found and play.
// "npm run dist" runs it.
// Usage: node app/e2e/packaged.mjs <the packaged executable>
import fs from 'node:fs';
import path from 'node:path';
import { _electron as electron } from 'playwright-core';
import { outDir, rerunUnderXvfb, openSettings } from './launch.mjs';

const TIMEOUT_MS = 120_000;
const isLinux = process.platform === 'linux';

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function scenario(app, shots) {
  const step = (text) => console.log(`✓ ${text}`);
  const page = await app.firstWindow();
  const errors = [];
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(String(error)));

  const where = await app.evaluate(({ app: electronApp }) => ({
    packaged: electronApp.isPackaged,
    resources: process.resourcesPath,
  }));
  check(where.packaged, 'this is not a packaged app');
  for (const part of [
    'bin',
    'data',
    path.join('engines', 'fairy-stockfish', 'Copying.txt'),
    path.join('engines', 'fairy-stockfish', 'SOURCE.txt'),
  ]) {
    check(fs.existsSync(path.join(where.resources, part)), `the package has no resources/${part}`);
  }
  // Stockfish and Pikafish come with the app (27/12/2026), each with its licences and where its
  // source code is; the network of Pikafish with the terms it is under.
  const exe = process.platform === 'win32' ? '.exe' : '';
  const shipped = {
    stockfish: [`stockfish${exe}`, 'Copying.txt', 'AUTHORS', 'SOURCE.txt'],
    pikafish: [`pikafish${exe}`, 'pikafish.nnue', 'Copying.txt', 'NNUE-License.md', 'AUTHORS', 'SOURCE.txt'],
  };
  for (const [engine, files] of Object.entries(shipped)) {
    for (const file of files)
      check(
        fs.existsSync(path.join(where.resources, 'engines', engine, file)),
        `the package has no resources/engines/${engine}/${file}`,
      );
  }
  step(`packaged, resources at ${where.resources}`);

  await page.waitForSelector('[data-menu="games"]', { timeout: 60_000 });
  await page.screenshot({ path: path.join(shots, 'menu.png') });
  step('the main menu is drawn');

  const request = (req) => page.evaluate((sent) => window.chess.request(sent), req);
  const hello = await request({ type: 'Hello' });
  check(hello.type === 'Hello', `Hello: got ${JSON.stringify(hello)}`);
  const variants = await request({ type: 'ListVariants' });
  check(
    variants.type === 'Variants' && variants.variants.length > 50,
    `ListVariants: got ${JSON.stringify(variants).slice(0, 200)}`,
  );
  step(`the host answers: protocol ${hello.protocol}, ${variants.variants.length} variants`);

  const e2e4 = { from: { file: 4, rank: 1 }, to: { file: 4, rank: 3 } };
  const fog = await request({ type: 'NewGame', variant: 'fog', human: 'White', bot: 'alphabeta', seed: 42 });
  check(fog.type === 'Game', `NewGame fog: got ${JSON.stringify(fog).slice(0, 200)}`);
  const moved = await request({ type: 'MakeMove', mv: e2e4 });
  check(
    moved.type === 'View' && moved.game.view.ply === 2,
    `fog: the bot did not answer: ${JSON.stringify(moved).slice(0, 200)}`,
  );
  step('alphabeta answers a move in the fog');

  const brains = await request({ type: 'ListBrains' });
  check(
    brains.type === 'Brains' && brains.brains.some((brain) => brain.id === 'fsf'),
    'the fsf bot is not offered: Fairy-Stockfish was not found in the package',
  );
  const engine = await request({ type: 'NewGame', variant: 'standard', human: 'White', bot: 'fsf', seed: 7 });
  check(engine.type === 'Game', `NewGame fsf: got ${JSON.stringify(engine).slice(0, 200)}`);
  const replied = await request({ type: 'MakeMove', mv: e2e4 });
  check(
    replied.type === 'View' && replied.game.moves.length === 2,
    `fsf: the engine did not answer: ${JSON.stringify(replied).slice(0, 200)}`,
  );
  step(`Fairy-Stockfish answers 1. e4 with ${replied.game.moves[1].notation}`);

  // The two engines of the package: offered at once, nothing to download, and each plays.
  for (const bot of ['stockfish', 'pikafish'])
    check(
      brains.brains.some((brain) => brain.id === bot),
      `the ${bot} bot is not offered: its engine was not found in the package`,
    );
  const chess = await request({
    type: 'NewGame',
    variant: 'standard',
    human: 'White',
    bot: 'stockfish',
    seed: 7,
    level: 4,
  });
  check(chess.type === 'Game', `NewGame stockfish: got ${JSON.stringify(chess).slice(0, 200)}`);
  const answered = await request({ type: 'MakeMove', mv: e2e4 });
  check(
    answered.type === 'View' && answered.game.moves.length === 2,
    `stockfish: the engine did not answer: ${JSON.stringify(answered).slice(0, 200)}`,
  );
  step(`Stockfish answers 1. e4 with ${answered.game.moves[1].notation}`);
  const xiangqi = await request({
    type: 'NewGame',
    variant: 'xiangqi',
    human: 'White',
    bot: 'pikafish',
    seed: 7,
    level: 4,
  });
  check(xiangqi.type === 'Game', `NewGame pikafish: got ${JSON.stringify(xiangqi).slice(0, 200)}`);
  const cannon = await request({ type: 'MakeMove', mv: { from: { file: 7, rank: 2 }, to: { file: 4, rank: 2 } } });
  check(
    cannon.type === 'View' && cannon.game.moves.length === 2,
    `pikafish: the engine did not answer: ${JSON.stringify(cannon).slice(0, 200)}`,
  );
  step(`Pikafish answers the central cannon with ${cannon.game.moves[1].notation}`);

  // The cards say that the engines are there, and offer neither a download nor a removal.
  await openSettings(page, 'more');
  for (const engine of ['stockfish', 'pikafish']) {
    await page.waitForSelector(`[data-${engine}="ready"] [data-${engine}-bundled="yes"]`, { timeout: 30_000 });
    check(
      (await page.locator(`[data-${engine}-install], [data-${engine}-remove]`).count()) === 0,
      `${engine}: the card of a bundled engine has no button`,
    );
  }
  check(/GPL-3/.test(await page.locator('.engine-card.pikafish').innerText()), 'Pikafish: the card names its licences');
  await page.locator('.engine-card.stockfish').scrollIntoViewIfNeeded();
  await page.screenshot({ path: path.join(shots, 'engines.png') });
  step('the settings show both engines as part of the app');

  check(errors.length === 0, `errors in the page: ${errors.join(' | ')}`);
}

async function run(executable) {
  check(fs.existsSync(executable), `not found: ${executable}`);
  const profile = path.join(outDir, 'packaged');
  fs.rmSync(profile, { recursive: true, force: true });
  fs.mkdirSync(profile, { recursive: true });
  const app = await electron.launch({
    executablePath: executable,
    // As in launch.mjs: the sandbox of an unpacked Electron does not start on Ubuntu 23.10 and later.
    args: isLinux ? ['--no-sandbox'] : [],
    timeout: 60_000,
    env: {
      ...process.env,
      FOG_CHESS_USER_DATA: path.join(profile, 'user-data'),
      FOG_CHESS_SAVES_DIR: path.join(profile, 'saves'),
    },
  });
  const child = app.process();
  let timer;
  try {
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
    });
    await Promise.race([scenario(app, profile), timeout]);
  } finally {
    clearTimeout(timer);
    await app.close().catch(() => {});
    if (child.exitCode === null && child.signalCode === null) child.kill();
  }
}

if (!rerunUnderXvfb(import.meta.url, process.argv.slice(2))) {
  const executable = process.argv[2];
  if (!executable) {
    console.error('usage: node app/e2e/packaged.mjs <the packaged executable>');
    process.exit(1);
  }
  try {
    await run(path.resolve(executable));
    console.log('PACKAGED APP OK');
  } catch (error) {
    console.error(`PACKAGED APP FAILED: ${error.message}`);
    process.exitCode = 1;
  }
}
