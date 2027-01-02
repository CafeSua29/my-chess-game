// The account of this computer and its games, and what it has seen of other players. Kept in two
// files of the profile: the account (precious, small) and the players met (a cache).
import {
  ABANDONED,
  type Card,
  type Contract,
  LADDERS,
  type LadderGame,
  type LadderResult,
  NEW_STANDING,
  type AccountView,
  type PastGame,
  type PlayerRef,
  type Reach,
  type SeasonRecord,
  type Signatures,
  type Standing,
  TAIL,
  cleanName,
  isBytes,
  isCard,
  isContract,
  isFields,
  isHex,
  isLadderGame,
  isReason,
  isSeasonRecord,
  isStanding,
  KEY_BYTES,
  REACHES,
  otherSide,
  seasonBefore,
  seasonOf,
  sideOf,
} from '../../shared/ladder';
import { type Account, exportKey, importKey, newAccount, openBackup, sealBackup, tagOf } from './keys';
import {
  cardHolds,
  contractSigned,
  resultSigned,
  sameStanding,
  signCard,
  signResult,
  standingAfter,
  standingFrom,
  standingIn,
} from './proof';

export interface Store {
  /** Undefined when there is nothing to read. */
  load(): unknown;
  save(value: unknown): void;
}

/** Seals the private key for this computer's user, when the system can. */
export interface SecretBox {
  seal(text: string): Promise<{ text: string; sealed: boolean }>;
  open(text: string, sealed: boolean): Promise<string>;
}

interface Chain {
  standing: Standing;
  /** The oldest first. */
  games: LadderGame[];
  /** The oldest first. Kept beside the games, of which only the latest stay. */
  seasons: SeasonRecord[];
}

/** A rated game that began and has no result yet. */
export interface OpenGame {
  contract: Contract;
  start: Required<Signatures>;
}

interface Profile {
  name: string;
  created: number;
  listed: boolean;
  reach: Reach;
  chains: Record<string, Chain>;
  open?: OpenGame;
  blocked: { player: string; name: string }[];
  friends: { player: string; name: string }[];
}

const MIN_PASSWORD = 6;
/** Games kept of each ladder. The rating needs the last few only. */
const MAX_GAMES = 200;
const MAX_LISTED = 50;
const MAX_SEEN = 3000;
const MAX_CARDS = 300;
const MAX_BLOCKED = 500;
const MAX_FRIENDS = 200;
/** Ten years of them. */
const MAX_SEASONS = 40;

/** The players of a list in a file. */
const readList = (value: unknown, most: number): { player: string; name: string }[] =>
  (Array.isArray(value) ? value : [])
    .filter(
      (entry): entry is { player: string; name: string } =>
        isFields(entry) && isBytes(entry.player, KEY_BYTES) && typeof entry.name === 'string',
    )
    .map(({ player, name }) => ({ player, name: cleanName(name) }))
    .slice(-most);

const playerRef = (player: string, name: string): PlayerRef => ({ player, tag: tagOf(player), name });

/** `records` with one game more of `player`. */
function withGame(records: readonly SeasonRecord[], player: string, { contract, result }: LadderGame): SeasonRecord[] {
  const side = sideOf(contract, player);
  if (side === null) return [...records];
  const season = seasonOf(contract.at);
  const before = contract[side].standing.rating;
  const after = standingAfter(contract, side, result).rating;
  const known = records.find((record) => record.season === season) ?? {
    season,
    games: 0,
    wins: 0,
    draws: 0,
    losses: 0,
    from: before,
    to: before,
    best: 0,
  };
  const record = {
    ...known,
    games: known.games + 1,
    wins: known.wins + (result === side ? 1 : 0),
    draws: known.draws + (result === 'draw' ? 1 : 0),
    losses: known.losses + (result !== side && result !== 'draw' ? 1 : 0),
    to: after,
    best: Math.max(known.best, after),
  };
  return [...records.filter((entry) => entry.season !== season), record];
}

