// Talks to a real chess-host process over stdin/stdout and checks every reply.
// Usage: node scripts/host-smoke.mjs [--build] [--bin <file>] [--data <dir>]
//   --build  build the debug binary first (ignored when --bin is given)
//   --bin    binary to test (default: target/debug/chess-host)
//   --data   data directory (default: data/ of the repo)
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import readline from 'node:readline';
import { buildEngine, hostBinaryPath } from './build-engine.mjs';
import { fsfBinary, hasFsf } from './lib/fsf.mjs';
import { hasPikafish, pikafishBinary } from './lib/pikafish.mjs';
import { hasStockfish, stockfishBinary } from './lib/stockfish.mjs';
import { repoRoot } from './lib/proc.mjs';

const TIMEOUT_MS = 30_000;
const PROTOCOL_VERSION = 42;

function parseArgs(argv) {
  const options = { build: false, bin: null, data: null };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--build') options.build = true;
    else if (arg === '--bin' || arg === '--data') {
      const value = argv[i + 1];
      if (!value) throw new Error(`${arg} needs a value`);
      options[arg.slice(2)] = path.resolve(value);
      i += 1;
    } else throw new Error(`unknown argument: ${arg}`);
  }
  return options;
}

function check(condition, message) {
  if (!condition) throw new Error(message);
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  if (options.build && !options.bin) buildEngine();
  const bin = options.bin ?? hostBinaryPath('debug');
  const data = options.data ?? path.join(repoRoot, 'data');
  check(fs.existsSync(bin), `host binary not found: ${bin} (run "npm run host:smoke" to build it first)`);
  check(fs.existsSync(data), `data directory not found: ${data}`);
  console.log(`host: ${bin}\ndata: ${data}`);

  // Fairy-Stockfish is checked when it is installed (npm run setup downloads it).
  const withFsf = hasFsf();
  // Saved games go to a folder of the build output, emptied first.
  const savesDir = path.join(repoRoot, 'target', 'host-smoke-saves');
  fs.rmSync(savesDir, { recursive: true, force: true });
  const args = ['--data', data, '--saves', savesDir, ...(withFsf ? ['--fsf', fsfBinary] : []), ...(hasPikafish() ? ['--pikafish', pikafishBinary] : []), ...(hasStockfish() ? ['--stockfish', stockfishBinary] : [])];
  // The binary is a real executable: no shell, so paths with spaces stay in one piece.
  const child = spawn(bin, args, { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
  const exited = new Promise((resolve) => {
    child.on('exit', (code, signal) => resolve({ code, signal }));
    child.on('error', (error) => resolve({ error }));
  });
  child.stderr.on('data', (chunk) => process.stderr.write(`  [host] ${chunk}`));

  const replies = [];
  const waiters = [];
  const lines = readline.createInterface({ input: child.stdout });
  lines.on('line', (line) => {
    const waiter = waiters.shift();
    if (waiter) waiter(line);
    else replies.push(line);
  });
  const nextLine = () =>
    replies.length > 0 ? Promise.resolve(replies.shift()) : new Promise((resolve) => waiters.push(resolve));

  let timer;
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`timed out after ${TIMEOUT_MS / 1000}s`)), TIMEOUT_MS);
  });
  const died = exited.then((status) => {
    throw new Error(`host exited early: ${JSON.stringify(status.error?.message ?? status)}`);
  });
  // Both promises may reject while nothing awaits them; the races below are what report it.
  died.catch(() => {});
  timeout.catch(() => {});

  let nextId = 1;
  /** Sends one raw line and returns the parsed reply envelope. */
  async function sendLine(line) {
    child.stdin.write(`${line}\n`);
    const text = await Promise.race([nextLine(), timeout, died]);
    try {
      return JSON.parse(text);
    } catch {
      throw new Error(`reply is not JSON: ${text}`);
    }
  }
  /** Reads the next line the host wrote without a request (an event). */
  async function nextEvent() {
    const text = await Promise.race([nextLine(), timeout, died]);
    return JSON.parse(text);
  }
  /** Sends a request as the guest `peer` of an online room and returns the whole reply envelope. */
  async function requestAs(peer, req) {
    const id = nextId;
    nextId += 1;
    const reply = await sendLine(JSON.stringify({ id, req, peer }));
    check(reply.id === id && reply.peer === peer, `${req.type} from peer ${peer}: got ${JSON.stringify(reply).slice(0, 200)}`);
    return reply.res;
  }
  /** Sends one request and returns the response after checking the id. */
  async function request(req) {
    const id = nextId;
    nextId += 1;
    const reply = await sendLine(JSON.stringify({ id, req }));
    check(reply.id === id, `${req.type}: expected reply id ${id}, got ${reply.id}`);
    check(reply.res && typeof reply.res.type === 'string', `${req.type}: reply has no res.type`);
    return reply.res;
  }
  const step = (text) => console.log(`✓ ${text}`);

  try {
    const hello = await request({ type: 'Hello' });
    check(hello.type === 'Hello', `Hello: got ${JSON.stringify(hello)}`);
    check(hello.protocol === PROTOCOL_VERSION, `Hello: protocol ${hello.protocol}, expected ${PROTOCOL_VERSION}`);
    step(`Hello: protocol ${hello.protocol}, version ${hello.version}`);

    const variants = await request({ type: 'ListVariants' });
    check(variants.type === 'Variants', `ListVariants: got ${JSON.stringify(variants)}`);
    const ids = variants.variants.map((variant) => variant.id);
    const expectedIds = [
      'fog',
      'fantasy-fog',
      'open',
      'standard',
      'ambush-fog',
      'rocks-fog',
      'river-10',
      'wild-12',
      'mega-16',
      'quake-fog',
      'xiangqi',
      'xiangqi-fog',
      'xiangqi-facedown',
      'standard-facedown',
      'shogi-lite',
      'capablanca',
      'shatranj',
      'makruk',
      'courier',
      'mythic-fog',
      'bestiary-12',
      'chaos-10',
      'chaos-fog',
      'dungeon-12',
      'dungeon-fog',
      'atomic',
      'hill',
      'hill-fog',
      'race-fog',
      'red-cliffs',
      'flag-fog',
      'builders-fog',
      'checkers-10',
      'forest-fog',
      'sanctum-10',
      'marsh-fog',
      'necropolis-fog',
      'beasts-10',
      'labyrinth-12',
      'legends-12',
      'three-kingdoms',
      'three-kingdoms-fog',
      // Roadmap 21.
      'ultima',
      'andernach',
      'circe',
      'monster',
      'progressive',
      'three-check',
      'legion-10',
      'smoke-fog',
      'siege-10',
      // Roadmap 22.
      'benedict',
      'checkers',
      'crazyhouse',
      'crazyhouse-fog',
      'draughts-10',
      'minishogi',
      'shogi',
      // Roadmap 23.
      'commander-chess',
      'commander-fog',
      // Roadmap 25.
      'commander-total',
      'commander-total-fog',
      // Roadmap 24.
      'janggi',
      'chu-shogi',
      'chu-shogi-fog',
      'glacier-10',
      'ruins-fog',
      // Roadmap 29.
      'antichess',
      // Roadmap 33, 37 and 40.
      'scattered',
      'scattered-cross',
      'scattered-fog',
      'scattered-gates',
      'scattered-gates-hex',
      'scattered-hex',
      'scattered-quake',
      // Roadmap 41.
      'circular',
      'byzantine',
    ];
    for (const id of expectedIds) check(ids.includes(id), `ListVariants: missing "${id}"`);
    const sizes = new Set(variants.variants.map((variant) => `${variant.width}x${variant.height}`));
    for (const size of ['8x8', '10x10', '12x12', '16x16']) check(sizes.has(size), `ListVariants: no ${size} board`);
    step(`ListVariants: ${ids.length} variants on boards ${[...sizes].join(', ')}`);

    const brains = await request({ type: 'ListBrains' });
    check(brains.type === 'Brains' && brains.brains.length > 0, `ListBrains: got ${JSON.stringify(brains)}`);
    step(`ListBrains: ${brains.brains.map((brain) => brain.id).join(', ')}`);

    // The piece library and the guide (roadmap 13).
    const pieces = await request({ type: 'ListPieces' });
    check(pieces.type === 'Pieces' && pieces.pieces.length > 200, `ListPieces: got ${JSON.stringify(pieces).slice(0, 200)}`);
    const sheet = await request({ type: 'PieceSheet', id: 'knight' });
    check(sheet.type === 'Sheet' && sheet.sheet.moves.length === 8, `PieceSheet knight: got ${JSON.stringify(sheet).slice(0, 200)}`);
    const tiles = await request({ type: 'ListTiles' });
    check(tiles.type === 'Tiles' && tiles.tiles.some((tile) => tile.id === 'rock'), `ListTiles: got ${JSON.stringify(tiles).slice(0, 200)}`);
    const preview = await request({ type: 'PreviewVariant', variant: 'rocks-fog' });
    check(preview.type === 'Preview' && preview.cells.length === 64, `PreviewVariant: got ${JSON.stringify(preview).slice(0, 200)}`);
    step(`library: ${pieces.pieces.length} pieces, ${tiles.tiles.length} tiles, knight sheet and rocks-fog preview`);

    const early = await request({ type: 'GetView' });
    check(early.type === 'Error', 'GetView before NewGame should be an Error');
    step('GetView before NewGame: Error');

    const game = await request({ type: 'NewGame', variant: 'fog', human: 'White', bot: 'greedy', seed: 42 });
    check(game.type === 'Game', `NewGame: got ${JSON.stringify(game).slice(0, 200)}`);
    check(game.info.id === 'fog' && game.info.width === 8 && game.info.height === 8, 'NewGame: wrong variant info');
    check(game.game.view.cells.length === 64, `NewGame: ${game.game.view.cells.length} cells, expected 64`);
    check(game.game.view.legal_moves.length === 20, `NewGame: ${game.game.view.legal_moves.length} legal moves, expected 20`);
    const fogged = game.game.view.cells.filter((cell) => cell.type === 'Fog').length;
    check(fogged === 32, `NewGame: ${fogged} fogged cells, expected 32`);
    const enemies = game.game.view.cells.filter((cell) => cell.type === 'Piece' && cell.color === 'Black').length;
    check(enemies === 0, `NewGame: ${enemies} enemy pieces visible, expected 0`);
    step('NewGame fog/White: 64 cells, 32 fogged, 20 legal moves, no enemy piece visible');

    const e2e4 = { from: { file: 4, rank: 1 }, to: { file: 4, rank: 3 } };
    const moved = await request({ type: 'MakeMove', mv: e2e4 });
    check(moved.type === 'View', `MakeMove: got ${JSON.stringify(moved).slice(0, 200)}`);
    check(moved.game.view.ply === 2 && moved.game.view.to_move === 'White', `MakeMove: ply ${moved.game.view.ply}, expected 2`);
    check(JSON.stringify(moved.game.view.my_last_move) === JSON.stringify(e2e4), 'MakeMove: my_last_move is not e2e4');
    check(!('opponent_last_move' in moved.game.view), 'MakeMove: opponent_last_move leaked through the fog');
    step('MakeMove e2e4: ply 2, bot replied, its move stays hidden');

    const illegal = await request({ type: 'MakeMove', mv: { from: { file: 0, rank: 0 }, to: { file: 0, rank: 7 } } });
    check(illegal.type === 'Error', 'illegal move should be an Error');
    step(`Illegal move: Error ("${illegal.message}")`);

    const garbage = await sendLine('this is not json');
    check(garbage.id === 0 && garbage.res?.type === 'Error', `garbage line: got ${JSON.stringify(garbage)}`);
    step('Garbage line: Error with id 0');

    const view = await request({ type: 'GetView' });
    check(view.type === 'View' && view.game.view.ply === 2, 'GetView after the garbage line should still work');
    step('GetView: host still answers');

    const standard = await request({ type: 'NewGame', variant: 'standard', human: 'White', bot: 'random', seed: 7 });
    check(standard.type === 'Game' && standard.info.win === 'checkmate', 'standard: expected win = checkmate');
    check(standard.game.view.in_check === false && standard.game.view.legal_moves.length === 20, 'standard: wrong opening view');
    const replied = await request({ type: 'MakeMove', mv: e2e4 });
    check(replied.type === 'View' && 'opponent_last_move' in replied.game.view, 'standard: the bot move should be visible');
    check(replied.game.moves.length === 2 && replied.game.moves[0].notation === 'e4', 'standard: the move list should start with e4');
    check(replied.game.moves[1].notation !== undefined, 'standard: without fog the bot move is written down');
    step(`NewGame standard: checkmate rules, no fog, the bot move is shown (${replied.game.moves.map((move) => move.notation).join(' ')})`);

    // Roadmap 16: the move shows before the bot answers, positions of the move list, takeback,
    // hint, draw offer.
    const held = await request({ type: 'MakeMove', mv: { from: { file: 3, rank: 1 }, to: { file: 3, rank: 3 } }, hold_bots: true });
    check(held.type === 'View' && held.game.view.ply === 3 && held.game.view.to_move === 'Black', `MakeMove hold_bots: got ${JSON.stringify(held).slice(0, 200)}`);
    const answered = await request({ type: 'PlayBots' });
    check(answered.type === 'View' && answered.game.view.ply === 4 && answered.game.moves.length === 4, 'PlayBots: the bot should have answered');
    const start = await request({ type: 'GetPosition', turn: 0 });
    check(start.type === 'Position' && start.view.ply === 0 && start.view.legal_moves.length === 0, `GetPosition 0: got ${JSON.stringify(start).slice(0, 200)}`);
    const hint = await request({ type: 'Hint' });
    check(
      hint.type === 'Hint' && answered.game.view.legal_moves.some((move) => JSON.stringify(move) === JSON.stringify(hint.mv)),
      `Hint: got ${JSON.stringify(hint).slice(0, 200)}`,
    );
    const takenBack = await request({ type: 'Takeback' });
    check(takenBack.type === 'View' && takenBack.game.view.ply === 2 && takenBack.game.moves.length === 2, `Takeback: got ${JSON.stringify(takenBack).slice(0, 200)}`);
    const offer = await request({ type: 'OfferDraw' });
    check(offer.type === 'View' && offer.game.view.outcome === undefined, 'OfferDraw: the bot should refuse an even position');
    check((await request({ type: 'OfferDraw' })).type === 'Error', 'OfferDraw twice in one turn must be refused');
    step('MakeMove hold_bots + PlayBots, GetPosition, Hint, Takeback, OfferDraw refused');

    // Protocol 14 (roadmap 17): a game without fog may be analysed while it runs; the analysis
    // board plays apart from the game.
    check(takenBack.game.analysis === true, 'standard against a bot: the analysis should be open');
    const judged = await request({ type: 'AnalyzeGame', from: 1, count: 4 });
    check(
      judged.type === 'Analysis' && judged.total === 2 && judged.turns.length === 2 && judged.turns.every((turn) => typeof turn.verdict === 'string')
        // Chess is judged by Stockfish where it is installed, then by Fairy-Stockfish.
        && judged.by === (hasStockfish() ? 'stockfish' : withFsf ? 'fsf' : 'alphabeta'),
      `AnalyzeGame: got ${JSON.stringify(judged).slice(0, 300)}`,
    );
    const board = await request({ type: 'AnalysisStart', turn: 0 });
    check(board.type === 'Sandbox' && board.sandbox.view.ply === 0 && board.sandbox.view.legal_moves.length === 20, `AnalysisStart: got ${JSON.stringify(board).slice(0, 200)}`);
    const tried = await request({ type: 'AnalysisMove', mv: { from: { file: 3, rank: 1 }, to: { file: 3, rank: 3 } } });
    check(tried.type === 'Sandbox' && tried.sandbox.moves.length === 1 && tried.sandbox.view.to_move === 'Black', `AnalysisMove: got ${JSON.stringify(tried).slice(0, 200)}`);
    const best = await request({ type: 'AnalysisBest' });
    check(best.type === 'Best' && best.mv !== undefined && typeof best.notation === 'string', `AnalysisBest: got ${JSON.stringify(best).slice(0, 200)}`);
    check((await request({ type: 'AnalysisStop' })).type === 'Done', 'AnalysisStop: expected Done');
    const untouched = await request({ type: 'GetView' });
    check(untouched.type === 'View' && untouched.game.view.ply === 2, 'the analysis board must not move the game');
    step(`AnalyzeGame by ${judged.by} (${judged.turns.map((turn) => turn.verdict).join(', ')}), analysis board d4 and best move ${best.notation}`);


    // Saved games (roadmap 06): written by the host as JSON, listed, replayed, deleted.
    const saved = await request({ type: 'SaveGame', name: 'smoke' });
    check(saved.type === 'Saved' && saved.save.ply === 2 && saved.save.variant === 'standard', `SaveGame: got ${JSON.stringify(saved)}`);
    const listed = await request({ type: 'ListSaves' });
    check(listed.type === 'Saves' && listed.saves.length === 1 && listed.saves[0].file === saved.save.file, 'ListSaves: expected the one save');
    const file = JSON.parse(fs.readFileSync(path.join(savesDir, saved.save.file), 'utf8'));
    check(file.format === 'fog-chess-save' && file.version === 14 && file.moves.length === 2, 'SaveGame: unexpected file content');
    const loaded = await request({ type: 'LoadGame', file: saved.save.file });
    check(loaded.type === 'Game' && loaded.game.view.ply === 2 && loaded.game.moves.length === 2, 'LoadGame: the two moves should be replayed');
    const left = await request({ type: 'DeleteSave', file: saved.save.file });
    check(left.type === 'Saves' && left.saves.length === 0, 'DeleteSave: expected the list, now empty');
    check((await request({ type: 'LoadGame', file: '../outside.json' })).type === 'Error', 'LoadGame: a path outside the folder must be refused');
    step(`SaveGame, ListSaves, LoadGame, DeleteSave: ${saved.save.file} replayed and removed`);

    // Import (roadmap 17): a FEN opens a game of standard chess against the bot.
    const imported = await request({ type: 'ImportGame', text: '4k3/8/8/8/8/8/4P3/4K3 w - - 0 1', bot: 'random', seed: 3, level: 1 });
    check(
      imported.type === 'Game' && imported.info.id === 'standard' && imported.game.view.perspective === 'White'
        && imported.game.view.cells.filter((cell) => cell.type === 'Piece').length === 3,
      `ImportGame FEN: got ${JSON.stringify(imported).slice(0, 200)}`,
    );
    const badImport = await request({ type: 'ImportGame', text: '1. e4 e5 2. Ke3', bot: 'random', seed: 3, level: 1 });
    check(badImport.type === 'Error' && badImport.message.includes('Ke3'), `ImportGame: a wrong move must be named, got ${JSON.stringify(badImport)}`);
    step('ImportGame: a FEN gives 3 pieces of standard chess; a wrong PGN move is named');

    // Drops (roadmap 22): a knight from the hand, and an enemy hand nobody is told about in the fog.
    const crazy = await request({
      type: 'ImportGame', text: '[VariantId "crazyhouse"]\n[FEN "4k3/pppppppp/8/8/8/8/PPPPPPPP/4K3[NNb] w - - 0 1"]\n\n*', bot: 'random', seed: 3, level: 1,
    });
    check(
      crazy.type === 'Game' && crazy.info.drops?.not_first_rank.join() === 'pawn' && JSON.stringify(crazy.game.view.hand) === '[{"kind":"knight","count":2}]'
        && JSON.stringify(crazy.game.view.opponent_hand) === '[{"kind":"bishop","count":1}]',
      `crazyhouse: got ${JSON.stringify(crazy).slice(0, 300)}`,
    );
    const square = { file: 4, rank: 3 };
    const dropped = await request({ type: 'MakeMove', mv: { from: square, to: square, promotion: 'knight', action: 'drop' }, hold_bots: true });
    check(
      dropped.type === 'View' && dropped.game.moves[0].notation === 'N@e4' && dropped.game.view.hand[0]?.count === 1,
      `crazyhouse: the drop gave ${JSON.stringify(dropped).slice(0, 300)}`,
    );
    const crazyFog = await request({ type: 'NewGame', variant: 'crazyhouse-fog', human: 'White', bot: 'random', seed: 3 });
    check(crazyFog.type === 'Game' && !('opponent_hand' in crazyFog.game.view), 'crazyhouse-fog: the hand of the enemy must stay unknown');
    step('drops: N@e4 from a hand of two knights; in the fog the enemy hand is not sent');

    // Difficulty and clock.
    const timed = await request({
      type: 'NewGame', variant: 'open', human: 'White', bot: 'alphabeta', seed: 3, level: 1,
      clock: { initial_ms: 60_000, increment_ms: 1000 },
    });
    check(timed.type === 'Game' && timed.game.clock?.left_ms.join() === '60000,60000' && timed.game.clock.running === undefined, 'clock: White starts with 60 s, not running');
    const timedBot = timed.game.players.find((player) => player.color === 'Black');
    check(timedBot?.bot === 'alphabeta' && timedBot.level === 1, 'clock: the bot plays at level 1');
    const timedMove = await request({ type: 'MakeMove', mv: e2e4 });
    check(timedMove.type === 'View' && timedMove.game.clock?.running === 'White', 'clock: after the bot replied, White\'s time runs');
    check((await request({ type: 'NewGame', variant: 'open', human: 'White', bot: 'alphabeta', seed: 3, level: 9 })).type === 'Error', 'level 9 must be refused');
    step('NewGame with level 1 and a 1 min + 1 s clock: the clock runs after White\'s first turn');

    // Modes on boards (roadmap 14): the game is composed from the mode, the board and the seed.
    const modes = await request({ type: 'ListModes' });
    // Roadmap 18: the armies, then the rules.
    check(
      modes.type === 'Modes'
        && modes.modes.map((mode) => `${mode.layer}:${mode.id}`).join(' ') === 'army:classic army:custom army:arcane army:legion army:eastern rule:fog rule:terrain rule:forest rule:objects rule:ambush rule:shuffle rule:atomic rule:forced rule:extinction rule:double rule:rifle rule:stalemate rule:andernach rule:circe rule:progressive rule:checks rule:drops rule:benedict rule:traps rule:wander rule:uneven rule:giveaway rule:river rule:gates rule:ranks3 rule:ranks4 rule:ranks5 rule:ranks6 rule:ranks7 rule:front rule:facedown rule:duck',
      `ListModes: got ${JSON.stringify(modes).slice(0, 300)}`,
    );
    check(modes.boards.some((board) => board.width === 10 && board.height === 10), 'ListModes: no 10x10 board');
    // Roadmap 21: the rules that cannot be one game say so, and why (roadmap 34).
    const rule = (id) => modes.modes.find((mode) => mode.id === id);
    const clashes = (id) => (rule(id)?.clashes ?? []).map((clash) => clash.id);
    check(
      clashes('checks').includes('fog') && clashes('checks').includes('ambush') && clashes('fog').includes('checks')
        && clashes('double').includes('progressive') && clashes('circe').includes('drops') && clashes('benedict').includes('atomic') && !clashes('drops').includes('fog')
        // Roadmap 29: losing chess must see every piece and lose them for good.
        && clashes('giveaway').includes('fog') && clashes('giveaway').includes('drops') && clashes('fog').includes('giveaway'),
      `ListModes: wrong clashes ${JSON.stringify(modes.modes.map((mode) => [mode.id, mode.clashes]))}`,
    );
    check(modes.modes.every((mode) => mode.clashes.every((clash) => clash.reason && clash.reason_en)), 'ListModes: a clash without its reason');
    check(clashes('shuffle').includes('uneven') && rule('forest').includes.includes('fog'), 'ListModes: shuffle and uneven clash, the forest brings the fog');
    check(rule('objects').portals && rule('objects').tiles.some((tile) => tile.id === 'bomb' && tile.name_en), 'ListModes: the objects say what they lay on the board');
    const refused = await request({ type: 'NewGame', variant: '', mode: 'custom+shuffle+uneven', board: 'square-10', human: 'White', bot: 'random', seed: 9 });
    check(refused.type === 'Error' && refused.message.includes('not played together'), `custom+shuffle+uneven: got ${JSON.stringify(refused).slice(0, 200)}`);
    // Roadmap 34: three ranks of pieces, the front one drawn, and a map that is not the same for both sides.
    const deep = await request({ type: 'NewGame', variant: '', mode: 'classic+terrain+ranks3+front', board: 'square-10', human: 'White', bot: 'random', seed: 9 });
    check(deep.type === 'Game', `classic+terrain+ranks3+front: got ${JSON.stringify(deep).slice(0, 300)}`);
    const own = deep.game.view.cells.slice(0, 30);
    check(own.every((cell) => cell.type === 'Piece' && cell.color === 'White') && deep.game.view.cells[30].type !== 'Piece', 'ranks3: White fills three ranks of ten');
    check(own.slice(20).some((cell) => cell.kind !== 'pawn'), 'front: the front rank is not all pawns');
    const map = deep.game.view.tiles;
    check(map.some((tile, index) => tile !== map[(9 - Math.floor(index / 10)) * 10 + (index % 10)]), 'terrain: the map should not be the same for both sides');
    const legion = await request({ type: 'NewGame', variant: '', mode: 'legion+circe', board: 'square-8', human: 'White', bot: 'greedy', seed: 9 });
    check(legion.type === 'Game' && legion.info.id === 'legion_circe-square-8' && legion.info.circe === true, `NewGame legion+circe: got ${JSON.stringify(legion).slice(0, 200)}`);
    check(legion.info.pieces.filter((piece) => piece.family === 'legion').length >= 1, 'NewGame legion+circe: no legion piece');
    const threeCheck = await request({ type: 'NewGame', variant: 'three-check', human: 'White', bot: 'random', seed: 9 });
    check(
      threeCheck.type === 'Game' && threeCheck.info.checks_to_win === 3 && JSON.stringify(threeCheck.game.view.checks) === '[0,0]',
      `three-check: got ${JSON.stringify(threeCheck).slice(0, 200)}`,
    );
    const composed = await request({ type: 'NewGame', variant: '', mode: 'custom+fog', board: 'square-10', human: 'White', bot: 'alphabeta', seed: 9, level: 1 });
    check(composed.type === 'Game' && composed.info.id === 'custom_fog-square-10' && composed.game.view.cells.length === 100, `NewGame custom+fog on square-10: got ${JSON.stringify(composed).slice(0, 200)}`);
    check(composed.info.fog && composed.game.view.cells.every((cell) => cell.type !== 'Piece' || cell.color === 'White'), 'NewGame custom+fog: an enemy piece is visible');
    check(
      !composed.game.view.cells.some((cell) => cell.type === 'Piece' && ['queen', 'rook', 'bishop', 'knight'].includes(cell.kind)),
      'NewGame custom+fog: the classic queen, rooks, bishops and knights should be replaced by custom pieces',
    );
    const match = await request({ type: 'NewGame', variant: 'commander-total', human: 'White', bot: 'random', seed: 9, series: true });
    check(match.type === 'Game' && match.game.series?.game === 1, `NewGame with series: got ${JSON.stringify(match.game?.series)}`);
    await request({ type: 'Resign' });
    const second = await request({ type: 'Rematch' });
    check(
      second.type === 'Game' && second.game.series.game === 2 && second.game.view.perspective === 'Black' && second.game.series.earlier.join() === '200,0',
      `Rematch of a match: got ${JSON.stringify(second).slice(0, 200)}`,
    );
    check((await request({ type: 'NewGame', variant: 'open', human: 'White', bot: 'random', seed: 9, series: true })).type === 'Error', 'a match without points must be refused');
    step('a match of two games on commander-total: colours swapped, 200 points for the game given up');
    // Roadmap 44: pieces face down. What they are is told to nobody before the end, and one that
    // moved is turned up.
    const facedown = await request({ type: 'NewGame', variant: 'xiangqi-facedown', human: 'White', bot: 'random', seed: 9 });
    check(
      facedown.type === 'Game' && facedown.info.facedown && facedown.game.view.facedown?.squares.length === 30 && facedown.game.view.facedown.real.length === 0,
      `xiangqi-facedown: got ${JSON.stringify(facedown.game?.view?.facedown ?? facedown).slice(0, 300)}`,
    );
    const forward = facedown.game.view.legal_moves.find((move) => move.from.file === 4 && move.from.rank === 3);
    const turnedUp = await request({ type: 'MakeMove', mv: forward });
    check(
      turnedUp.type === 'View' && turnedUp.game.view.facedown.squares.every((square) => square.file !== 4 || square.rank !== 4) && /\(.\)/.test(turnedUp.game.moves[0]?.notation ?? ''),
      `a piece that moved is turned up: got ${JSON.stringify(turnedUp.game?.moves ?? turnedUp).slice(0, 300)}`,
    );
    const givenUp = await request({ type: 'Resign' });
    check(
      givenUp.game?.view.facedown.real.length === givenUp.game?.view.facedown.squares.length && givenUp.game.view.facedown.real.length >= 28,
      `the end of the game tells what lay there: got ${JSON.stringify(givenUp.game?.view?.facedown ?? givenUp).slice(0, 300)}`,
    );
    step('xiangqi-facedown: 30 pieces face down, one turned up by its move, all of them shown at the end');
    const legacy = await request({ type: 'NewGame', variant: '', mode: 'chaos', board: 'square-10', human: 'White', bot: 'random', seed: 9 });
    check(legacy.type === 'Game' && legacy.info.id === 'chaos-square-10', `the chaos mode of roadmap 14 should still load: got ${JSON.stringify(legacy).slice(0, 200)}`);
    const lone = await request({ type: 'NewGame', variant: '', mode: 'fog', human: 'White', bot: 'random', seed: 9 });
    check(lone.type === 'Error', 'a mode without a board must be refused');
    const unfair = await request({ type: 'NewGame', variant: '', mode: 'classic', board: 'square-8', human: 'Black', bot: 'alphabeta', seed: 9, level: 6 });
    check(
      unfair.type === 'Game' && unfair.game.view.ply === 1 && unfair.game.players.find((player) => player.color === 'White')?.level === 6,
      `level 6: got ${JSON.stringify(unfair).slice(0, 200)}`,
    );
    step(`ListModes: ${modes.modes.length} parts, ${modes.boards.length} boards, clashes; legion+circe, three-check counts checks; custom+fog on square-10, legacy chaos, level 6 moved first`);

    // Roadmap 28: an army within a budget, bans, a position set up by hand, why a move is not there,
    // the start of the game, its FEN, and puzzles beside the game.
    const onBoard = { mode: 'custom', board: 'square-8' };
    const muster = await request({ type: 'GetArmyRules', ...onBoard, budget: 130 });
    check(
      muster.type === 'ArmyRules' && muster.rules.budget > 0 && muster.rules.pool.length > 100 && muster.rules.pool.every((entry) => entry.cost > 0),
      `GetArmyRules: got ${JSON.stringify(muster).slice(0, 300)}`,
    );
    const banned = await request({ type: 'DraftBan', ...onBoard, bans: ['queen'], seed: 4 });
    check(banned.type === 'Ban' && typeof banned.piece === 'string' && banned.piece !== 'queen', `DraftBan: got ${JSON.stringify(banned)}`);
    const bans = ['queen', banned.piece];
    const drawnArmy = await request({ type: 'DrawArmy', ...onBoard, bans, seed: 4 });
    check(
      drawnArmy.type === 'Army' && drawnArmy.army.length === 16 && !drawnArmy.army.some((slot) => bans.includes(slot.piece)),
      `DrawArmy: got ${JSON.stringify(drawnArmy).slice(0, 300)}`,
    );
    const mustered = await request({
      type: 'NewGame', variant: '', ...onBoard, human: 'White', bot: 'random', seed: 4,
      prepare: { bans, armies: [{ color: 'White', army: drawnArmy.army }], others: 'random' },
    });
    check(mustered.type === 'Game', `NewGame with an army: got ${JSON.stringify(mustered).slice(0, 300)}`);
    const smuggled = drawnArmy.army.map((slot) => (slot.square.file === 3 && slot.square.rank === 0 ? { ...slot, piece: 'queen' } : slot));
    const refusedArmy = await request({
      type: 'NewGame', variant: '', ...onBoard, human: 'White', bot: 'random', seed: 4,
      prepare: { bans, armies: [{ color: 'White', army: smuggled }] },
    });
    check(refusedArmy.type === 'Error' && refusedArmy.message.includes('queen'), `a banned piece in an army must be refused: got ${JSON.stringify(refusedArmy)}`);
    const place = (color, piece, file, rank) => ({ square: { file, rank }, color, piece });
    const wolves = await request({
      type: 'NewGame', variant: '', mode: 'classic', board: 'square-8', human: 'White', bot: 'random', seed: 4,
      prepare: {
        position: {
          to_move: 'White',
          pieces: [place('White', 'king', 0, 0), place('White', 'wolf', 3, 3), place('Black', 'king', 7, 7), place('Black', 'wolf', 3, 4), place('Black', 'guardian', 4, 5)],
        },
      },
    });
    check(wolves.type === 'Game' && wolves.game.view.cells.filter((cell) => cell.type === 'Piece').length === 5, `NewGame with a position: got ${JSON.stringify(wolves).slice(0, 300)}`);
    const why = await request({ type: 'Explain', from: { file: 3, rank: 3 }, to: { file: 3, rank: 4 } });
    check(why.type === 'Explained' && why.obstacle?.kind === 'guarded' && why.obstacle.by?.file === 4 && why.obstacle.by.rank === 5, `Explain: got ${JSON.stringify(why)}`);
    const startOfGame = await request({ type: 'GameStart' });
    check(startOfGame.type === 'Preview' && startOfGame.cells.length === 64, `GameStart: got ${JSON.stringify(startOfGame).slice(0, 200)}`);
    const puzzleSets = await request({ type: 'ListPuzzles' });
    check(puzzleSets.type === 'Puzzles' && puzzleSets.sets.some((set) => set.variant === 'xiangqi' && set.count > 0), `ListPuzzles: got ${JSON.stringify(puzzleSets).slice(0, 200)}`);
    const riddle = await request({ type: 'GetPuzzle', variant: 'standard', rating: 800, skip: [], seed: 1 });
    check(riddle.type === 'Puzzle', `GetPuzzle: got ${JSON.stringify(riddle).slice(0, 200)}`);
    check((await request({ type: 'GetView' })).game?.view.cells.filter((cell) => cell.type === 'Piece').length === 5, 'a puzzle must not touch the game');
    step(`roadmap 28: ${muster.rules.pool.length} pieces to choose from, ${bans.join(' and ')} banned, a wolf ${why.obstacle.kind} by the guardian, ${puzzleSets.sets.length} sets of puzzles`);

    // Cờ Tam Quốc (roadmap 19): three halves of a xiangqi board, the lord's pieces go to the captor.
    const kingdoms = await request({ type: 'NewGame', variant: 'three-kingdoms', human: 'White', bot: 'random', seed: 9 });
    check(
      kingdoms.type === 'Game' && kingdoms.info.geometry === 'kingdoms' && kingdoms.info.annex === true
        && kingdoms.info.players === 3 && kingdoms.game.players.length === 3 && kingdoms.game.view.cells.length === 135,
      `three-kingdoms: got ${JSON.stringify(kingdoms).slice(0, 300)}`,
    );
    check(kingdoms.game.view.legal_moves.length === 39, `three-kingdoms: Shu should open with 39 moves, got ${kingdoms.game.view.legal_moves.length}`);
    check(kingdoms.game.analysis === true, 'three-kingdoms: nothing is hidden, so a game of three is analysed too');
    step('NewGame three-kingdoms: 9x15, three players, annex, 39 opening moves');

    // More players and other shapes (roadmap 15): four around a cross, six on a hexagon.
    const four = await request({ type: 'NewGame', variant: '', mode: 'classic', board: 'cross-12', human: 'Red', bot: 'greedy', seed: 9 });
    check(
      four.type === 'Game' && four.info.players === 4 && four.game.players.length === 4 && four.game.view.perspective === 'Red' && four.game.view.ply === 2,
      `4 players on cross-12: got ${JSON.stringify(four).slice(0, 300)}`,
    );
    check(four.info.tiles.some((tile) => tile.id === 'void') && four.game.view.legal_moves.length > 0, 'cross-12: expected cut corners and moves for Red');
    const six = await request({ type: 'NewGame', variant: '', mode: 'fog', board: 'hex-13-6', human: 'White', bot: 'random', seed: 9 });
    check(
      six.type === 'Game' && six.info.geometry === 'hex' && six.info.frames.length === 6 && six.game.view.cells.length === 169 && six.game.view.out.length === 0,
      `6 players on hex-13-6: got ${JSON.stringify(six).slice(0, 300)}`,
    );
    check(
      six.game.view.cells.every((cell) => cell.type !== 'Piece' || cell.color === 'White'),
      'hex-13-6 under fog: another player\'s piece is visible at the start',
    );
    const clocked = await request({
      type: 'NewGame', variant: '', mode: 'classic', board: 'cross-12', human: 'White', bot: 'greedy', seed: 9,
      clock: { initial_ms: 60_000, increment_ms: 0 },
    });
    check(clocked.type === 'Game' && clocked.game.clock?.left_ms.length === 4, `a clock for four: got ${JSON.stringify(clocked).slice(0, 200)}`);
    step(`NewGame on cross-12 as Red (ply ${four.game.view.ply}), fog on hex-13-6 for six; a clock for each of four`);

    // Roadmap 24: the rules that wait: passing and facing generals, the lion, ground that changes.
    // Roadmap 26: before a game of janggi both sides set their horses and elephants out, Black first;
    // the pieces left count when nobody wins.
    const janggi = await request({ type: 'NewGame', variant: 'janggi', human: 'White', bot: 'greedy', seed: 9 });
    check(
      janggi.type === 'Game' && janggi.info.pass && janggi.info.bikjang && janggi.info.perpetual?.times === 3
        && janggi.info.lineups.length === 4 && janggi.info.points?.counts === 'kept' && janggi.info.points.second_tenths === 15
        && janggi.game.view.arranging && janggi.game.lineups.length === 1 && janggi.game.view.legal_moves.length === 4
        && janggi.game.view.legal_moves.every((move) => move.action === 'arrange'),
      `janggi: got ${JSON.stringify(janggi).slice(0, 300)}`,
    );
    const set = await request({ type: 'MakeMove', mv: janggi.game.view.legal_moves.find((move) => move.promotion === 'outer') });
    check(
      set.type === 'View' && !set.game.view.arranging && set.game.view.ply === 0 && set.game.moves.length === 0
        && set.game.lineups[1] === 'outer' && set.game.view.facing === false && set.game.view.points.join() === '72,72',
      `janggi: setting the pieces out gave ${JSON.stringify(set).slice(0, 300)}`,
    );
    const pass = set.game.view.legal_moves.find((move) => move.action === 'pass');
    check(pass !== undefined, 'janggi: no move passes');
    const passed = await request({ type: 'MakeMove', mv: pass });
    check(passed.type === 'View' && passed.game.view.ply === 2 && passed.game.moves[0].notation === '--', `janggi: a pass gave ${JSON.stringify(passed).slice(0, 300)}`);
    const chu = await request({ type: 'NewGame', variant: 'chu-shogi', human: 'White', bot: 'random', seed: 9 });
    check(
      chu.type === 'Game' && chu.info.trade?.piece === 'lion' && chu.info.promotes_on_entry && chu.info.repetition === 4
        && chu.info.pieces.find((piece) => piece.id === 'lion')?.moves.some((rule) => rule.again === 'any')
        && chu.game.view.cells.filter((cell) => cell.type === 'Piece').length === 92,
      `chu-shogi: got ${JSON.stringify(chu).slice(0, 300)}`,
    );
    const ground = await request({ type: 'NewGame', variant: '', mode: 'classic+traps+wander', board: 'square-10', human: 'White', bot: 'random', seed: 9 });
    check(
      ground.type === 'Game' && ground.info.tiles.some((tile) => tile.fatal) && ground.info.portal_cycle?.stops.length > 1
        && ground.game.view.portals?.length > 0 && ground.game.view.next_terrain_change === ground.info.portal_cycle.every,
      `classic+traps+wander: got ${JSON.stringify(ground).slice(0, 300)}`,
    );
    step('janggi: the pieces set out, points, a pass; chu-shogi: 92 pieces, a lion; classic+traps+wander: traps, portals on a schedule');

    // Roadmap 24: armies mixed in one game, several people at this computer, a bot of its own for a seat.
    const mixed = await request({
      type: 'NewGame', variant: '', mode: 'classic+eastern+fog', board: 'cross-14-3', human: 'White', bot: 'random', seed: 4,
      people: ['White', 'Red'], bots: [{ color: 'Black', bot: 'greedy', level: 3 }],
    });
    check(
      mixed.type === 'Game' && mixed.info.id === 'classic_eastern_fog-cross-14-3' && mixed.info.players === 3
        && mixed.game.players.map((player) => player.bot ?? '-').join() === '-,greedy,-',
      `classic+eastern+fog for three: got ${JSON.stringify(mixed).slice(0, 300)}`,
    );
    const families = new Set(mixed.info.pieces.map((piece) => piece.family));
    check(families.size > 1, `classic+eastern: only pieces of ${[...families].join()}`);
    check((await request({ type: 'TakeSeat', color: 'Red' })).type === 'Error', 'TakeSeat: Red may not look during White\'s turn');
    const firstOfThree = await request({ type: 'MakeMove', mv: mixed.game.view.legal_moves.find((move) => !move.action) });
    check(firstOfThree.type === 'View' && firstOfThree.game.view.to_move === 'Red' && firstOfThree.game.view.perspective === 'White', 'the bot answered, the screen is still White\'s');
    const seated = await request({ type: 'TakeSeat', color: 'Red' });
    check(
      seated.type === 'View' && seated.game.view.perspective === 'Red' && seated.game.view.cells.every((cell) => cell.type !== 'Piece' || cell.color === 'Red'),
      `TakeSeat: got ${JSON.stringify(seated).slice(0, 200)}`,
    );
    step(`NewGame classic+eastern+fog for three (${[...families].join(', ')}): two people take the seat in turn, a greedy bot between them`);

    // Online room (roadmap 07): the guest's lines carry a peer number, replies and events go back to it.
    const room = await request({ type: 'OpenRoom', variant: 'fog', color: 'White', name: 'Ann' });
    check(room.type === 'Room' && room.room.color === 'White' && room.room.free === 1 && room.room.people.length === 1, `OpenRoom: got ${JSON.stringify(room).slice(0, 200)}`);
    const joined = await requestAs(1, { type: 'JoinRoom', name: 'Bob' });
    check(joined.type === 'Joined' && joined.game.view.perspective === 'Black' && joined.room.people[0]?.name === 'Ann', 'JoinRoom: the guest plays Black against Ann');
    check(joined.game.view.cells.filter((cell) => cell.type === 'Fog').length === 32, 'JoinRoom: the guest sees 32 fogged cells');
    const started = await nextEvent();
    check(started.peer === undefined && started.event?.type === 'Game' && started.event.game.view.perspective === 'White', 'JoinRoom: the creator gets the game');
    const opponent = await nextEvent();
    check(opponent.event?.type === 'Room' && opponent.event.room.people[1]?.name === 'Bob', 'JoinRoom: the creator sees Bob');
    const ownMove = await request({ type: 'MakeMove', mv: e2e4 });
    check(ownMove.type === 'View' && ownMove.game.view.to_move === 'Black', 'room: the creator played e4');
    const pushed = await nextEvent();
    check(pushed.peer === 1 && pushed.event?.type === 'View' && pushed.event.game.view.perspective === 'Black', 'room: the guest is told');
    check(pushed.event.game.moves[0].notation === undefined, 'room: the creator\'s move stays in the fog for the guest');
    const e7e5 = { from: { file: 4, rank: 6 }, to: { file: 4, rank: 4 } };
    const guestMove = await requestAs(1, { type: 'MakeMove', mv: e7e5 });
    check(guestMove.type === 'View' && guestMove.game.view.to_move === 'White', 'room: the guest played e5');
    const back = await nextEvent();
    check(back.peer === undefined && back.event?.type === 'View', 'room: the creator is told');
    check((await requestAs(1, { type: 'ListSaves' })).type === 'Error', 'room: a guest may not list saves');
    // Protocol 14: a takeback in a room is a request the other player answers.
    const asked = await requestAs(1, { type: 'Takeback' });
    check(asked.type === 'View' && asked.game.takeback_offer?.by === 'Black' && asked.game.view.ply === 2, `room: Takeback from the guest, got ${JSON.stringify(asked).slice(0, 200)}`);
    const askedTold = await nextEvent();
    check(askedTold.peer === undefined && askedTold.event?.game?.takeback_offer?.by === 'Black', 'room: the creator is asked for the takeback');
    const declined = await request({ type: 'DeclineTakeback' });
    check(declined.type === 'View' && declined.game.takeback_offer === undefined && declined.game.view.ply === 2, 'room: DeclineTakeback keeps the game');
    const declinedTold = await nextEvent();
    check(declinedTold.peer === 1 && declinedTold.event?.game?.takeback_offer === undefined, 'room: the guest is told no');
    const shut = await requestAs(1, { type: 'AnalyzeGame', from: 1, count: 1 });
    check(shut.type === 'Error' && shut.message.includes('once the game is over'), 'room under fog: no analysis while the game runs');
    // Roadmap 35: the creator keeps the game to play it on in another room.
    check((await requestAs(1, { type: 'SaveGame', name: 'mine' })).type === 'Error', 'room: a guest may not save the game');
    const kept = await request({ type: 'SaveGame', name: 'room' });
    check(kept.type === 'Saved' && kept.save.guests[0] === 'Bob' && kept.save.ply === 2, `SaveGame in a room: got ${JSON.stringify(kept).slice(0, 300)}`);
    check((await request({ type: 'LeaveRoom' })).type === 'Done', 'LeaveRoom: expected Done');
    // Leaving an unfinished game resigns it: the guest first gets the final view, then the notice.
    const final = await nextEvent();
    check(final.peer === 1 && final.event?.type === 'View' && final.event.game.view.outcome?.winner === 'Black', 'LeaveRoom: the guest wins the game');
    const closed = await nextEvent();
    check(closed.peer === 1 && closed.event?.type === 'Closed', `LeaveRoom: the guest should be told the room closed, got ${JSON.stringify(closed).slice(0, 300)}`);
    step('OpenRoom, JoinRoom as peer 1, a move each way, takeback asked and declined, no analysis under fog, LeaveRoom: lines routed by peer, fog kept');

    check((await request({ type: 'LoadGame', file: kept.save.file })).type === 'Error', 'LoadGame: an unfinished room game would show both sides');
    const resumed = await request({ type: 'ResumeRoom', file: kept.save.file, name: 'Ann' });
    check(resumed.type === 'Room' && resumed.room.color === 'White' && resumed.room.awaits[0] === 'Bob', `ResumeRoom: got ${JSON.stringify(resumed).slice(0, 300)}`);
    const rejoined = await requestAs(1, { type: 'JoinRoom', name: 'Bob' });
    check(rejoined.type === 'Joined' && rejoined.game.view.perspective === 'Black' && rejoined.game.view.ply === 2, 'ResumeRoom: Bob has the black pieces back');
    check(rejoined.game.view.cells.every((cell, index) => JSON.stringify(cell) === JSON.stringify(declinedTold.event.game.view.cells[index])), 'ResumeRoom: Bob sees what Bob saw');
    const resumedGame = await nextEvent();
    check(resumedGame.peer === undefined && resumedGame.event?.type === 'Game' && resumedGame.event.game.view.ply === 2, 'ResumeRoom: the creator gets the game');
    check((await nextEvent()).event?.type === 'Room', 'ResumeRoom: the creator sees Bob');
    check((await request({ type: 'LeaveRoom' })).type === 'Done', 'LeaveRoom: expected Done');
    await nextEvent();
    await nextEvent();
    check((await request({ type: 'DeleteSave', file: kept.save.file })).type === 'Saves', 'DeleteSave: expected the list');
    step('SaveGame in a room, ResumeRoom, JoinRoom: the guest got the same seat and the same view');

    const ambushGame = await request({ type: 'NewGame', variant: 'ambush-fog', human: 'White', bot: 'random', seed: 7 });
    check(ambushGame.type === 'Game' && ambushGame.info.max_hidden === 1, 'ambush-fog: expected max_hidden = 1');
    const b1 = { file: 1, rank: 0 };
    const hide = { from: b1, to: b1, action: 'ambush' };
    check(
      ambushGame.game.view.legal_moves.some((move) => JSON.stringify(move) === JSON.stringify(hide)),
      'ambush-fog: the ambush of b1 is not offered',
    );
    const hidden = await request({ type: 'MakeMove', mv: hide });
    check(hidden.type === 'View' && hidden.game.view.ply === 2, 'ambush-fog: the ambush should use up the move');
    check(hidden.game.view.cells[1].type === 'Piece' && hidden.game.view.cells[1].hidden === true, 'ambush-fog: b1 is not marked hidden');
    check(!hidden.game.view.legal_moves.some((move) => move.action), 'ambush-fog: a second ambush is offered');
    step('NewGame ambush-fog: ambush of b1 accepted, piece marked hidden, no second ambush');

    // Map: tiles and portals come with the game; a pawn sent into a portal comes out of the other end.
    const rocks = await request({ type: 'NewGame', variant: 'rocks-fog', human: 'White', bot: 'random', seed: 7 });
    check(rocks.type === 'Game', `rocks-fog: got ${JSON.stringify(rocks).slice(0, 200)}`);
    check(rocks.info.tiles.length === 2 && rocks.info.tiles[1].id === 'rock', 'rocks-fog: expected the tiles plain and rock');
    check(rocks.info.portals.length === 1, 'rocks-fog: expected one portal');
    check(rocks.game.view.tiles.length === 64 && rocks.game.view.tiles.filter((tile) => tile === 1).length === 4, 'rocks-fog: expected 4 rocks');
    const a2a4 = { from: { file: 0, rank: 1 }, to: { file: 0, rank: 3 } };
    const through = await request({ type: 'MakeMove', mv: a2a4 });
    check(through.type === 'View', `rocks-fog: a2a4 refused: ${JSON.stringify(through).slice(0, 200)}`);
    check(JSON.stringify(through.game.view.my_last_landing) === JSON.stringify({ file: 7, rank: 4 }), 'rocks-fog: the pawn should come out on h5');
    const h5 = through.game.view.cells[4 * 8 + 7];
    check(h5.type === 'Piece' && h5.kind === 'pawn' && h5.color === 'White', 'rocks-fog: no white pawn on h5');
    // a4 is back in the fog: with a white pawn on the exit, no white piece can move there.
    check(through.game.view.cells[3 * 8].type !== 'Piece', 'rocks-fog: the pawn should have left a4');
    check(!('opponent_last_move' in through.game.view), 'rocks-fog: opponent_last_move leaked through the fog');
    step('NewGame rocks-fog: 4 rocks, one portal, a2a4 came out on h5');

    // Protocol 10: one-way portals, levers and gates, goals, atomic captures.
    const labyrinth = await request({ type: 'NewGame', variant: 'labyrinth-12', human: 'White', bot: 'random', seed: 7 });
    check(labyrinth.type === 'Game', `labyrinth-12: got ${JSON.stringify(labyrinth).slice(0, 200)}`);
    check(labyrinth.info.portals.length === 2 && labyrinth.info.portals.every((portal) => portal.one_way === true), 'labyrinth-12: expected two one-way portals');
    const lever = labyrinth.info.tiles.find((tile) => tile.id === 'lever');
    const gate = labyrinth.info.tiles.find((tile) => tile.id === 'gate');
    check(lever?.switch === true && gate?.flips_to === 'gate_open', 'labyrinth-12: expected a lever and gates that flip');
    const hill = await request({ type: 'NewGame', variant: 'hill', human: 'White', bot: 'random', seed: 7 });
    check(hill.type === 'Game' && hill.info.goal?.zone === 'hill' && hill.info.goal.pieces.join() === 'king', `hill: goal ${JSON.stringify(hill.info?.goal)}`);
    const atomic = await request({ type: 'NewGame', variant: 'atomic', human: 'White', bot: 'random', seed: 7 });
    check(atomic.type === 'Game' && atomic.info.atomic === 1 && !('goal' in atomic.info), 'atomic: expected atomic = 1 and no goal');
    check(atomic.info.forced_capture === false && atomic.info.chain_captures === false, 'atomic: expected no draughts rules');
    const checkers = await request({ type: 'NewGame', variant: 'checkers-10', human: 'White', bot: 'random', seed: 7 });
    check(checkers.type === 'Game' && checkers.info.forced_capture === true && checkers.info.chain_captures === true, 'checkers-10: expected forced and chain captures');
    check(checkers.game.view.continuation === undefined, 'checkers-10: no turn in progress at the start');
    step('NewGame labyrinth-12, hill, atomic, checkers-10: one-way portals, lever and gates, goal, atomic, draughts rules');

    // Dynamic terrain is announced, and big boards and imported pieces load.
    const quake = await request({ type: 'NewGame', variant: 'quake-fog', human: 'White', bot: 'random', seed: 7 });
    check(quake.type === 'Game' && quake.game.view.next_terrain_change === 12, 'quake-fog: expected the first terrain change at ply 12');
    check(quake.info.events.length === 2, 'quake-fog: expected two terrain events');
    const mega = await request({ type: 'NewGame', variant: 'mega-16', human: 'White', bot: 'greedy', seed: 7 });
    check(mega.type === 'Game' && mega.game.view.cells.length === 256, 'mega-16: expected 256 cells');
    check(mega.game.view.legal_moves.length === 54, `mega-16: ${mega.game.view.legal_moves.length} legal moves, expected 54`);
    check(mega.info.pieces.length === 20 && mega.info.portals.length === 2, 'mega-16: expected 20 piece kinds and 2 portals');
    const xiangqi = await request({ type: 'NewGame', variant: 'xiangqi', human: 'White', bot: 'greedy', seed: 7 });
    check(xiangqi.type === 'Game' && xiangqi.game.view.cells.length === 90, 'xiangqi: expected 90 cells');
    check(xiangqi.game.view.legal_moves.length === 44, `xiangqi: ${xiangqi.game.view.legal_moves.length} legal moves, expected 44`);
    check(
      xiangqi.info.zones.some((zone) => zone.id === 'palace' && zone.squares[0].length === 9 && zone.squares.length === 2),
      'xiangqi: the palace zone is missing',
    );
    step('NewGame quake-fog, mega-16, xiangqi: terrain schedule, 16x16 board, zones');

    // Roadmap 45: the duck after the move, a queen given away, a pause, bots among themselves, lessons.
    const pond = await request({ type: 'NewGame', variant: 'duck', human: 'White', bot: 'random', seed: 7 });
    check(pond.type === 'Game' && pond.info.duck === true, `duck: got ${JSON.stringify(pond).slice(0, 200)}`);
    const [from, to, duckAt] = [{ file: 4, rank: 1 }, { file: 4, rank: 3 }, { file: 4, rank: 4 }];
    const half = await request({ type: 'MakeMove', mv: { from, to } });
    check(half.type === 'View' && half.game.view.continuation?.duck === true && half.game.view.to_move === 'White', 'duck: White still has to place it');
    const placed = await request({ type: 'MakeMove', mv: { from: duckAt, to: duckAt, action: 'duck' } });
    check(placed.type === 'View' && placed.game.view.to_move === 'White' && placed.game.moves[0].notation.includes('&e5'), 'duck: placed, and the bot answered');
    const odds = await request({
      type: 'NewGame', variant: 'standard', human: 'White', bot: 'random', seed: 7, clock: { initial_ms: 60000, increment_ms: 0, byoyomi_ms: 10000, periods: 3 },
      prepare: { handicap: [{ file: 3, rank: 7 }] },
    });
    check(odds.type === 'Game' && odds.game.view.cells.filter((cell) => JSON.stringify(cell).includes('"queen"')).length === 1, `handicap: got ${JSON.stringify(odds).slice(0, 200)}`);
    check(odds.game.clock.periods?.join() === '3,3', `byoyomi: got ${JSON.stringify(odds.game.clock)}`);
    const paused = await request({ type: 'Pause', paused: true });
    check(paused.type === 'View' && paused.game.clock.paused === true, `Pause: got ${JSON.stringify(paused).slice(0, 200)}`);
    check((await request({ type: 'MakeMove', mv: { from, to } })).type === 'Error', 'Pause: nobody moves');
    check((await request({ type: 'Pause', paused: false })).game?.clock.paused === undefined, 'Pause: the game goes on');
    const seat = (color) => ({ color, bot: 'random', level: 3 });
    const bots = await request({ type: 'NewGame', variant: 'standard', human: 'White', bot: 'random', seed: 7, people: [], bots: [seat('White'), seat('Black')] });
    check(bots.type === 'Game' && bots.game.view.ply === 0 && bots.game.view.legal_moves.length === 0, `bots: got ${JSON.stringify(bots).slice(0, 200)}`);
    check((await request({ type: 'PlayBots' })).game?.view.ply === 1, 'bots: one turn at a time');
    const lessons = await request({ type: 'ListLessons' });
    check(lessons.type === 'Lessons' && lessons.lessons.length >= 20, `ListLessons: got ${JSON.stringify(lessons).slice(0, 200)}`);
    const lesson = await request({ type: 'StartLesson', id: 'rook', step: 1 });
    check(lesson.type === 'Lesson' && lesson.lesson.targets.length === 1 && lesson.lesson.state === 'solving', `StartLesson: got ${JSON.stringify(lesson).slice(0, 200)}`);
    const told = await request({ type: 'LessonHint' });
    const right = await request({ type: 'LessonMove', mv: told.mv });
    check(right.type === 'LessonBoard' && right.lesson.state === 'solved', `LessonMove: got ${JSON.stringify(right).slice(0, 200)}`);
    step(`roadmap 45: ${placed.game.moves[0].notation}, a game without a queen, byoyomi, a pause, two bots, ${lessons.lessons.length} lessons`);

    // Roadmap 46: a piece turned up as a move, two teams at two boards, a queen and time given in a room.
    const covered = await request({ type: 'NewGame', variant: 'banqi', human: 'White', bot: 'random', seed: 7 });
    check(covered.type === 'Game' && covered.game.view.facedown.squares.length === 32, `banqi: got ${JSON.stringify(covered).slice(0, 200)}`);
    check(!JSON.stringify(covered.game).includes('"White","kind"') && covered.game.view.cells.every((cell) => cell.color === 'Yellow'), 'banqi: nobody is told whose a covered piece is');
    const turned = await request({ type: 'MakeMove', mv: { from: { file: 2, rank: 1 }, to: { file: 2, rank: 1 }, action: 'flip' }, hold_bots: true });
    check(turned.type === 'View' && turned.game.view.cells[10].color === 'White' && turned.game.view.facedown.squares.length === 31, `banqi: got ${JSON.stringify(turned).slice(0, 200)}`);
    const tables = await request({ type: 'NewGame', variant: 'bughouse', human: 'White', bot: 'random', seed: 7 });
    check(tables.type === 'Game' && tables.info.partners.join() === 'Red,Blue,White,Black', `bughouse: got ${JSON.stringify(tables.info?.partners)}`);
    check(tables.game.view.hands.length === 4 && tables.game.view.legal_moves.length === 20, 'bughouse: four hands, and the moves of one board');
    const given = await request({
      type: 'OpenRoom', variant: 'standard', color: 'Black', name: 'Ann', clock: { initial_ms: 300000, increment_ms: 0 },
      odds: { creator: true, white: [{ file: 3, rank: 0 }], black: [{ file: 3, rank: 7 }], initial_ms: 60000 },
    });
    check(given.type === 'Room' && given.room.odds?.initial_ms === 60000, `OpenRoom with odds: got ${JSON.stringify(given).slice(0, 200)}`);
    const taker = await requestAs(1, { type: 'JoinRoom', name: 'Bob' });
    check(taker.type === 'Joined' && taker.game.view.cells[59].type === 'Empty' && taker.game.view.cells[3].type === 'Piece', 'odds: Ann plays Black without her queen');
    check(taker.game.clock.left_ms.join() === '300000,60000', `odds: got ${JSON.stringify(taker.game.clock)}`);
    check((await nextEvent()).event?.type === 'Game' && (await nextEvent()).event?.type === 'Room', 'odds: Ann gets the game and sees Bob');
    check((await request({ type: 'LeaveRoom' })).type === 'Done', 'LeaveRoom: expected Done');
    await nextEvent();
    await nextEvent();
    const timeless = await request({ type: 'OpenRoom', variant: 'standard', name: 'Ann', odds: { creator: true, initial_ms: 60000 } });
    check(timeless.type === 'Error' && timeless.message.includes('clock'), `odds: no time to give without a clock, got ${JSON.stringify(timeless).slice(0, 200)}`);
    step(`roadmap 46: ${turned.game.moves[0].notation} turned up in banqi, bughouse for four, a room with odds`);

    // Fairy-Stockfish: offered with the variants it plays, refuses the others, moves first as White.
    const fsf = brains.brains.find((brain) => brain.id === 'fsf');
    if (withFsf) {
      check(fsf && fsf.variants.includes('standard') && fsf.variants.includes('xiangqi'), `fsf: got ${JSON.stringify(fsf)}`);
      // Roadmap 41: in the fog it judges what alphabeta guesses.
      check(fsf.variants.includes('fog') && !fsf.variants.includes('ambush-fog'), 'fsf: it should play in the fog, but not where pieces hide');
      // Roadmap 29: the engine's own janggi, losing chess and extinction.
      for (const id of ['janggi', 'antichess', 'extinction']) check(fsf.variants.includes(id), `fsf: it should play ${id}`);
      const refused = await request({ type: 'NewGame', variant: 'ambush-fog', human: 'White', bot: 'fsf', seed: 7 });
      check(refused.type === 'Error', 'fsf: NewGame on ambush-fog should be an Error');
      const hidden = await request({ type: 'NewGame', variant: 'fog', human: 'Black', bot: 'fsf', seed: 7 });
      check(hidden.type === 'Game' && hidden.game.view.ply === 1 && !hidden.game.view.opponent_last_move, 'fsf: it should open the game in the fog, unseen');
      const engine = await request({ type: 'NewGame', variant: 'standard', human: 'Black', bot: 'fsf', seed: 7 });
      check(engine.type === 'Game' && engine.game.view.ply === 1 && 'opponent_last_move' in engine.game.view, 'fsf: it should open the game');
      step(`fsf: ${fsf.variants.length} variants, opened fog, refuses ambush-fog, opened standard with ${JSON.stringify(engine.game.view.opponent_last_move)}`);
    } else {
      check(!fsf, 'fsf: offered although Fairy-Stockfish is not installed');
      step('fsf: not installed, not offered');
    }

    // Roadmap 47: a bot of its own, for xiangqi only.
    const pikafish = brains.brains.find((brain) => brain.id === 'pikafish');
    if (hasPikafish()) {
      check(pikafish && pikafish.variants.join() === 'xiangqi', `pikafish: got ${JSON.stringify(pikafish)}`);
      const refused = await request({ type: 'NewGame', variant: 'standard', human: 'White', bot: 'pikafish', seed: 7 });
      check(refused.type === 'Error', 'pikafish: NewGame on standard should be an Error');
      const engine = await request({ type: 'NewGame', variant: 'xiangqi', human: 'Black', bot: 'pikafish', seed: 7 });
      check(engine.type === 'Game' && engine.game.view.ply === 1, 'pikafish: it should open the game');
      step('pikafish: xiangqi only, opened it, refuses standard');
    } else {
      check(!pikafish, 'pikafish: offered although it is not installed');
      step('pikafish: not installed, not offered');
    }

    // Stockfish: a bot of its own, for chess only.
    const stockfish = brains.brains.find((brain) => brain.id === 'stockfish');
    if (hasStockfish()) {
      check(stockfish && stockfish.variants.join() === 'standard,classic-square-8,classic_shuffle-square-8', `stockfish: got ${JSON.stringify(stockfish)}`);
      const refused = await request({ type: 'NewGame', variant: 'xiangqi', human: 'White', bot: 'stockfish', seed: 7 });
      check(refused.type === 'Error', 'stockfish: NewGame on xiangqi should be an Error');
      const engine = await request({ type: 'NewGame', variant: 'standard', human: 'Black', bot: 'stockfish', seed: 7, level: 1 });
      check(engine.type === 'Game' && engine.game.view.ply === 1, 'stockfish: it should open the game');
      step('stockfish: chess only, opened it, refuses xiangqi');
    } else {
      check(!stockfish, 'stockfish: offered although it is not installed');
      step('stockfish: not installed, not offered');
    }

    // Closing stdin must make the host exit on its own with code 0.
    child.stdin.end();
    const status = await Promise.race([exited, timeout]);
    check(status.code === 0, `host exit status after stdin closed: ${JSON.stringify(status)}`);
    step('stdin closed: host exited with code 0');
  } finally {
    clearTimeout(timer);
    lines.close();
    if (child.exitCode === null && child.signalCode === null) child.kill();
  }
}

main().then(
  () => console.log('\nhost smoke test passed'),
  (error) => {
    console.error(`\nhost smoke test FAILED: ${error.message}`);
    process.exit(1);
  },
);
