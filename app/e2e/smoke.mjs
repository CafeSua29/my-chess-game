// UI smoke test: opens the built app and plays through the screens with Playwright, taking
// screenshots along the way: a fantasy-fog game (click and drag), the move list, an ambush, a
// portal, big boards and imported pieces, a multi-step turn, a loss in the fog, a promotion from
// a saved game, saving, clocks and levels, the setup by mode, board and difficulty, the piece
// library and the guide, English, and the fsf bot when it is installed; what every chess game has
// (roadmap 16): queued premoves, hint, flip, arrows and coloured squares, red capture squares,
// going over the game, takeback, draw offer, PGN, the end-of-game dialog and the settings page;
// roadmaps 17-19: the main menu, the setup in layers (army, rules, board, bot), custom pieces in
// the fog, Cờ Tam Quốc, the piece card, the analysis, the analysis board and PGN/FEN import;
// roadmap 24: several armies mixed, two people at one screen (open and in the fog, with the cover
// between them), people and bots around a cross with a clock each;
// roadmap 23: Cờ Tư Lệnh from two saved games (pieces carried and put down one by one, a shot
// without moving, an aircraft shot down in the fog); roadmap 25: two pieces leaving a ship together,
// and a Total War game that ends on points.
// Needs "electron-vite build" output in app/out and a debug chess-host; "npm run e2e" does both.
// Usage: node app/e2e/smoke.mjs
import fs from 'node:fs';
import path from 'node:path';
import { launchApp, openPage, outDir, rerunUnderXvfb, showStep, openSettings, unfold } from './launch.mjs';

const TIMEOUT_MS = 240_000;

function check(condition, message) {
  if (!condition) throw new Error(message);
}

/** The save of a game of `human` against the random bot, after `moves`. Version 1 has the least in it; an
 * older version than 9 has the sea of Cờ Tư Lệnh on the left. */
function writeSave(dir, name, savedAt, variant, moves, { human = 'White', version = 1 } = {}) {
  fs.mkdirSync(dir, { recursive: true });
  const save = {
    format: 'fog-chess-save',
    version,
    name,
    saved_at: savedAt,
    variant,
    human,
    bot: 'random',
    level: 4,
    seed: 1,
    moves,
  };
  fs.writeFileSync(path.join(dir, `save-${savedAt}.json`), JSON.stringify(save, null, 2));
}

/** The positions a scenario cannot reach against a bot that moves at random. */
function writeSaves(dir) {
  // White's pawn on b7 can promote on b8 or by taking on a8.
  writeSave(dir, 'Phong cấp', 1_797_000_000, 'open', ['a2a4', 'b7b5', 'a4b5', 'a7a6', 'b5a6', 'c8b7', 'a6b7', 'b8c6']);
  // Cờ Tư Lệnh: a ship with infantry and an aircraft on i4, a target for a bomb on c6, a ship at sea on j5.
  const landing = ['i5i4', 'j11j7', 'g2i4', 'j7j5', 'e5f4', 'b8b7', 'h5h6', 'b7b6', 'a5a6', 'b6c6'];
  writeSave(dir, 'Hải lục không quân', 1_797_000_001, 'commander-chess', landing, { version: 9 });
  // Total War, one turn before the points decide: White has bombed an engineer, then the Commanders
  // walked to and fro. Black is to move.
  const waiting = Array.from({ length: 42 }, () => ['e12e11', 'e1e2', 'e11e12', 'e2e1']).flat();
  writeSave(dir, 'Hết lượt', 1_797_000_003, 'commander-total', [...landing, 'c2c6*fire', ...waiting], {
    human: 'Black',
    version: 9,
  });
  // In the fog: the aircraft on c6 does not see the missile that covers the way to g10.
  writeSave(dir, 'Bắn rơi', 1_797_000_002, 'commander-fog', ['g2c6', 'a8a7'], { version: 9 });
}

/** What the other UI tests write into the same folder: one of them may be running beside this one. */
const OTHERS =
  /^(boards|club|play|study|learn|quest|window|packaged|profile-boards|profile-club|profile-play|profile-study|profile-learn|profile-quest|profile-window|profile-no-engine|no-engine|online-.*|ladder-.*)$/;

