import { afterEach, describe, expect, it, vi } from 'vitest';
import { DEFAULT_SETTINGS, inWindowMode, loadSettings } from './settings';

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
    stored({
      music: 'rock',
      musicVolume: 900,
      blindLevel: 'half',
      letterWeight: 'fat',
      hintColour: 'pink',
      pieceSize: 5,
    });
    const { music, musicVolume, blindLevel, letterWeight, hintColour, pieceSize } = loadSettings();
    expect({ music, musicVolume, blindLevel, letterWeight, hintColour, pieceSize }).toEqual({
      music: 'none',
      musicVolume: 100,
      blindLevel: 'all',
      letterWeight: 'normal',
      hintColour: 'purple',
      pieceSize: 70,
    });
    const chosen = {
      music: 'chords',
      musicVolume: 15,
      blindfold: true,
      blindLevel: 'sides',
      letterWeight: 'heavy',
      hintColour: 'blue',
      pieceSize: 110,
    };
    stored(chosen);
    expect(loadSettings()).toMatchObject(chosen);
    // Blindfold chess as it was saved before there were levels: nothing is drawn.
    stored({ blindfold: true });
    expect(loadSettings()).toMatchObject({ blindfold: true, blindLevel: 'all' });
  });

  it('keeps the window to a mode and a zoom there are', () => {
    const stored = (saved: object): void => {
      vi.stubGlobal('localStorage', { getItem: () => JSON.stringify(saved), setItem: () => undefined });
    };
    stored({ windowMode: 'toString', coverMode: 'windowed', zoom: 5000, attention: 'yes' });
    expect(loadSettings()).toMatchObject({
      windowMode: 'windowed',
      coverMode: 'borderless',
      zoom: 100,
      attention: true,
      muteAway: false,
    });
    stored({ windowMode: 'borderless', coverMode: 'fullscreen', zoom: 125, attention: false, muteAway: true });
    expect(loadSettings()).toMatchObject({
      windowMode: 'borderless',
      coverMode: 'fullscreen',
      zoom: 125,
      attention: false,
      muteAway: true,
    });
    // F11 comes back to the mode that covered the screen last.
    expect(inWindowMode('fullscreen')).toEqual({ windowMode: 'fullscreen', coverMode: 'fullscreen' });
    expect(inWindowMode('windowed')).toEqual({ windowMode: 'windowed' });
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

  it('keeps what was saved before the pieces had a speed, and a speed there is', () => {
    const stored = (saved: object): void => {
      vi.stubGlobal('localStorage', { getItem: () => JSON.stringify(saved), setItem: () => undefined });
    };
    stored({ animation: false });
    expect(loadSettings()).toMatchObject({ animation: false, flightSpeed: 'normal', showLastMove: true });
    stored({ flightSpeed: 'warp', showLastMove: 'no', wheelMoves: 0 });
    expect(loadSettings()).toMatchObject({ flightSpeed: 'normal', showLastMove: true, wheelMoves: true });
    stored({ flightSpeed: 'slow', showLastMove: false, wheelMoves: false });
    expect(loadSettings()).toMatchObject({ flightSpeed: 'slow', showLastMove: false, wheelMoves: false });
  });
});
