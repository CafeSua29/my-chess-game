// The xiangqi games of the library (scripts/games-library.mjs), read from pages or texts that hold one
// game each in the DhtmlXQ form of the Chinese xiangqi sites. Players and events are written the way
// they are known in Vietnam where xiangqi-names.json knows them (docs/credits.md tells how it was made).
import fs from 'node:fs';
import path from 'node:path';

/** A record shorter than this is a fragment, not a game. */
const MIN_PLIES = 20;
const RESULTS = { W: '1-0', L: '0-1', D: '1/2-1/2' };
const FILES = 'abcdefghi';
const YEAR = /(1[5-9]\d\d|20\d\d)/;

/** `players`: a name as the records spell it to the name as the library writes it. `events`: the same
 * for the name of an event without its year. */
const NAMES = JSON.parse(fs.readFileSync(new URL('./xiangqi-names.json', import.meta.url), 'utf8'));

/** A name with a capital at the start of each word only, as "HU RongHua" is "Hu Ronghua". */
function nameOf(raw) {
  const plain = raw
    .trim()
    .split(/\s+/)
    .map((word) => word.slice(0, 1).toUpperCase() + word.slice(1).toLowerCase())
    .join(' ');
  if (plain === '' || plain === 'Na') return '';
  return NAMES.players[plain] ?? plain;
}

/** The name of an event with its year at the end. */
function eventOf(raw, year) {
  const own = YEAR.exec(raw)?.[1];
  const plain = raw
    .replace(new RegExp(`${YEAR.source}年?`, 'g'), ' ')
    .replace(/\s+/g, ' ')
    .trim();
  const known = NAMES.events[plain];
  if (!known) return year && raw && !raw.includes(year) ? `${raw} ${year}` : raw;
  return [known, year ?? own].filter(Boolean).join(' ');
}

/** The game of a DhtmlXQ text, null when it holds none. Squares are a column from the left and a row
 * from the top, two digits each. */
function gameOf(text, source) {
  // Some fields say the same thing on several lines: the first one is it.
  const field = (name) =>
    new RegExp(`\\[DhtmlXQ_${name}\\](.*?)\\[/DhtmlXQ_${name}\\]`, 's')
      .exec(text)?.[1]
      .trim()
      .split(/\s*[\t\r\n]\s*/)[0];
  const list = field('movelist') ?? '';
  if (field('binit') || !/^(\d{4})+$/.test(list)) return null;
  const square = (column, row) => `${FILES[Number(column)]}${10 - Number(row)}`;
  const moves = list.match(/\d{4}/g).map(([a, b, c, d]) => square(a, b) + square(c, d));
  if (moves.length < MIN_PLIES) return null;
  // The year stands in the date, or at the end of the heading of the page.
  const heading = /<h3>(.*?)<\/h3>/s.exec(text)?.[1].trim() ?? '';
  const year = YEAR.exec(field('date') ?? '')?.[1] ?? new RegExp(`${YEAR.source}$`).exec(heading)?.[1];
  const event = (field('event') ?? '').replace(/^Openning/, 'Opening');
  return {
    moves,
    result: RESULTS[field('result')] ?? '*',
    // The order of the first library, which named an event as its record does.
    order: [year ? Number(year) : 0, year && event && !event.includes(year) ? `${event} ${year}` : event, source],
    tags: [
      ['Event', eventOf(event, year)],
      ['Date', year ? `${year}.??.??` : ''],
      ['Red', nameOf(field('red') ?? '')],
      ['Black', nameOf(field('black') ?? '')],
      ['RedTeam', field('redteam') ?? ''],
      ['BlackTeam', field('blackteam') ?? ''],
    ],
  };
}

/** The games of the files under `folder`, each once, the newest first and those without a year last. */
export function readXiangqiGames(folder) {
  const games = [];
  const seen = new Set();
  let files = 0;
  for (const entry of fs.readdirSync(folder, { recursive: true, withFileTypes: true })) {
    if (!entry.isFile()) continue;
    files += 1;
    const game = gameOf(fs.readFileSync(path.join(entry.parentPath, entry.name), 'utf8'), entry.name);
    if (!game) continue;
    const key = game.moves.join('');
    if (seen.has(key)) continue;
    seen.add(key);
    games.push(game);
  }
  // The name of the file keeps the order the same each time.
  games.sort(
    ({ order: a }, { order: b }) =>
      b[0] - a[0] || a[1].localeCompare(b[1], 'en') || a[2].localeCompare(b[2], 'en', { numeric: true }),
  );
  console.log(`${files} files, ${games.length} games of ${MIN_PLIES} moves or more, each once`);
  return games;
}