async function run() {
  fs.mkdirSync(outDir, { recursive: true });
  for (const name of fs.readdirSync(outDir)) {
    if (!OTHERS.test(name)) fs.rmSync(path.join(outDir, name), { recursive: true, force: true });
  }
  const saves = path.join(outDir, 'profile-solo', 'saves');
  writeSaves(saves);
  const app = await launchApp('profile-solo');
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
    const file = path.join(outDir, name);
    await page.screenshot({ path: file });
    console.log(`  screenshot: ${path.relative(process.cwd(), file)}`);
  };
  const count = (selector) => page.locator(selector).count();

  /** The last step of the setup: bot, level, colour, clock, then the start button; waits for the board. */
  const finishSetup = async (variant, firstSquare, options) => {
    if (options.bot) await page.selectOption('select[name="bot"]', options.bot);
    if (options.color) await page.click(`.setup button[data-color="${options.color}"]`);
    if (options.level) await page.click(`button[data-level="${options.level}"]`);
    await page.selectOption('select[name="clock"]', options.clock ?? 'none');
    // The form remembers the seed, so a game that asks for none clears the last one.
    const seed = page.locator('input[name="seed"]');
    if ((await seed.inputValue()) !== (options.seed ?? '')) {
      // A game of more than two sides has the bots of its seats in an advanced section too.
      if (!(await seed.isVisible())) await page.click('details.advanced:not(.seat-bots) summary');
      await seed.fill(options.seed ?? '');
    }
    await page.click('button.start-game');
    // The setup goes when the new game is there: the board alone may still be that of the last game,
    // of the same variant.
    await page.waitForSelector('.setup.wizard', { state: 'detached', timeout: 30_000 });
    await page.waitForFunction(
      ([id, square]) =>
        document.querySelector('.board')?.getAttribute('data-variant') === id &&
        document.querySelector(`[data-square="${square}"]`),
      [variant, firstSquare],
      { timeout: 30_000 },
    );
  };
  /** Opens the first step of the setup, the kind of chess: a page without a game, a tab beside the
   * board with one. */
  const openGames = async () => {
    await openPage(page, 'play');
    if ((await count('[data-tab="setup"]')) > 0) await page.click('[data-tab="setup"]');
    await page.click('button[data-step="game"]');
  };
  /** Opens the step of the armies, for a game put together by hand (roadmap 28). */
  const openSetup = async () => {
    await openGames();
    await page.click('[data-games-custom]');
    await page.waitForSelector('[data-setup-step="army"]');
  };
  /** The step of the players: how many of them are people at this computer (one unless asked). */
  const choosePeople = async (people = 1) => {
    await page.click(`[data-count-field="people"] [data-count-value="${people}"]`);
    await page.click('button.setup-next');
  };
  /** Ticks exactly `armies`, coming from whatever was chosen before. */
  const chooseArmies = async (armies) => {
    // The card is the button: its checkbox is only there for the keyboard and screen readers.
    for (const army of armies) {
      const card = page.locator(`.army-list [data-army="${army}"]`);
      if (!(await card.locator('input').isChecked())) await card.click();
    }
    for (const card of await page.locator('.army-list [data-army]').all()) {
      if (armies.includes(await card.getAttribute('data-army'))) continue;
      if (await card.locator('input').isChecked()) await card.click();
    }
  };
  /** Opens the setup, takes a ready-made variant and starts a game. */
  const startGame = async (variant, firstSquare, options = {}) => {
    await openGames();
    await page.click('[data-games-preset]');
    await page.selectOption('select[name="variant"]', variant);
    await page.click('button.setup-next');
    await choosePeople(options.people);
    await finishSetup(variant, firstSquare, options);
  };
  /** The rules of the second layer, in the host's order. */
  const RULES = [
    'fog',
    'terrain',
    'forest',
    'objects',
    'ambush',
    'shuffle',
    'atomic',
    'forced',
    'extinction',
    'double',
    'rifle',
    'stalemate',
    'andernach',
    'circe',
    'progressive',
    'checks',
    'drops',
    'benedict',
    'traps',
    'wander',
    'giveaway',
    'river',
    'gates',
    'front',
    'facedown',
    'duck',
    'synergy',
  ];
  /** Ticks exactly `rules` (a rule brought by another one is locked and left alone). The ones to leave
   * go first: a rule is locked while one it does not go with is ticked (roadmap 34). `ranks3`…
   * `ranks7` are one card, with a button for each number. */
  const chooseRules = async (rules) => {
    for (const wanted of [false, true]) {
      for (const rule of RULES.filter((entry) => rules.includes(entry) === wanted)) {
        const box = page.locator(`[data-rule="${rule}"] input`);
        if ((await box.count()) === 0 || !(await box.isEnabled())) continue;
        if ((await box.isChecked()) !== wanted) await page.click(`[data-rule="${rule}"]`);
      }
    }
    const ranks = rules.find((rule) => rule.startsWith('ranks'))?.slice(5) ?? '2';
    if ((await count(`[data-ranks="${ranks}"]:not(.active)`)) === 1) await page.click(`[data-ranks="${ranks}"]`);
  };
  /** How many sides a board has. */
  const sidesOf = (board) =>
    ({
      kingdoms: 3,
      'cross-14-3': 3,
      'hex-11-3': 3,
      'cross-16-3': 3,
      'cross-12': 4,
      'cross-14': 4,
      'cross-16': 4,
      'hex-13-5': 5,
      'hex-13-6': 6,
    })[board] ?? 2;
  /** Opens the setup, takes the armies (joined by "+"), the rules and a board, and starts a game; the
   * host names it `<army>_<rule>…-<board>` (roadmap 18). Armies and rules are in the host's order. */
  const startMode = async (army, rules, board, firstSquare, options = {}) => {
    await openSetup();
    await chooseArmies(army.split('+'));
    await page.click('button.setup-next');
    await chooseRules(rules);
    await page.click('button.setup-next');
    // Rules only two can play leave nothing to choose.
    if ((await count('[data-count-field="sides"]')) > 0) {
      await page.click(`[data-count-field="sides"] [data-count-value="${sidesOf(board)}"]`);
    }
    await choosePeople(options.people);
    await page.click(`button[data-board="${board}"]`);
    // The usual pieces, no bans, unless the scenario set something else up before.
    await page.waitForSelector('[data-setup-step="prepare"]');
    await options.prepare?.();
    await page.click('button.setup-next');
    await finishSetup(`${[...army.split('+'), ...rules].join('_')}-${board}`, firstSquare, options);
  };
  /** Waits until no request is on its way (the bot has answered). */
  const settled = () => page.waitForSelector('.status:not([data-waiting])', { timeout: 30_000 });
  const move = async (from, to) => {
    await page.click(`[data-square="${from}"]`);
    await page.waitForSelector(`[data-square="${from}"].selected`);
    await page.click(`[data-square="${to}"]`);
    // The move shows at once; the bot answers after it.
    await page.waitForSelector(`[data-square="${to}"].last-mine`, { timeout: 20_000 });
    await settled();
  };
  /** A move in an open game of several people at this screen: the next one sits down at once, so the
   * move is the opponent's to them. */
  const sharedMove = async (from, to) => {
    await page.click(`[data-square="${from}"]`);
    await page.waitForSelector(`[data-square="${from}"].selected`);
    await page.click(`[data-square="${to}"]`);
    await page.waitForFunction((square) => document.querySelector(`[data-square="${square}"] .piece`), to, {
      timeout: 20_000,
    });
    await settled();
  };
  const topLeftSquare = () => page.locator('.board .square').first().getAttribute('data-square');
  const center = async (square) => {
    const box = await page.locator(`[data-square="${square}"]`).boundingBox();
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  };

  // The main menu, once the app is connected to its host: no empty board (roadmap 18).
  await page.waitForSelector('[data-menu="games"]', { timeout: 30_000 });
  check((await count('.menu-card')) === 3, 'menu: three choices before the first game');
  check((await count('[data-menu="continue"]')) === 0, 'menu: nothing to continue yet');
  check((await count('.board-placeholder:visible, .board:visible')) === 0, 'menu: no empty board on the first screen');
  await shot('00-menu.png');
  // Roadmap 62: what does the same kind of thing stands behind one card, and shows in the rail once open.
  for (const [group, pages] of [
    ['learn', 6],
    ['games', 4],
  ]) {
    await page.click(`.menu-card[data-menu="${group}"]`);
    await page.waitForSelector(`.nav-item.open[data-nav="${group}"]`);
    check((await count('.menu-card')) === pages, `menu: the ${pages} pages of ${group}`);
    check((await count('.nav-sub')) === pages, `menu: the rail shows the ${pages} pages of ${group}`);
    await shot(`00-menu-${group}.png`);
    await page.click('[data-nav="home"]');
  }
  await openPage(page, 'play');
  // Roadmap 28: the kinds of chess first; everything else is behind them.
  await page.waitForSelector('[data-setup-step="game"] [data-game="xiangqi"]');
  check((await count('.game-card')) >= 16, 'setup: the kinds of chess to choose from');
  await shot('00a-setup-games.png');
  await page.click('[data-games-custom]');
  await page.waitForSelector('.army-list [data-army="classic"]');
  check((await count('.army-list input[type="checkbox"]')) === 5, 'setup: five armies to tick');
  check(
    (await page.locator('.army-list input').first().boundingBox()).width <= 1,
    'setup: no checkbox is drawn on the cards',
  );
  check((await count('.mode-card.alone')) === 2, 'setup: Cờ Tam Quốc and the ready-made variants go alone');
  check(
    (await count('.board-placeholder:visible, .board:visible')) === 0,
    'setup: a page of its own while no game is on',
  );
  step('app connected to the host: the main menu, then the setup page');
  await shot('00b-setup-army.png');

  await startGame('fantasy-fog', 'e2', { bot: 'random', color: 'White' });
  check((await count('.board .square')) === 64, 'fantasy-fog: expected 64 squares');
  check((await count('.board .square.fog')) === 32, 'fantasy-fog: expected 32 fogged squares at the start');
  check(
    (await count('.board .piece.svg.figure')) === 3,
    'fantasy-fog: expected 3 custom pieces drawn as figures (two mages, one dragon)',
  );
  check(
    (await count('.board .piece.svg:not(.figure)')) === 13,
    'fantasy-fog: expected the 13 standard white pieces drawn in SVG',
  );
  const topLeft = await page.locator('.board .square').first().getAttribute('data-square');
  check(topLeft === 'a8', `fantasy-fog: expected a8 in the top-left corner for White, found ${topLeft}`);
  check((await count('.player-bar')) === 2, 'fantasy-fog: a player bar above and below the board');
  step('new fantasy-fog game: 64 squares, 32 in fog, standard pieces and custom figures, two player bars');
  await shot('01-new-game.png');

  await page.click('[data-square="e2"]');
  await page.waitForSelector('[data-square="e2"].selected');
  check((await count('.board .square.target')) === 2, 'fantasy-fog: expected 2 target dots for the e2 pawn');
  await shot('02-selected.png');

  await page.click('[data-square="e4"]');
  await page.waitForSelector('[data-square="e4"].last-mine', { timeout: 20_000 });
  check((await count('[data-square="e4"] .piece')) === 1, 'the pawn should now stand on e4');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2);
  const firstMoves = await page.locator('.move-list .move').allTextContents();
  check(
    firstMoves[0] === 'e4' && firstMoves[1] === '?',
    `move list: expected "e4 ?", found ${JSON.stringify(firstMoves)}`,
  );
  step('played e2-e4 by clicking: highlighted, written "e4", the bot reply in the fog is "?"');
  await shot('03-after-move.png');

  // Drag and drop: the mage on g1 (fantasy-fog has mages where the knights stand) to f3.
  const from = await page.locator('[data-square="g1"]').boundingBox();
  const to = await page.locator('[data-square="f3"]').boundingBox();
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(from.x + from.width / 2 + 10, from.y + from.height / 2 - 10, { steps: 3 });
  await page.waitForSelector('.board .drag-ghost');
  await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 8 });
  await shot('04-dragging.png');
  await page.mouse.up();
  await page.waitForSelector('[data-square="f3"].last-mine', { timeout: 20_000 });
  check((await count('.board .drag-ghost')) === 0, 'drag: the dragged piece should be gone after the drop');
  const dragMoves = await page.locator('.move-list .move').allTextContents();
  // A custom piece keeps its letter in the list: only standard pieces get a figurine.
  check(
    dragMoves[2] === 'Mf3' && (await count('.move-list .move .piece')) === 0,
    `drag: expected "Mf3" without figurine, found ${JSON.stringify(dragMoves)}`,
  );
  step('dragged the mage g1-f3: moved, written "Mf3"');

  // Ambush: selecting a piece offers the action; using it costs the move and marks the piece.
  await startGame('ambush-fog', 'b1');
  await page.click('[data-square="b1"]');
  await page.waitForSelector('[data-square="b1"].selected');
  check((await count('.board .square.target')) === 2, 'ambush-fog: expected 2 target dots for the b1 knight');
  await page.click('button.ambush-action');
  await page.waitForSelector('[data-square="b1"].ambush.last-mine', { timeout: 20_000 });
  await settled();
  check((await count('.board .square.ambush')) === 1, 'ambush-fog: exactly one piece should be in ambush');
  const ambushMove = (await page.locator('.move-list .move').allTextContents())[0];
  check(ambushMove === '(Nb1)', `ambush-fog: the ambush should be written "(Nb1)", found "${ambushMove}"`);
  await page.click('[data-square="g1"]');
  await page.waitForSelector('[data-square="g1"].selected');
  check((await count('button.ambush-action')) === 0, 'ambush-fog: a second ambush must not be offered');
  step('ambush-fog: hid the b1 knight, written "(Nb1)", no second ambush is offered');
  await shot('05-ambush.png');

  // Map: rocks and a portal are drawn; a pawn sent into the portal comes out of its other end.
  await startGame('rocks-fog', 'a2');
  check((await count('.board .square.tile-rock')) === 4, 'rocks-fog: expected 4 rock squares');
  check((await count('.board .square[data-portal="1"]')) === 2, 'rocks-fog: expected the two ends of portal 1');
  await page.click('[data-square="a2"]');
  await page.waitForSelector('[data-square="h5"].landing');
  await shot('06-portal-selected.png');
  await page.click('[data-square="a4"]');
  await page.waitForSelector('[data-square="h5"].last-mine', { timeout: 20_000 });
  check((await count('[data-square="a4"].last-mine')) === 1, 'rocks-fog: the portal that was used should be tinted');
  step('rocks-fog: 4 rocks and a portal drawn, a2-a4 came out on h5');
  await shot('07-portal-used.png');

  // Big board with every tile, dynamic terrain announced.
  await startGame('mega-16', 'p16');
  check((await count('.board .square')) === 256, 'mega-16: expected 256 squares');
  for (const tile of ['rock', 'water', 'wall', 'chasm']) {
    check((await count(`.board .square.tile-${tile}`)) > 0, `mega-16: no ${tile} square drawn`);
  }
  check((await count('[data-terrain-in="24"]')) === 1, 'mega-16: the terrain countdown should say 24 plies');
  check((await count('.board .square.shifting')) === 8, 'mega-16: the 8 bridge squares should be marked as changing');
  const box = await page.locator('.board-column').boundingBox();
  const stage = await page.locator('.stage').boundingBox();
  check(
    box && stage && box.width <= stage.width + 1 && box.height <= stage.height + 1,
    'mega-16: the board and its bars do not fit the window',
  );
  step('mega-16: 256 squares, four tile kinds, terrain countdown, board fits the window');
  await shot('08-mega-16.png');

  // Imported pieces: xiangqi with its palace and river, shogi with its pointed pieces.
  await startGame('xiangqi', 'i10');
  check((await count('.board .square')) === 90, 'xiangqi: expected 90 squares');
  check((await count('.board .square.zone-palace')) === 18, 'xiangqi: expected two palaces of 9 squares');
  check((await count('.board .square.river-top')) === 9, 'xiangqi: expected the river along 9 squares');
  check((await count('.board .piece.token.disc')) === 32, 'xiangqi: expected 32 round pieces');
  // The squares meet edge to edge: no line of the page shows between two ranks (roadmap 29).
  const gap = await page.$$eval('.board .square', (squares) => {
    const rects = squares.map((square) => square.getBoundingClientRect());
    const tops = [...new Set(rects.map((rect) => rect.top))].sort((a, b) => a - b);
    const bottoms = [...new Set(rects.map((rect) => rect.bottom))].sort((a, b) => a - b);
    return Math.max(0, ...tops.slice(1).map((top, index) => Math.abs(top - bottoms[index])));
  });
  check(gap < 0.01, `xiangqi: the ranks should meet without a gap, found ${gap}px`);
  const xiangqiBox = await page.locator('.board').boundingBox();
  check(
    xiangqiBox && Math.abs(xiangqiBox.width / xiangqiBox.height - 0.9) < 0.02,
    'xiangqi: the board should be 9 wide and 10 high',
  );
  await page.click('[data-square="b3"]');
  await page.waitForSelector('[data-square="b10"].capture');
  check(
    (await count('[data-square="b10"] .capture-tint')) === 1,
    'xiangqi: the square of the piece the cannon can take should turn red',
  );
  step('xiangqi: 9x10 board, palaces and river drawn, the cannon on b3 may capture on b10 (a red square)');
  await shot('09-xiangqi.png');
  // A finger held on a piece opens its card: a touch screen has nothing to hover with (roadmap 29).
  const held = await page.locator('[data-square="a10"]').boundingBox();
  const finger = {
    pointerType: 'touch',
    pointerId: 41,
    isPrimary: true,
    button: 0,
    buttons: 1,
    clientX: held.x + held.width / 2,
    clientY: held.y + held.height / 2,
  };
  await page.dispatchEvent('[data-square="a10"]', 'pointerdown', finger);
  await page.waitForSelector('.piece-modal[data-piece="chariot"]', { timeout: 5_000 });
  await page.dispatchEvent('.board', 'pointerup', { ...finger, buttons: 0 });
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('.piece-modal'));
  step('xiangqi: a long press with a finger on the chariot opens its card');

  await startGame('shogi-lite', 'i9');
  check((await count('.board .square')) === 81, 'shogi-lite: expected 81 squares');
  check(
    (await count('.board .square.zone-promotion_zone')) === 54,
    'shogi-lite: expected two promotion zones of 27 squares',
  );
  check(
    (await count('.board .piece.token.koma.flip')) === 20,
    'shogi-lite: the 20 enemy pieces, the king among them, should point down the board',
  );
  step('shogi-lite: 9x9 board, promotion zones, enemy pieces turned around');
  await shot('10-shogi.png');

  // Pieces from the second batch: the roguelike-inspired army in the fog, and a crowded fairy board.
  await startGame('mythic-fog', 'j10');
  check((await count('.board .square')) === 100, 'mythic-fog: expected 100 squares');
  check((await count('.board .piece.svg.figure')) === 26, 'mythic-fog: expected 26 custom figures');
  await page.click('[data-square="d1"]');
  await page.waitForSelector('[data-square="f2"].target');
  check(
    (await count('.board .square.target, .board .square.capture')) === 2,
    'mythic-fog: the griffon should have e2 and f2',
  );
  step('mythic-fog: 10x10 fog board, custom figures, the griffon turns on e2 and slides to f2');
  await shot('11-mythic-fog.png');

  await startGame('bestiary-12', 'l12');
  check((await count('.board .square')) === 144, 'bestiary-12: expected 144 squares');
  check((await count('.board .square.fog')) === 0, 'bestiary-12: no fog');
  check((await count('.board .piece.svg.figure')) === 32, 'bestiary-12: expected 16 fairy figures a side');
  step('bestiary-12: 12x12 board, 32 fairy figures');
  await shot('12-bestiary-12.png');

  // Pieces with abilities: bombs on the map, and a marauder that takes up to three steps a turn.
  await startGame('chaos-10', 'j10');
  check((await count('.board .square.tile-bomb')) === 4, 'chaos-10: expected 4 bomb squares');
  await page.click('[data-tab="pieces"]');
  check(
    (await page.locator('.legend .legend-rule', { hasText: 'dịch chuyển (tới ô xa' }).count()) === 1,
    'chaos-10: the legend should say that the blinker teleports',
  );
  await shot('13-chaos-legend.png');
  await page.click('[data-tab="moves"]');
  await page.click('[data-square="f2"]');
  await page.waitForSelector('[data-square="f3"].target');
  await page.click('[data-square="f3"]');
  await page.waitForSelector('button.stop-action', { timeout: 20_000 });
  check((await count('[data-square="f3"].selected')) === 1, 'chaos-10: the marauder should stay picked up');
  check(
    (await count('.board .square.last-opponent')) === 0,
    'chaos-10: the bot must not move in the middle of my turn',
  );
  step('chaos-10: 4 bombs, abilities in the legend, the marauder may go on after its first step');
  await shot('14-chaos-continuation.png');
  await page.click('button.stop-action');
  await page.waitForSelector('.board .square.last-opponent', { timeout: 30_000 });
  check((await count('button.stop-action')) === 0, 'chaos-10: the stop button should be gone after the turn');
  step('chaos-10: stopped the turn, the bot replied');

  // Roadmap 20: two moves a turn, with any pieces; the legend writes the variant's own rules out.
  await startGame('marseillais', 'h8');
  await page.click('[data-tab="pieces"]');
  check(
    (await page.locator('.legend .hint', { hasText: 'Mỗi lượt đi 2 nước liền nhau' }).count()) === 1,
    'marseillais: the legend should give the rule of two moves a turn',
  );
  await page.click('[data-tab="moves"]');
  // White's first turn is a single move; the bot then plays both of its moves.
  await move('e2', 'e4');
  check(
    (await count('.board .square.last-opponent')) > 0,
    'marseillais: the bot should have replied to the first move',
  );
  // c3 is always open to the knight after two black moves (it may take what stands there).
  await move('b1', 'c3');
  const midTurn = (await page.locator('.status:not(.page-status)').first().textContent()) ?? '';
  check(
    midTurn.includes('đi thêm 1 nước nữa'),
    `marseillais: the status should ask for a second move, got "${midTurn}"`,
  );
  check((await count('.board .square.selected')) === 0, 'marseillais: no piece is picked up for the second move');
  await shot('14a-marseillais.png');
  await move('g1', 'f3');
  const after = (await page.locator('.status:not(.page-status)').first().textContent()) ?? '';
  check(!after.includes('đi thêm'), `marseillais: the turn should be over, got "${after}"`);
  step('marseillais: the rule in the legend, a second move with another piece, then the bot played its turn');

  // A swap: the lure changes places with a piece of its own, marked by a dashed ring.
  await startGame('dungeon-fog', 'j10');
  await page.click('[data-square="b2"]');
  await page.waitForSelector('[data-square="a1"].swap');
  check(
    (await count('.board .square.swap')) === 29,
    'dungeon-fog: the lure should swap with each of its 29 other pieces',
  );
  check((await count('.board .square.capture')) === 0, 'dungeon-fog: a swap is not a capture');
  await shot('14b-dungeon-swap.png');
  await page.click('[data-square="a1"]');
  await page.waitForSelector('[data-square="a1"].last-mine', { timeout: 20_000 });
  check((await count('[data-square="b2"].last-mine')) === 1, 'dungeon-fog: the swap should mark both squares');
  step('dungeon-fog: the lure has 29 swaps (dashed rings) and changed places with the prowler on a1');

  // Protocol 10: levers, gates, treasures and one-way portals; currents drawn as arrows; goals.
  await startGame('labyrinth-12', 'l12');
  check((await count('.board .square.tile-lever')) === 2, 'labyrinth-12: expected two levers');
  check((await count('.board .square.tile-gate')) > 0, 'labyrinth-12: no closed gate drawn');
  check((await count('.board .square.tile-treasure')) === 2, 'labyrinth-12: expected two treasures');
  check((await count('.board .portal.portal-out')) === 2, 'labyrinth-12: expected the exits of two one-way portals');
  await shot('14c-labyrinth.png');
  await startGame('marsh-fog', 'j10');
  check(
    (await page.locator('[data-square="a6"] .terrain').textContent()) === '←',
    'marsh-fog: the current on rank 6 should point left',
  );
  check(
    (await page.locator('[data-square="a5"] .terrain').textContent()) === '→',
    'marsh-fog: the current on rank 5 should point right',
  );
  check((await count('.board .square.tile-mud')) === 4, 'marsh-fog: expected four mud squares');
  await shot('14d-marsh.png');
  await startGame('hill', 'h8');
  check((await count('.board .square.goal-mine')) === 4, 'hill: expected the four squares of the hill');
  check((await page.locator('[data-square="a6"] .terrain').count()) === 0, 'hill: no tile drawn');
  step('labyrinth-12, marsh-fog, hill: levers, gates, treasures, one-way exits, current arrows, mud, goal squares');

  // Draughts rules are explained in the legend.
  await startGame('checkers-10', 'j10');
  await page.click('[data-tab="pieces"]');
  check(
    (await page.locator('.legend .hint', { hasText: 'Bắt buộc ăn' }).count()) === 1,
    'checkers-10: the legend should explain forced captures',
  );
  check(
    (await page.locator('.legend .hint', { hasText: 'Ăn liên tiếp' }).count()) === 1,
    'checkers-10: the legend should explain chain captures',
  );
  await page.click('[data-tab="moves"]');
  step('checkers-10: the legend explains forced and chain captures');

  // A loss in the fog: the queen goes out early against greedy, which takes whatever it sees. The
  // seed is fixed: with 14 of the seeds 1..400 Black's g6 closes the way from h5 to f7 instead.
  await startGame('fog', 'h8', { bot: 'greedy', seed: '1' });
  for (const [a, b] of [
    ['e2', 'e4'],
    ['d1', 'h5'],
    ['h5', 'f7'],
  ]) {
    if ((await count('.board .square.lost')) > 0) break;
    await move(a, b);
  }
  const lostSquares = await page
    .locator('.board .square.lost')
    .evaluateAll((cells) => cells.map((cell) => cell.dataset.square));
  check(lostSquares.length > 0, 'fog: greedy took nothing, no lost square to show');
  const note = (await page.locator('.lost-note').textContent()) ?? '';
  check(note.includes(lostSquares.join(', ')), `fog: the note should name ${lostSquares.join(', ')}, found "${note}"`);
  step(`fog: the bot took a piece on ${lostSquares.join(', ')}, the square is tinted and named`);
  await shot('15-lost.png');

  // Saving the game from the panel, then the saves screen.
  await unfold(page, 'details.game-tools');
  await page.click('button.save-game');
  await page.fill('input[name="save-name"]', 'Ván thử');
  await page.click('button.save-confirm');
  await page.waitForSelector('.notice', { timeout: 10_000 });
  await openPage(page, 'saves');
  await page.waitForSelector('.save-item', { timeout: 10_000 });
  const saveNames = await page.locator('.save-name').allTextContents();
  check(
    saveNames.includes('Ván thử') && saveNames.includes('Phong cấp'),
    `saves: expected both saves, found ${JSON.stringify(saveNames)}`,
  );
  step('saved "Ván thử"; the saves screen lists it next to the prepared one');
  await shot('16-saves.png');

  // The prepared save: White's pawn on b7 promotes through the chooser over the b file.
  await page.locator('.save-item', { hasText: 'Phong cấp' }).locator('button.load-save').click();
  await page.waitForSelector('.board[data-variant="open"] [data-square="b7"] .piece', { timeout: 20_000 });
  check((await count('.move-list .move')) === 8, 'promotion: the 8 saved moves should be listed');
  await page.click('[data-square="b7"]');
  await page.click('[data-square="b8"]');
  await page.waitForSelector('.promotion .promotion-option');
  check((await count('.promotion .promotion-option')) === 4, 'promotion: expected 4 choices');
  await shot('17-promotion.png');
  await page.click('.promotion .promotion-option[data-promotion="queen"]');
  await page.waitForSelector('[data-square="b8"] .piece[data-kind="queen"]', { timeout: 20_000 });
  const promoted = (await page.locator('.move-list .move').allTextContents())[8];
  check(promoted?.startsWith('b8=Q'), `promotion: expected "b8=Q", found "${promoted}"`);
  step('loaded the save, promoted b7-b8 to a queen through the chooser');

  // Clock and levels.
  await page.click('[data-tab="setup"]');
  await page.click('button[data-step="level"]');
  await page.selectOption('select[name="bot"]', 'alphabeta');
  check((await count('button[data-level]')) === 6, 'levels: 6 difficulty cards for alphabeta');
  check((await count('button.level-card.unfair[data-level="6"]')) === 1, 'levels: the sixth card is "Unfair"');
  await page.selectOption('select[name="bot"]', 'random');
  check((await count('button[data-level]')) === 0, 'levels: random has no levels');
  await startGame('open', 'e2', { bot: 'alphabeta', level: 2, clock: '1+0' });
  check((await page.locator('[data-clock="White"]').textContent()) === '1:00', 'clock: White starts with 1:00');
  await move('e2', 'e4');
  await page.waitForSelector('.clock.running[data-clock="White"]', { timeout: 20_000 });
  const botBar = (await page.locator('.player-bar[data-player="Black"] .player-name').textContent()) ?? '';
  check(
    botBar.includes('alphabeta') && botBar.includes('2'),
    `clock: the bot bar should name alphabeta level 2, found "${botBar}"`,
  );
  step("open with 1 min: White's clock runs after the bot replied; the bar names the bot and its level");
  await shot('18-clock.png');

  // Roadmap 16. "Unfair" thinks at least 1.5 s: long enough to set up premoves meanwhile. They
  // queue up as on chess.com: Ng1-f3, then d2-d3 from the board as the first one leaves it (black
  // cannot reach f3 nor d3 in two moves, so both stay legal).
  await startGame('open', 'e2', { bot: 'alphabeta', level: 6, color: 'White', clock: 'none' });
  await page.click('[data-square="e2"]');
  await page.click('[data-square="e4"]');
  await page.waitForSelector('[data-square="e4"].last-mine', { timeout: 20_000 });
  check((await count('.status[data-waiting]')) === 1, 'premove: the bot should still be thinking after e4 shows');
  await page.click('[data-square="g1"]');
  await page.waitForSelector('[data-square="g1"].selected');
  await page.click('[data-square="f3"]');
  await page.waitForSelector('[data-square="f3"].premove');
  check((await count('[data-square="f3"] .piece')) === 1, 'premove: the knight is drawn where the premove puts it');
  await page.click('[data-square="d2"]');
  await page.click('[data-square="d3"]');
  // Both at one instant: the bot may answer, and the first premove be played, between two questions.
  await page.waitForFunction(
    () =>
      document.querySelector('.premove-note[data-premoves="2"]') !== null &&
      document.querySelectorAll('.square.premove').length === 4,
  );
  await shot('37-premove.png');
  // Taken now: after d3 there is only the second and a half of the bot's thinking, and page.click
  // took more than half of it on a busy computer.
  const [b1, c3, a6] = [await center('b1'), await center('c3'), await center('a6')];
  await page.waitForSelector('[data-square="f3"].last-mine', { timeout: 30_000 });
  await page.waitForSelector('[data-square="d3"].last-mine', { timeout: 30_000 });
  // While the bot answers d3: a premove taken back with the right button, which draws nothing then.
  check((await count('.status[data-waiting]')) === 1, 'premove: the bot should still be thinking after d3 shows');
  await page.mouse.click(b1.x, b1.y);
  await page.mouse.click(c3.x, c3.y);
  await page.waitForSelector('.premove-note[data-premoves="1"]');
  await page.mouse.move(a6.x, a6.y);
  await page.mouse.down({ button: 'right' });
  await page.mouse.up({ button: 'right' });
  await page.waitForFunction(() => !document.querySelector('.premove-note'));
  // Played already, the premove would leave the right button to colour the square: the bot was quicker.
  check((await count('[data-square="b1"] .piece')) === 1, 'premove: the bot answered before the right button came');
  check((await count('.square .highlight')) === 0, 'premove: the right button only took the premove back');
  await settled();
  check((await count('.square.premove')) === 0, 'premove: played on the turn, the marks are gone');
  check((await count('[data-square="b1"] .piece')) === 1, 'premove: the premove taken back was not played');
  step('premoves: Nf3 and d3 queued while the bot thought, played one a turn; a right click took back Nc3');

  await page.click('button.hint-move');
  await page.waitForSelector('.board-marks .mark-hint', { timeout: 30_000 });
  check((await count('.hint-note')) === 1, 'hint: the suggested move should be named');
  check(
    /\d%/.test((await page.locator('.hint-note').textContent()) ?? ''),
    'hint: it should say how likely the player is to win',
  );
  await shot('38-hint.png');
  step('hint: an arrow and a line name a move and the chance to win');

  // Flip with the button and with F; arrows and coloured squares with the right button, as on chess.com.
  await page.click('button.flip-board');
  check((await topLeftSquare()) === 'h1', 'flip: h1 should be in the top-left corner');
  check(
    (await page.locator('.player-bar').last().getAttribute('data-player')) === 'Black',
    'flip: Black sits at the bottom',
  );
  await page.keyboard.press('f');
  check((await topLeftSquare()) === 'a8', 'flip: F turns the board back');
  const g1 = await center('g1');
  const f3 = await center('f3');
  await page.mouse.move(g1.x, g1.y);
  await page.mouse.down({ button: 'right' });
  await page.mouse.move(f3.x, f3.y, { steps: 5 });
  await page.mouse.up({ button: 'right' });
  const h5 = await center('h5');
  await page.mouse.move(h5.x, h5.y);
  await page.mouse.down({ button: 'right' });
  await page.mouse.up({ button: 'right' });
  await page.keyboard.down('Shift');
  const a3 = await center('a3');
  await page.mouse.move(a3.x, a3.y);
  await page.mouse.down({ button: 'right' });
  await page.mouse.up({ button: 'right' });
  await page.keyboard.up('Shift');
  check((await count('.board-marks polygon.mark-yellow')) === 1, 'arrows: an orange arrow from g1 to f3');
  check((await count('[data-square="h5"] .highlight.mark-red')) === 1, 'arrows: h5 coloured red');
  check((await count('[data-square="a3"] .highlight.mark-green')) === 1, 'arrows: a3 coloured green with Shift');
  await shot('39-arrows.png');
  await page.click('[data-square="h4"]');
  check(
    (await count('.board-marks polygon.mark-yellow, .square .highlight')) === 0,
    'arrows: a left click rubs the marks out',
  );
  step('flip by button and key; an arrow and coloured squares drawn with the right button, gone on a left click');

  // Going over the game: the start, one move on, back to the game.
  const played = await count('.move-list .move');
  await page.click('button.review-first');
  await page.waitForSelector('.review-note[data-review="0"]', { timeout: 10_000 });
  check(
    (await count('[data-square="e2"] .piece')) === 1 && (await count('[data-square="e4"] .piece')) === 0,
    'review: the starting position',
  );
  await shot('40-review-start.png');
  await page.keyboard.press('ArrowRight');
  await page.waitForSelector('.review-note[data-review="1"]', { timeout: 10_000 });
  check((await count('[data-square="e4"] .piece')) === 1, 'review: after the first move the pawn stands on e4');
  await page
    .locator('.move-list .move')
    .nth(played - 1)
    .click();
  await page.waitForFunction(() => !document.querySelector('.review-note'));
  await page.keyboard.press('Home');
  await page.waitForSelector('.review-note[data-review="0"]', { timeout: 10_000 });
  await page.keyboard.press('End');
  await page.waitForFunction(() => !document.querySelector('.review-note'));
  step(`review: ${played} moves gone over with the buttons, the keys and the move list`);

  // Takeback, draw offer, PGN (written to a stand-in clipboard, not the real one).
  await page.click('button.takeback');
  await page.waitForFunction((count) => document.querySelectorAll('.move-list .move').length === count, played - 2, {
    timeout: 30_000,
  });
  check((await count('[data-square="d2"] .piece')) === 1, 'takeback: the d-pawn is back on d2');
  check((await count('[data-square="f3"] .piece')) === 1, 'takeback: the knight stays on f3');
  await settled();
  await page.click('button.offer-draw');
  await page.waitForSelector('.notice:has-text("từ chối hòa")', { timeout: 30_000 });
  check(await page.locator('button.offer-draw').isDisabled(), 'draw: one offer a turn');
  await page.evaluate(() => {
    window.copied = [];
    Object.defineProperty(navigator.clipboard, 'writeText', { value: async (text) => window.copied.push(text) });
  });
  await unfold(page, 'details.game-tools');
  await page.click('button.copy-pgn');
  await page.waitForSelector('.notice:has-text("PGN")');
  const pgn = await page.evaluate(() => window.copied[0] ?? '');
  const pgnMoves = await count('.move-list .move');
  check(pgn.includes('[Site "Fog Chess"]') && pgn.includes('[Result "*"]') && pgn.includes('1. e4'), `pgn: got ${pgn}`);
  check(pgn.includes('[VariantId "open"]') && pgn.includes('[Seed "'), `pgn: the headers to open it again, got ${pgn}`);
  step('takeback undid d3 and the answer; the bot declined a draw; the PGN was copied');

  // Resigning ends the game: the dialog, then going over the game from it; a takeback goes on.
  await page.click('button.resign');
  await page.click('button.resign');
  await page.waitForSelector('.end-dialog', { timeout: 20_000 });
  check(((await page.locator('.end-score').textContent()) ?? '') === '0-1', 'end: White resigned, 0-1');
  await shot('41-game-over.png');
  check((await count('.end-dialog button.end-analyze')) === 1, 'end: the dialog offers the analysis');
  await page.click('.end-dialog button.end-review');
  await page.waitForSelector('.review-note[data-review="0"]', { timeout: 10_000 });
  check((await count('.end-dialog')) === 0, 'end: the dialog closes');

  // The analysis (roadmap 17): every turn judged, the summary, then the verdict of one turn.
  await page.click('button.analyze-game');
  await page.waitForSelector('.analysis-panel[data-analysis="done"]', { timeout: 120_000 });
  const judged = await count('.move-list .move[data-verdict]');
  const turns = await count('.move-list .move');
  check(judged === turns && turns > 0, `analysis: ${judged} of ${turns} turns judged`);
  check((await count('.review-table thead th')) === 2, 'analysis: a column for each side');
  check(
    (await count('.review-accuracy td')) === 2 && (await count('.advantage-area')) === 1,
    'analysis: the accuracy and the advantage graph',
  );
  await page.locator('.move-list .move').nth(1).click();
  await page.waitForSelector('.review-note[data-review="2"]', { timeout: 10_000 });
  await page.waitForSelector('.analysis-turn');
  await shot('43-analysis.png');
  // The analysis board from the start: any move, the bot's choice, back, out.
  await page.click('button.review-first');
  await page.waitForSelector('.review-note[data-review="0"]', { timeout: 10_000 });
  await unfold(page, 'details.game-tools');
  await page.click('button.open-sandbox');
  await page.waitForSelector('.sandbox-panel[data-sandbox-moves="0"]', { timeout: 10_000 });
  await page.click('[data-square="d2"]');
  await page.waitForSelector('[data-square="d2"].selected');
  await page.click('[data-square="d4"]');
  await page.waitForSelector('.sandbox-panel[data-sandbox-moves="1"]', { timeout: 10_000 });
  check((await count('[data-square="d4"] .piece')) === 1, 'analysis board: the pawn went to d4');
  await page.click('button.sandbox-best');
  await page.waitForSelector('.sandbox-best-line', { timeout: 30_000 });
  check((await count('.board-marks .mark-hint')) === 1, "analysis board: the bot's choice is drawn");
  await shot('44-analysis-board.png');
  await page.click('button.sandbox-undo');
  await page.waitForSelector('.sandbox-panel[data-sandbox-moves="0"]', { timeout: 10_000 });
  await page.click('button.sandbox-exit');
  await page.waitForFunction(() => !document.querySelector('.sandbox-panel'));
  check((await count('.move-list .move')) === turns, 'analysis board: the game itself did not change');
  step(
    `analysis: ${turns} turns judged with a summary; the analysis board tried d4, showed the bot's choice and closed`,
  );

  await page.click('button.takeback');
  await page.waitForFunction(() => !document.querySelector('.status.finished'), null, { timeout: 30_000 });
  step('resigned: the dialog shows 0-1 and opens the review; a takeback undid the resignation');

  // Import (roadmap 17): the PGN copied above opens the same game again; a FEN opens a position.
  await page.click('[data-nav="home"]');
  await page.waitForSelector('[data-menu="continue"]');
  check((await count('.board:visible')) === 0, 'menu: the board gives way to the menu');
  await shot('45-menu-continue.png');
  await openPage(page, 'saves');
  await page.click('.import-game');
  await page.fill('textarea[name="import-text"]', pgn);
  await page.waitForSelector('.import-kind:has-text("PGN")');
  await page.click('button.import-start');
  await page.waitForFunction(() => !document.querySelector('.import-dialog'), null, { timeout: 30_000 });
  await page.waitForSelector('.board[data-variant="open"]');
  await settled();
  check((await count('.move-list .move')) === pgnMoves, `import: the ${pgnMoves} moves of the PGN were played again`);
  await openPage(page, 'saves');
  await page.click('.import-game');
  await page.fill('textarea[name="import-text"]', '4k3/8/8/8/8/8/4P3/4K3 w - - 0 1');
  await page.waitForSelector('.import-kind:has-text("FEN")');
  await shot('46-import.png');
  await page.click('button.import-start');
  await page.waitForFunction(() => !document.querySelector('.import-dialog'), null, { timeout: 30_000 });
  await page.waitForSelector('[data-square="e2"] .piece');
  check((await count('.board .piece')) === 3, 'import: the FEN position has three pieces');
  step(`import: the copied PGN opened the game again (${pgnMoves} moves); a FEN opened a position of three pieces`);

  // Drops (roadmap 22): pieces in hand on the player bars, put down by a click or by dragging.
  const importGame = async (text, variant) => {
    await openPage(page, 'saves');
    await page.click('.import-game');
    await page.fill('textarea[name="import-text"]', text);
    await page.click('button.import-start');
    await page.waitForFunction(() => !document.querySelector('.import-dialog'), null, { timeout: 30_000 });
    await page.waitForSelector(`.board[data-variant="${variant}"]`);
    await settled();
  };
  // Chess960 (roadmap 32): the king castles by going onto its rook, wherever the two stand.
  await importGame('[Variant "Chess960"]\n[FEN "4k3/pppppppp/8/8/8/8/PPPPPPPP/1R4KR w HB - 0 1"]\n\n*', 'standard');
  await page.click('[data-square="g1"]');
  await page.waitForSelector('[data-square="h1"].swap');
  await shot('49-chess960.png');
  await page.click('[data-square="h1"]');
  await page.waitForSelector('[data-square="f1"] .piece', { timeout: 20_000 });
  await settled();
  check(
    (await page.locator('.move-list .move').first().textContent())?.includes('O-O'),
    'chess960: castling is written O-O',
  );
  check(
    (await count('[data-square="g1"] .piece')) === 1 && (await count('[data-square="h1"] .piece')) === 0,
    'chess960: king on g1, rook on f1',
  );
  step('chess960: an imported position castled with the king already on g1 (rook h1-f1)');
  await importGame(
    '[VariantId "crazyhouse"]\n[FEN "4k3/pppppppp/8/8/8/8/PPPPPPPP/4K3[QNNbp] w - - 0 1"]\n\n*',
    'crazyhouse',
  );
  check((await count('[data-hand="White"] .hand-piece.usable')) === 2, 'crazyhouse: a queen and knights to drop');
  check(
    (await page.locator('[data-hand="White"] [data-held="knight"] .hand-count').textContent()) === '2',
    'crazyhouse: two knights in hand',
  );
  check(
    (await count('[data-hand="Black"] .hand-piece')) === 2 && (await count('[data-hand="Black"] .usable')) === 0,
    'crazyhouse: the enemy hand is shown, not usable',
  );
  await page.click('[data-hand="White"] [data-held="knight"]');
  await page.waitForSelector('[data-square="e4"].target');
  check(
    (await count('.board .square.target')) === 46,
    'crazyhouse: a knight may be dropped on each of the 46 empty squares',
  );
  await shot('50-hand-held.png');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('.board .square.target'));
  await page.click('[data-hand="White"] [data-held="knight"]');
  await page.click('[data-square="e4"]');
  await page.waitForSelector('[data-square="e4"].last-mine .piece', { timeout: 20_000 });
  await settled();
  check(
    (await page.locator('.move-list .move').first().textContent())?.includes('@e4'),
    'crazyhouse: the drop is written with @e4',
  );
  check(
    (await count('[data-hand="White"] [data-held="knight"] .hand-count')) === 0,
    'crazyhouse: one knight is left in hand',
  );
  await page.click('[data-hand="White"] [data-held="queen"]');
  await page.waitForSelector('.board .square.target');
  const aims = await page
    .locator('.board .square.target')
    .evaluateAll((squares) => squares.map((square) => square.getAttribute('data-square')));
  await page.keyboard.press('Escape');
  const aim = aims.find((name) => name.endsWith('3'));
  const queenBox = await page.locator('[data-hand="White"] [data-held="queen"]').boundingBox();
  const aimed = await center(aim);
  await page.mouse.move(queenBox.x + queenBox.width / 2, queenBox.y + queenBox.height / 2);
  await page.mouse.down();
  await page.mouse.move(queenBox.x + queenBox.width / 2 + 12, queenBox.y - 12, { steps: 3 });
  await page.waitForSelector('.hand-ghost');
  await page.mouse.move(aimed.x, aimed.y, { steps: 8 });
  await shot('51-hand-drag.png');
  await page.mouse.up();
  await page.waitForSelector(`[data-square="${aim}"].last-mine .piece`, { timeout: 20_000 });
  check((await count('.hand-ghost')) === 0, 'crazyhouse: the dragged piece is gone after the drop');
  await settled();
  step(`crazyhouse: dropped a knight on e4 by clicking and the queen on ${aim} by dragging, written with @`);
  await startGame('crazyhouse-fog', 'e2', { bot: 'random', color: 'White' });
  check((await count('[data-hand="Black"].hand-hidden')) === 1, 'crazyhouse-fog: the enemy hand is a question mark');
  await shot('52-hand-fog.png');
  await startGame('shogi', 'e1', { bot: 'random', color: 'White' });
  check(
    (await count('.board .square')) === 81 && (await count('[data-hand]')) === 2,
    'shogi: 81 squares and two hands',
  );
  await shot('53-shogi.png');
  await startGame('draughts-10', 'a1', { bot: 'random', color: 'White' });
  check((await count('.board .piece')) === 40, 'draughts-10: 20 men a side');
  await page.click('[data-tab="pieces"]');
  await shot('54-draughts.png');
  await page.click('[data-tab="moves"]');
  step('crazyhouse-fog hides the enemy hand; shogi and draughts-10 drawn');

  // Roadmap 24: the palaces and the pass of janggi, the big board of chu shogi, traps and portals
  // that move.
  await startGame('janggi', 'e2', { bot: 'greedy', color: 'White' });
  check(
    (await count('.board .palace-lines')) === 10,
    'janggi: the diagonals of both palaces are drawn on their ten points',
  );
  // Roadmap 26: the bot has set its horses and elephants out, White chooses next.
  check((await count('.lineups [data-lineup]')) === 4, 'janggi: four ways to set the pieces out');
  check((await count('.lineup[data-lineup="outer"] .piece')) === 4, 'janggi: a choice shows its four pieces');
  check(await page.locator('button.hint-move').isDisabled(), 'janggi: no hint before the game has begun');
  await shot('60-janggi-lineups.png');
  await page.click('[data-lineup="outer"]');
  await page.waitForFunction(() => document.querySelector('.lineups') === null, null, { timeout: 20_000 });
  await settled();
  check((await count('[data-square="b1"] [data-kind="janggi_elephant"]')) === 1, 'janggi: the elephants stand outside');
  check((await count('[data-square="c1"] [data-kind="horse"]')) === 1, 'janggi: the horses stand inside');
  check((await count('.move-list .move')) === 0, 'janggi: setting the pieces out is no move');
  check(
    ((await page.locator('[data-points="Black"]').textContent()) ?? '').includes('73,5'),
    'janggi: Black starts with 73.5 points',
  );
  await page.click('button.pass-action');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 2, null, {
    timeout: 20_000,
  });
  await settled();
  check((await page.locator('.move-list .move').first().textContent()) === '--', 'janggi: a pass is written --');
  // The bot is ahead on points: it passes too, and wins.
  check(
    ((await page.locator('.status').first().textContent()) ?? '').includes('đối thủ nhiều điểm hơn'),
    'janggi: two passes in a row, and Black wins on points',
  );
  await shot('60-janggi.png');
  await startGame('chu-shogi', 'e1', { bot: 'random', color: 'White' });
  check(
    (await count('.board .square')) === 144 && (await count('.board .piece')) === 92,
    'chu-shogi: 144 squares and 46 pieces a side',
  );
  await page.click('[data-tab="pieces"]');
  await shot('61-chu-shogi.png');
  await page.click('[data-tab="moves"]');
  step('janggi: palace diagonals, setting the pieces out, two passes and a win on points; chu shogi drawn');
  await startMode('classic', ['traps', 'wander'], 'square-8', 'e2', { bot: 'random', color: 'White', seed: '3' });
  check((await count('.board [data-tile="trap"]')) >= 2, 'traps: there are traps on the board');
  const portalEnds = await count('.board [data-portal]');
  check(portalEnds === 2 || portalEnds === 4, `wander: a pair of portals or two, found ${portalEnds} ends`);
  const portalAt = () =>
    page.locator('.board [data-portal]').evaluateAll((squares) =>
      squares
        .map((square) => square.getAttribute('data-square'))
        .sort()
        .join(' '),
    );
  const portalsBefore = await portalAt();
  await page.click('[data-tab="pieces"]');
  await shot('62-traps-legend.png');
  await page.click('[data-tab="moves"]');
  // The portals move on after ten plies: five knight moves, out and back along the edge.
  for (const [from, to] of [
    ['b1', 'a3'],
    ['a3', 'b1'],
    ['b1', 'a3'],
    ['a3', 'b1'],
    ['b1', 'a3'],
  ])
    await move(from, to);
  const portalsAfter = await portalAt();
  check(portalsAfter !== portalsBefore, `wander: the portals should have moved from ${portalsBefore}`);
  check(
    ((await page.locator('.side, aside, body').first().textContent()) ?? '').includes('Cổng vừa dời sang chỗ khác'),
    'wander: the panel says that the portals moved',
  );
  await shot('63-portals-moved.png');
  step(`traps and moving portals: from ${portalsBefore} to ${portalsAfter}`);

  // The settings page: board colours, no coordinates; back to the defaults afterwards.
  await openSettings(page, 'board');
  await page.waitForSelector('.settings .theme-choice[data-theme="brown"]');
  await page.click('.theme-choice[data-theme="brown"]');
  await page.click('[data-setting="coordinates"] input');
  const light = await page.locator('[data-square="a8"]').evaluate((square) => getComputedStyle(square).backgroundColor);
  check(light === 'rgb(240, 217, 181)', `settings: a8 should be light brown, found ${light}`);
  check((await count('.board-frame.no-coords')) === 1, 'settings: the coordinates are hidden');
  await shot('42-settings.png');
  await page.click('.theme-choice[data-theme="green"]');
  await page.click('[data-setting="coordinates"] input');
  check((await count('.board-frame.no-coords')) === 0, 'settings: the coordinates are back');
  await openPage(page, 'play');
  step('settings: brown board without coordinates, then back to the defaults');

  // Modes in layers (roadmaps 14, 18): army, rules, board, then the bot.
  await openSetup();
  await page.waitForSelector('.army-list [data-army="custom"]');
  await chooseArmies(['classic', 'custom']);
  check(
    (await count('.army-list .active')) === 2 && (await count('.army-mix')) === 1,
    'armies: two ticked, and what that means',
  );
  await shot('28-setup-armies.png');
  await chooseArmies(['classic']);
  check((await count('.army-list [data-army="classic"] input:disabled')) === 1, 'armies: the last one ticked stays');
  await page.click('button.setup-next');
  await chooseRules(['terrain']);
  check(
    (await count('.rule-card')) === 28,
    'rules: the twenty-eight cards of the second layer (roadmap 34: the ranks, the front rank; roadmap 44: face down; roadmap 45: the duck; roadmap 52: races and classes)',
  );
  check(
    (await count('[data-rule-amounts="terrain"] [data-rule-tile]')) === 3,
    'rules: the card of the terrain says what each of its tiles does',
  );
  check(
    (await count('[data-rule="objects"] [data-rule-tile="portal"]')) === 1,
    'rules: the card of the objects explains the portals',
  );
  await shot('28b-setup-rules.png');
  await page.click('button.setup-next');
  await page.waitForSelector('[data-setup-step="players"]');
  check((await count('[data-count-field="sides"] button')) === 5, 'players: games of 2, 3, 4, 5 and 6 sides');
  await page.click('[data-count-field="sides"] [data-count-value="4"]');
  await page.click('[data-count-field="people"] [data-count-value="2"]');
  await page.click('[data-person-seat="Blue"]');
  check((await count('.seats-summary[data-people="3"][data-bots="1"]')) === 1, 'players: a third seat became a person');
  await page.click('[data-person-seat="Black"]');
  check((await count('.seats-summary[data-people="2"][data-bots="2"]')) === 1, 'players: White and Blue, two bots');
  await shot('28c-setup-players.png');
  await page.click('button.setup-next');
  check(
    (await count('.board-card')) === 7,
    'boards: three crosses, an octagon, a diamond, a ring and a round board for four sides',
  );
  await page.click('button[data-step="players"]');
  await page.click('[data-count-field="sides"] [data-count-value="2"]');
  await choosePeople(1);
  await page.waitForSelector('.board-card[data-board="square-16"]');
  check(
    (await count('.board-card')) === 22,
    'modes: 5 square boards, 10 boards of other games, two hexagons, an octagon, a diamond, a ring and two round boards for two sides',
  );
  await shot('29-setup-boards.png');
  await page.click('button[data-board="square-10"]');
  await page.waitForSelector('[data-setup-step="prepare"] [data-prepare-kind="army"]');
  await page.click('button.setup-next');
  await page.selectOption('select[name="bot"]', 'alphabeta');
  await page.click('button[data-level="6"]');
  await shot('30-setup-levels.png');
  await startMode('classic', ['terrain'], 'square-10', 'e2', { bot: 'random', color: 'White' });
  check((await count('.board .square')) === 100, 'terrain on 10x10: expected 100 squares');
  const terrain = await count('.board .square.has-tile');
  check(terrain === 16, `terrain on 10x10: ${terrain} terrain squares, expected 8 on each half`);
  await shot('31-mode-terrain.png');
  // "Unfair" against the fog: the bot opens as White; nothing tells the player how it plays.
  await startMode('classic', ['fog'], 'square-10', 'e9', { bot: 'alphabeta', color: 'Black', level: 6 });
  await page.waitForSelector('.board .square.fog');
  const unfairBar = (await page.locator('.player-bar[data-player="White"] .player-name').textContent()) ?? '';
  check(unfairBar.includes('6'), `unfair: the bot bar should name level 6, found "${unfairBar}"`);
  const pageText = (await page.locator('body').innerText()).toLowerCase();
  check(!pageText.includes('seer') && !pageText.includes('xuyên'), 'unfair: the page should not say how the bot sees');
  await shot('32-mode-fog-unfair.png');
  step(
    `modes: armies and rules, 10 boards, terrain on 10x10 with ${terrain} terrain squares, "Unfair" in the fog on 10x10`,
  );

  // Roadmap 34: what does not go together is locked, and says why; the ranks and the front rank.
  await openSetup();
  await chooseArmies(['custom']);
  await page.click('[data-army-sides="same"]');
  await page.click('button.setup-next');
  await chooseRules(['shuffle']);
  await showStep(page, 'army');
  check(
    await page.locator('[data-army-sides="own"]').isDisabled(),
    'custom+shuffle: an army for each side is locked out',
  );
  check((await count('[data-sides-clash="shuffle"]')) === 1, 'custom+shuffle: and says which rule is in the way');
  await page.click('button.setup-next');
  await chooseRules([]);
  await showStep(page, 'army');
  await page.click('[data-army-sides="own"]');
  await page.click('button.setup-next');
  check(
    (await count('[data-rule="shuffle"][data-standing="clash"] input:disabled')) === 1,
    'custom, an army each: the shuffle that is the same for both is locked out',
  );
  const why = (await page.locator('[data-rule="shuffle"] .rule-reason').textContent()) ?? '';
  check(why.length > 20, `custom, an army each: the reason on the card, found "${why}"`);
  await page.locator('[data-rule="shuffle"]').scrollIntoViewIfNeeded();
  await shot('70-rules-clash.png');
  await showStep(page, 'army');
  await page.click('[data-army-sides="same"]');
  await chooseArmies(['classic']);
  await page.click('button.setup-next');
  await chooseRules(['ranks3', 'front']);
  check((await count('[data-rule="ranks"].active [data-ranks="3"].active')) === 1, 'ranks: three are chosen');
  check((await count('.army-sides [data-army-sides]')) === 2, 'front: the same front rank for both sides, or one each');
  await page.locator('[data-rule="ranks"]').scrollIntoViewIfNeeded();
  await shot('71-rules-ranks.png');
  await startMode('classic', ['objects', 'traps', 'ranks3', 'front'], 'square-12', 'e3', {
    bot: 'random',
    color: 'White',
    seed: '5',
  });
  check((await count('.board .piece')) === 72, 'ranks3 on 12x12: three ranks of twelve pieces a side');
  const front = await page
    .locator('.board .square .piece')
    .evaluateAll((pieces) =>
      pieces
        .filter((piece) => piece.closest('[data-square]')?.getAttribute('data-square')?.endsWith('3'))
        .map((piece) => piece.getAttribute('data-kind')),
    );
  check(
    front.length === 12 && front.some((kind) => kind !== 'pawn'),
    `front: the front rank is drawn, found ${front.join(' ')}`,
  );
  // What lies on the board is explained beside it, and on the square pointed at.
  check(
    (await count('.map-notes [data-map-note="bomb"]')) === 1 &&
      (await count('.map-notes [data-map-note="portal"]')) === 1,
    'map notes: the bomb and the portals are explained',
  );
  await shot('72-map-notes.png');
  const bare = await page
    .locator('.board .square[data-tile="bomb"]:not(:has(.piece))')
    .first()
    .getAttribute('data-square');
  await page.hover(`[data-square="${bare}"]`);
  await page.waitForSelector(`.square-tip[data-tip="${bare}"]`);
  check(
    ((await page.locator('.square-tip').textContent()) ?? '').includes('nổ'),
    'tip: the square of a bomb says that it goes off',
  );
  check((await count('.piece-inspector [data-ground="bomb"]')) === 1, 'inspector: the bomb pointed at, in full');
  const tipBox = await page.locator('.square-tip').boundingBox();
  const boardBox = await page.locator('.board').boundingBox();
  check(
    tipBox.x >= boardBox.x - 1 &&
      tipBox.x + tipBox.width <= boardBox.x + boardBox.width + 1 &&
      tipBox.y >= boardBox.y - 1 &&
      tipBox.y + tipBox.height <= boardBox.y + boardBox.height + 1,
    'tip: it stays on the board',
  );
  await shot('73-tip-bomb.png');
  const gate = await page.locator('.board .square[data-portal]').first().getAttribute('data-square');
  await page.hover(`[data-square="${gate}"]`);
  await page.waitForSelector(`.square-tip[data-tip="${gate}"]`);
  check((await count('.board .square.joined')) === 2, 'tip: both ends of the portal are shown');
  await shot('74-tip-portal.png');
  await page.click('[data-tab="pieces"]');
  check((await count('.map-legend .legend-tip')) >= 4, 'legend: each thing on the board with what it does');
  check(
    (await page.locator('.legend').first().getAttribute('class')).includes('map-legend'),
    'legend: the map comes first',
  );
  await shot('75-map-legend.png');
  await page.click('[data-tab="moves"]');
  // Without the setting nothing pops up over the board.
  await openSettings(page, 'board');
  await page.click('[data-setting="tileTips"] input');
  await openPage(page, 'play');
  await page.hover('[data-square="a1"]');
  await page.hover(`[data-square="${bare}"]`);
  await page.waitForSelector('.piece-inspector [data-ground="bomb"]');
  await page.waitForTimeout(700);
  check((await count('.square-tip')) === 0, 'tip: turned off in the settings');
  await openSettings(page, 'board');
  await page.click('[data-setting="tileTips"] input');
  await openPage(page, 'play');
  step(
    'rules that clash are locked with the reason; three ranks with a drawn front rank; the things on the board explained beside it, over it and in the legend',
  );

  // Roadmap 36: how much of each thing is on the map; and what would leave a rule nothing to lay.
  const amount = (rule, tile, wanted) =>
    page.click(`[data-rule-amounts="${rule}"] [data-rule-tile="${tile}"] [data-amount="${wanted}"]`);
  await openSetup();
  await chooseArmies(['classic']);
  await page.click('button.setup-next');
  await chooseRules(['terrain', 'forest', 'objects', 'wander', 'gates']);
  check(
    await page.locator('[data-rule-amounts="forest"] [data-amount="0"]').isDisabled(),
    'amounts: the only thing the forest lays cannot be left out',
  );
  check((await count('[data-rule-amounts="forest"] [data-map-fault="empty"]')) === 1, 'amounts: and the card says why');
  check(
    await page.locator('[data-rule-amounts="wander"] [data-amount="0"]').isDisabled(),
    'amounts: portals that move are there',
  );
  check(
    await page.locator('[data-rule-amounts="gates"] [data-rule-tile="lever"] [data-amount="0"]').isDisabled(),
    'amounts: gates need a lever',
  );
  await chooseRules(['terrain', 'objects']);
  check(
    (await count('[data-rule-amounts="objects"] [data-rule-tile="watchtower"] [data-amount]')) === 0,
    'amounts: no watchtowers without the fog',
  );
  await amount('terrain', 'rock', 0);
  await amount('terrain', 'water', 0);
  await amount('terrain', 'mud', 200);
  await amount('objects', 'bomb', 3);
  await amount('objects', 'sanctuary', 0);
  await amount('objects', 'portal', 2);
  check(
    (await count('[data-rule-amounts="terrain"] [data-rule-tile="mud"] [data-amount="200"].active')) === 1,
    'amounts: much mud is chosen',
  );
  check(
    ((await page.locator('button[data-step="rules"] small').textContent()) ?? '').includes('bản đồ tự chỉnh'),
    'amounts: the summary of the step says so',
  );
  await page.locator('[data-rule-amounts="terrain"]').scrollIntoViewIfNeeded();
  await shot('76-map-amounts.png');
  await page.locator('[data-rule-amounts="objects"]').scrollIntoViewIfNeeded();
  await shot('76b-map-amounts-objects.png');
  await startMode('classic', ['terrain', 'objects'], 'square-12', 'e2', { bot: 'random', color: 'White', seed: '4' });
  const lying = async (tile) => count(`.board .square[data-tile="${tile}"]`);
  const mud = await lying('mud');
  check(
    (await lying('rock')) === 0 && (await lying('water')) === 0 && mud >= 10,
    `amounts: only mud, and much of it, found ${mud}`,
  );
  check(
    (await lying('bomb')) === 6 && (await lying('treasure')) === 2 && (await lying('sanctuary')) === 0,
    'amounts: three bombs a side, a treasure each, no sanctuary',
  );
  check((await count('.board .square[data-portal]')) === 8, 'amounts: two pairs of portals a side');
  await shot('77-map-amounts-game.png');
  await openSetup();
  await page.click('button.setup-next');
  for (const rule of ['terrain', 'objects']) await page.click(`[data-rule-amounts="${rule}"] [data-amounts-reset]`);
  check(
    (await count('[data-amounts-reset]')) === 0 &&
      (await count('[data-rule-tile="bomb"] [data-amount="1"].active')) === 1,
    'amounts: back to the usual ones',
  );
  step(`the amounts of the map: no rocks, ${mud} squares of mud, three bombs and two pairs of portals a side`);

  // Roadmap 36: more ranks and a drawn front rank on crosses, hexagons and the boards of other games.
  const kindsAt = (color) =>
    page
      .locator(`.board .piece.${color}`)
      .evaluateAll((pieces) => pieces.map((piece) => piece.getAttribute('data-kind') ?? ''));
  await startMode('classic', ['ranks3'], 'cross-16', 'e3', { bot: 'random', color: 'White', seed: '2' });
  check((await kindsAt('white')).length === 24, 'ranks3 on the cross: three ranks of eight pieces');
  await shot('78-cross-ranks.png');
  await startMode('classic', ['ranks4', 'front'], 'hex-15', 'h1', { bot: 'random', color: 'White', seed: '2' });
  const hexArmy = await kindsAt('white');
  check(
    hexArmy.length > 30 && new Set(hexArmy).size > 7 && hexArmy.every((kind) => kind.startsWith('hex_')),
    `ranks4+front on the hexagon: ${hexArmy.length} pieces, ${[...new Set(hexArmy)].join(' ')}`,
  );
  await page.waitForTimeout(500);
  await shot('79-hex-ranks-front.png');
  await startMode('classic', ['ranks4', 'front'], 'xiangqi', 'e1', { bot: 'random', color: 'White', seed: '2' });
  const redArmy = await kindsAt('white');
  check(
    redArmy.length > 16 && redArmy.filter((kind) => kind === 'general' || kind === 'xiangqi_general').length <= 1,
    `ranks4+front on the xiangqi board: ${redArmy.join(' ')}`,
  );
  await shot('80-xiangqi-ranks-front.png');
  await openSetup();
  await page.click('button.setup-next');
  await chooseRules([]);
  step(
    `more ranks and drawn fronts on the cross, the hexagon (${hexArmy.length} pieces a side) and the board of xiangqi (${redArmy.length})`,
  );

  // What could not be chosen before roadmap 18: custom pieces and the fog together, with the forest.
  await startMode('custom', ['fog'], 'square-8', 'e2', { bot: 'random', color: 'White' });
  check((await count('.board .square.fog')) > 0, 'custom+fog: the fog is there');
  check((await count('.board .piece.svg.figure')) > 0, 'custom+fog: custom pieces are drawn as figures');
  await shot('31b-custom-fog.png');
  await openSetup();
  await chooseArmies(['custom']);
  await page.click('button.setup-next');
  await chooseRules(['forest']);
  check(
    (await count('[data-rule="fog"].active input:disabled')) === 1,
    'custom+forest: the forest brings the fog, ticked and locked',
  );
  await shot('31c-forest-brings-fog.png');
  // Roadmap 21: counting checks does not go with the fog, so its card is locked, with the reason.
  check(
    (await count('[data-rule="checks"].clashing input:disabled')) === 1,
    'custom+forest: counted checks are locked out',
  );
  await chooseRules([]);
  await chooseRules(['checks']);
  check((await count('[data-rule="fog"].clashing input:disabled')) === 1, 'custom+checks: the fog is locked out');
  check((await count('[data-rule="ambush"].clashing input:disabled')) === 1, 'custom+checks: the ambush is locked out');
  await page.locator('[data-rule="fog"]').scrollIntoViewIfNeeded();
  await shot('31d-checks-lock-fog.png');
  await chooseRules([]);
  step('custom pieces in the fog; the forest brings the fog with it; counted checks lock the fog out');

  // More players and other shapes (roadmap 15). The seed is fixed: with 5 of the seeds 1..40 e11-e9
  // opens the way to Red's king and Black's queen takes it, so the game is over before Red resigns.
  await startMode('classic', [], 'cross-12', 'f12', { bot: 'greedy', color: 'Red', seed: '3' });
  check((await count('.player-row .player-bar')) === 3, 'cross-12: a bar for each of the three other players');
  check((await count('.board .square.hole')) === 36, 'cross-12: the four cut corners (3x3) are not drawn');
  check((await count('.move-list .move-row.round')) === 1, 'cross-12: White and Black moved in the first round');
  await move('e11', 'e9');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move-row.round').length === 2, null, {
    timeout: 30_000,
  });
  await shot('34-cross-four.png');
  // The analysis of a game of four (roadmap 32): one column and one line for each player.
  await page.click('button.resign');
  await page.click('button.resign');
  await page.waitForSelector('.end-dialog', { timeout: 20_000 });
  await page.click('.end-dialog button.end-review');
  await page.click('button.analyze-game');
  await page.waitForSelector('.analysis-panel[data-analysis="done"]', { timeout: 120_000 });
  check((await count('.review-table thead th')) === 4, 'analysis of four: a column for each player');
  check((await count('.advantage-line')) === 4, 'analysis of four: a line for each player');
  await shot('34b-analysis-four.png');
  await startMode('classic', [], 'hex-11', 'g1', { bot: 'random', color: 'White' });
  check((await count('.board.hex .square')) === 91, 'hex-11: 91 hexagonal cells');
  check((await count('.board.hex .piece.svg')) === 36, 'hex-11: the 36 hexagonal pieces drawn like chess pieces');
  await move('f5', 'f6');
  await shot('35-hex-glinski.png');
  await startMode('classic', ['fog'], 'hex-13-6', 'g1', { bot: 'random', color: 'White' });
  check((await count('.board.hex .square')) === 127, 'hex-13-6: 127 hexagonal cells');
  await page.waitForSelector('.board.hex .square.fog');
  check((await count('.player-row .player-bar')) === 5, 'hex-13-6: a bar for each of the five other players');
  await shot('36-hex-six-fog.png');
  step('more players: four on cross-12 as Red, hexagonal chess, six on a hexagon in the fog');

  // Roadmap 35: arcane pieces made for hexagons, played for checkmate.
  await startMode('arcane', [], 'hex-11', 'g1', { bot: 'random', color: 'White', seed: '3' });
  const onHexagons = await page
    .locator('.board.hex .piece')
    .evaluateAll((pieces) => pieces.map((piece) => piece.getAttribute('data-kind') ?? ''));
  check(
    onHexagons.length === 36 && onHexagons.every((kind) => kind.startsWith('hex_')),
    `arcane on hexagons: ${[...new Set(onHexagons)].join(' ')}`,
  );
  await shot('36b-hex-arcane.png');
  step('arcane pieces on hexagons');

  // Roadmap 24: armies mixed on one back rank, the pieces of both on the board.
  await startMode('classic+eastern', [], 'square-8', 'e2', { bot: 'random', color: 'White', seed: '3' });
  check(
    (await count('.board .piece.token')) > 0 && (await count('.board .piece.svg')) > 16,
    'classic+eastern: pieces of both kinds on the board',
  );
  await shot('60-mixed-armies.png');
  step('classic and eastern pieces mixed in one game');

  // Two people at this computer. Nothing is hidden: whoever has the turn moves, the board stays.
  // Races and classes (roadmap 52): both armies are told beside the board, and every tier in the list.
  await startMode('custom', ['synergy'], 'square-10', 'e2', { bot: 'random', color: 'White', seed: '4' });
  await page.waitForSelector('.trait-bar');
  check((await count('.trait-bar [data-army-of]')) === 2, 'synergy: both armies should be told beside the board');
  const reached = await count('.trait-bar [data-army-of="White"] .trait-chip');
  check(reached > 0, 'synergy: the army of this seed should have a tier');
  await shot('60b-synergy.png');
  await page.click('[data-open-traits]');
  await page.waitForSelector('.synergy-legend [data-army-traits="White"] .trait-row');
  check(
    (await count('.synergy-legend [data-army-traits="White"] .trait-row:not([data-reached="0"])')) === reached,
    'synergy: the list and the bar should tell of the same tiers',
  );
  // What an army has not reached is told when asked for.
  await page.click('.synergy-legend [data-army-traits="White"] .trait-row[data-reached="0"] .trait-head');
  await page.waitForSelector('.synergy-legend .trait-row[data-reached="0"] .trait-tiers li');
  const wide = await page
    .locator('.synergy-legend [data-army-traits="White"]')
    .evaluate((army) =>
      [...army.querySelectorAll('.trait-head, .trait-tiers')].every(
        (part) => part.clientWidth > army.clientWidth * 0.8,
      ),
    );
  check(wide, 'synergy: the lines of the list should take the width of the panel');
  await shot('60c-synergy-tiers.png');
  await page.click('[data-tab="moves"]');
  await move('e2', 'e3');
  step(`races and classes: ${reached} tiers of White told beside the board, every tier in the list, a move played`);
  await startMode('classic', [], 'square-8', 'e2', { people: 2 });
  await sharedMove('e2', 'e4');
  await page.waitForFunction(() => document.querySelector('.status')?.textContent?.includes('Đen'), null, {
    timeout: 10_000,
  });
  check((await topLeftSquare()) === 'a8', "two people: the board stays White's way up");
  await sharedMove('e7', 'e5');
  check(
    (await page.locator('.move-list .move').allTextContents()).join(' ') === 'e4 e5',
    'two people: both moves are in the list',
  );
  await page.click('button.offer-draw');
  await page.click('.shared-offer [data-answer="Black"] button.accept-draw', { timeout: 20_000 });
  await page.waitForSelector('.status.finished', { timeout: 20_000 });
  await page.click('.end-dialog button.end-close');
  await shot('61-two-people.png');
  step('two people at one computer: e4 e5 without turning the board, a draw offered and accepted');

  // In the fog the screen changes hands behind a cover.
  await startMode('classic', ['fog'], 'square-8', 'e2', { people: 2, clock: '10+0' });
  await move('e2', 'e4');
  await page.waitForSelector('.hand-over[data-hand-over="Black"]', { timeout: 20_000 });
  check(
    (await topLeftSquare()) === 'a8' && (await count('.board .square.fog')) > 0,
    'fog for two: White still looks at the board',
  );
  await page.click('button.pass-screen');
  await page.waitForSelector('.curtain[data-curtain="Black"]');
  const beneath = await page.evaluate(() => {
    const square = document.querySelector('[data-square="e4"]').getBoundingClientRect();
    return (
      document.elementFromPoint(square.x + square.width / 2, square.y + square.height / 2)?.closest('.curtain') !== null
    );
  });
  check(beneath, 'fog for two: the cover hides the board');
  await shot('62-curtain.png');
  await page.click('button.take-seat');
  await page.waitForFunction(
    () => document.querySelector('.board .square')?.getAttribute('data-square') === 'h1',
    null,
    { timeout: 20_000 },
  );
  check((await count('.curtain')) === 0, 'fog for two: the cover is gone');
  check(
    (await page.locator('.move-list .move').first().textContent()) === '?',
    "fog for two: Black is not told White's move",
  );
  check(await page.locator('button.takeback').isDisabled(), 'fog for two: no move is taken back');
  await move('e7', 'e5');
  await page.waitForSelector('.hand-over[data-hand-over="White"]');
  await shot('63-fog-two-people.png');
  step('two people in the fog: the cover between them, each sees their own side only');

  // Two people and two bots around a cross, a clock each; one of the bots is another one.
  await openSetup();
  await chooseArmies(['classic']);
  await page.click('button.setup-next');
  await chooseRules([]);
  await page.click('button.setup-next');
  await page.click('[data-count-field="sides"] [data-count-value="4"]');
  await page.click('[data-count-field="people"] [data-count-value="2"]');
  // The seats chosen last time are remembered (White and Blue): Black takes Blue's place.
  await page.click('[data-person-seat="Black"]');
  await page.click('[data-person-seat="Blue"]');
  check((await count('[data-person-seat][aria-pressed="true"]')) === 2, 'four sides: White and Black are people');
  await page.click('button.setup-next');
  await page.click('button[data-board="cross-12"]');
  await page.click('button.setup-next');
  await page.click('.seat-bots summary');
  await page.selectOption('.seat-row[data-seat="Blue"] select.seat-bot', 'greedy');
  await shot('64-setup-seat-bots.png');
  await finishSetup('classic-cross-12', 'e2', { bot: 'random', clock: '3+2' });
  check((await count('.clock')) === 4, 'four sides: a clock for each');
  const blueBar = (await page.locator('.player-bar[data-player="Blue"] .player-name').textContent()) ?? '';
  const redBar = (await page.locator('.player-bar[data-player="Red"] .player-name').textContent()) ?? '';
  check(blueBar.includes('greedy') && redBar.includes('random'), `four sides: Red "${redBar}", Blue "${blueBar}"`);
  await sharedMove('e2', 'e3');
  await page.waitForSelector('.clock.running[data-clock="Black"]', { timeout: 20_000 });
  check((await center('e2')).y > (await center('e11')).y, "four sides: the board stays White's way up");
  // The pawn leaves the diagonal of White's bishop on f1 open to the king on a6: asked first (roadmap 64).
  await page.click('[data-square="b5"]');
  await page.waitForSelector('[data-square="b5"].selected');
  await page.click('[data-square="c5"]');
  await page.waitForSelector('.confirm-move[data-exposed]', { timeout: 20_000 });
  await page.click('.confirm-move .confirm-yes');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length === 4, null, {
    timeout: 30_000,
  });
  await shot('65-four-two-people.png');
  step('four sides: two people, a random and a greedy bot, four clocks');

  // Cờ Tam Quốc (roadmap 19): three halves of a xiangqi board round a river; the rules that suit
  // three players and its board may be added (roadmap 33), races and classes since roadmap 56.
  await openSetup();
  await page.click('button[data-army="kingdoms"]');
  check(
    (await count('[data-rule]')) === 18 &&
      (await count('[data-rule="ambush"]')) === 1 &&
      (await count('[data-rule="river"]')) === 1 &&
      (await count('[data-rule="facedown"]')) === 1 &&
      (await count('[data-rule="synergy"]')) === 1,
    'kingdoms: the eighteen cards of rules that go on the board of three kingdoms, hiding, a river, lying face down and races and classes among them',
  );
  await chooseRules([]);
  await page.click('button.setup-next');
  check((await count('.sides-fixed')) === 1, 'kingdoms: always three sides');
  await choosePeople(1);
  check(
    (await count('.setup [data-naming="kingdoms"] button[data-color]')) === 4,
    'kingdoms: the three kingdoms and "random" to play',
  );
  await finishSetup('three-kingdoms', 'e1', { bot: 'random', color: 'White' });
  check((await count('.board.kingdoms .square')) === 135, 'kingdoms: 135 points');
  // Each kingdom: 5 ranks, 9 files, 2 palace diagonals, 4 lines over the river and 1 to the centre.
  check((await count('.board.kingdoms .board-lines line')) === 63, 'kingdoms: the 63 lines of the board are drawn');
  check((await count('.board.kingdoms .piece.token.disc')) === 54, 'kingdoms: 18 discs for each kingdom');
  check((await count('.app[data-naming="kingdoms"]')) === 1, 'kingdoms: the players are named by kingdom');
  check((await count('.player-row .player-bar')) === 2, 'kingdoms: a bar for each of the other two kingdoms');
  await page.click('[data-square="e5"]');
  await page.waitForSelector('[data-square="e10"].capture');
  check(
    (await count('[data-square="e15"].capture')) === 1,
    'kingdoms: the middle soldier forks over the river to both neighbours',
  );
  await shot('47-kingdoms-fork.png');
  await page.click('[data-square="e5"]');
  await move('a1', 'a2');
  await page.waitForFunction(() => document.querySelectorAll('.move-list .move').length >= 3, null, {
    timeout: 30_000,
  });
  await shot('48-kingdoms.png');
  // The piece under the pointer, then its card with the I key (roadmap 18).
  await page.hover('[data-square="c3"]');
  await page.waitForSelector('.piece-inspector[data-inspect="kingdom_banner"]');
  await page.keyboard.press('i');
  await page.waitForSelector('.piece-modal[data-piece="kingdom_banner"] .move-diagram', { timeout: 20_000 });
  check((await count('.piece-modal .piece-lines li')) >= 1, "piece card: the banner's moves in words");
  await shot('49-piece-card.png');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('.piece-modal'));
  await page.click('[data-tab="pieces"]');
  await page.click('.legend-open[data-open-piece="cannon"]');
  await page.waitForSelector('.piece-modal[data-piece="cannon"]');
  await page.click('.piece-modal .modal-close');
  await page.click('[data-tab="moves"]');
  step(
    "Cờ Tam Quốc: 135 points, lines and river, 54 discs, the middle soldier forks; the banner's card by hover and I, the cannon's from the legend",
  );

  // Roadmap 33: a rule on the board of Cờ Tam Quốc; the half of every kingdom gets as many of its tiles.
  await openSetup();
  await page.click('button[data-army="kingdoms"]');
  await chooseRules(['gates']);
  await page.click('button.setup-next');
  await choosePeople(1);
  await finishSetup('classic_gates-kingdoms', 'e1', { bot: 'random', color: 'White', seed: '3' });
  check(
    (await count('.board.kingdoms .square.tile-lever')) === 3 &&
      (await count('.board.kingdoms .square.tile-gate_open')) === 3,
    'kingdoms with gates: a lever and an open gate in every kingdom',
  );
  await shot('48b-kingdoms-gates.png');
  step(
    'Cờ Tam Quốc with Gates and Levers: the classic army on the board of three kingdoms, a lever and an open gate in every half',
  );

  // Roadmap 35: other pieces on that board, some of them hidden in a forest.
  await startMode('custom', ['forest'], 'kingdoms', 'e1', { bot: 'random', color: 'White', seed: '3' });
  check((await count('.board.kingdoms .square.tile-forest')) >= 3, 'kingdoms: a forest in every kingdom');
  const drawn = await page
    .locator('.board.kingdoms .piece')
    .evaluateAll((pieces) => pieces.map((piece) => piece.getAttribute('data-kind')));
  check(drawn.length >= 18, `kingdoms with drawn pieces: only ${drawn.length} in sight`);
  // Every kingdom has its own colour, the figures like the discs: Wu (Red) is green.
  const fills = await page
    .locator('.board.kingdoms .piece.svg')
    .evaluateAll((pieces) =>
      Object.fromEntries(
        pieces.map((piece) => [
          ['white', 'black', 'red'].find((side) => piece.classList.contains(side)),
          getComputedStyle(piece).getPropertyValue('--fill').trim(),
        ]),
      ),
    );
  check(
    fills.white === '#c9473d' && (fills.red ?? '#3f9a52') === '#3f9a52',
    `kingdoms: the figures wear the colours of the kingdoms, got ${JSON.stringify(fills)}`,
  );
  await shot('48c-kingdoms-custom.png');
  step('custom pieces and a forest on the board of three kingdoms');

  // Cờ Tư Lệnh (roadmap 23), from two saved games.
  const load = async (name, variant) => {
    await openPage(page, 'saves');
    await page.locator('.save-item', { hasText: name }).locator('button.load-save').click();
    await page.waitForSelector(`.board[data-variant="${variant}"]`, { state: 'visible', timeout: 20_000 });
    await settled();
  };
  const units = () =>
    page.locator('.unit-chooser .unit-option').evaluateAll((options) => options.map((option) => option.dataset.unit));
  await load('Hải lục không quân', 'commander-chess');
  check(
    (await count('.board .square')) === 132 && (await count('.board .tile-sea')) === 24,
    'commander: 11x12 with two files of sea',
  );
  check(
    (await count('.board .square.tile-sea:is([data-square^="j"], [data-square^="k"])')) === 24,
    'commander: the sea is on the right of White',
  );
  check(
    (await count('.board .river-line')) === 9 && (await count('.board .zone-ford .river-line')) === 2,
    'commander: the river from a to i, with two fords',
  );
  check(
    (await count('[data-square="i4"] .cargo-piece')) === 2,
    'commander: the ship on i4 shows the two pieces it carries',
  );
  check(
    (await count('[data-square="f4"] [data-cargo="militia"]')) === 1,
    'commander: the tank on f4 carries the militia',
  );
  // A gun on land against a ship at sea: a crosshair, not a move.
  await page.click('[data-square="h3"]');
  await page.waitForSelector('[data-square="j5"] .crosshair');
  await shot('55-commander-crosshair.png');
  await page.click('[data-square="h3"]');
  // Boarding and picking the other piece are the same click: the game asks.
  await page.click('[data-square="b3"]');
  await page.click('[data-square="b5"]');
  await page.click('.unit-option.reselect');
  await page.waitForSelector('[data-square="b5"].selected');
  await page.click('[data-square="b5"]');
  // Putting pieces down one by one, in one turn.
  await page.click('[data-square="i4"]');
  await page.click('[data-square="i5"]');
  await page.waitForSelector('.unit-chooser');
  const deploys = await units();
  // All together, the ship or the infantry alone, or the ship with one of the two; not the aircraft
  // with what it carries: the enemy ship on j5 covers i5.
  check(
    [...deploys].sort().join(' ') === 'i4i5 i4i5@infantry i4i5@navy i4i5@navy+air_force i4i5@navy+infantry',
    `commander: the choices on i5 are ${deploys.join(', ')}`,
  );
  await shot('56-commander-who-goes.png');
  await page.click('[data-unit="i4i5@infantry"]');
  await page.waitForSelector('button.stop-action');
  check(
    (await count('[data-square="i4"] .cargo-piece')) === 1,
    'commander: the infantry has left the ship, the aircraft is still on it',
  );
  // The card beside the board follows what the ship carries. The chooser covered another piece, which
  // the pointer is on now.
  await page.hover('[data-square="i4"]');
  await page.waitForSelector('.piece-inspector[data-inspect="navy"] .inspector-cargo');
  check(
    !(await page.locator('.inspector-cargo').textContent()).includes('Bộ binh'),
    'commander: the card of the ship still counts the infantry',
  );
  await shot('57-commander-deploying.png');
  await page.click('button.stop-action');
  await settled();
  // The aircraft takes the infantry off the ship; the ship may go on in the same turn.
  await load('Hải lục không quân', 'commander-chess');
  await page.click('[data-square="i4"]');
  await page.click('[data-square="h5"]');
  await page.waitForSelector('.unit-chooser');
  await shot('60-commander-two-of-three.png');
  await page.click('[data-unit="i4h5@air_force+infantry"]');
  await page.waitForSelector('button.stop-action');
  check(
    (await count('[data-square="h5"] [data-cargo="infantry"]')) === 1,
    'commander: the aircraft on h5 carries the infantry',
  );
  check(
    (await count('[data-square="i4"] .piece')) === 1 && (await count('[data-square="i4"] .cargo-piece')) === 0,
    'commander: the ship on i4 is empty',
  );
  await page.click('button.stop-action');
  await settled();
  // A bomb: the aircraft takes the engineer on c6 and is back on c2.
  await load('Hải lục không quân', 'commander-chess');
  await page.click('[data-square="c2"]');
  await page.click('[data-square="c6"]');
  await page.waitForSelector('.unit-chooser');
  const strikes = await units();
  check(
    strikes.length === 2 && strikes.includes('c2c6') && strikes.includes('c2c6*fire'),
    `commander: the choices on c6 are ${strikes.join(', ')}`,
  );
  await page.click('[data-unit="c2c6*fire"]');
  await page.waitForSelector('.move-list .move:has-text("F_c6")');
  await settled();
  check((await count('[data-square="c2"] .piece')) === 1, 'commander: the bomber is back on c2');
  step(
    'Cờ Tư Lệnh: sea, river and fords, cargo on its carrier, a crosshair at sea, boarding asks, deploying one by one or two together, a bomb',
  );
  // Total War (roadmap 25): the points on the bars, the turns left, and a game that ends on points.
  await load('Hết lượt', 'commander-total');
  check(
    (await page.locator('[data-points="White"]').textContent()) === '10 điểm',
    'commander-total: White has 10 points for the engineer',
  );
  check((await page.locator('[data-points="Black"]').textContent()) === '0 điểm', 'commander-total: Black has none');
  check((await count('[data-points-in="1"]')) === 1, 'commander-total: one turn is left');
  await shot('61-commander-total.png');
  await page.click('[data-square="e12"]');
  await page.click('[data-square="e11"]');
  await page.waitForSelector('.end-dialog', { timeout: 20_000 });
  check(
    (await page.locator('.end-dialog').textContent()).includes('đối thủ nhiều điểm hơn'),
    'commander-total: the dialog says that the points decided',
  );
  await shot('62-commander-points.png');
  await page.click('.end-dialog button.end-review');
  step('Cờ Tư Lệnh, Total War: points and turns left on screen, then White wins on points');
  // A match of two games (roadmap 27): White resigns the first, the colours change, and so does the
  // sign of the points.
  await openSetup();
  await page.click('button[data-army="preset"]');
  await page.selectOption('select[name="variant"]', 'open');
  await page.click('button.setup-next');
  await page.click('button.setup-next');
  check((await count('input[name="series"]')) === 0, 'match: only offered where points are counted');
  await openSetup();
  await page.click('button[data-army="preset"]');
  await page.selectOption('select[name="variant"]', 'commander-total');
  await page.click('button.setup-next');
  await choosePeople();
  await page.click('.series-field');
  check(await page.locator('input[name="series"]').isChecked(), 'match: a click on the card chooses it');
  await shot('63-match-setup.png');
  await finishSetup('commander-total', 'a12', { bot: 'greedy', color: 'White', seed: '27' });
  await settled();
  check((await count('[data-series-game="1"]')) === 1, 'match: the panel should say that the first game is on');
  await page.click('button.resign');
  await page.click('button.resign');
  await page.waitForSelector('.end-dialog .end-series', { timeout: 20_000 });
  check(
    (await page.locator('.end-series').textContent()).includes('200'),
    'match: giving up costs the points of the Commander',
  );
  check((await count('.end-dialog button.end-new')) === 0, 'match: the second game comes before a new one');
  await shot('64-match-half.png');
  await page.click('.end-dialog button.end-rematch');
  await page.waitForSelector('[data-series-game="2"]', { timeout: 30_000 });
  await settled();
  check((await topLeftSquare()) === 'k1', 'match: Black is at the bottom in the second game');
  check(
    (await page.locator('[data-points="White"]').textContent()).includes('cả trận 2'),
    'match: the bar of the bot counts the first game',
  );
  await page.click('button.resign');
  await page.click('button.resign');
  await page.waitForSelector('.end-dialog .end-series', { timeout: 20_000 });
  check(
    (await page.locator('.end-series').textContent()).startsWith('Bạn thua cả trận'),
    'match: both games given up, the match is lost',
  );
  check((await count('.end-dialog button.end-rematch')) === 0, 'match: there is no third game');
  await shot('65-match-over.png');
  await page.click('.end-dialog button.end-review');
  step('Cờ Tư Lệnh, Total War: a match of two games, colours swapped, points added up');
  await load('Bắn rơi', 'commander-fog');
  await page.click('[data-square="c6"]');
  await page.click('[data-square="g10"]');
  await page.waitForSelector('.shot-down', { timeout: 20_000 });
  await settled();
  check(
    (await page.locator('.shot-down').textContent()).includes('e8'),
    'commander-fog: the note says where the aircraft was lost',
  );
  check((await count('[data-square="c6"] .piece')) === 0, 'commander-fog: the aircraft is gone');
  check(
    (await page.locator('.panel .meta:has-text("vào cổng")').count()) === 0,
    'commander-fog: a lost aircraft went through no portal',
  );
  await shot('58-commander-shot-down.png');
  step('Cờ Tư Lệnh in the fog: an unseen gun shoots the aircraft down over e8');
  // Its board with the rules of other games (roadmap 30): the forest lies on the mainland only.
  // Roadmap 33: an army, bans and a position of one's own, of the pieces of Cờ Tư Lệnh.
  await startMode('classic', ['forest'], 'commander', 'a1', {
    bot: 'random',
    color: 'White',
    prepare: async () => {
      await page.waitForSelector('[data-prepare-kind="army"]:not([disabled])', { timeout: 20_000 });
      check(
        (await count('[data-prepare-kind="position"][disabled]')) === 0,
        "commander board: a position of one's own",
      );
      await shot('66-commander-board-prepare.png');
    },
  });
  check((await count('.board .square')) === 132, 'commander board: 11x12');
  check((await count('.board .tile-sea')) === 24, 'commander board: the sea stays');
  const forest = await count('.board .tile-forest');
  // Forests take a tenth of the free mainland in the middle: one pair on this board.
  check(
    forest >= 2 && (await count('.board .square.tile-forest:is([data-square^="j"], [data-square^="k"])')) === 0,
    `commander board: ${forest} forest squares, none at sea`,
  );
  await shot('67-commander-forest.png');
  step(
    "Cờ Tư Lệnh board with the forest: the map stays, the forest is on the mainland, an army of one's own may be chosen",
  );

  // Roadmap 37: pieces of other games fight beside those of Cờ Tư Lệnh, in the places of seven troops
  // a side.
  await startMode('custom', [], 'commander', 'a1', { bot: 'random', color: 'White', seed: '5' });
  const soldiers = await count('.board .piece');
  const guests = await count('.board .piece:not(:has(.emblem))');
  check(
    soldiers === 38 && guests >= 2 && guests <= 14 && guests % 2 === 0,
    `commander board: ${guests} of ${soldiers} pieces are of other games`,
  );
  check((await count('.board .square.fog')) === 0, 'commander board: fog in a game without it');
  await page.waitForTimeout(800); // the fog of the game before lifts
  await shot('67b-commander-guests.png');
  step(`Cờ Tư Lệnh board with custom pieces: ${guests} pieces of other games among ${soldiers}`);

  // Roadmap 37: a map drawn from the seed for more than two, on the cross and on the hexagon.
  await startGame('scattered-cross', 'd1', { bot: 'random', color: 'White', seed: '3' });
  check((await count('.board .square.tile-watchtower')) === 4, 'scattered-cross: a watchtower for each player');
  await page.waitForTimeout(800); // the fog comes down
  await shot('67c-scattered-cross.png');
  await startGame('scattered-hex', 'g1', { bot: 'random', color: 'White', seed: '3' });
  const hexTiles = await count('.board.hex .square:is(.tile-rock, .tile-water, .tile-mud)');
  check(hexTiles >= 9 && hexTiles % 3 === 0, `scattered-hex: ${hexTiles} tiles, not as many for each player`);
  // A tile has its own colour on each of the three colours of the board (it had none on the third).
  const muds = await page.$$eval('.board.hex .square.tile-mud', (cells) =>
    cells.map((cell) => [cell.classList.contains('mid'), getComputedStyle(cell).backgroundColor]),
  );
  const mids = await page.$$eval('.board.hex .square.mid:not(.has-tile)', (cells) =>
    cells.map((cell) => getComputedStyle(cell).backgroundColor),
  );
  check(
    muds.some(([mid]) => mid) && muds.every(([, color]) => !mids.includes(color)),
    'scattered-hex: mud without its colour',
  );
  await shot('67d-scattered-hex.png');
  step(`maps drawn from the seed for four on the cross and three on the hexagon (${hexTiles} tiles)`);

  // The piece library: a grid of every piece, filters, and the page of one piece.
  await openPage(page, 'library');
  await page.waitForSelector('.piece-card', { timeout: 30_000 });
  const cards = await count('.piece-card');
  check(cards >= 200, `library: ${cards} pieces in the grid, expected every piece of the catalog`);
  check(await page.locator('main.stage').isHidden(), 'library: the board should give way to the library');
  await shot('21-library.png');
  await page.selectOption('[data-family-filter]', 'rogue');
  const rogue = await count('.piece-card');
  check(rogue > 20 && rogue < cards, `library: the rogue filter shows ${rogue} pieces`);
  check((await count('.piece-card svg.figure')) === rogue, 'library: every rogue piece should be drawn as a figure');
  await shot('22-library-rogue.png');
  await page.selectOption('[data-family-filter]', 'commander');
  check((await count('.piece-card:has(.emblem)')) === 21, 'library: the pieces of Cờ Tư Lệnh are discs with an emblem');
  await shot('59-library-commander.png');
  await page.selectOption('[data-family-filter]', '');
  await page.selectOption('[data-trait-filter]', 'dragon');
  await page.waitForSelector('.trait-card[data-trait="dragon"]');
  const dragons = await count('.piece-card');
  check(dragons >= 5 && dragons < 40, `library: the race of dragons shows ${dragons} pieces`);
  await shot('22b-library-dragons.png');
  await page.selectOption('[data-trait-filter]', '');
  await page.fill('.library-search', 'knight');
  await page.click('.piece-card[data-piece="knight"]');
  await page.waitForSelector('.piece-page[data-piece="knight"] .move-diagram');
  check((await count('.move-diagram .mark.move')) === 8, 'library: the knight should have 8 move marks');
  check((await count('.move-diagram .mark.capture')) === 8, 'library: the knight should have 8 capture marks');
  check((await count('.piece-page .piece-lines li')) >= 1, 'library: the knight page should put its moves into words');
  check(
    (await count('.piece-page [data-piece-traits] .trait-card')) === 2,
    'library: the knight should have a race and a class',
  );
  check(
    (await count('.piece-page .trait-card [data-ground="commander"]')) > 0,
    'library: the knight should have the tiers of Cờ Tư Lệnh, where it is a guest',
  );
  check(
    (await count('.piece-page .trait-card [data-ground="hexagon"]')) === 0,
    'library: the knight never stands on hexagons',
  );
  await shot('23-piece-knight.png');
  await page.locator('.piece-page .trait-card [data-ground="commander"] summary').first().click();
  await page.locator('.piece-page [data-piece-traits]').scrollIntoViewIfNeeded();
  await shot('23b-piece-knight-traits.png');
  await page.click('.library-back');
  await page.fill('.library-search', '');
  await page.click('.piece-card[data-piece="cannon"]');
  await page.waitForSelector('.piece-page[data-piece="cannon"] .move-diagram .mark.screen');
  await shot('24-piece-cannon.png');
  step(`library: ${cards} pieces, ${rogue} rogue figures, the knight's 8 moves, the cannon's screen`);

  // The guide: the rules, every tile with tips, and every map with its starting board.
  await openPage(page, 'guide');
  await page.waitForSelector('.guide-card[data-section="fog"]');
  await shot('25-guide-rules.png');
  await page.click('[data-guide-tab="tiles"]');
  await page.waitForSelector('.tile-card[data-tile="lever"]');
  check((await count('.tile-card')) === 29, 'guide: every tile of the catalog should be explained');
  // Once the map previews are in, each tile names the maps that have it.
  await page.waitForSelector('.tile-card[data-tile="rock"] .hint:has-text("Có trong")');
  await shot('26-guide-tiles.png');
  await page.click('[data-guide-tab="maps"]');
  await page.click('.map-list [data-map="labyrinth-12"]');
  await page.waitForSelector('.map-page[data-map="labyrinth-12"] .mini-board .square.tile-lever');
  check((await count('.map-page .mini-board .square')) === 144, 'guide: the labyrinth preview should have 144 squares');
  check((await count('.map-page .mini-board .square.fog')) === 0, 'guide: a preview has no fog');
  await shot('27-guide-map.png');
  await page.click('.map-page .piece-chip >> nth=0');
  await page.waitForSelector('.piece-page .move-diagram');
  step('guide: rules, 26 tiles, the labyrinth preview, and a piece chip opens the library');
  await openPage(page, 'guide');
  await page.click('[data-guide-tab="maps"]');
  await page.click('.map-list [data-map="rocks-fog"]');
  await page.click('.map-page[data-map="rocks-fog"] button.primary');
  await page.waitForSelector('[data-nav="play"].active');
  await page.waitForSelector('select[name="variant"]');
  check(
    (await page.locator('select[name="variant"]').inputValue()) === 'rocks-fog',
    'guide: "play this map" should pick the map',
  );
  step('guide: "play this map" opens the setup with the map chosen');

  // English.
  await page.click('[data-lang="en"]');
  await page.waitForSelector('[data-nav="play"]:has-text("Play the computer")');
  await page.click('[data-tab="setup"]');
  await page.click('button[data-step="level"]');
  check(
    (await page.locator('button.start-game').textContent()) === 'Play',
    'english: the start button should say Play',
  );
  await shot('19-english.png');
  await page.click('[data-lang="vi"]');
  await page.waitForSelector('button.start-game:has-text("Chơi")');
  step('switched to English and back');

  // Fairy-Stockfish: offered in the fog (roadmap 41), not where pieces lie in ambush; as White in standard
  // it opens the game.
  const fsfOption = page.locator('select[name="bot"] option[value="fsf"]');
  if ((await fsfOption.count()) > 0) {
    await showStep(page, 'rules');
    await page.selectOption('select[name="variant"]', 'ambush-fog');
    await page.click('button.setup-next');
    await choosePeople(1);
    check(
      await fsfOption.evaluate((option) => option.disabled),
      'fsf: it should not be selectable for a variant with ambush',
    );
    await showStep(page, 'rules');
    await page.selectOption('select[name="variant"]', 'fog');
    await page.click('button.setup-next');
    await choosePeople(1);
    check(!(await fsfOption.evaluate((option) => option.disabled)), 'fsf: it should be selectable in the fog');
    await page.selectOption('select[name="bot"]', 'fsf');
    const inTheFog = await page.locator('.level-card[data-level="5"] .level-elo').textContent();
    check(
      inTheFog === 'Elo ≈ 1950',
      `fsf: in the fog its top level should not claim its strength in chess, got ${inTheFog}`,
    );
    await startGame('standard', 'h8', { bot: 'fsf', color: 'Black' });
    await page.waitForSelector('.board .square.last-opponent', { timeout: 30_000 });
    check((await count('.board .square.last-opponent')) === 2, 'fsf: its opening move should be marked');
    step('fsf: greyed out under ambush, offered in the fog, opened the standard game as White');
    await shot('20-fsf.png');
  } else {
    step('fsf: not installed, skipped');
  }

  const errors = await page.locator('.error').allTextContents();
  check(errors.length === 0, `the UI shows an error: ${errors.join(' | ')}`);
  check(consoleErrors.length === 0, `console errors: ${consoleErrors.join(' | ')}`);
  step('no error in the UI or the console');
}

if (!rerunUnderXvfb(import.meta.url)) {
  run().then(
    () => console.log('\nUI smoke test passed'),
    (error) => {
      console.error(`\nUI smoke test FAILED: ${error.message}`);
      process.exitCode = 1;
    },
  );
}
