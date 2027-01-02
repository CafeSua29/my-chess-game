// The chess games of the library (scripts/games-library.mjs), read from PGN files, plain or packed as
// `.pgn.zst`, the way Lichess publishes the games of the tournaments it has broadcast. Those files spell
// one player in many ways, date some games wrongly and hold games of engines and of online accounts:
// what is read here is written one way, and what cannot be is left out.
import fs from 'node:fs';
import path from 'node:path';
import readline from 'node:readline';
import zlib from 'node:zlib';

/** A record shorter than this is a fragment, not a game. */
const MIN_PLIES = 20;
/** Seconds each side starts with, at or below which a game is bullet: too fast to learn from. */
const BULLET_SECONDS = 120;
const TITLE = /^(?:W?GM|W?IM|W?FM|W?CM|NM|LM)\s+/i;
const FEDERATION = /\s*\([A-Z]{2,3}\)\s*$/;
/** What a broadcast of one round adds to the name of its tournament. */
const ROUND = /\s+-\s+(?:Round|Rd|Day|Game)\b.*$/i;
const NOT_PEOPLE = /\bTCEC\b|\bCCC\b|computer|engine|bullet/i;
/** No player has been rated this high by FIDE: such a number is the rating of an online account. */
const TOP_ELO = 3000;
/** A name that is a pair of teams, or has the team before the player. */
const NOT_A_NAME = / - |-\p{Lu}\.\s/u;
/** A board that broadcasts its game is told the result by standing the kings in the middle, and some
 * records keep that as the last moves. */
const KINGS_IN_THE_MIDDLE = /^K[de][45]$/;

/** A name without its title and federation, with a capital at the start of each word only when it
 * was all capitals. */