/** What `player` did in each season that `games` tell of. */
const seasonsIn = (player: string, games: readonly LadderGame[]): SeasonRecord[] =>
  games.reduce<SeasonRecord[]>((records, game) => withGame(records, player, game), []);

/** Of two accounts of the same seasons, for each the one that knows more games. */
function mergeSeasons(a: readonly SeasonRecord[], b: readonly SeasonRecord[]): SeasonRecord[] {
  const merged = new Map(a.map((record) => [record.season, record]));
  for (const record of b)
    if (record.games >= (merged.get(record.season)?.games ?? 0)) merged.set(record.season, record);
  return [...merged.values()].sort((x, y) => (x.season < y.season ? -1 : 1)).slice(-MAX_SEASONS);
}

/** What the files say, or null when they say nothing usable. A chain that does not hold is dropped. */
function readProfile(value: unknown, player: string): Profile | null {
  if (!isFields(value) || typeof value.name !== 'string' || cleanName(value.name) === '') return null;
  const chains: Record<string, Chain> = {};
  const saved = isFields(value.chains) ? value.chains : {};
  for (const { id } of LADDERS) {
    const chain = saved[id];
    if (
      !isFields(chain) ||
      !isStanding(chain.standing) ||
      !Array.isArray(chain.games) ||
      !chain.games.every(isLadderGame)
    )
      continue;
    const proven = standingFrom(player, id, chain.games.slice(-TAIL));
    if (!proven || !sameStanding(proven, chain.standing)) continue;
    const kept = Array.isArray(chain.seasons) ? chain.seasons.filter(isSeasonRecord) : [];
    const games = chain.games.slice(-MAX_GAMES);
    chains[id] = { standing: chain.standing, games, seasons: mergeSeasons(kept, seasonsIn(player, games)) };
  }
  const open = value.open;
  const usable =
    isFields(open) && isContract(open.contract) && sideOf(open.contract, player) !== null && isFields(open.start);
  return {
    name: cleanName(value.name),
    created: typeof value.created === 'number' ? value.created : 0,
    listed: value.listed !== false,
    reach: REACHES.find((reach) => reach === value.reach) ?? 'page',
    chains,
    ...(usable ? { open: open as unknown as OpenGame } : {}),
    blocked: readList(value.blocked, MAX_BLOCKED),
    friends: readList(value.friends, MAX_FRIENDS),
  };
}

export class Book {
  private account: Account | null = null;
  private profile: Profile | null = null;
  private secret: { text: string; sealed: boolean } | null = null;
  /** There is an account whose key cannot be read here. */
  locked = false;
  /** The furthest anybody was seen to have come on each ladder: a card from before that hides games. */
  private readonly seen = new Map<string, Record<string, { games: number; last: string }>>();
  private readonly cards = new Map<string, Map<string, Card>>();
  /** For each player the card that tells best where they stood at the end of the last season: their
   * newest one may have left it behind. */
  private readonly finals = new Map<string, Map<string, Card>>();

  constructor(
    private readonly accounts: Store,
    private readonly players: Store,
    private readonly box: SecretBox,
    private readonly now: () => number = Date.now,
  ) {}

  async load(): Promise<void> {
    this.readPlayers(this.players.load());
    const saved = this.accounts.load();
    if (!isFields(saved) || typeof saved.secret !== 'string') return;
    try {
      const sealed = saved.sealed === true;
      const account = importKey(await this.box.open(saved.secret, sealed));
      const profile = readProfile(saved, account.player);
      if (!profile) throw new Error('unreadable account');
      this.account = account;
      this.profile = profile;
      this.secret = { text: saved.secret, sealed };
    } catch {
      this.locked = true;
    }
  }

  // ---------- the account ----------

  get me(): Account | null {
    return this.account;
  }

  get name(): string {
    return this.profile?.name ?? '';
  }

