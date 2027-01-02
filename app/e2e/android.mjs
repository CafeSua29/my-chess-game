// The app on a real Android, a phone with USB debugging or an emulator (roadmap 59): the .apk is
// installed and played by touch. What the page alone can show is in mobile.mjs; here it is about what
// Android adds: programs started as processes, files that last, the back button, turning the phone, a
// picture of the board, sending a file to another app, the network.
// "npm run e2e:android" builds the .apk and passes it on. What the app had stored on the device is lost.
// Usage: node app/e2e/android.mjs <file.apk>
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { _android as android } from 'playwright-core';
import { androidSdk } from '../../scripts/lib/android.mjs';
import { startBroker } from './broker.mjs';
import { launchApp, openPage, outDir } from './launch.mjs';
import { fingers } from './phone/launch.mjs';

const TIMEOUT_MS = 400_000;
const APP = 'com.fogchess.app';
const shotsDir = path.join(outDir, 'android');
// A phone reads all the data of the game at the first start.
const START_MS = 60_000;

function check(condition, message) {
  if (!condition) throw new Error(message);
}

const step = (text) => console.log(`✓ ${text}`);

async function scenario(device, apk, broker, computer) {
  const adb = path.join(androidSdk(), 'platform-tools', process.platform === 'win32' ? 'adb.exe' : 'adb');
  const usb = (...args) => execFileSync(adb, ['-s', device.serial(), ...args], { encoding: 'utf8', timeout: 120_000 });
  const shell = async (command) => (await device.shell(command)).toString('utf8').trim();
  const shot = async (name) => {
    // An emulator draws without a graphics card: the screen is up to two seconds behind the page.
    await new Promise((resolve) => setTimeout(resolve, 2500));
    await device.screenshot({ path: path.join(shotsDir, `${name}.png`) });
  };
  const press = (key) => shell(`input keyevent ${key}`);
  /** Waits until the app is, or is not, what the player sees and touches. */
  const inFront = async (wanted) => {
    const end = Date.now() + 15_000;
    while ((await shell('dumpsys activity activities | grep topResumedActivity')).includes(APP) !== wanted) {
      if (Date.now() > end) throw new Error(`the app is ${wanted ? 'not ' : ''}in front`);
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
  };
  const errors = [];

  const start = async () => {
    await shell(`am start -W -n ${APP}/.MainActivity --es FOG_CHESS_SIGNAL_URLS ${broker.url} --es FOG_CHESS_ICE none`);
    const view = await device.webView({ pkg: APP }, { timeout: 30_000 });
    const page = await view.page();
    page.on('console', (message) => {
      if (message.type() === 'error') errors.push(message.text());
    });
    page.on('pageerror', (error) => errors.push(String(error)));
    await page.waitForSelector('[data-menu="games"]', { timeout: START_MS });
    const count = (selector) => page.locator(selector).count();
    return { page, count, ...fingers(page, await page.context().newCDPSession(page)) };
  };
  const moves = (page, made) =>
    page.waitForFunction((wanted) => document.querySelectorAll('.move-list .move').length >= wanted, made, {
      timeout: 60_000,
    });

  usb('install', '-r', apk);
  await shell(`pm clear ${APP}`);
  usb('reverse', `tcp:${broker.port}`, `tcp:${broker.port}`);
  await shell('settings put system accelerometer_rotation 0; settings put system user_rotation 0');
  let { page, count, tap, drag } = await start();
  await shot('01-home');
  step(`installed and started on Android ${await shell('getprop ro.build.version.release')}`);

  // Every bot of the package plays here.
  const offered = async () => {
    await tap('[data-nav="home"]');
    await openPage(page, 'play', tap);
    await tap('[data-game="chess"]');
    await page.waitForSelector('select[name="bot"]');
    return page.locator('select[name="bot"] option').evaluateAll((found) => found.map((bot) => bot.value));
  };
  // Stockfish and Pikafish have no program for Android on x86-64, which an emulator on a computer is.
  const phone = (await shell('getprop ro.product.cpu.abi')) === 'arm64-v8a';
  const engines = phone ? ['alphabeta', 'fsf', 'stockfish'] : ['alphabeta', 'fsf'];
  // An engine that takes long to start for the first time is offered when the page is opened again.
  let bots = await offered();
  for (let tries = 0; tries < 10 && !engines.every((bot) => bots.includes(bot)); tries += 1) {
    await page.waitForTimeout(3_000);
    bots = await offered();
  }
  check(
    engines.every((bot) => bots.includes(bot)),
    `the bots are ${bots.join(', ')}, wanted ${engines.join(', ')}`,
  );
  for (const bot of engines) {
    if ((await count('[data-tab="setup"]')) > 0) await tap('[data-tab="setup"]');
    await page.selectOption('select[name="bot"]', bot);
    await tap('button.start-game');
    await page.waitForSelector('.setup.wizard', { state: 'detached' });
    await tap('.stage [data-square="e2"]');
    await tap('.stage [data-square="e4"]');
    await moves(page, 2);
  }
  await drag('.stage [data-square="g1"]', '.stage [data-square="f3"]');
  await moves(page, 4);
  await shot('02-game');
  step(`a move against each of ${engines.join(', ')}${phone ? '' : ' (an emulator: not the other engines)'}`);

  await press('KEYCODE_BACK');
  await page.waitForSelector('.game-menu');
  await press('KEYCODE_BACK');
  await page.waitForSelector('.game-menu', { state: 'detached' });
  await shell('settings put system user_rotation 1');
  await page.waitForFunction(() => innerWidth > innerHeight);
  await shot('03-lying');
  await shell('settings put system user_rotation 0');
  await page.waitForFunction(() => innerWidth < innerHeight);
  await press('KEYCODE_HOME');
  await inFront(false);
  await shell(`am start -W -n ${APP}/.MainActivity`);
  await inFront(true);
  check((await count('.move-list .move')) >= 4, 'the game is still there after a look at another app');
  step('the back button, the phone turned, another app in between: the game goes on');

  // The picture is taken by Android from the screen: what is drawn there is on it.
  const image = await page.evaluate(async () => {
    const { x, y, width, height } = document.querySelector('.stage .board').getBoundingClientRect();
    const png = await window.chess.takeImage({ x, y, width, height });
    if (!png) return null;
    const drawn = await createImageBitmap(new Blob([png], { type: 'image/png' }));
    const colours = new Set();
    const canvas = new OffscreenCanvas(drawn.width, drawn.height).getContext('2d');
    canvas.drawImage(drawn, 0, 0);
    for (let at = 0; at < 64; at += 1) {
      const place = [((at % 8) + 0.1) * (drawn.width / 8), (Math.floor(at / 8) + 0.5) * (drawn.height / 8)];
      colours.add(canvas.getImageData(...place, 1, 1).data.join());
    }
    return { width: drawn.width, wanted: Math.round(width * devicePixelRatio), colours: colours.size };
  });
  check(image !== null, 'no picture of the board');
  check(
    Math.abs(image.width - image.wanted) <= 2 && image.colours >= 2,
    `the picture is not of the board: ${JSON.stringify(image)}`,
  );
  await openPage(page, 'study', tap);
  await tap('.opening-list button.primary');
  await tap('.study-export button:has-text("PGN") >> nth=1');
  await inFront(false);
  await shot('04-share');
  await press('KEYCODE_BACK');
  step('a picture of the board; a PGN handed to the apps that take one');

  await openPage(page, 'ladder', tap);
  await page.fill('input[name="account-name"]', 'An');
  await tap('button.create-account');
  await page.waitForSelector('.ladder-me:has-text("An")');
  const tag = await page.locator('.ladder-me').textContent();
  await shell(`am force-stop ${APP}`);
  ({ page, count, tap, drag } = await start());
  await openPage(page, 'ladder', tap);
  await page.waitForSelector('.ladder-me');
  check((await page.locator('.ladder-me').textContent()) === tag, 'the account is the same after the app was ended');
  await tap('[data-nav="home"]');
  await tap('[data-menu="resume"]');
  // Its bot may still be starting, on a slow phone: the app says so, and the player tries again.
  while (
    await page
      .waitForSelector('.stage .board, .page > .error')
      .then((found) => found.evaluate((at) => at.matches('.error')))
  ) {
    await page.waitForTimeout(3_000);
    await tap('[data-menu="resume"]');
  }
  await moves(page, 4);
  step('ended by the system: the account and the game that was left open are still there');

  const host = await computer.electron.firstWindow();
  await host.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
  await openPage(host, 'online');
  await host.fill('input[name="player-name"]', 'An');
  await host.click('.online button[data-army="preset"]');
  await host.selectOption('select[name="online-variant"]', 'fog');
  await host.click('.online button[data-color="White"]');
  await host.click('button.create-room');
  const code = await host.locator('[data-room-code]').getAttribute('data-room-code', { timeout: 30_000 });
  await openPage(page, 'online', tap);
  await page.fill('input[name="room-code"]', code);
  await tap('button.join-room');
  await page.waitForSelector('.board[data-variant="fog"]', { timeout: 120_000 });
  await host.click('[data-square="e2"]');
  await host.click('[data-square="e4"]');
  await moves(page, 1);
  await tap('.stage [data-square="e7"]');
  await tap('.stage [data-square="e5"]');
  await moves(host, 2);
  await shot('05-room');
  step('joined the room of a computer: a move each way');

  check(errors.length === 0, `errors in the console: ${errors.join(' | ')}`);
}

async function run(apk) {
  const wanted = process.env.ANDROID_SERIAL;
  const devices = (await android.devices()).filter((found) => !wanted || found.serial() === wanted);
  if (devices.length !== 1) {
    throw new Error(
      devices.length === 0
        ? 'no Android device: connect a phone with USB debugging or start an emulator'
        : `say which device with ANDROID_SERIAL: ${devices.map((found) => found.serial()).join(', ')}`,
    );
  }
  const [device] = devices;
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.rmSync(path.join(outDir, 'android-computer'), { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  const broker = await startBroker();
  const computer = await launchApp('android-computer', { FOG_CHESS_SIGNAL_URLS: broker.url, FOG_CHESS_ICE: 'none' });
  let timer;
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
  });
  try {
    await Promise.race([scenario(device, path.resolve(apk), broker, computer), timeout]);
  } catch (error) {
    await device.screenshot({ path: path.join(shotsDir, 'failed.png') }).catch(() => {});
    throw error;
  } finally {
    clearTimeout(timer);
    await device.close();
    await computer.close();
    await broker.close();
  }
}

const [apk] = process.argv.slice(2);
if (!apk) {
  console.error('usage: node app/e2e/android.mjs <file.apk>');
  process.exit(1);
}
run(apk).then(
  () => {
    console.log('OK: android');
    process.exit(0);
  },
  (error) => {
    console.error(`FAILED: ${error.stack ?? error}`);
    process.exit(1);
  },
);