function cleanName(raw) {
  const name = raw.replace(TITLE, '').replace(FEDERATION, '').replace(/\s+/g, ' ').replace(/ ,/g, ',').trim();
  if (name !== name.toUpperCase()) return name;
  return name.toLowerCase().replace(/(^|[\s,'-])(\p{L})/gu, (_, before, letter) => before + letter.toUpperCase());
}

/** What two spellings of one name share: its words, whatever their order, marks and capitals. */
function nameKey(name) {
  const plain = name.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  return plain
    .split(/[^a-z]+/)
    .filter(Boolean)
    .sort()
    .join(' ');
}

/** The day of a game as PGN writes it; the month of the file where the record says none. */
function dateOf(tags, month) {
  for (const value of [tags.Date, tags.UTCDate]) {
    const [, year, mon, day] = /^(\d{4})[.-](\d\d)[.-](\d\d)$/.exec(value ?? '') ?? [];
    if (year) return `${year}.${mon}.${day}`;
    const [, d, m, y] = /^(\d\d)\/(\d\d)\/(\d{4})$/.exec(value ?? '') ?? [];
    if (y) return `${y}.${m}.${d}`;
  }
  return `${month.replace('-', '.')}.??`;
}

const isBullet = (control) => {
  const seconds = /^(\d+)(?:\+\d+)?$/.exec(control ?? '')?.[1];
  return seconds !== undefined && Number(seconds) <= BULLET_SECONDS;
};

/** The moves of a game without comments, side lines, signs and numbers; its result comes last. */
function wordsOf(text) {
  let plain = text.replace(/\{[^}]*\}/g, ' ');
  while (/\([^()]*\)/.test(plain)) plain = plain.replace(/\([^()]*\)/g, ' ');
  return plain
    .replace(/\$\d+|\d+\.+|[?!]+/g, ' ')
    .trim()
    .split(/\s+/);
}

/** The game of one record, null when it is not one the library takes. */
function gameOf(tags, text, file, minElo) {
  const ratings = [Number(tags.WhiteElo), Number(tags.BlackElo)];
  const isRated = Math.min(...ratings) >= minElo && Math.max(...ratings) < TOP_ELO;
  if (!isRated || (tags.Variant ?? 'Standard') !== 'Standard' || tags.FEN) return null;
  const event = (tags.BroadcastName ?? tags.Event ?? '').replace(ROUND, '').replace(/\s+/g, ' ').trim();
  if (NOT_PEOPLE.test(event) || isBullet(tags.TimeControl)) return null;
  const moves = wordsOf(text);
  const result = moves.pop();
  if (moves.length < MIN_PLIES || !tags.White || !tags.Black) return null;
  if (NOT_A_NAME.test(tags.White) || NOT_A_NAME.test(tags.Black)) return null;
  const last = moves.slice(-2).map((move) => KINGS_IN_THE_MIDDLE.test(move));
  return {
    moves,
    // How many moves at the end may be no moves of the game.
    spare: last[1] ? (last[0] ? 2 : 1) : 0,
    result: ['1-0', '0-1', '1/2-1/2'].includes(result) ? result : '*',
    event,
    date: dateOf(tags, /(\d{4}-\d\d)/.exec(file)?.[1] ?? '????-??'),
    round: /^[\d.]+$/.test(tags.Round ?? '') ? tags.Round : '',
    names: [cleanName(tags.White), cleanName(tags.Black)],
    ids: [tags.WhiteFideId, tags.BlackFideId],
    ratings,
  };
}

/** The records of a file, one call of `take` for each. */
async function eachRecord(file, take) {
  const bytes = fs.createReadStream(file);
  const input = file.endsWith('.zst') ? bytes.pipe(zlib.createZstdDecompress()) : bytes;
  let tags = {};
  let text = '';
  const close = () => {
    if (text) take(tags, text);
    tags = {};
    text = '';
  };
  for await (const line of readline.createInterface({ input })) {
    if (line.startsWith('[')) {
      if (text) close();
      const [, name, value] = /^\[(\w+) "(.*)"\]$/.exec(line) ?? [];
      if (name) tags[name] = value;
    } else if (line.trim()) text += ` ${line}`;
  }
  close();
}

/** Spellings of one player brought together: by the words of the name, and by the FIDE id where the
 * record has one (an online account is known by it alone). */
class People {
  #parent = new Map();
  #spellings = new Map();

  #root(node) {
    let root = node;
    while (this.#parent.has(root)) root = this.#parent.get(root);
    return root;
  }

  #nodes(name, id) {
    return [`name:${nameKey(name)}`, ...(id ? [`id:${id}`] : [])];
  }

  add(name, id) {
    const [first, second] = this.#nodes(name, id).map((node) => this.#root(node));
    if (second && first !== second) this.#parent.set(second, first);
    const counts =
      this.#spellings.get(name) ?? this.#spellings.set(name, { nodes: this.#nodes(name, id), count: 0 }).get(name);
    counts.count += 1;
  }

  /** The spelling each player is written with: the most common "Family, Given" one, or the most common
   * of any kind. A player every record calls by one word is an account, not a name: null. */
  names() {
    const best = new Map();
    for (const [name, { nodes, count }] of this.#spellings) {
      const root = this.#root(nodes[0]);
      const rank = (name.includes(',') ? 1e9 : /\s/.test(name) ? 1e6 : 0) + count;
      if (rank > (best.get(root)?.rank ?? -1)) best.set(root, { name, rank });
    }
    return (name, id) => {
      const found = best.get(this.#root(this.#nodes(name, id)[0]));
      return found && found.rank >= 1e6 ? found.name : null;
    };
  }
}

/** The games of the PGN files under `folder` whose two players are both rated `minElo` or more, each
 * once, the newest first. */
export async function readChessGames(folder, minElo) {
  const games = [];
  const people = new People();
  let records = 0;
  const files = fs
    .readdirSync(folder, { recursive: true })
    .filter((name) => /\.pgn(\.zst)?$/.test(name))
    .sort();
  for (const file of files) {
    await eachRecord(path.join(folder, file), (tags, text) => {
      records += 1;
      const game = gameOf(tags, text, file, minElo);
      if (!game) return;
      game.names.forEach((name, side) => people.add(name, game.ids[side]));
      games.push(game);
    });
  }
  const nameOf = people.names();
  const seen = new Set();
  const kept = [];
  for (const game of games) {
    const [white, black] = game.names.map((name, side) => nameOf(name, game.ids[side]));
    if (!white || !black) continue;
    // One game broadcast twice is one game; the same moves between other players are another.
    const key = `${game.moves.join(' ')}|${[white, black].sort().join('|')}`;
    if (seen.has(key)) continue;
    seen.add(key);
    kept.push({
      moves: game.moves,
      spare: game.spare,
      result: game.result,
      order: [game.date, game.event, game.round],
      tags: [
        ['Event', game.event],
        ['Date', game.date],
        ['Round', game.round],
        ['White', white],
        ['Black', black],
        ['WhiteElo', String(game.ratings[0])],
        ['BlackElo', String(game.ratings[1])],
      ],
    });
  }
  kept.sort(
    ({ order: a }, { order: b }) =>
      b[0].localeCompare(a[0]) || a[1].localeCompare(b[1], 'en') || a[2].localeCompare(b[2], 'en', { numeric: true }),
  );
  console.log(`${files.length} files, ${records} records, ${kept.length} games of players rated ${minElo} or more`);
  return kept;
}
