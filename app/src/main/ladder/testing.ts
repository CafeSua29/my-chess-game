// Helpers of the tests: accounts kept in memory and rated games played on paper.
import crypto from 'node:crypto';
import type { Contract, LadderResult, SideName } from '../../shared/ladder';
import { Book, type SecretBox, type Store } from './book';
import { type Account } from './keys';
import { signContract, signResult } from './proof';

export function memoryStore(value?: unknown): Store & { value: unknown } {
  const store = {
    value,
    load: () => (store.value === undefined ? undefined : (JSON.parse(JSON.stringify(store.value)) as unknown)),
    save: (next: unknown) => {
      store.value = next === null ? undefined : (JSON.parse(JSON.stringify(next)) as unknown);
    },
  };
  return store;
}

/** Stands in for the safe of one computer. */
export function box(computer = 'A'): SecretBox {
  return {
    seal: async (text) => ({ text: `${computer}|${text}`, sealed: true }),
    open: async (text) => {
      if (!text.startsWith(`${computer}|`)) throw new Error('sealed by another computer');
      return text.slice(computer.length + 1);
    },
  };
}

export interface Person {
  book: Book;
  accounts: ReturnType<typeof memoryStore>;
  players: ReturnType<typeof memoryStore>;
}

export async function person(name: string, now: () => number = Date.now): Promise<Person> {
  const accounts = memoryStore();
  const players = memoryStore();
  const book = new Book(accounts, players, box(), now);
  await book.load();
  await book.create(name);
  return { book, accounts, players };
}

let clock = 1_700_000_000_000;

/** The next games on paper are played after `at`. */
export function playFrom(at: number): void {
  clock = at;
}

export function contractOf(white: Book, black: Book, ladder = 'standard'): Contract {
  const side = (book: Book): Contract['white'] => ({
    player: book.me!.player,
    name: book.name,
    standing: book.standing(ladder),
  });
  clock += 60_000;
  return {
    v: 1,
    id: crypto.randomBytes(16).toString('hex'),
    ladder,
    tempo: '10+5',
    white: side(white),
    black: side(black),
    at: clock,
  };
}

export const startOf = (contract: Contract, white: Account, black: Account) => ({
  white: signContract(white, contract),
  black: signContract(black, contract),
});

/** A whole game between two books, signed by both. */
export function play(white: Book, black: Book, result: LadderResult, ladder = 'standard'): Contract {
  const contract = contractOf(white, black, ladder);
  const start = startOf(contract, white.me!, black.me!);
  const books: Record<SideName, Book> = { white, black };
  for (const side of ['white', 'black'] as const) {
    const other = side === 'white' ? 'black' : 'white';
    books[side].begin({ contract, start });
    books[side].finish(result, 'checkmate', signResult(books[other].me!, contract, result));
  }
  return contract;
}