  describe(): AccountView | null {
    if (!this.account || !this.profile) return null;
    const { name, listed, created, reach } = this.profile;
    return { ...playerRef(this.account.player, name), listed, created, reach };
  }

  async create(name: string): Promise<void> {
    if (this.account || this.locked) throw new Error('there is an account already');
    const cleaned = cleanName(name);
    if (cleaned === '') throw new Error('a name is needed');
    await this.settle(newAccount(), {
      name: cleaned,
      created: this.now(),
      listed: true,
      reach: 'page',
      chains: {},
      blocked: [],
      friends: [],
    });
  }

  rename(name: string): void {
    const cleaned = cleanName(name);
    if (cleaned === '') throw new Error('a name is needed');
    this.needed().name = cleaned;
    this.save();
  }

  list(listed: boolean): void {
    this.needed().listed = listed;
    this.save();
  }

  /** Who may challenge this player. */
  setReach(reach: Reach): void {
    this.needed().reach = reach;
    this.save();
  }

  forget(): void {
    this.account = null;
    this.profile = null;
    this.secret = null;
    this.locked = false;
    this.accounts.save(null);
  }

  /** The key, the name and the proof of every rating, sealed with `password`. */
  async backup(password: string): Promise<string> {
    const profile = this.needed();
    if (password.length < MIN_PASSWORD) throw new Error('the password is too short');
    const chains = Object.fromEntries(
      Object.entries(profile.chains).map(([id, chain]) => [id, { ...chain, games: chain.games.slice(-TAIL) }]),
    );
    return sealBackup(password, { v: 1, key: exportKey(this.account as Account), ...profile, open: undefined, chains });
  }

  /** Brings an account back. One that is already here only takes the games it does not know. */
  async restore(text: string, password: string): Promise<void> {
    const content = await openBackup(password, text);
    if (!isFields(content) || typeof content.key !== 'string') throw new Error('not a backup');
    const account = importKey(content.key);
    const profile = readProfile(content, account.player);
    if (!profile) throw new Error('not a backup');
    if (this.account && this.profile) {
      if (this.account.player !== account.player) throw new Error('there is an account already');
      for (const [id, chain] of Object.entries(profile.chains)) this.takeChain(id, chain);
      for (const { player, name } of profile.friends)
        if (!this.isFriend(player) && !this.isBlocked(player)) this.befriend(player, name, true);
      this.save();
      return;
    }
    await this.settle(account, profile);
  }

  // ---------- where the player stands ----------

  standing(ladder: string): Standing {
    return this.profile?.chains[ladder]?.standing ?? NEW_STANDING;
  }

  standings(): Record<string, Standing> {
    return Object.fromEntries(Object.entries(this.profile?.chains ?? {}).map(([id, chain]) => [id, chain.standing]));
  }

  pastGames(): PastGame[] {
    const games = Object.values(this.profile?.chains ?? {}).flatMap((chain) => chain.games.slice(-MAX_LISTED));
    return games
      .map((game) => this.describeGame(game))
      .sort((a, b) => b.at - a.at)
      .slice(0, MAX_LISTED);
  }

  /** The player's own seasons, the newest first. */
  seasons(): (SeasonRecord & { ladder: string })[] {
    return Object.entries(this.profile?.chains ?? {})
      .flatMap(([ladder, chain]) => chain.seasons.map((record) => ({ ...record, ladder })))
      .sort((a, b) => (a.season === b.season ? b.games - a.games : a.season < b.season ? 1 : -1));
  }

  /** The player's own games of a ladder, the oldest first. */
  gamesOf(ladder: string): readonly LadderGame[] {
    return this.profile?.chains[ladder]?.games ?? [];
  }

  /** The player's card of a ladder, signed now. */
  card(ladder: string): Card {
    const profile = this.needed();
    const account = this.account as Account;
    const chain = profile.chains[ladder];
    return signCard(account, {
      v: 1,
      player: account.player,
      name: profile.name,
      ladder,
      standing: chain?.standing ?? NEW_STANDING,
      tail: chain?.games.slice(-TAIL) ?? [],
      at: this.now(),
    });
  }

