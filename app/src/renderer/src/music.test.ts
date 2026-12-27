import { describe, expect, it } from 'vitest';
import { BAR, notesOf, playMusic, TUNES } from './music';

describe('the music', () => {
  it('stays in the scale and in its bar, for as long as one listens', () => {
    for (const tune of TUNES) {
      for (let index = 0; index < 400; index += 1) {
        for (const note of notesOf(tune, index)) {
          expect([2, 4, 7, 9, 11]).toContain(note.pitch % 12);
          expect(note.at).toBeGreaterThanOrEqual(0);
          expect(note.at).toBeLessThan(BAR);
          expect(note.loud).toBeGreaterThan(0);
          expect(note.loud).toBeLessThanOrEqual(1);
        }
      }
    }
  });

  it('is the same every time, and not one bar over and over', () => {
    const bars = Array.from({ length: 40 }, (_, index) => JSON.stringify(notesOf('strings', index)));
    expect(Array.from({ length: 40 }, (_, index) => JSON.stringify(notesOf('strings', index)))).toEqual(bars);
    expect(new Set(bars).size).toBeGreaterThan(8);
    expect(notesOf('none', 3)).toEqual([]);
  });

  it('is silent, without an error, on a computer without sound', () => {
    expect(() => {
      playMusic('strings', 40);
      playMusic('strings', 80);
      playMusic('none', 0);
    }).not.toThrow();
  });
});
