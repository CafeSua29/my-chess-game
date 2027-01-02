// Makes the games shipped with the app (data/games/<variant>/NN.pgn) from a folder of game records.
// Usage: node scripts/games-library.mjs --in <folder> [--variant xiangqi] [--elo 2500] [--out <folder>]
//   --in       xiangqi: pages or texts holding one game each in the DhtmlXQ form of the Chinese sites;
//              standard: PGN files, plain or .pgn.zst, as Lichess publishes its broadcasts
//   --variant  what the games are played in: xiangqi (default) or standard
//   --elo      standard only: the rating both players of a game have at least (default 2500)
//   --out      where the files go (default: data/games/<variant> of the repo); its *.pgn are replaced
// Every game is played through by chess-host (release build): one it cannot follow is left out, and so
// is one played before. Where the records came from and how they may be used: docs/credits.md.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import readline from 'node:readline';
import { buildEngine, hostBinaryPath } from './build-engine.mjs';
import { readChessGames } from './lib/games-chess.mjs';
import { readXiangqiGames } from './lib/games-xiangqi.mjs';
import { repoRoot } from './lib/proc.mjs';

const TIMEOUT_MS = 60 * 60_000;
/** Games the host reads in one request. */
const BATCH = 100;
/** Games of one file. */
const FILE_GAMES = 5000;

/** Who reads the records of each kind of chess: games with their `moves`, `result` and `tags`, in the
 * order they are kept in. */
const READERS = {
  xiangqi: (options) => readXiangqiGames(options.in),
  standard: (options) => readChessGames(options.in, Number(options.elo)),
};

function parseArgs(argv) {
  const options = { in: null, out: null, variant: 'xiangqi', elo: '2500' };
  for (let i = 0; i < argv.length; i += 2) {
    const name = argv[i].replace(/^--/, '');
    if (!(name in options) || argv[i + 1] === undefined) throw new Error(`unexpected argument: ${argv[i]}`);
    options[name] = argv[i + 1];
  }
  if (!options.in) throw new Error('--in <folder> is needed');
  if (!READERS[options.variant]) throw new Error(`no records are read for '${options.variant}'`);
  return options;
}

const quoted = (text) => text.replaceAll('\\', '\\\\').replaceAll('"', '\\"');

/** The game as it is kept: the moves as the host writes them for a reader. */
function pgnOf(game, nodes) {
  const tags = [...game.tags, ['Result', game.result], ['PlyCount', String(nodes.length)]].filter(
    ([, value]) => value !== '',
  );
  const moves = nodes.map(
    ({ mv }, ply) => `${ply % 2 === 0 ? `${ply / 2 + 1}. ` : ''}${mv.traditional ?? mv.notation}`,
  );
  return `${tags.map(([name, value]) => `[${name} "${quoted(value)}"]`).join('\n')}\n\n${moves.join(' ')} ${game.result}\n`;
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  const out = path.resolve(options.out ?? path.join(repoRoot, 'data', 'games', options.variant));
  const games = await READERS[options.variant]({ ...options, in: path.resolve(options.in) });
  const bin = fs.existsSync(hostBinaryPath('release')) ? hostBinaryPath('release') : buildEngine({ release: true });
  const child = spawn(bin, ['--data', path.join(repoRoot, 'data')], {
    stdio: ['pipe', 'pipe', 'inherit'],
    windowsHide: true,
  });
  const lines = readline.createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const timer = setTimeout(() => child.kill(), TIMEOUT_MS);
  let id = 0;
  const request = async (req) => {
    id += 1;
    child.stdin.write(`${JSON.stringify({ id, req })}\n`);
    const { value, done } = await lines.next();
    if (done) throw new Error('the host stopped answering');
    return JSON.parse(value).res;
  };
  try {
    const kept = [];
    let wrong = 0;
    for (let at = 0; at < games.length; at += BATCH) {
      const batch = games.slice(at, at + BATCH);
      const text = batch.map((game) => `[Event "?"]\n\n${game.moves.join(' ')} *\n`).join('\n');
      const res = await request({ type: 'ReadRecords', text, variant: options.variant });
      if (res.type !== 'Records' || res.records.length !== batch.length) {
        throw new Error(`games ${at}…: ${JSON.stringify(res).slice(0, 300)}`);
      }
      for (const [index, record] of res.records.entries()) {
        const game = batch[index];
        // A record may end in moves that are none (`spare`): the game is kept without them.
        const followed = !record.problem || game.moves.length - record.nodes.length <= (game.spare ?? 0);
        if (followed) kept.push(pgnOf(game, record.nodes));
        else wrong += 1;
      }
      if ((at / BATCH) % 50 === 0) console.log(`read ${at + batch.length} of ${games.length}`);
    }
    fs.mkdirSync(out, { recursive: true });
    for (const name of fs.readdirSync(out)) if (name.endsWith('.pgn')) fs.rmSync(path.join(out, name));
    for (let at = 0; at < kept.length; at += FILE_GAMES) {
      const name = `${String(at / FILE_GAMES + 1).padStart(2, '0')}.pgn`;
      fs.writeFileSync(path.join(out, name), kept.slice(at, at + FILE_GAMES).join('\n'));
    }
    console.log(`${kept.length} games in ${out}; ${wrong} left out because the host could not follow them`);
  } finally {
    clearTimeout(timer);
    child.kill();
  }
}

main().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