  // ---------- rated games ----------

  get open(): OpenGame | undefined {
    return this.profile?.open;
  }

  /** The game begins: from here on it ends with a result, whatever happens to this app. */
  begin(game: OpenGame): void {
    const profile = this.needed();
    const side = sideOf(game.contract, (this.account as Account).player);
    if (side === null || !sameStanding(game.contract[side].standing, this.standing(game.contract.ladder)))
      throw new Error('the contract is not about this account as it stands');
    profile.open = game;
    this.save();
  }

  /** The game that is open ended. `theirs`: the other player's signature under the same result. */
  finish(result: LadderResult, reason: string, theirs?: string): { game: PastGame; signature: string } {
    const profile = this.needed();
    const account = this.account as Account;
    const open = profile.open;
    if (!open) throw new Error('no rated game is open');
    const { contract, start } = open;
    const side = sideOf(contract, account.player);
    if (side === null) throw new Error('the open game is not of this account');
    const other = otherSide(side);
    const signature = signResult(account, contract, result);
    const agreed = theirs !== undefined && resultSigned(contract, other, result, theirs);
    const game: LadderGame = {
      contract,
      result,
      reason: isReason(reason) ? reason : ABANDONED,
      start,
      end: { [side]: signature, ...(agreed ? { [other]: theirs } : {}) },
    };
    const chain = profile.chains[contract.ladder];
    profile.chains[contract.ladder] = {
      standing: standingAfter(contract, side, result),
      games: [...(chain?.games ?? []), game].slice(-MAX_GAMES),
      seasons: mergeSeasons(withGame(chain?.seasons ?? [], account.player, game), []),
    };
    delete profile.open;
    this.save();
    return { game: this.describeGame(game), signature };
  }

  /** The open game is not counted: this computer lost its own connection. */
  drop(): void {
    const profile = this.needed();
    delete profile.open;
    this.save();
  }

  /** The other player's signature under a game that already counts here. */
  countersign(contract: Contract, signature: string): void {
    const game = this.profile?.chains[contract.ladder]?.games.find((entry) => entry.contract.id === contract.id);
    if (!game || !this.account) return;
    const side = sideOf(game.contract, this.account.player);
    if (side === null || game.end[otherSide(side)] !== undefined) return;
    if (!resultSigned(game.contract, otherSide(side), game.result, signature)) return;
    game.end[otherSide(side)] = signature;
    this.save();
  }

  /** A game left open when the app last stopped was left by this player. */
  settleOpen(): PastGame | null {
    const open = this.profile?.open;
    if (!open || !this.account) return null;
    const side = sideOf(open.contract, this.account.player);
    const signed =
      contractSigned(open.contract, 'white', open.start.white) &&
      contractSigned(open.contract, 'black', open.start.black);
    if (side === null || !signed || !sameStanding(open.contract[side].standing, this.standing(open.contract.ladder))) {
      this.drop();
      return null;
    }
    return this.finish(otherSide(side), ABANDONED).game;
  }

  // ---------- other players ----------

  /** Whether a card can be trusted, as far as this app can tell; a good one is remembered. */
  judge(card: unknown): 'good' | 'invalid' | 'old' {
    if (!isCard(card) || !cardHolds(card)) return 'invalid';
    const known = this.seen.get(card.player)?.[card.ladder];
    if (known) {
      if (card.standing.games < known.games) return 'old';
      // As many games but not the same ones, or a history that leaves out the last one known.
      if (card.standing.games === known.games && card.standing.last !== known.last) return 'old';
      const since = card.standing.games - known.games;
      if (since > 0 && since < card.tail.length) {
        const next = card.tail[card.tail.length - since];
        const side = sideOf(next.contract, card.player);
        if (side === null || next.contract[side].standing.last !== known.last) return 'old';
      }
    }
    const before = this.seen.get(card.player);
    this.seen.delete(card.player);
    this.seen.set(card.player, { ...before, [card.ladder]: { games: card.standing.games, last: card.standing.last } });
    for (const player of this.seen.keys()) {
      if (this.seen.size <= MAX_SEEN) break;
      this.seen.delete(player);
    }
    return 'good';
  }

