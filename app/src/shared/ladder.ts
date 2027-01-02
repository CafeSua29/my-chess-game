// Accounts, ratings and matchmaking without a server (roadmap 42): the types and the rules that
// both apps have to work out alike. An account is a key pair; a rated game is a contract both keys
// signed before it began and a result signed after it; a rating is what follows from those games.
// Signing and checking signatures is main's (src/main/ladder).
import type { TimeControl } from './protocol/index';

/** A kind of chess people are paired for, with a rating of its own. */
export interface Ladder {
  id: string;
  /** The variant played, by its id in the catalog. Never one that draws pieces or a map from a seed:
   * the app that opens the room would know the seed. */
  variant: string;
}

export const LADDERS: readonly Ladder[] = [
  { id: 'standard', variant: 'standard' },
  { id: 'fog', variant: 'fog' },
  { id: 'ambush-fog', variant: 'ambush-fog' },
  { id: 'xiangqi', variant: 'xiangqi' },
  { id: 'xiangqi-fog', variant: 'xiangqi-fog' },
  { id: 'shogi', variant: 'shogi' },
  { id: 'crazyhouse', variant: 'crazyhouse' },
  { id: 'commander-chess', variant: 'commander-chess' },
];

export interface Tempo {
  id: string;
  clock: TimeControl;
}

const tempo = (minutes: number, seconds: number): Tempo => ({
  id: `${minutes}+${seconds}`,
  clock: { initial_ms: minutes * 60_000, increment_ms: seconds * 1000 },
});

export const TEMPOS: readonly Tempo[] = [tempo(5, 3), tempo(10, 5), tempo(20, 10)];

/** What somebody looks for, "fog:10+5". */
export function wantId(ladder: string, pace: string): string {
  return `${ladder}:${pace}`;
}

export function parseWant(want: string): { ladder: Ladder; tempo: Tempo } | null {
  const [ladderId, tempoId, ...rest] = want.split(':');
  const ladder = LADDERS.find((entry) => entry.id === ladderId);
  const pace = TEMPOS.find((entry) => entry.id === tempoId);
  return ladder && pace && rest.length === 0 ? { ladder, tempo: pace } : null;
}

// ---------- ratings: Glicko, one game at a time ----------

/** Where a player stands on a ladder. Whole numbers, so that both apps get the same ones. */
export interface Standing {
  rating: number;
  /** How unsure the rating is: about two times out of three the true strength is within this much. */
  rd: number;
  games: number;
  /** Hash of the last game counted, "" before the first. */
  last: string;
}

export const NEW_STANDING: Standing = { rating: 1200, rd: 350, games: 0, last: '' };
/** A player who makes no first move for this long may find the game called off. */
export const FIRST_MOVE_MS = 60_000;
/** Above this a rating is shown with a question mark. */
export const PROVISIONAL_RD = 110;
const MIN_RD = 60;
const RATING_RANGE = [100, 4000] as const;
const Q = Math.LN10 / 400;

const weight = (rd: number): number => 1 / Math.sqrt(1 + (3 * Q * Q * rd * rd) / (Math.PI * Math.PI));

/** How likely `own` beats `other`, a draw counting half. */
export function expected(own: Pick<Standing, 'rating'>, other: Pick<Standing, 'rating' | 'rd'>): number {
  return 1 / (1 + 10 ** ((-weight(other.rd) * (own.rating - other.rating)) / 400));
}

/** The rating and its uncertainty after one game that scored 1, 0.5 or 0 against `other`. */
export function rated(own: Standing, other: Standing, score: number): Pick<Standing, 'rating' | 'rd'> {
  const g = weight(other.rd);
  const chance = expected(own, other);
  const information = Q * Q * g * g * chance * (1 - chance);
  const precision = 1 / (own.rd * own.rd) + information;
  const rating = Math.round(own.rating + (Q / precision) * g * (score - chance));
  return {
    rating: Math.min(RATING_RANGE[1], Math.max(RATING_RANGE[0], rating)),
    rd: Math.max(MIN_RD, Math.round(Math.sqrt(1 / precision))),
  };
}

// ---------- games ----------

export type SideName = 'white' | 'black';
export type LadderResult = SideName | 'draw';

export interface ContractSide {
  /** The account: its public key (Ed25519), base64url. */
  player: string;
  name: string;
  standing: Standing;
}

