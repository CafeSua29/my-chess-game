import { describe, expect, it } from 'vitest';
import { CHESS_GLYPHS } from './glyphs';
import { ICON_KEYS } from './PieceArt';
import { STANDARD_KINDS } from './pieces';

declare global {
  interface ImportMeta {
    glob(pattern: string, options: { query: '?raw'; import: 'default'; eager: true }): Record<string, string>;
  }
}

/** Every piece file of the catalog, as text. */
const PIECE_FILES = import.meta.glob('../../../../../../data/pieces/*.toml', {
  query: '?raw',
  import: 'default',
  eager: true,
});

describe('piece art library', () => {
  it('reads the piece files of the catalog', () => {
    expect(Object.keys(PIECE_FILES).length).toBeGreaterThan(200);
  });

  it('draws the six pieces of chess', () => {
    expect(Object.keys(CHESS_GLYPHS).sort()).toEqual([...STANDARD_KINDS].sort());
  });

  it('draws every head a piece file names', () => {
    const missing: string[] = [];
    for (const [path, text] of Object.entries(PIECE_FILES)) {
      const icon = /^icon\s*=\s*"([^"]*)"/m.exec(text)?.[1];
      if (icon && !ICON_KEYS.includes(icon)) missing.push(`${path}: ${icon}`);
    }
    expect(missing).toEqual([]);
  });

  it('has no head that no piece uses', () => {
    const used = new Set(Object.values(PIECE_FILES).map((text) => /^icon\s*=\s*"([^"]*)"/m.exec(text)?.[1]));
    // The fallbacks of `guessIcon` are drawn even when no file names them.
    const fallbacks = [
      'crown',
      'wall',
      'blink',
      'checker',
      'cannon',
      'star',
      'mitre',
      'tower',
      'horse',
      'helmet',
      'gem',
    ];
    expect(ICON_KEYS.filter((key) => !used.has(key) && !fallbacks.includes(key))).toEqual([]);
  });
});