  /** Keeps a card for the leaderboard. */
  keepCard(card: Card): void {
    const cards = this.cards.get(card.ladder) ?? new Map<string, Card>();
    this.cards.set(card.ladder, cards);
    this.keepFinal(card);
    const known = cards.get(card.player);
    if (known && (known.at > card.at || known.standing.games > card.standing.games)) return;
    cards.delete(card.player);
    cards.set(card.player, card);
    for (const player of cards.keys()) {
      if (cards.size <= MAX_CARDS) break;
      cards.delete(player);
    }
  }

  /** How many games the player of `card` had when the last season ended, as far as it tells. */
  private told(card: Card | undefined): number {
    if (!card) return 0;
    return standingIn(card.player, card.tail, card.standing, seasonBefore(seasonOf(this.now())))?.standing.games ?? 0;
  }

  /** Keeps `card` when it tells more of the last season than the one kept for that. */
  private keepFinal(card: Card): void {
    const finals = this.finals.get(card.ladder) ?? new Map<string, Card>();
    this.finals.set(card.ladder, finals);
    // The newest card known so far may be the last to tell of it, once the season has changed.
    for (const entry of [this.cards.get(card.ladder)?.get(card.player), card]) {
      if (entry && this.told(entry) > this.told(finals.get(card.player))) finals.set(card.player, entry);
    }
    for (const player of finals.keys()) {
      if (finals.size <= MAX_CARDS) break;
      finals.delete(player);
    }
  }

  dropCard(ladder: string, player: string): void {
    this.cards.get(ladder)?.delete(player);
    this.finals.get(ladder)?.delete(player);
  }

  cardsOf(ladder: string): Card[] {
    return [...(this.cards.get(ladder)?.values() ?? [])];
  }

  /** The cards that tell of the last season: for each player the one that tells most. */
  finalsOf(ladder: string): Card[] {
    for (const card of this.cardsOf(ladder)) this.keepFinal(card);
    const finals = this.finals.get(ladder);
    for (const [player, card] of finals ?? []) if (this.told(card) === 0) finals?.delete(player);
    return [...(finals?.values() ?? [])];
  }

  savePlayers(): void {
    const all = (kept: Map<string, Map<string, Card>>): Card[] =>
      [...kept.values()].flatMap((cards) => [...cards.values()]);
    this.players.save({ v: 1, seen: Object.fromEntries(this.seen), cards: all(this.cards), finals: all(this.finals) });
  }

  /** A card of the player's own that knows more games than this computer: the account was brought
   * back from an old backup. Returns whether anything was learned. */
  adopt(card: Card): boolean {
    if (!this.account || card.player !== this.account.player || this.profile?.open) return false;
    if (
      !cardHolds(card) ||
      !this.takeChain(card.ladder, {
        standing: card.standing,
        games: card.tail,
        seasons: seasonsIn(card.player, card.tail),
      })
    )
      return false;
    this.save();
    return true;
  }

  get blocked(): PlayerRef[] {
    return (this.profile?.blocked ?? []).map((entry) => playerRef(entry.player, entry.name));
  }

  isBlocked(player: string): boolean {
    return this.profile?.blocked.some((entry) => entry.player === player) ?? false;
  }

  block(player: string, name: string, blocked: boolean): void {
    const profile = this.needed();
    profile.blocked = profile.blocked.filter((entry) => entry.player !== player);
    if (blocked && isBytes(player, KEY_BYTES)) {
      profile.blocked = [...profile.blocked, { player, name: cleanName(name) }].slice(-MAX_BLOCKED);
      profile.friends = profile.friends.filter((entry) => entry.player !== player);
    }
    this.save();
  }

