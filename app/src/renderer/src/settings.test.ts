import { afterEach, describe, expect, it, vi } from 'vitest';
import { DEFAULT_SETTINGS, loadSettings } from './settings';

describe('loadSettings', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('keeps the volume a whole number from 0 to 100', () => {
    const stored = (volume: unknown): void => {
      vi.stubGlobal('localStorage', { getItem: () => JSON.stringify({ volume }), setItem: () => undefined });
    };
    stored(250);
    expect(loadSettings().volume).toBe(100);
    stored(-3);
    expect(loadSettings().volume).toBe(0);
    stored(42.4);
    expect(loadSettings().volume).toBe(42);
    stored('loud');
    expect(loadSettings().volume).toBe(DEFAULT_SETTINGS.volume);
  });

  it('keeps the look of the pieces and the music to what there is', () => {
    const stored = (saved: object): void => {
      vi.stubGlobal('localStorage', { getItem: () => JSON.stringify(saved), setItem: () => undefined });
    };
    stored({ music: 'rock', musicVolume: 900, blindLevel: 'half', letterWeight: 'fat', hintColour: 'pink', pieceSize: 5 });
    const { music, musicVolume, blindLevel, letterWeight, hintColour, pieceSize } = loadSettings();
    expect({ music, musicVolume, blindLevel, letterWeight, hintColour, pieceSize }).toEqual({
      music: 'none',
      musicVolume: 100,
      blindLevel: 'all',
      letterWeight: 'normal',
      hintColour: 'purple',
      pieceSize: 70,
    });
    const chosen = { music: 'chords', musicVolume: 15, blindfold: true, blindLevel: 'sides', letterWeight: 'heavy', hintColour: 'blue', pieceSize: 110 };
    stored(chosen);
    expect(loadSettings()).toMatchObject(chosen);
    // Blindfold chess as it was saved before there were levels: nothing is drawn.
    stored({ blindfold: true });
    expect(loadSettings()).toMatchObject({ blindfold: true, blindLevel: 'all' });
  });

  it('puts back the default for a choice there is not', () => {
    const stored = (saved: object): void => {
      vi.stubGlobal('localStorage', { getItem: () => JSON.stringify(saved), setItem: () => undefined });
    };
    stored({ pieceSet: 'marble', timeOdds: '9:9', handicapBy: 'nobody', watchSpeed: 'light', typeMoves: 'yes' });
    const { pieceSet, timeOdds, handicapBy, watchSpeed, typeMoves } = loadSettings();
    expect({ pieceSet, timeOdds, handicapBy, watchSpeed, typeMoves }).toEqual({
      pieceSet: DEFAULT_SETTINGS.pieceSet,
      timeOdds: DEFAULT_SETTINGS.timeOdds,
      handicapBy: 'them',
      watchSpeed: 'normal',
      typeMoves: false,
    });
    stored({ pieceSet: 'letters', confirmMoves: true, watchSpeed: 'fast' });
    expect(loadSettings()).toMatchObject({ pieceSet: 'letters', confirmMoves: true, watchSpeed: 'fast' });
  });
});
