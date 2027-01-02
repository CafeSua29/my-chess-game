import { describe, expect, it } from 'vitest';

// The dictionary is put together from several files (`strings.ts`). A name in two of them is no error
// for TypeScript: the later one silently takes the place of the other.

const FILES = import.meta.glob('./*trings.ts', { query: '?raw', import: 'default', eager: true }) as Record<
  string,
  string
>;

describe('the strings', () => {
  it('have one meaning for every name', () => {
    const owners = new Map<string, string[]>();
    for (const [file, text] of Object.entries(FILES)) {
      const names = new Set(
        [...text.matchAll(/^ {2}([a-z]\w*):/gm)]
          .map((match) => match[1])
          .filter((name) => name !== 'vi' && name !== 'en'),
      );
      expect(names.size, file).toBeGreaterThan(40);
      for (const name of names) owners.set(name, [...(owners.get(name) ?? []), file]);
    }
    expect(Object.keys(FILES).length).toBeGreaterThanOrEqual(6);
    const shared = [...owners]
      .filter(([, files]) => files.length > 1)
      .map(([name, files]) => `${name}: ${files.join(', ')}`);
    expect(shared).toEqual([]);
  });
});