/** What both players sign before the first move. */
export interface Contract {
  v: 1;
  /** Random, made by the app that invited. */
  id: string;
  ladder: string;
  tempo: string;
  white: ContractSide;
  black: ContractSide;
  /** When it was made, in milliseconds since 1970, by the clock of the app that made it. */
  at: number;
}

export interface Signatures {
  white?: string;
  black?: string;
}

/** A rated game that ended. */
export interface LadderGame {
  contract: Contract;
  result: LadderResult;
  /** Why it ended: a reason of the host, or "abandoned". */
  reason: string;
  /** Under the contract, by both. */
  start: Required<Signatures>;
  /** Under the result: by both, or by the one who stayed when the other left. */
  end: Signatures;
}

export const ABANDONED = 'abandoned';

export function sideOf(contract: Contract, player: string): SideName | null {
  if (contract.white.player === player) return 'white';
  return contract.black.player === player ? 'black' : null;
}

export const otherSide = (side: SideName): SideName => (side === 'white' ? 'black' : 'white');

export function scoreFor(side: SideName, result: LadderResult): number {
  if (result === 'draw') return 0.5;
  return result === side ? 1 : 0;
}

/** The same text for the same value, whatever the order its fields were set in. */
export function canonical(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonical).join(',')}]`;
  if (typeof value === 'object' && value !== null) {
    const entries = Object.entries(value)
      .filter(([, entry]) => entry !== undefined)
      .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
    return `{${entries.map(([key, entry]) => `${JSON.stringify(key)}:${canonical(entry)}`).join(',')}}`;
  }
  return JSON.stringify(value);
}

/** Nothing of ours nests deeper. */
const MAX_DEPTH = 16;

/** The value a stranger wrote, or undefined when it is not JSON or nests so deep that walking
 * through it would run out of stack. */
export function readJson(text: string): unknown {
  let depth = 0;
  let quoted = false;
  for (let index = 0; index < text.length; index += 1) {
    const char = text[index];
    if (quoted) {
      if (char === '\\') index += 1;
      else if (char === '"') quoted = false;
    } else if (char === '"') quoted = true;
    else if (char === '[' || char === '{') {
      depth += 1;
      if (depth > MAX_DEPTH) return undefined;
    } else if (char === ']' || char === '}') depth -= 1;
  }
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return undefined;
  }
}

// ---------- cards ----------

/** The latest games a card carries as proof of its rating. */
export const TAIL = 5;

/** What a player shows of a ladder: to an opponent before a game, and on the leaderboard. */
export interface Card {
  v: 1;
  player: string;
  name: string;
  ladder: string;
  standing: Standing;
  /** The last `TAIL` games (all of them when fewer), the oldest first. */
  tail: LadderGame[];
  at: number;
  sig: string;
}

// ---------- seasons ----------

/** A season is a quarter of a year by the clock of Greenwich, "2026-4". It is read off the dates the
 * two players signed, so nothing about the games or the ratings changes with it: a new season starts
 * an empty board, and everybody goes on from their rating (roadmap 43). */
export function seasonOf(at: number): string {
  const date = new Date(at);
  return `${date.getUTCFullYear()}-${Math.floor(date.getUTCMonth() / 3) + 1}`;
}

const SEASON = /^(\d{4})-([1-4])$/;

/** The first moment of `season`, and that of the one after it. */
export function seasonSpan(season: string): { start: number; end: number } | null {
  const [, year, quarter] = SEASON.exec(season) ?? [];
  if (!year || !quarter) return null;
  const month = (Number(quarter) - 1) * 3;
  return { start: Date.UTC(Number(year), month), end: Date.UTC(Number(year), month + 3) };
}

export function seasonBefore(season: string): string {
  const span = seasonSpan(season);
  return span ? seasonOf(span.start - 1) : '';
}

/** What a player did on one ladder in one season. */
export interface SeasonRecord {
  season: string;
  games: number;
  wins: number;
  draws: number;
  losses: number;
  /** The rating before the first game of it, after the last one, and the highest after any. */
  from: number;
  to: number;
  best: number;
}

/** Which games a leaderboard goes by: all of them, or those of this season or of the last one. */
export type BoardSpan = 'all' | 'now' | 'last';
export const BOARD_SPANS: readonly BoardSpan[] = ['now', 'last', 'all'];

// ---------- reading what strangers send ----------

export const MAX_NAME = 24;

/** A name as it may be shown: one line, no control or direction marks, not too long. */
export function cleanName(text: string): string {
  return [
    ...text
      .normalize('NFC')
      .replace(/[\p{Cc}\p{Cf}\p{Co}\p{Cs}\p{Zl}\p{Zp}]/gu, '')
      .replace(/\s+/g, ' ')
      .trim(),
  ]
    .slice(0, MAX_NAME)
    .join('')
    .trim();
}

type Fields = Record<string, unknown>;

export const isFields = (value: unknown): value is Fields =>
  typeof value === 'object' && value !== null && !Array.isArray(value);
const isWhole = (value: unknown, low: number, high: number): value is number =>
  typeof value === 'number' && Number.isInteger(value) && value >= low && value <= high;
/** `bytes` bytes in base64url. */
export const isBytes = (value: unknown, bytes: number): value is string =>
  typeof value === 'string' && value.length === Math.ceil((bytes * 4) / 3) && /^[A-Za-z0-9_-]+$/.test(value);
export const isHex = (value: unknown, bytes: number): value is string =>
  typeof value === 'string' && value.length === bytes * 2 && /^[0-9a-f]+$/.test(value);

export const KEY_BYTES = 32;
export const SIGNATURE_BYTES = 64;
const HASH_BYTES = 32;
export const ID_BYTES = 16;

const isName = (value: unknown): value is string =>
  typeof value === 'string' && value !== '' && cleanName(value) === value;
const isTime = (value: unknown): value is number => isWhole(value, 0, 8.64e15);

export function isStanding(value: unknown): value is Standing {
  return (
    isFields(value) &&
    isWhole(value.rating, RATING_RANGE[0], RATING_RANGE[1]) &&
    isWhole(value.rd, MIN_RD, NEW_STANDING.rd) &&
    isWhole(value.games, 0, 0xffff_ffff) &&
    (value.last === '' ? value.games === 0 : isHex(value.last, HASH_BYTES) && value.games > 0)
  );
}

function isSide(value: unknown): value is ContractSide {
  return isFields(value) && isBytes(value.player, KEY_BYTES) && isName(value.name) && isStanding(value.standing);
}

export function isContract(value: unknown): value is Contract {
  return (
    isFields(value) &&
    value.v === 1 &&
    isHex(value.id, ID_BYTES) &&
    typeof value.ladder === 'string' &&
    typeof value.tempo === 'string' &&
    parseWant(wantId(value.ladder, value.tempo)) !== null &&
    isSide(value.white) &&
    isSide(value.black) &&
    value.white.player !== value.black.player &&
    isTime(value.at)
  );
}

export const isResult = (value: unknown): value is LadderResult =>
  value === 'white' || value === 'black' || value === 'draw';
export const isReason = (value: unknown): value is string => typeof value === 'string' && /^[a-z_]{1,40}$/.test(value);
const isSignature = (value: unknown): value is string => isBytes(value, SIGNATURE_BYTES);

export function isLadderGame(value: unknown): value is LadderGame {
  return (
    isFields(value) &&
    isContract(value.contract) &&
    isResult(value.result) &&
    isReason(value.reason) &&
    isFields(value.start) &&
    isSignature(value.start.white) &&
    isSignature(value.start.black) &&
    isFields(value.end) &&
    (value.end.white === undefined || isSignature(value.end.white)) &&
    (value.end.black === undefined || isSignature(value.end.black))
  );
}

export function isSeasonRecord(value: unknown): value is SeasonRecord {
  const count = (entry: unknown): entry is number => isWhole(entry, 0, 0xffff_ffff);
  const rating = (entry: unknown): boolean => isWhole(entry, RATING_RANGE[0], RATING_RANGE[1]);
  return (
    isFields(value) &&
    typeof value.season === 'string' &&
    SEASON.test(value.season) &&
    count(value.games) &&
    count(value.wins) &&
    count(value.draws) &&
    count(value.losses) &&
    value.games > 0 &&
    value.wins + value.draws + value.losses === value.games &&
    rating(value.from) &&
    rating(value.to) &&
    rating(value.best)
  );
}

export function isCard(value: unknown): value is Card {
  return (
    isFields(value) &&
    value.v === 1 &&
    isBytes(value.player, KEY_BYTES) &&
    isName(value.name) &&
    LADDERS.some((ladder) => ladder.id === value.ladder) &&
    isStanding(value.standing) &&
    Array.isArray(value.tail) &&
    value.tail.length === Math.min(TAIL, value.standing.games) &&
    value.tail.every(isLadderGame) &&
    isTime(value.at) &&
    isSignature(value.sig)
  );
}

// ---------- between main and the game window ----------

export interface PlayerRef {
  player: string;
  /** Short enough to read out, and telling two players of one name apart. */
  tag: string;
  name: string;
}

/** A game of the player's own, as the page lists it. */
export interface PastGame {
  id: string;
  at: number;
  ladder: string;
  tempo: string;
  opponent: PlayerRef;
  opponentRating: number;
  side: SideName;
  result: 'win' | 'loss' | 'draw';
  reason: string;
  before: number;
  after: number;
}

export interface SearchView {
  ladders: string[];
  tempos: string[];
  /** When it began, in milliseconds since 1970. */
  since: number;
  /** Others who look for a game right now, and those among them who look for one of the same. */
  others: number;
  fitting: number;
  /** Brokers that carry the search; none: this computer reaches no one. */
  brokers: number;
  /** Somebody was found and the game is being set up. */
  pairing: boolean;
}

export interface BoardEntry extends PlayerRef {
  /** On the board of the last season: as it was at the end of it. */
  standing: Standing;
  /** Games of the season, or all of them on the board of all time. `more`: the card shows only the
   * last ones, and there may have been others before. */
  games: number;
  more: boolean;
  /** Players met in the games the card carries: a rating won against one friend shows. */
  opponents: number;
  at: number;
  you: boolean;
}

/** Who may challenge this player: nobody, anybody while the page of ratings is open, or anybody as
 * long as the app runs (which then keeps a line to the brokers). */
export type Reach = 'off' | 'page' | 'always';
export const REACHES: readonly Reach[] = ['off', 'page', 'always'];

/** A challenge somebody sent this player. */
export interface Offer {
  id: string;
  from: PlayerRef;
  rating: number;
  rd: number;
  ladder: string;
  tempo: string;
  /** When it lapses, in milliseconds since 1970. */
  until: number;
}

/** A challenge that is under way: the player's own, or one they accepted. */
export interface DuelView {
  mine: boolean;
  with: PlayerRef;
  ladder: string;
  tempo: string;
  /** On its way; shown to the other player, who has yet to answer; accepted. */
  step: 'sent' | 'shown' | 'pairing';
  until: number;
}

/** Why a challenge came to nothing: the other player said no, was busy, did not answer, was not there
 * any more, or the game could not be set up. */
export type DuelEnd = 'declined' | 'busy' | 'silent' | 'away' | 'failed';

export interface AccountView extends PlayerRef {
  listed: boolean;
  created: number;
  reach: Reach;
}

// ---------- friends (roadmap 46) ----------

/** An invitation of a friend into the room they opened. */
export interface RoomInvite {
  id: string;
  from: PlayerRef;
  /** The way into the room. */
  code: string;
  /** The id of the variant played there; "" when it was put together by hand. */
  variant: string;
  /** When it lapses, in milliseconds since 1970. */
  until: number;
}

/** Where an invitation of the player's own stands: on its way, shown to the friend, and what became of
 * it. `stranger`: the other one does not have this player on their list. */
export type InviteStep = 'sent' | 'shown' | 'coming' | 'declined' | 'busy' | 'stranger' | 'away';

export interface Invited {
  player: string;
  name: string;
  step: InviteStep;
}

export const isVariantId = (value: unknown): value is string =>
  typeof value === 'string' && /^[a-z0-9-]{0,40}$/.test(value);

/** What a player gives somebody to be put on their list of friends: the name and the key. */
export function friendCode(friend: Pick<PlayerRef, 'player' | 'name'>): string {
  return `${friend.name}@${friend.player}`;
}

/** Whom a friend code names, or null when it is none. */
export function readFriendCode(text: string): { player: string; name: string } | null {
  const [, name = '', player = ''] = /^(.*)@([A-Za-z0-9_-]+)$/s.exec(text.trim()) ?? [];
  return isBytes(player, KEY_BYTES) ? { player, name: cleanName(name) } : null;
}

export interface LadderState {
  account: AccountView | null;
  /** The key on this computer cannot be read: the profile came from another one. */
  locked: boolean;
  standings: Record<string, Standing>;
  /** The latest games, the newest first. */
  games: PastGame[];
  blocked: PlayerRef[];
  /** The list of friends kept on this computer, by name. */
  friends: PlayerRef[];
  /** Players who put this one on their list and are not on this one. */
  greetings: PlayerRef[];
  /** Friends who ask this player into their rooms. */
  invites: RoomInvite[];
  /** The invitations of the player's own into the room that is open. */
  invited: Invited[];
  search: SearchView | null;
  duel: DuelView | null;
  /** Challenges that wait for an answer, the oldest first. */
  offers: Offer[];
  /** Players who can be challenged right now, by their keys. Known while a leaderboard is followed. */
  here: string[];
  /** The player's own seasons, the newest first. */
  seasons: (SeasonRecord & { ladder: string })[];
  board: { ladder: string; span: BoardSpan; entries: BoardEntry[]; brokers: number } | null;
  /** A rated game is going on. */
  playing: boolean;
  /** The game that counted as lost because this app was closed during it. */
  left: PastGame | null;
}

/** Two apps agreed on a game. The one that hosts opens the room, the other joins it. */
export interface MatchInfo {
  id: string;
  role: 'host' | 'guest';
  /** The guest's way into the room. */
  code?: string;
  ladder: string;
  variant: string;
  tempo: string;
  clock: TimeControl;
  side: SideName;
  /** The player's own name, as it stands in the contract. */
  name: string;
  rating: number;
  opponent: PlayerRef & { rating: number; rd: number };
  /** The game goes through the relay, so that neither learns the address of the other. */
  hidden: boolean;
}

export type LadderCommand =
  | { type: 'state' }
  | { type: 'create'; name: string }
  | { type: 'rename'; name: string }
  /** Whether the leaderboard may show this account. */
  | { type: 'list'; listed: boolean }
  /** The account as a text, sealed with a password. */
  | { type: 'backup'; password: string }
  | { type: 'restore'; text: string; password: string }
  /** Removes the account from this computer. */
  | { type: 'forget' }
  /** `direct`: connect the two computers directly when the other player wants that too. */
  | { type: 'search'; ladders: string[]; tempos: string[]; direct: boolean }
  | { type: 'stop' }
  /** Follows the leaderboard of a ladder; none: stops. */
  | { type: 'board'; ladder?: string; span?: BoardSpan }
  | { type: 'reach'; reach: Reach }
  | { type: 'challenge'; player: string; name: string; ladder: string; tempo: string; direct: boolean }
  /** Takes the player's own challenge back. */
  | { type: 'withdraw' }
  | { type: 'answer'; id: string; accept: boolean; direct: boolean }
  /** Puts a player on the list of friends, or takes them off it. */
  | { type: 'friend'; player: string; name: string; friend: boolean }
  /** The player does not put somebody who greeted them on the list. */
  | { type: 'dismiss'; player: string }
  /** Keeps up with which friends are there, while a page shows it. */
  | { type: 'watch'; on: boolean }
  /** Asks a friend into the room `code`. */
  | { type: 'invite'; player: string; name: string; code: string; variant: string }
  /** The room is closed or full. */
  | { type: 'uninvite' }
  /** Answers an invitation; `text` of the reply is the code of the room. */
  | { type: 'invite-answer'; id: string; accept: boolean }
  | { type: 'block'; player: string; name: string; blocked: boolean };

export type LadderReply = { ok: true; state: LadderState; text?: string } | { ok: false; message: string };

/** Main → game window, inside an `AppEvent`. */
/** Why a rated game does not count: the opponent made no first move and this player called it off, the
 * other way round, or this computer lost its connection. */
export type CalledOff = 'me' | 'other' | 'offline';

export type LadderEvent =
  | { type: 'state'; state: LadderState }
  | { type: 'match'; match: MatchInfo }
  /** The other player vanished before the game began: the search goes on. */
  | { type: 'unmatched' }
  /** A rated game was counted. */
  | { type: 'counted'; game: PastGame }
  /** The rated game of `match` ended without counting. */
  | { type: 'off'; match: string; why: CalledOff }
  /** The challenge between this player and `name` came to nothing. */
  | { type: 'duel-over'; name: string; mine: boolean; why: DuelEnd };