  /** The friends of the player, by name (roadmap 46). */
  get friends(): PlayerRef[] {
    return (this.profile?.friends ?? [])
      .map((entry) => playerRef(entry.player, entry.name))
      .sort((a, b) => a.name.localeCompare(b.name) || (a.player < b.player ? -1 : 1));
  }

  isFriend(player: string): boolean {
    return this.profile?.friends.some((entry) => entry.player === player) ?? false;
  }

  /** Puts `player` on the list of friends under `name`, or takes them off it. */
  befriend(player: string, name: string, friend: boolean): void {
    const profile = this.needed();
    const others = profile.friends.filter((entry) => entry.player !== player);
    if (friend) {
      if (!isBytes(player, KEY_BYTES)) throw new Error('not a friend code');
      if (player === this.account?.player) throw new Error('that is your own code');
      if (others.length >= MAX_FRIENDS) throw new Error('the list of friends is full');
      profile.blocked = profile.blocked.filter((entry) => entry.player !== player);
      others.push({ player, name: cleanName(name) || tagOf(player) });
    }
    profile.friends = others;
    this.save();
  }

  // ---------- inside ----------

  private takeChain(ladder: string, chain: Chain): boolean {
    const profile = this.needed();
    if (chain.standing.games <= this.standing(ladder).games) return false;
    const known = profile.chains[ladder]?.games ?? [];
    const first = chain.games[0]?.contract.id;
    const overlap = known.findIndex((game) => game.contract.id === first);
    const games = overlap < 0 ? chain.games : [...known.slice(0, overlap), ...chain.games];
    const seasons = mergeSeasons(
      mergeSeasons(profile.chains[ladder]?.seasons ?? [], chain.seasons),
      seasonsIn((this.account as Account).player, games),
    );
    profile.chains[ladder] = { standing: chain.standing, games, seasons };
    return true;
  }

  private describeGame(game: LadderGame): PastGame {
    const { contract, result, reason } = game;
    const side = contract.white.player === this.account?.player ? 'white' : 'black';
    const other = contract[otherSide(side)];
    return {
      id: contract.id,
      at: contract.at,
      ladder: contract.ladder,
      tempo: contract.tempo,
      opponent: playerRef(other.player, other.name),
      opponentRating: other.standing.rating,
      side,
      result: result === 'draw' ? 'draw' : result === side ? 'win' : 'loss',
      reason,
      before: contract[side].standing.rating,
      after: standingAfter(contract, side, result).rating,
    };
  }

  private async settle(account: Account, profile: Profile): Promise<void> {
    this.secret = await this.box.seal(exportKey(account));
    this.account = account;
    this.profile = profile;
    this.locked = false;
    this.save();
  }

  private needed(): Profile {
    if (!this.account || !this.profile) throw new Error('there is no account');
    return this.profile;
  }

  private save(): void {
    if (!this.profile || !this.secret) return;
    this.accounts.save({ v: 1, secret: this.secret.text, sealed: this.secret.sealed, ...this.profile });
  }

  private readPlayers(saved: unknown): void {
    if (!isFields(saved)) return;
    for (const [player, ladders] of Object.entries(isFields(saved.seen) ? saved.seen : {})) {
      if (!isBytes(player, KEY_BYTES) || !isFields(ladders)) continue;
      const entries = Object.entries(ladders).filter(
        (entry): entry is [string, { games: number; last: string }] =>
          isFields(entry[1]) && Number.isInteger(entry[1].games) && (entry[1].last === '' || isHex(entry[1].last, 32)),
      );
      this.seen.set(player, Object.fromEntries(entries));
    }
    for (const card of Array.isArray(saved.finals) ? saved.finals : []) if (isCard(card)) this.keepFinal(card);
    for (const card of Array.isArray(saved.cards) ? saved.cards : []) if (isCard(card)) this.keepCard(card);
  }
}
