// UI test of roadmap 39: a position and an army set up by hand on a hexagon and on the board of three
// kingdoms, water on that board (the rule "River" and the ready-made variant with a tide), and a hint
// that names several moves in the fog. Roadmap 40: octagons, diamonds and rings, the schedule of the
// portals that move, portals and rocks drawn from the seed, and skilled guests among the troops of Cờ
// Tư Lệnh. Roadmap 41: round boards, and circular chess on a ring. Roadmap 43: Byzantine chess.
// Roadmap 44: pieces that lie face down, in xiangqi, in chess and as a rule on the board of shogi.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/boards.mjs
import fs from 'node:fs';
import path from 'node:path';
import { launchApp, openPage, outDir, rerunUnderXvfb, showStep, unfold } from './launch.mjs';

const TIMEOUT_MS = 420_000;
const shotsDir = path.join(outDir, 'boards');

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function run() {
  fs.rmSync(shotsDir, { recursive: true, force: true });
  fs.rmSync(path.join(outDir, 'profile-boards'), { recursive: true, force: true });
  fs.mkdirSync(shotsDir, { recursive: true });
  const app = await launchApp('profile-boards');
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

  /** The first step of the setup, whether or not a game is on the board. */
  const openGames = async () => {
    await openPage(page, 'play');
    if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
  };
  const go = async (name) => {
    await showStep(page, name);
    await page.waitForSelector(`[data-setup-step="${name}"]`);
  };
  /** Chess on another board, up to the step that sets the pieces out. */
  const prepareOn = async (board, sides) => {
    await openGames();
    await page.click('[data-game="chess"]');
    await page.waitForSelector('[data-setup-step="level"]');
    await go('players');
    await page.click(`[data-count-field="sides"] [data-count-value="${sides}"]`);
    await go('board');
    await page.click(`button[data-board="${board}"]`);
    await go('prepare');
  };
  const start = async ({ seed } = {}) => {
    if ((await count('[data-setup-step="level"]')) === 0) await go('level');
    await page.selectOption('select[name="bot"]', 'random');
    await page.click('.setup button[data-color="White"]');
    await page.selectOption('select[name="clock"]', 'none');
    if (seed !== undefined) {
      await unfold(page, 'details.advanced:not(.seat-bots)');
      await page.fill('details.advanced:not(.seat-bots) input', seed);
    }
    await page.click('button.start-game');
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
  const place = async (color, piece, square) => {
    await page.click(`[data-position-color="${color}"]`);
    await page.fill('.palette input', piece);
    await page.click(`[data-palette="${piece}"]`);
    await page.click(`.position-editor [data-square="${square}"]`);
    // Put down again, for the next one to be picked up.
    await page.click(`[data-palette="${piece}"]`);
  };
  const checked = async (pieces) => {
    await page.click('[data-position-check]');
    await page.waitForSelector('[data-position-valid]');
    const verdict = (await page.locator('[data-position-valid]').textContent()) ?? '';
    check((await count('[data-position-valid="true"]')) === 1, `position: refused with "${verdict}"`);
    check((await count(`[data-position-pieces="${pieces}"]`)) === 1, `position: ${pieces} pieces on the board`);
  };
  const water = '.stage .board.kingdoms .square:is(.tile-river_east, .tile-river_west)';

  await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });

  // ---------- positions ----------
  await prepareOn('hex-11', 2);
  await page.click('[data-prepare-kind="position"]');
  await page.click('[data-position-tool="clear"]');
  await place('White', 'hex_king', 'f1');
  await place('White', 'hex_rook', 'b6');
  await place('Black', 'hex_king', 'f11');
  await place('Black', 'hex_knight', 'j6');
  await checked(4);
  await shot('01-position-hexagon.png');
  await start();
  check(
    (await count('.stage .board.hex')) === 1 && (await count('.stage .board .piece')) === 4,
    'position: a game on a hexagon starts from it',
  );
  await press('b6');
  await page.waitForSelector('.stage [data-square="j6"].capture');
  await shot('02-position-hexagon-game.png');
  step('a position set up by hand on a hexagon');

  await prepareOn('kingdoms', 3);
  await page.click('[data-prepare-kind="position"]');
  await page.click('[data-position-tool="clear"]');
  await place('White', 'kingdom_general', 'e1');
  await place('White', 'chariot', 'c5');
  await place('Black', 'kingdom_general', 'd6');
  await place('Black', 'horse', 'b10');
  await place('Red', 'kingdom_general', 'f11');
  await place('Red', 'cannon', 'h13');
  await checked(6);
  await shot('03-position-kingdoms.png');
  await start();
  check(
    (await count('.stage .board.kingdoms')) === 1 && (await count('.stage .board .piece')) === 6,
    'position: a game of three kingdoms starts from it',
  );
  step('a position set up by hand on the board of three kingdoms');

  // ---------- an army on a hexagon ----------
  await prepareOn('hex-11', 2);
  await page.click('[data-prepare-kind="army"]');
  await page.waitForSelector('.builder .board.hex');
  await page.click('[data-army-tool="ordinary"]');
  await page.click('[data-army-tool="random"]');
  await page.waitForFunction(() => document.querySelectorAll('.builder .board .piece').length > 0);
  check((await count('[data-fault]')) === 0, 'army: the random army of a hexagon keeps to the rules');
  await shot('04-army-hexagon.png');
  const brought = await count('.builder .board .piece');
  await page.click('[data-others="same"]');
  await start();
  check(
    (await count('.stage .board.hex')) === 1 && (await count('.stage .board .piece.white')) === brought,
    'army: the army built for a hexagon stands on it',
  );
  await shot('05-army-hexagon-game.png');
  step('an army built for a hexagon, and the bot brought the same');

  // ---------- water on the board of three kingdoms ----------
  await openGames();
  await page.click('[data-game="kingdoms"]');
  await page.waitForSelector('[data-setup-step="level"]');
  await go('rules');
  await page.click('[data-rule="river"]');
  await start({ seed: '3' });
  await page.waitForSelector('.board[data-variant="classic_river-kingdoms"]');
  check((await count(water)) === 18, `river: six points of water in every half, found ${await count(water)}`);
  const halves = await page
    .locator('.stage .board.kingdoms .tile-river_east > .terrain')
    .evaluateAll((arrows) => [...new Set(arrows.map((arrow) => arrow.style.rotate))].sort().join(' '));
  check(halves === '0deg 120deg 240deg', `river: the arrows turn with the halves, found "${halves}"`);
  await shot('06-kingdoms-river.png');
  step('Cờ Tam Quốc with a river: water behind the soldiers of every kingdom, its arrows turned with the halves');

  await openGames();
  await page.click('[data-games-preset]');
  await page.selectOption('select[name="variant"]', 'red-cliffs');
  await start({ seed: '3' });
  await page.waitForSelector('.board[data-variant="red-cliffs"]');
  check((await count(water)) === 0, 'red cliffs: dry at the start');
  // Ten rounds of a chariot going up and down: the water rises after thirty moves.
  for (let round = 0; round < 10; round += 1) {
    const [from, to] = round % 2 ? ['a2', 'a1'] : ['a1', 'a2'];
    await move(from, to);
  }
  check(
    (await count(water)) === 18,
    `red cliffs: the banks are flooded after thirty moves, found ${await count(water)}`,
  );
  await shot('07-red-cliffs.png');
  step('Trận Xích Bích: the banks of the three kingdoms are flooded after thirty moves');

  // ---------- boards of other shapes (roadmap 40) ----------
  const holes = '.stage .board .square.hole';
  const onBoard = async (board, sides, rules = []) => {
    await openGames();
    await page.click('[data-game="chess"]');
    await page.waitForSelector('[data-setup-step="level"]');
    await go('rules');
    for (const rule of rules) await page.click(`[data-rule="${rule}"]`);
    await go('players');
    await page.click(`[data-count-field="sides"] [data-count-value="${sides}"]`);
    await go('board');
    await page.click(`button[data-board="${board}"]`);
  };
  await onBoard('octagon-10', 2);
  await go('board');
  await page.locator('button[data-board="ring-12"]').scrollIntoViewIfNeeded();
  await shot('09-boards-two.png');
  await start({ seed: '5' });
  check((await count(holes)) === 12, `octagon: three squares cut from every corner, found ${await count(holes)}`);
  await shot('10-octagon.png');
  await onBoard('diamond-12', 2);
  await start({ seed: '5' });
  check((await count(holes)) === 60, `diamond: fifteen squares cut from every corner, found ${await count(holes)}`);
  // Every row and column is named, on the first square that is there.
  const labels = async (kind) => (await page.locator(`.stage .board .coord.${kind}`).allTextContents()).join(' ');
  check(
    (await labels('rank')) === '12 11 10 9 8 7 6 5 4 3 2 1',
    `diamond: all the ranks are named, found "${await labels('rank')}"`,
  );
  check(
    (await labels('file')).split(' ').sort().join('') === 'abcdefghijkl',
    `diamond: all the files are named, found "${await labels('file')}"`,
  );
  await shot('11-diamond.png');
  await onBoard('ring-12', 2);
  await start({ seed: '5' });
  check(
    (await count(holes)) === 24,
    `ring: a hole of twelve squares, and three at every corner, found ${await count(holes)}`,
  );
  await shot('12-ring.png');
  await onBoard('octagon-14', 4);
  await go('board');
  await shot('13-boards-four.png');
  await start({ seed: '5' });
  await shot('14-octagon-four.png');
  await onBoard('diamond-16', 4);
  await start({ seed: '5' });
  await shot('15-diamond-four.png');
  await onBoard('ring-14', 4);
  await start({ seed: '5' });
  check((await count('.stage .board .piece')) === 64, 'ring: four armies of sixteen');
  await shot('16-ring-four.png');
  step('octagons, diamonds and rings for two and for four');

  // ---------- round boards (roadmap 41) ----------
  await prepareOn('round-18', 2);
  await shot('25-round-prepare.png');
  await page.click('[data-prepare-kind="position"]');
  await page.click('[data-position-tool="clear"]');
  await place('White', 'king', 'd1');
  await place('White', 'rook', 'b3');
  await place('White', 'pawn', 'q2');
  await place('Black', 'king', 'n1');
  await place('Black', 'knight', 'k2');
  await checked(5);
  await shot('26-round-position.png');
  await start({ seed: '5' });
  check((await count('.stage .board.round')) === 1, 'round: a board of rings and sectors');
  check(
    (await count('.stage .board .square')) === 68,
    `round: 72 cells but for two gaps of two, found ${await count('.stage .board .square')}`,
  );
  await press('b3');
  // Inwards, over the middle, and out again in the sector across.
  await page.waitForSelector('.stage [data-square="k2"].capture');
  await shot('27-round-over-the-middle.png');
  await press('k2');
  await page.waitForSelector('.stage [data-square="k2"].last-mine');
  await settled();
  // Among the sectors of the other player forward is outwards, and the rim is the last rank.
  await press('q2');
  await press('q1');
  await page.waitForSelector('.promotion [data-promotion="queen"]');
  await shot('28-round-promotion.png');
  await page.click('.promotion [data-promotion="queen"]');
  await page.waitForSelector('.stage [data-square="q1"].last-mine');
  await settled();
  await onBoard('round-22', 2, ['terrain', 'objects']);
  await go('board');
  await page.locator('button[data-board="round-22"]').scrollIntoViewIfNeeded();
  await shot('29-boards-round.png');
  await start({ seed: '5' });
  check((await count('.stage .board .piece')) === 40, 'round: two armies of twenty');
  await shot('30-round-terrain.png');
  await onBoard('round-20-4', 4, ['fog']);
  await start({ seed: '5' });
  check(
    (await count('.stage .board .piece')) === 12,
    `round: only the own army of twelve shows in the fog, found ${await count('.stage .board .piece')}`,
  );
  check((await count('.stage .board .square.fog')) > 40, 'round: most of the board lies in the fog');
  await shot('31-round-fog-four.png');
  step('round boards: over the middle, a promotion at the far rim, terrain, and four players in the fog');

  await openGames();
  await page.click('[data-games-preset]');
  await page.selectOption('select[name="variant"]', 'circular');
  await start();
  await page.waitForSelector('.board[data-variant="circular"]');
  check((await count('.stage .board .square')) === 64, 'circular chess: a ring of 64 cells');
  await move('f1', 'g1');
  await shot('32-circular.png');
  step('circular chess: the pawns go round the ring');

  // ---------- Byzantine chess (roadmap 43) ----------
  // Two pawns of White went round the ring opposite ways and block each other: Black lifts them, at
  // no cost, and then moves. Everybody else still stands, so the game goes on.
  await openPage(page, 'saves');
  await page.click('.import-game');
  await page.fill(
    'textarea[name="import-text"]',
    '[VariantId "byzantine"]\n\nTb3 Lj1 Ta3 Lo1 Tp3 o2 Txo2 No3 Txn3 Tj4 Tm3+ Kk4 Tl3+ Kl4 Txk2 Ll3 g2 Tj1 h2 Ti1 i2 Th1 j2 *',
  );
  await page.click('.import-dialog [data-side="Black"]');
  await page.click('button.import-start');
  await page.waitForSelector('.stage .board[data-variant="byzantine"]:visible', { timeout: 30_000 });
  await page.waitForSelector('button.lift-action[data-lift="j2"]');
  const offer = (await page.locator('.lift-action').textContent()) ?? '';
  check(offer.includes('j2, k2'), `Byzantine chess: the button names both pawns, found "${offer}"`);
  await page.hover('.lift-action');
  await page.waitForFunction(() => document.querySelectorAll('.stage .board .square.highlighted').length === 2);
  await shot('33-byzantine-blocked-pawns.png');
  const before = await count('.stage .board .piece');
  await page.click('.lift-action');
  await page.waitForFunction((left) => document.querySelectorAll('.stage .board .piece').length === left, before - 2);
  check((await count('.lift-action')) === 0, 'Byzantine chess: nothing is left to lift');
  check((await count('.stage .board .square.highlighted')) === 0, 'Byzantine chess: the marks went with the pawns');
  await move('h1', 'g1');
  const record = (await page.locator('.move-list').textContent()) ?? '';
  check(record.includes('~j2k2'), 'Byzantine chess: the lift stands in the list of moves');
  await shot('34-byzantine-lifted.png');
  step('Byzantine chess: two pawns that block each other are lifted, and the turn goes on');

  // The guide draws every board in its own shape, not as a grid.
  await openPage(page, 'guide');
  await page.click('[data-guide-tab="maps"]');
  for (const [id, shape, cells] of [
    ['circular', 'round', 64],
    ['scattered-hex', 'hex', 91],
    ['red-cliffs', 'kingdoms', 135],
  ]) {
    await page.click(`button[data-map="${id}"]`);
    await page.waitForSelector(`.mini-board.${shape}[data-variant="${id}"]`);
    const drawn = await count('.map-page .mini-board .square');
    check(drawn === cells, `guide: ${id} should show ${cells} cells, found ${drawn}`);
  }
  await shot('35-guide-shapes.png');
  step('guide: a ring, a hexagon and three kingdoms keep their shape');

  // ---------- pieces that lie face down (roadmap 44) ----------
  const down = '.stage .board .piece[data-facedown]';
  await openGames();
  await page.locator('[data-game="facedown"]').scrollIntoViewIfNeeded();
  await shot('36-facedown-card.png');
  await page.click('[data-game="facedown"]');
  await page.waitForSelector('[data-setup-step="level"]');
  await start({ seed: '5' });
  await page.waitForSelector('.board[data-variant="xiangqi-facedown"]');
  check((await count(down)) === 30, `facedown: all but the two generals lie face down, found ${await count(down)}`);
  check(
    (await count('.stage .board .piece[data-kind="general"]:not([data-facedown])')) === 2,
    'facedown: the generals lie up',
  );
  check(
    (await count('[data-facedown-panel] [data-under]')) === 2,
    'facedown: what is left to turn up is listed for both sides',
  );
  await page.hover('.stage [data-square="b3"]');
  await page.waitForSelector('.piece-inspector[data-inspect="cannon"] [data-under]');
  await shot('37-facedown-xiangqi.png');
  // The soldier's square: it goes one step like a soldier, and shows what it is.
  await move('e4', 'e5');
  check(
    (await count('.stage [data-square="e5"] .piece[data-facedown]')) === 0,
    'facedown: the piece that moved is turned up',
  );
  check((await count(down)) === 28, `facedown: one piece of each side is turned up, found ${await count(down)}`);
  const turned = (await page.locator('.move-list .move').first().textContent()) ?? '';
  check(/\(.\)/.test(turned), `facedown: the list says what was turned up, found "${turned}"`);
  await shot('38-facedown-turned-up.png');
  await page.click('button.resign');
  await page.click('button.resign.danger');
  await page.waitForSelector('.stage .board .square.was-down');
  check(
    (await count(down)) === 0 && (await count('.stage .board .square.was-down')) === 28,
    'facedown: the end of the game shows what every piece was',
  );
  await shot('39-facedown-over.png');
  await openGames();
  await page.click('[data-game="facedown"]');
  await page.waitForSelector('[data-setup-step="level"]');
  await go('game');
  await page.click('[data-game-kind="standard-facedown"]');
  await page.waitForSelector('[data-setup-step="level"]');
  await start({ seed: '5' });
  await page.waitForSelector('.board[data-variant="standard-facedown"]');
  check((await count(down)) === 30, `facedown: all but the two kings lie face down, found ${await count(down)}`);
  await move('b1', 'c3');
  await shot('40-facedown-chess.png');
  // As a rule, over the pieces of another game and under the fog.
  await openGames();
  await page.click('[data-game="shogi"]');
  await page.waitForSelector('[data-setup-step="level"]');
  await go('rules');
  await page.locator('[data-rule="facedown"]').scrollIntoViewIfNeeded();
  await page.click('[data-rule="facedown"]');
  await page.click('[data-rule="fog"]');
  await shot('41-facedown-rule.png');
  await start({ seed: '5' });
  check((await count(down)) === 19, `facedown: the own army but the king, found ${await count(down)}`);
  await shot('42-facedown-shogi-fog.png');
  step('pieces face down: xiangqi and chess, turned up as they move and at the end, and as a rule of shogi in the fog');

  // ---------- the portals go round as the player likes ----------
  await onBoard('square-10', 2, ['wander']);
  await go('rules');
  const wander = '[data-rule-amounts="wander"]';
  check(
    (await count(`${wander} [data-amount-of="stops"] [data-amount="4"].active`)) === 1,
    'portals: four places as a rule',
  );
  check(
    (await count(`${wander} [data-amount-of="every"] [data-amount="10"].active`)) === 1,
    'portals: every ten moves as a rule',
  );
  await page.click(`${wander} [data-amount-of="stops"] [data-amount="2"]`);
  await page.click(`${wander} [data-amount-of="every"] [data-amount="4"]`);
  await page.locator(wander).scrollIntoViewIfNeeded();
  await shot('17-portal-schedule.png');
  await start({ seed: '5' });
  const gates = () =>
    page.locator('.stage .board .square[data-portal]').evaluateAll((squares) =>
      squares
        .map((square) => square.getAttribute('data-square'))
        .sort()
        .join(' '),
    );
  const first = await gates();
  await move('a2', 'a3');
  check((await gates()) === first, 'portals: still where they were after two moves');
  await move('a3', 'a4');
  const second = await gates();
  check(second !== first, `portals: elsewhere after four moves, still on ${second}`);
  await move('b2', 'b3');
  await move('b3', 'b4');
  check((await gates()) === first, 'portals: back where they were after eight');
  await shot('18-portals-back.png');
  await onBoard('square-10', 2, ['wander']);
  await go('rules');
  await page.click(`${wander} [data-amounts-reset]`);
  check(
    (await count(`${wander} [data-amount-of="stops"] [data-amount="4"].active`)) === 1,
    'portals: back to four places',
  );
  check((await count(`${wander} [data-amounts-reset]`)) === 0, 'portals: nothing left to set back');
  step('portals that move: two places, every four moves');

  // ---------- portals and rocks drawn from the seed ----------
  for (const [variant, file] of [
    ['scattered-gates', '19-scattered-gates.png'],
    ['scattered-gates-hex', '20-scattered-gates-hex.png'],
  ]) {
    await openGames();
    await page.click('[data-games-preset]');
    await page.selectOption('select[name="variant"]', variant);
    await start({ seed: '7' });
    await page.waitForSelector(`.board[data-variant="${variant}"]`);
    check((await count('.stage .board .square[data-portal]')) > 0, `${variant}: there are portals`);
    await shot(file);
  }
  step('portals, their stops and rocks that rise, drawn from the seed on squares and on a hexagon');

  // ---------- guests with skills among the troops ----------
  await prepareOn('commander', 2);
  await page.click('[data-prepare-kind="position"]');
  await page.click('[data-position-tool="clear"]');
  await place('White', 'commander', 'e1');
  await place('White', 'pawn', 'd11');
  await place('White', 'trickster', 'd4');
  await place('White', 'tank', 'f6');
  await place('White', 'cannon', 'h3');
  await place('Black', 'commander', 'g12');
  await place('Black', 'infantry', 'h5');
  await place('Black', 'missile', 'h9');
  await checked(8);
  await shot('21-guests-position.png');
  await start({ seed: '5' });
  await press('h3');
  await page.waitForSelector('.stage [data-square="h9"].capture');
  await shot('22-guests-cannon.png');
  await press('h3');
  await press('d4');
  await press('f6');
  await page.waitForSelector('.unit-chooser');
  const swap = (await page.locator('.unit-chooser .unit-option').first().textContent()) ?? '';
  check(swap.includes('đổi chỗ với'), `guests: the trickster changes places, found "${swap}"`);
  await shot('23-guests-swap.png');
  await page.click('.unit-chooser .unit-cancel');
  // The trickster is still picked up and could change places with the pawn as well: put it down.
  await press('d4');
  check((await count('.stage .square.selected')) === 0, 'guests: nothing is picked up');
  await press('d11');
  await press('d12');
  await page.waitForSelector('.promotion [data-promotion="queen"]');
  await shot('24-guests-promotion.png');
  await page.click('.promotion [data-promotion="queen"]');
  await page.waitForSelector('.stage [data-square="d12"].last-mine');
  await settled();
  const written = (await page.locator('.move-list .move').first().textContent()) ?? '';
  check(written.includes('='), `guests: the promotion is written down, found "${written}"`);
  step('a cannon, a trickster and a pawn among the troops of Cờ Tư Lệnh: over a screen, a swap, a promotion');

  // ---------- a hint in the fog ----------
  await openGames();
  await page.click('[data-game="fog"]');
  await page.waitForSelector('[data-setup-step="level"]');
  await start();
  await page.click('button.hint-move');
  await page.waitForSelector('.board-marks .mark-hint', { timeout: 30_000 });
  const others = await count('[data-hint-other]');
  check(others >= 1 && others <= 2, `hint: one or two other moves in the fog, found ${others}`);
  check((await count('.board-marks .mark-hint-other')) === others, 'hint: an arrow for each of them');
  const lines = (await page.locator('.hint-note').allTextContents()).join(' ');
  check((lines.match(/\d+%/g) ?? []).length === others + 1, `hint: a chance for every move, found "${lines}"`);
  await shot('08-hint-fog.png');
  step(`a hint in the fog names ${others + 1} moves, each with its chance from what the player sees`);

  // ---------- races and classes on the boards with tiers of their own (roadmap 56) ----------
  for (const [board, sides, words] of [
    ['hex-11', 2, 'qua góc'],
    ['kingdoms', 3, 'một ô'],
    ['commander', 2, 'qua sông'],
  ]) {
    await openGames();
    await page.click('[data-game="chess"]');
    await page.waitForSelector('[data-setup-step="level"]');
    await go('rules');
    if (!(await page.locator('[data-rule="synergy"] input').isChecked())) await page.click('[data-rule="synergy"]');
    await go('players');
    await page.click(`[data-count-field="sides"] [data-count-value="${sides}"]`);
    await go('board');
    await page.click(`button[data-board="${board}"]`);
    await start({ seed: '7' });
    check((await count('.trait-bar [data-army-of]')) === sides, `synergy: every army of ${board} is told`);
    const reached = await count('.trait-bar [data-army-of="White"] .trait-chip');
    check(reached > 0, `synergy: the army of ${board} should have a tier`);
    check(
      (await count('.trait-bar [data-army-of="Black"] .trait-chip')) === reached,
      `synergy: Black starts with the same pieces on ${board}`,
    );
    await page.click('[data-open-traits]');
    await page.waitForSelector('.synergy-legend [data-army-traits="White"] .trait-row');
    const told = (await page.locator('.synergy-legend [data-army-traits="White"]').textContent()) ?? '';
    check(told.includes(words), `synergy: the tiers of ${board} should say "${words}", found "${told}"`);
    await shot(`43-synergy-${board}.png`);
  }
  step('races and classes on hexagons, on the board of three kingdoms and on that of Cờ Tư Lệnh');

  const errors = consoleErrors.filter((text) => !text.includes('Autofill'));
  check(errors.length === 0, `errors in the console:\n${errors.join('\n')}`);
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('OK: boards'),
    (error) => {
      console.error(`FAILED: ${error.message}`);
      process.exitCode = 1;
    },
  );
}
