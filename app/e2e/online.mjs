// Online UI test (roadmap 07): two copies of the app on this machine play through a room.
// Signalling goes through a local MQTT broker and WebRTC uses this machine's own addresses, so
// the test never reaches the Internet. One copy opens a room, the other joins with the code; they
// play a move each, the guest resigns, both ask for a rematch (colours swap), the guest leaves.
// Then the guest's app loses every UDP path (as behind a network that blocks direct connections)
// and joins again: it must fall back to the relay through the broker and play on.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Then the guest enters a TURN server (turn.mjs, on this machine) in the settings and joins once
// more: the game goes through that server instead of the broker.
// Then a room for three (roadmap 24): two copies as guests, a bot on the fourth seat, the creator
// starts early. Last, a room where each player bans a piece and the guest brings an army of its own
// (roadmap 31); that game is saved, the room closed, and the game played on in a new room (roadmap 35).
// Usage: node app/e2e/online.mjs [--public]
// --public signals through the public brokers the app ships with instead of the local one (needs
// the Internet; not part of "npm run e2e"). WebRTC still stays on this machine.
import fs from 'node:fs';
import path from 'node:path';
import { startBroker } from './broker.mjs';
import { closeWindow, launchApp, openPage, outDir, rerunUnderXvfb, openSettings, unfold } from './launch.mjs';
import { startTurn } from './turn.mjs';

const TIMEOUT_MS = 420_000;
const PUBLIC = process.argv.includes('--public');

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function run() {
  fs.mkdirSync(outDir, { recursive: true });
  // Its own profiles and pictures of the run before.
  for (const name of fs.readdirSync(outDir)) {
    if (name.startsWith('online-')) fs.rmSync(path.join(outDir, name), { recursive: true, force: true });
  }
  const broker = PUBLIC ? null : await startBroker();
  const turn = await startTurn();
  const env = PUBLIC ? { FOG_CHESS_ICE: 'none' } : { FOG_CHESS_SIGNAL_URLS: broker.url, FOG_CHESS_ICE: 'none' };
  const apps = [];
  let timer;
  try {
    apps.push(await launchApp('online-host', env));
    apps.push(await launchApp('online-guest', env));
    const timeout = new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
    });
    const third = async () => {
      apps.push(await launchApp('online-third', env));
      return apps[2].electron;
    };
    await Promise.race([scenario(apps[0].electron, apps[1].electron, broker, turn, third), timeout]);
  } catch (error) {
    // What each window showed when it went wrong.
    for (const [index, app] of apps.entries()) {
      const page = await app.electron.firstWindow().catch(() => null);
      if (!page) continue;
      await page.screenshot({ path: path.join(outDir, `online-failed-${index}.png`) }).catch(() => {});
      const shown = await page
        .locator('.error, .notice')
        .allTextContents()
        .catch(() => []);
      if (shown.length > 0) console.error(`app ${index}: ${shown.join(' | ')}`);
    }
    throw error;
  } finally {
    clearTimeout(timer);
    for (const app of apps) await app.close();
    await broker?.close();
    await turn.close();
  }
}

