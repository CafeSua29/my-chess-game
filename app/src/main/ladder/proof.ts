// What a rating rests on: signed games, each starting from where the one before it ended. Used for
// the player's own games and for what strangers show of theirs.
import {
  type Card,
  type Contract,
  type LadderGame,
  type LadderResult,
  NEW_STANDING,
  type SideName,
  type Standing,
  canonical,
  otherSide,
  rated,
  scoreFor,
  seasonOf,
  sideOf,
} from '../../shared/ladder';
import { type Account, hash, sign, verify } from './keys';

/** What is signed under the result of a game. The reason is left out: the one who stays may not know
 * why the other left. */
const resultOf = (contract: Contract, result: LadderResult): unknown => ({ contract: hash(contract), result });

export const signContract = (account: Account, contract: Contract): string => sign(account, 'contract', contract);
export const signResult = (account: Account, contract: Contract, result: LadderResult): string =>
  sign(account, 'result', resultOf(contract, result));

/** Agrees that the game of the contract does not count. */
export const signOff = (account: Account, contract: Contract): string =>
  sign(account, 'off', { contract: hash(contract) });

export const contractSigned = (contract: Contract, side: SideName, signature: string): boolean =>
  verify(contract[side].player, 'contract', contract, signature);
export const resultSigned = (contract: Contract, side: SideName, result: LadderResult, signature: string): boolean =>
  verify(contract[side].player, 'result', resultOf(contract, result), signature);

export const offSigned = (contract: Contract, side: SideName, signature: string): boolean =>
  verify(contract[side].player, 'off', { contract: hash(contract) }, signature);

/** Where `side` of the contract stands after the game ended with `result`. */
export function standingAfter(contract: Contract, side: SideName, result: LadderResult): Standing {
  const own = contract[side].standing;
  return {
    ...rated(own, contract[otherSide(side)].standing, scoreFor(side, result)),
    games: own.games + 1,
    last: hash(resultOf(contract, result)),
  };
}

export const sameStanding = (a: Standing, b: Standing): boolean => canonical(a) === canonical(b);

/** Whether the game counts for `side`: both signed the contract, `side` signed the result, and the
 * other either signed it too or left. */
export function holds(game: LadderGame, side: SideName): boolean {
  const { contract, result, start, end } = game;
  if (!contractSigned(contract, 'white', start.white) || !contractSigned(contract, 'black', start.black)) return false;
  const [mine, theirs] = [end[side], end[otherSide(side)]];
  if (mine === undefined || !resultSigned(contract, side, result, mine)) return false;
  return theirs === undefined || resultSigned(contract, otherSide(side), result, theirs);
}

/** Where `player` stands after `games`, the oldest first; null when they do not hold together. */
export function standingFrom(player: string, ladder: string, games: readonly LadderGame[]): Standing | null {
  let standing: Standing | null = null;
  for (const game of games) {
    const side = sideOf(game.contract, player);
    if (side === null || game.contract.ladder !== ladder || !holds(game, side)) return null;
    if (standing !== null && !sameStanding(standing, game.contract[side].standing)) return null;
    standing = standingAfter(game.contract, side, game.result);
  }
  return standing;
}

/** Where the player of `games` (the oldest first, each going on from the one before) stood after the
 * last of them that belongs to `season`, and which those are. `now`: where they stand after all of
 * them. Null when none belongs to it. */
export function standingIn(
  player: string,
  games: readonly LadderGame[],
  now: Standing,
  season: string,
): { standing: Standing; games: LadderGame[] } | null {
  const last = games.findLastIndex((game) => seasonOf(game.contract.at) === season);
  if (last < 0) return null;
  const next = games[last + 1]?.contract;
  const side = next ? sideOf(next, player) : null;
  return {
    standing: next && side ? next[side].standing : now,
    games: games.filter((game) => seasonOf(game.contract.at) === season),
  };
}

export function signCard(account: Account, card: Omit<Card, 'sig'>): Card {
  return { ...card, sig: sign(account, 'card', card) };
}

/** Whether the owner signed the card and its games lead to the standing it claims. */
export function cardHolds(card: Card): boolean {
  const { sig, ...signed } = card;
  if (!verify(card.player, 'card', signed, sig)) return false;
  if (card.standing.games === 0) return card.tail.length === 0 && sameStanding(card.standing, NEW_STANDING);
  const proven = standingFrom(card.player, card.ladder, card.tail);
  if (proven === null || !sameStanding(proven, card.standing)) return false;
  // Every game there is: then the first one starts from nothing.
  if (card.tail.length < card.standing.games) return true;
  const side = sideOf(card.tail[0].contract, card.player);
  return side !== null && sameStanding(card.tail[0].contract[side].standing, NEW_STANDING);
}
