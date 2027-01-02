// Quiet music behind the game (roadmap 49), made with the Web Audio API like the sounds: no files to
// ship or license. A tune is an endless row of bars; what is in a bar follows from its number alone.
import { audio, output } from './sound';

export const TUNES = ['none', 'strings', 'chords'] as const;
export type Tune = (typeof TUNES)[number];

export interface Note {
  /** Seconds from the start of the bar, and how long it rings. */
  at: number;
  length: number;
  /** As in MIDI: 69 is the A of 440 Hz. */
  pitch: number;
  /** 0 to 1. */
  loud: number;
}

/** How long a bar takes, in seconds. */
export const BAR = 6;
/** The five notes of the scale (D E G A B), in half tones over the D. */
const SCALE = [0, 2, 5, 7, 9] as const;
const LOW_D = 50;

/** Walks through the scale, as steps over the D in the middle, with the beats (of eight) they fall on. */
const PHRASES: readonly (readonly (readonly [beat: number, step: number])[])[] = [
  [
    [0, 5],
    [2, 7],
    [3, 6],
    [5, 5],
  ],
  [
    [0, 7],
    [1, 8],
    [3, 7],
    [6, 5],
  ],
  [
    [0, 3],
    [3, 5],
    [4, 6],
  ],
  [
    [1, 9],
    [2, 8],
    [4, 7],
    [5, 5],
    [6, 6],
  ],
  [
    [0, 6],
    [4, 4],
  ],
  [
    [0, 5],
    [1, 6],
    [2, 7],
    [5, 9],
  ],
  [
    [2, 4],
    [4, 5],
    [6, 3],
  ],
  [
    [0, 8],
    [3, 6],
    [5, 7],
  ],
];

/** The chords, as steps of the scale. */
const CHORDS: readonly (readonly number[])[] = [
  [0, 3, 5, 7],
  [2, 5, 6, 8],
  [3, 5, 7, 9],
  [1, 4, 6, 8],
];

/** The pitch of a step of the scale, counted from the D below the middle of the piano. */
function pitchOf(step: number): number {
  const place = ((step % SCALE.length) + SCALE.length) % SCALE.length;
  return LOW_D + 12 * Math.floor(step / SCALE.length) + SCALE[place];
}

/** A number that looks picked at random, the same for the same `index` (after mulberry32). */
function pick(index: number, count: number): number {
  let value = Math.imul(index + 0x6d2b79f5, 0x9e3779b1);
  value = Math.imul(value ^ (value >>> 15), value | 1);
  value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
  return ((value ^ (value >>> 14)) >>> 0) % count;
}

/** The notes of bar `index` of a tune. */
export function notesOf(tune: Tune, index: number): Note[] {
  const beat = BAR / 8;
  if (tune === 'strings') {
    const phrase = PHRASES[pick(index, PHRASES.length)];
    const base = [0, 3, 1, 3][index % 4];
    // Every fourth bar has only the low string, so that the music breathes.
    const melody = index % 4 === 3 ? [] : phrase;
    return [
      { at: 0, length: 5, pitch: pitchOf(base), loud: 0.5 },
      ...melody.map(([on, step]) => ({
        at: on * beat,
        length: 2.6,
        pitch: pitchOf(step),
        loud: on === 0 ? 0.6 : 0.45,
      })),
    ];
  }
  if (tune === 'chords') {
    const chord = CHORDS[index % CHORDS.length];
    return chord.map((step, voice) => ({
      at: voice * 0.09,
      length: BAR + 1.2,
      pitch: pitchOf(step),
      loud: voice === 0 ? 0.5 : 0.32,
    }));
  }
  return [];
}

let playing: { tune: Tune; volume: GainNode; next: number; at: number; timer: ReturnType<typeof setInterval> } | null =
  null;

function ring(ctx: AudioContext, into: AudioNode, tune: Tune, note: Note, start: number): void {
  const at = start + note.at;
  const frequency = 440 * 2 ** ((note.pitch - 69) / 12);
  const gain = ctx.createGain();
  gain.gain.setValueAtTime(0.0001, at);
  if (tune === 'strings') {
    // A plucked string: at once there, long in going.
    gain.gain.exponentialRampToValueAtTime(note.loud * 0.22, at + 0.012);
  } else {
    gain.gain.linearRampToValueAtTime(note.loud * 0.12, at + note.length * 0.35);
    gain.gain.setValueAtTime(note.loud * 0.12, at + note.length * 0.6);
  }
  gain.gain.exponentialRampToValueAtTime(0.0001, at + note.length);
  gain.connect(into);
  for (const [times, share] of tune === 'strings'
    ? [
        [1, 1],
        [2.001, 0.35],
        [3.003, 0.12],
      ]
    : [
        [1, 0.8],
        [1.004, 0.8],
      ]) {
    const voice = ctx.createOscillator();
    const part = ctx.createGain();
    voice.type = tune === 'strings' ? 'triangle' : 'sine';
    voice.frequency.value = frequency * times;
    part.gain.value = share;
    voice.connect(part).connect(gain);
    voice.start(at);
    voice.stop(at + note.length + 0.05);
  }
}

/** Puts the bars that begin in the next seconds on the clock of the sound card. */
function fill(ctx: AudioContext): void {
  if (!playing) return;
  // The computer slept, or the window did: go on from now, not with all that was missed.
  if (playing.at < ctx.currentTime) playing.at = ctx.currentTime + 0.1;
  while (playing.at < ctx.currentTime + 3) {
    for (const note of notesOf(playing.tune, playing.next)) ring(ctx, playing.volume, playing.tune, note, playing.at);
    playing.next += 1;
    playing.at += BAR;
  }
}

/** Plays `tune` from now on, `percent` loud; 'none' stops the music. The same tune just goes on. */
export function playMusic(tune: Tune, percent: number): void {
  const loud = (Math.min(100, Math.max(0, percent)) / 100) ** 2;
  try {
    if (playing?.tune === tune) {
      playing.volume.gain.setTargetAtTime(loud, playing.volume.context.currentTime, 0.05);
      return;
    }
    if (playing) {
      const { volume, timer } = playing;
      clearInterval(timer);
      volume.gain.setTargetAtTime(0, volume.context.currentTime, 0.15);
      setTimeout(() => volume.disconnect(), 1000);
      playing = null;
    }
    if (tune === 'none') return;
    const ctx = audio();
    if (!ctx) return;
    const volume = ctx.createGain();
    volume.gain.value = loud;
    volume.connect(output(ctx));
    playing = { tune, volume, next: 0, at: ctx.currentTime + 0.2, timer: setInterval(() => fill(ctx), 1000) };
    fill(ctx);
  } catch {
    // No audio device: the game goes on without music.
  }
}