async function scenario(hostApp, guestApp, broker, turn, launchThird) {
  const host = await hostApp.firstWindow();
  const guest = await guestApp.firstWindow();
  const consoleErrors = [];
  for (const [who, page] of [
    ['host', host],
    ['guest', guest],
  ]) {
    page.on('console', (message) => {
      if (message.type() === 'error') consoleErrors.push(`${who}: ${message.text()}`);
    });
    page.on('pageerror', (error) => consoleErrors.push(`${who}: ${error}`));
  }
  const step = (text) => console.log(`✓ ${text}`);
  const shot = async (page, name) => {
    const file = path.join(outDir, name);
    await page.screenshot({ path: file });
    console.log(`  screenshot: ${path.relative(process.cwd(), file)}`);
  };
  const move = async (page, from, to) => {
    await page.click(`[data-square="${from}"]`);
    await page.waitForSelector(`[data-square="${from}"].selected`);
    await page.click(`[data-square="${to}"]`);
    await page.waitForSelector(`[data-square="${to}"].last-mine`, { timeout: 20_000 });
  };

  for (const page of [host, guest]) {
    // The main menu shows once the app is connected to its host.
    await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
    await openPage(page, 'online');
  }

  // The host opens a fog room, playing White with 3 min + 2 s.
  await host.fill('input[name="player-name"]', 'An');
  await host.click('.online button[data-army="preset"]');
  await host.selectOption('select[name="online-variant"]', 'fog');
  await host.click('.online button[data-color="White"]');
  await host.selectOption('select[name="online-clock"]', '3+2');
  await host.click('button.create-room');
  await host.waitForSelector('[data-room-code]', { timeout: 30_000 });
  const code = await host.locator('[data-room-code]').getAttribute('data-room-code');
  check(/^[2-9A-Z]{6}$/.test(code ?? ''), `room code: got ${code}`);
  check(!broker || broker.published === 0, 'nothing should be published before a guest knocks');
  step(`host opened room ${code}`);
  await shot(host, 'online-01-room.png');

  // The guest joins with the code typed in lower case with a dash.
  await guest.fill('input[name="player-name"]', 'Bình');
  await guest.fill('input[name="room-code"]', `${code.slice(0, 3)}-${code.slice(3)}`.toLowerCase());
  await guest.click('button.join-room');
  await guest.waitForSelector('.board[data-variant="fog"]', { timeout: 60_000 });
  await host.waitForSelector('.board[data-variant="fog"]', { timeout: 20_000 });
  check(!broker || broker.published > 0, 'the offer and the answer should have gone through the broker');
  const guestTopLeft = await guest.locator('.board .square').first().getAttribute('data-square');
  check(guestTopLeft === 'h1', `guest: plays Black, expected h1 in the top-left corner, found ${guestTopLeft}`);
  check((await guest.locator('.board .square.fog').count()) === 32, 'guest: 32 squares in the fog');
  const hostSees = (await host.locator('.player-bar[data-player="Black"] .player-name').textContent()) ?? '';
  const guestSees = (await guest.locator('.player-bar[data-player="White"] .player-name').textContent()) ?? '';
  check(
    hostSees.includes('Bình') && guestSees.includes('An'),
    `names: host sees "${hostSees}", guest sees "${guestSees}"`,
  );
  check((await guest.locator('[data-clock="Black"]').textContent()) === '3:00', 'guest: Black starts with 3:00');
  step('guest joined over WebRTC: plays Black, sees its own fog, both names and clocks shown');

  // A move each way.
  await move(host, 'e2', 'e4');
  await guest.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 1);
  check(
    (await guest.locator('.move-list .move').first().textContent()) === '?',
    "guest: the host's move stays in the fog",
  );
  await move(guest, 'e7', 'e5');
  await host.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2);
  await host.waitForSelector('.clock.running[data-clock="White"]');
  step('host played e4, guest played e5; each sees the other\'s move as "?" in the fog, the clock runs');
  await shot(host, 'online-02-host-playing.png');
  await shot(guest, 'online-03-guest-playing.png');

  // Taking back in a room (roadmap 17): the host says no to the guest; then the guest lets the
  // host take e4 back, and both moves are played again.
  await guest.click('button.ask-takeback');
  await guest.waitForSelector('.takeback-pending', { timeout: 20_000 });
  await host.waitForSelector('.takeback-offer button.decline-takeback', { timeout: 20_000 });
  await shot(host, 'online-03a-takeback-asked.png');
  await host.click('.takeback-offer button.decline-takeback');
  await guest.waitForFunction(() => !document.querySelector('.takeback-pending'), null, { timeout: 20_000 });
  check(await guest.locator('button.ask-takeback').isDisabled(), 'guest: one request to take back a turn');
  await host.click('button.ask-takeback');
  await guest.waitForSelector('.takeback-offer button.accept-takeback', { timeout: 20_000 });
  await guest.click('.takeback-offer button.accept-takeback');
  for (const page of [host, guest]) {
    await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 0, null, {
      timeout: 20_000,
    });
  }
  await move(host, 'e2', 'e4');
  await guest.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 1);
  await move(guest, 'e7', 'e5');
  await host.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2);
  step('takeback in a room: the host refused the guest, then the guest let the host take e4 back');

  // Talking (roadmap 28): a ready-made phrase, then words of one's own; both sides see both.
  await guest.click('.chat-phrases button:first-child');
  await host.waitForSelector('.chat-lines [data-said-by="Black"]', { timeout: 10_000 });
  check(
    (await host.locator('.speech[data-speech="Black"]').count()) === 1,
    'chat: the words stand beside the name of the guest',
  );
  await host.fill('input[name="chat"]', 'Chúc may mắn <b>nhé</b>');
  await host.press('input[name="chat"]', 'Enter');
  await guest.waitForSelector('.chat-lines [data-said-by="White"]', { timeout: 10_000 });
  check(
    ((await guest.locator('.chat-lines [data-said-by="White"]').textContent()) ?? '').includes(
      'Chúc may mắn <b>nhé</b>',
    ),
    'chat: the words arrive as they were written',
  );
  check((await host.locator('input[name="chat"]').inputValue()) === '', 'chat: the field is empty again');
  await shot(host, 'online-03c-chat.png');
  step('chat: a phrase from the guest, an answer from the host');

  // A draw offered by the host and declined by the guest; the guest goes over the game.
  await host.click('button.offer-draw');
  await host.waitForSelector('.draw-pending', { timeout: 20_000 });
  await guest.waitForSelector('.draw-offer button.decline-draw', { timeout: 20_000 });
  await shot(guest, 'online-03b-draw-offer.png');
  await guest.click('.draw-offer button.decline-draw');
  await host.waitForFunction(() => !document.querySelector('.draw-pending'), null, { timeout: 20_000 });
  check(await host.locator('button.offer-draw').isDisabled(), 'host: one draw offer a turn');
  await guest.locator('.move-list .move').first().click();
  await guest.waitForSelector('.review-note[data-review="1"]', { timeout: 20_000 });
  check(
    (await guest.locator('.board .square.fog').count()) === 32,
    'guest: going over the game keeps the fog of that moment',
  );
  await guest.keyboard.press('End');
  await guest.waitForFunction(() => !document.querySelector('.review-note'));
  step('host offered a draw, the guest declined it; the guest went over the game in its own fog');

  // The guest resigns; both ask for a rematch and the colours swap.
  await guest.click('button.resign');
  await guest.click('button.resign');
  await host.waitForSelector('.status.finished', { timeout: 20_000 });
  check(((await host.locator('.status').textContent()) ?? '').includes('đầu hàng'), 'host: should win by resignation');
  await host.click('button.rematch');
  await guest.waitForSelector('.notice:has-text("đấu lại")', { timeout: 20_000 });
  await guest.click('button.rematch');
  await guest.waitForFunction(
    () => document.querySelector('.board .square')?.getAttribute('data-square') === 'a8',
    null,
    { timeout: 20_000 },
  );
  await host.waitForFunction(
    () => document.querySelector('.board .square')?.getAttribute('data-square') === 'h1',
    null,
    { timeout: 20_000 },
  );
  step('guest resigned, both asked for a rematch: the guest now plays White');
  await shot(guest, 'online-04-rematch.png');

  // Closing the window in the middle of a game asks first (roadmap 53), whoever's room it is.
  await closeWindow(guestApp, guest);
  await guest.waitForSelector('.quit-dialog:has-text("phòng của người khác")', { timeout: 10_000 });
  await shot(guest, 'online-04b-quit.png');
  await guest.click('.quit-stay');
  await guest.waitForSelector('.quit-dialog', { state: 'detached' });
  await host.keyboard.press('Escape');
  await host.click('.game-menu .menu-leave');
  await host.waitForSelector('.quit-dialog:has-text("chủ phòng")', { timeout: 10_000 });
  await host.keyboard.press('Escape');
  await host.waitForSelector('.quit-dialog', { state: 'detached' });
  await host.click('.menu-go-on');
  await host.waitForSelector('.game-menu', { state: 'detached' });
  step('closing the app during a game asked both first; both stayed');

  // The guest leaves: the host's room waits for a new guest again.
  await guest.click('button.leave-room');
  await host.waitForSelector('[data-room-code]', { timeout: 20_000 });
  await guest.waitForSelector('button.join-room', { timeout: 10_000 });
  step('guest left; the host is told and shows the code again');

  // No UDP for the guest's app any more: WebRTC finds no path, the game must go through the broker.
  await guestApp.evaluate(({ webContents }) => {
    for (const contents of webContents.getAllWebContents())
      contents.setWebRTCIPHandlingPolicy('disable_non_proxied_udp');
  });
  const publishedBefore = broker?.published ?? 0;
  await guest.fill('input[name="room-code"]', code);
  const joinedAt = Date.now();
  await guest.click('button.join-room');
  await guest.waitForSelector('.notice.relay[data-via="relay"]', { timeout: 90_000 });
  const relayAfter = Math.round((Date.now() - joinedAt) / 1000);
  await host.waitForSelector('.board[data-variant="fog"]', { timeout: 20_000 });
  await host.waitForFunction(() => !document.querySelector('[data-room-code]'), null, { timeout: 20_000 });
  step(`the guest could not connect directly and joined through the relay after ${relayAfter} s; its UI says so`);
  // Whoever has White moves first, whichever colours the new game gave.
  const guestIsWhite = (await guest.locator('.board .square').first().getAttribute('data-square')) === 'a8';
  const [white, black] = guestIsWhite ? [guest, host] : [host, guest];
  await move(white, 'e2', 'e4');
  await black.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 1, null, {
    timeout: 20_000,
  });
  await move(black, 'e7', 'e5');
  await white.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, {
    timeout: 20_000,
  });
  check(
    !broker || broker.published - publishedBefore > 10,
    `the game should have gone through the broker (${(broker?.published ?? 0) - publishedBefore} messages)`,
  );
  step('a move each way through the relay');
  await shot(guest, 'online-05-relay.png');
  // Black offers a draw and White accepts it.
  await black.click('button.offer-draw');
  await white.click('.draw-offer button.accept-draw', { timeout: 20_000 });
  for (const page of [white, black]) {
    await page.waitForSelector('.status.finished', { timeout: 20_000 });
    check(((await page.locator('.status').textContent()) ?? '').includes('đồng ý hòa'), 'a draw by agreement');
  }
  await white.click('.end-dialog button.end-close');
  step('Black offered a draw through the relay, White accepted: both see a draw by agreement');
  await guest.click('button.leave-room');
  await host.waitForSelector('[data-room-code]', { timeout: 30_000 });
  await guest.waitForSelector('button.join-room', { timeout: 10_000 });
  step('the relayed guest left; the host shows the code again');

  // Still without UDP, but with a TURN server of its own, reached over TCP.
  await openSettings(guest, 'more');
  await guest.fill('input[name="turnUrl"]', 'https://not-a-turn-server');
  await guest.waitForSelector('[data-turn-state="bad-address"]');
  check(await guest.locator('button.check-turn').isDisabled(), 'an address that is not one cannot be tried');
  await guest.fill('input[name="turnUrl"]', turn.url);
  await guest.fill('input[name="turnUser"]', turn.username);
  await guest.fill('input[name="turnPassword"]', 'wrong');
  await guest.click('button.check-turn');
  await guest.waitForSelector('[data-turn-check="failed"]', { timeout: 25_000 });
  check(
    turn.refused > 0 && turn.allocations === 0,
    `TURN: the wrong password should be refused (${turn.refused} refused, ${turn.allocations} lent)`,
  );
  check(
    ((await guest.locator('[data-turn-check="failed"]').textContent()) ?? '').includes('mật khẩu'),
    'TURN: the settings say the password is wrong',
  );
  await guest.fill('input[name="turnPassword"]', turn.credential);
  await guest.click('button.check-turn');
  await guest.waitForSelector('[data-turn-check="ok"]', { timeout: 25_000 });
  await guest.locator('.turn-settings').scrollIntoViewIfNeeded();
  await shot(guest, 'online-05a-turn-settings.png');
  step('the settings try a TURN server out: a bad address, a wrong password, then it works');
  await openPage(guest, 'online');
  const relayedBefore = turn.relayed;
  await guest.fill('input[name="room-code"]', code);
  await guest.click('button.join-room');
  await guest.waitForSelector('.notice.relay[data-via="turn"]', { timeout: 90_000 });
  await host.waitForSelector('.board[data-variant="fog"]', { timeout: 20_000 });
  const guestFirst = (await guest.locator('.board .square').first().getAttribute('data-square')) === 'a8';
  await move(guestFirst ? guest : host, 'd2', 'd4');
  await (guestFirst ? host : guest).waitForFunction(
    () => document.querySelectorAll('.move-list .move').length === 1,
    null,
    { timeout: 20_000 },
  );
  check(
    turn.relayed - relayedBefore > 10,
    `the game should have gone through the TURN server (${turn.relayed - relayedBefore} packets)`,
  );
  step('the guest joined through its TURN server and a move went through it');
  await guest.click('button.leave-room');
  await host.waitForSelector('[data-room-code]', { timeout: 30_000 });
  await guest.waitForSelector('button.join-room', { timeout: 10_000 });
  await guest.click('details.online-help summary');
  check(
    (await guest.locator('details.online-help').textContent())?.includes('Radmin VPN'),
    'the help should explain Radmin VPN',
  );
  await guest.locator('details.online-help').evaluate((element) => element.scrollIntoView({ block: 'start' }));
  await shot(guest, 'online-06-help.png');
  await host.click('button.leave-room');
  await host.waitForSelector('button.create-room', { timeout: 10_000 });

  // Roadmap 24: a room for three guests around a cross, in the fog. The second guest joins, the
  // creator starts without the third, whose seat becomes a bot.
  const third = await (await launchThird()).firstWindow();
  third.on('console', (message) => {
    if (message.type() === 'error') consoleErrors.push(`third: ${message.text()}`);
  });
  third.on('pageerror', (error) => consoleErrors.push(`third: ${error}`));
  await third.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
  await openPage(third, 'online');
  await host.click('.online .army-list [data-army="classic"]');
  await host.click('.online [data-rule="fog"]');
  await host.click('[data-count-field="online-sides"] [data-count-value="4"]');
  await host.click('[data-count-field="guests"] [data-count-value="3"]');
  check(
    (await host.locator('.seats-summary[data-guests="3"][data-bots="0"]').count()) === 1,
    'room of four: three guests and no bot',
  );
  await shot(host, 'online-07-room-of-four.png');
  await host.click('.online button[data-color="White"]');
  await host.click('button.create-room');
  await host.waitForSelector('[data-room-code]', { timeout: 30_000 });
  const second = await host.locator('[data-room-code]').getAttribute('data-room-code');
  await guest.fill('input[name="room-code"]', second);
  await guest.click('button.join-room');
  await guest.waitForSelector('.room-header[data-free="2"]', { timeout: 90_000 });
  check((await guest.locator('.board').count()) === 0, 'room of four: the guest waits without a game');
  await third.fill('input[name="player-name"]', 'Chi');
  await third.fill('input[name="room-code"]', second);
  await third.click('button.join-room');
  await third.waitForSelector('.room-header[data-free="1"]', { timeout: 60_000 });
  await host.waitForSelector('.room-person[data-person="Red"]', { timeout: 20_000 });
  check((await host.locator('.room-person').count()) === 3, 'room of four: three people are listed');
  await shot(host, 'online-08-waiting.png');
  await host.click('button.start-room');
  for (const page of [host, guest, third])
    await page.waitForSelector('.board[data-variant="classic_fog-cross-12"]', { timeout: 30_000 });
  check(
    ((await host.locator('.player-bar[data-player="Blue"] .player-name').textContent()) ?? '').includes('alphabeta'),
    'room of four: the free seat is a bot',
  );
  check(
    (await third.locator('.player-bar.you[data-player="Red"]').count()) === 1,
    'room of four: the third app plays Red',
  );
  await move(host, 'e2', 'e3');
  await guest.waitForSelector('.status:has-text("Tới lượt bạn")', { timeout: 20_000 });
  await move(guest, 'b5', 'c5');
  await third.waitForSelector('.status:has-text("Tới lượt bạn")', { timeout: 20_000 });
  check(
    (await third.locator('.move-list .move').allTextContents()).every((text) => text === '?'),
    'room of four: Red does not read the moves in the fog',
  );
  await shot(third, 'online-09-third.png');
  step(
    'a room for three guests: two joined and waited, the creator started, a bot took the last seat; moves go to all',
  );
  // The creator puts the third player out: it is told so, the others play on.
  await host.click('.room-person[data-person="Red"] button.remove-guest');
  await host.click('.room-person[data-person="Red"] button.remove-guest');
  await third.waitForSelector('.notice.warning:has-text("mời bạn ra")', { timeout: 20_000 });
  await host.waitForSelector('.player-bar.out[data-player="Red"]', { timeout: 20_000 });
  check((await host.locator('.status.finished').count()) === 0, 'room of four: the game goes on without Red');
  step('the creator put the third player out: its side is out, the game goes on');

  // Roadmap 39: it comes back to watch. The game is in the fog, so it sees the map and no piece until a
  // player lets it look on; the game goes on around it.
  await third.click('button.leave-room');
  await third.waitForSelector('button.watch-room', { timeout: 10_000 });
  await third.fill('input[name="room-code"]', second);
  await third.click('button.watch-room');
  await third.waitForSelector('.room-watchers[data-watching="yes"]', { timeout: 60_000 });
  await third.waitForSelector('.board[data-variant="classic_fog-cross-12"]', { timeout: 20_000 });
  check((await third.locator('.board .piece').count()) === 0, 'watching: no piece is shown in the fog');
  check((await third.locator('.watch-hidden[data-shown="no"]').count()) === 1, 'watching: the page says why');
  for (const button of ['resign', 'offer-draw', 'ask-takeback'])
    check((await third.locator(`button.${button}`).count()) === 0, `watching: no button ${button}`);
  await host.waitForSelector('.room-watchers [data-watcher]', { timeout: 20_000 });
  await shot(third, 'online-09a-watching-fog.png');
  await host.check('input[name="show-watchers"]');
  await third.click('[data-watch-from="White"]');
  await third.waitForSelector('.watch-hidden[data-shown="yes"]', { timeout: 20_000 });
  const boardOf = (page) =>
    page.locator('.board .piece').evaluateAll((pieces) =>
      pieces
        .map((piece) => `${piece.closest('[data-square]').dataset.square} ${piece.dataset.kind}`)
        .sort()
        .join(', '),
    );
  await third.waitForFunction(() => document.querySelectorAll('.board .piece').length > 10, null, { timeout: 20_000 });
  check((await boardOf(third)) === (await boardOf(host)), 'watching: exactly what White sees');
  await third.click('[data-watch-from="Black"]');
  await third.waitForFunction(() => document.querySelectorAll('.board .piece').length === 0, null, { timeout: 20_000 });
  await third.click('[data-watch-from="White"]');
  await third.waitForFunction(() => document.querySelectorAll('.board .piece').length > 10, null, { timeout: 20_000 });
  await shot(third, 'online-09b-watching-white.png');
  await shot(host, 'online-09c-watched.png');
  // What it says does not reach the players while the game is on.
  await third.fill('input[name="chat"]', 'Coi chừng cột b!');
  await third.press('input[name="chat"]', 'Enter');
  await third.waitForSelector('.chat-lines [data-said-by="watcher"]', { timeout: 10_000 });
  await host.click('.chat-phrases button:first-child');
  await third.waitForSelector('.chat-lines [data-said-by="White"]', { timeout: 10_000 });
  check(
    (await host.locator('.chat-lines [data-said-by="watcher"]').count()) === 0,
    'watching: the players do not read what a spectator says',
  );
  step(
    'a spectator came in during the game: nothing of the fog, then what White sees once White allowed it; its words stay among spectators',
  );
  await host.click('button.leave-room');
  await guest.waitForSelector('.notice.warning', { timeout: 20_000 });
  await third.waitForSelector('.notice.warning', { timeout: 20_000 });

  // Roadmap 31: each player bans a piece, then the guest brings an army of its own.
  await guest.click('button.leave-room');
  await guest.waitForSelector('button.join-room', { timeout: 10_000 });
  await host.waitForSelector('button.create-room', { timeout: 10_000 });
  await host.click('[data-count-field="online-sides"] [data-count-value="2"]');
  if (await host.locator('.online [data-rule="fog"] input').isChecked()) await host.click('.online [data-rule="fog"]');
  await host.selectOption('select[name="online-board"]', 'square-8');
  // Roadmap 36: the map of the room, with much mud and nothing in the way of a piece.
  await host.click('.online [data-rule="terrain"]');
  for (const [tile, amount] of [
    ['rock', 0],
    ['water', 0],
    ['mud', 200],
  ])
    await host.click(`.online [data-rule-amounts="terrain"] [data-rule-tile="${tile}"] [data-amount="${amount}"]`);
  await host.locator('.online [data-rule-amounts="terrain"]').scrollIntoViewIfNeeded();
  await shot(host, 'online-10a-room-map.png');
  await host.click('details.room-lineup summary');
  await host.click('.room-lineup [data-prepare-kind="army"]');
  await host.waitForSelector('.room-lineup [data-army-cost]');
  await host.click('.room-lineup [data-army-tool="ordinary"]');
  await host.click('.room-lineup [data-own-armies="true"]');
  await host.click('.room-lineup [data-bans="1"]');
  await host.click('.online button[data-color="White"]');
  await shot(host, 'online-10-room-armies.png');
  await host.click('button.create-room');
  await host.waitForSelector('[data-room-code]', { timeout: 30_000 });
  const armies = await host.locator('[data-room-code]').getAttribute('data-room-code');
  await guest.fill('input[name="room-code"]', armies);
  await guest.click('button.join-room');
  await guest.waitForSelector('.room-draft[data-room-draft="banning"]', { timeout: 90_000 });
  await host.waitForSelector('.room-draft [data-palette="queen"]', { timeout: 20_000 });
  check(
    (await guest.locator('.room-draft [data-draft-ban]').count()) === 0,
    'room draft: the guest waits for the creator to ban',
  );
  check((await guest.locator('.board:visible').count()) === 0, 'room draft: no board before the game');
  await host.click('.room-draft [data-palette="queen"]');
  await host.click('.room-draft [data-draft-ban]');
  await guest.waitForSelector('.room-draft [data-palette="rook"]', { timeout: 20_000 });
  await guest.click('.room-draft [data-palette="rook"]');
  await shot(guest, 'online-11-room-ban.png');
  await guest.click('.room-draft [data-draft-ban]');
  for (const page of [host, guest]) {
    await page.waitForSelector('.room-draft[data-room-draft="arming"]', { timeout: 20_000 });
    check(
      (await page.locator('[data-banned="queen"]').count()) === 1 &&
        (await page.locator('[data-banned="rook"]').count()) === 1,
      'room draft: both bans are shown to both',
    );
  }
  step('room with bans: the creator banned the queen, then the guest the rook, each on their turn');
  // The creator's ordinary army has banned pieces: it changes them, then is ready.
  check(
    await host.locator('.room-draft [data-bring-army]').isDisabled(),
    'room draft: an army with a banned piece cannot be brought',
  );
  await host.click('.room-draft [data-army-tool="swap"]');
  await host.click('.room-draft [data-bring-army]:not([disabled])');
  await guest.waitForSelector('.room-person[data-person="White"] .room-ready[data-ready="yes"]', { timeout: 20_000 });
  // The guest draws an army of its own and brings it: the game starts with both.
  await guest.click('.room-draft [data-army-tool="random"]');
  await guest.waitForFunction(() => document.querySelector('.room-draft [data-army-cost]') !== null);
  await shot(guest, 'online-12-room-army.png');
  await guest.click('.room-draft [data-bring-army]:not([disabled])');
  for (const page of [host, guest]) await page.waitForSelector('.board[data-variant]:visible', { timeout: 30_000 });
  const piecesOf = (page, side) =>
    page.evaluate((color) => {
      const out = {};
      for (const piece of document.querySelectorAll(`.board .piece.${color}`))
        out[piece.closest('[data-square]').dataset.square] = piece.dataset.kind;
      return out;
    }, side);
  // The guest's board is turned around, so the squares come in another order: compare them sorted.
  const sorted = (pieces) => JSON.stringify(Object.entries(pieces).sort(([a], [b]) => a.localeCompare(b)));
  const [hostWhite, hostBlack, guestBlack] = [
    await piecesOf(host, 'white'),
    await piecesOf(host, 'black'),
    await piecesOf(guest, 'black'),
  ];
  check(
    sorted(hostBlack) === sorted(guestBlack),
    `room armies: the creator sees the guest's army as it is (${JSON.stringify(hostBlack)} / ${JSON.stringify(guestBlack)})`,
  );
  const kinds = [...Object.values(hostWhite), ...Object.values(hostBlack)];
  check(
    !kinds.includes('queen') && !kinds.includes('rook'),
    `room armies: no banned piece in the game (${kinds.join(', ')})`,
  );
  const mirrored = Object.fromEntries(
    Object.entries(hostWhite).map(([square, kind]) => [`${square[0]}${9 - Number(square.slice(1))}`, kind]),
  );
  check(sorted(mirrored) !== sorted(hostBlack), "room armies: the guest plays its own army, not the creator's");
  const mapOf = (page) =>
    page
      .locator('.board .square[data-tile]')
      .evaluateAll((cells) => cells.map((cell) => `${cell.dataset.square} ${cell.dataset.tile}`).sort());
  const [hostMap, guestMap] = [await mapOf(host), await mapOf(guest)];
  check(
    hostMap.length > 0 && hostMap.every((entry) => entry.endsWith(' mud')),
    `room map: only mud, found ${hostMap.join(', ')}`,
  );
  check(JSON.stringify(hostMap) === JSON.stringify(guestMap), 'room map: the guest plays on the same map');
  await shot(host, 'online-13-room-armies-game.png');
  step('the creator swapped its banned pieces, the guest brought an army of its own: the game started with both');

  // Roadmap 35: the creator saves the game after a move each way and closes the room; the same two
  // people play it on in a new one.
  const anyMove = async (page, side) => {
    for (const square of await page
      .locator(`.board .piece.${side}`)
      .evaluateAll((pieces) => pieces.map((piece) => piece.closest('[data-square]').dataset.square))) {
      await page.click(`[data-square="${square}"]`);
      const target = page.locator('.board .square.target:not(.capture)').first();
      if ((await target.count()) === 0) continue;
      const to = await target.getAttribute('data-square');
      await page.click(`[data-square="${to}"]`);
      await page.waitForSelector(`[data-square="${to}"].last-mine`, { timeout: 20_000 });
      return;
    }
    throw new Error(`no ${side} piece can move`);
  };
  const listed = (page, count) =>
    page.waitForFunction((moves) => document.querySelectorAll('.move-list .move').length === moves, count, {
      timeout: 20_000,
    });
  await anyMove(host, 'white');
  await listed(guest, 1);
  await anyMove(guest, 'black');
  await listed(host, 2);
  check((await guest.locator('button.save-game').count()) === 0, 'saving: only the creator of the room can');
  await unfold(host, 'details.game-tools');
  await host.click('button.save-game');
  await host.fill('input[name="save-name"]', 'Ván với Bình');
  await host.click('button.save-confirm');
  await host.waitForSelector('.notice:has-text("Ván với Bình")', { timeout: 10_000 });
  const before = [sorted(await piecesOf(host, 'white')), sorted(await piecesOf(host, 'black'))];
  await host.click('button.leave-room');
  await guest.waitForSelector('.notice.warning', { timeout: 20_000 });
  await guest.click('button.leave-room');
  await guest.waitForSelector('button.join-room', { timeout: 10_000 });
  await openPage(host, 'saves');
  const saved = host.locator('.save-item', { hasText: 'Ván với Bình' });
  await saved.waitFor({ timeout: 10_000 });
  check(
    ((await saved.locator('.save-guests').textContent()) ?? '').includes('Bình'),
    'saves: a game of a room names the guest',
  );
  check((await saved.locator('button.load-save').count()) === 0, 'saves: it is not opened as a game of this computer');
  await shot(host, 'online-14-saved-room.png');
  await saved.locator('button.resume-save').click();
  await host.waitForSelector('[data-room-code]', { timeout: 30_000 });
  await host.waitForSelector('.room-awaits:has-text("Bình")', { timeout: 10_000 });
  await shot(host, 'online-15-resumed-room.png');
  const again = await host.locator('[data-room-code]').getAttribute('data-room-code');
  check(again !== armies, 'a resumed game has a room code of its own');
  await guest.fill('input[name="room-code"]', again);
  await guest.click('button.join-room');
  for (const page of [host, guest]) {
    await page.waitForSelector('.board[data-variant]:visible', { timeout: 90_000 });
    await listed(page, 2);
    check(
      sorted(await piecesOf(page, 'white')) === before[0] && sorted(await piecesOf(page, 'black')) === before[1],
      'a resumed game goes on from the same position',
    );
  }
  check(
    (await guest.locator('.player-bar.you[data-player="Black"]').count()) === 1,
    'a resumed game: the guest has its own side back',
  );
  await anyMove(host, 'white');
  await listed(guest, 3);
  await shot(guest, 'online-16-resumed-game.png');
  step(
    'the creator saved the game, closed the room and opened the save in a new one: the guest got its side back and the game goes on',
  );
  await host.click('button.leave-room');
  await guest.waitForSelector('.notice.warning', { timeout: 20_000 });

  const errors = [
    ...(await host.locator('.error').allTextContents()),
    ...(await guest.locator('.error').allTextContents()),
  ];
  check(errors.length === 0, `the UI shows an error: ${errors.join(' | ')}`);
  check(consoleErrors.length === 0, `console errors: ${consoleErrors.join(' | ')}`);
  step('no error in either UI or console');
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('\nonline UI test passed'),
    (error) => {
      console.error(`\nonline UI test FAILED: ${error.stack ?? error.message}`);
      process.exitCode = 1;
    },
  );
}
