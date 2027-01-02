// The sounds of the game, made with the Web Audio API: no sound files to ship or license.
// Every sound is a few short tones and a burst of filtered noise (the knock of a wooden piece).
import type { SoundKind } from './logic';

let context: AudioContext | null = null;
let noise: AudioBuffer | null = null;
/** Every sound goes through it, at the volume of the settings. */
let master: GainNode | null = null;
let level = 1;

/** The loudness of every sound, from 0 (silent) to 100 (as the sounds are made). */
export function setVolume(percent: number): void {
  level = Math.min(100, Math.max(0, percent)) / 100;
  if (master && context) master.gain.setValueAtTime(level, context.currentTime);
}

/** Where every sound goes: through the volume of the settings. */
export function output(ctx: BaseAudioContext): AudioNode {
  // A recording has no volume of its own.
  if (ctx !== context) return ctx.destination;
  if (!master || master.context !== ctx) {
    master = ctx.createGain();
    master.gain.value = level;
    master.connect(ctx.destination);
  }
  return master;
}

/** The audio context, made on the first sound (after a click, so the browser lets it play). */
export function audio(): AudioContext | null {
  if (typeof AudioContext === 'undefined') return null;
  if (!context) context = new AudioContext();
  if (context.state === 'suspended') void context.resume();
  return context;
}

function noiseBuffer(ctx: BaseAudioContext): AudioBuffer {
  if (!noise || noise.sampleRate !== ctx.sampleRate) {
    noise = ctx.createBuffer(1, Math.floor(ctx.sampleRate * 0.25), ctx.sampleRate);
    const data = noise.getChannelData(0);
    for (let index = 0; index < data.length; index += 1) data[index] = Math.random() * 2 - 1;
  }
  return noise;
}

/** A tone of `duration` seconds starting at `at`, fading out; it may glide to `endFrequency`. */
function tone(
  ctx: BaseAudioContext,
  at: number,
  frequency: number,
  duration: number,
  volume: number,
  type: OscillatorType = 'sine',
  endFrequency?: number,
): void {
  const oscillator = ctx.createOscillator();
  const gain = ctx.createGain();
  oscillator.type = type;
  oscillator.frequency.setValueAtTime(frequency, at);
  if (endFrequency) oscillator.frequency.exponentialRampToValueAtTime(endFrequency, at + duration);
  gain.gain.setValueAtTime(0.0001, at);
  gain.gain.exponentialRampToValueAtTime(volume, at + 0.008);
  gain.gain.exponentialRampToValueAtTime(0.0001, at + duration);
  oscillator.connect(gain).connect(output(ctx));
  oscillator.start(at);
  oscillator.stop(at + duration + 0.02);
}

/** The knock of a piece put down on the board: a short band of noise over a low thump. */
function knock(ctx: BaseAudioContext, at: number, pitch: number, volume: number): void {
  const source = ctx.createBufferSource();
  source.buffer = noiseBuffer(ctx);
  const filter = ctx.createBiquadFilter();
  filter.type = 'bandpass';
  filter.frequency.value = pitch * 6;
  filter.Q.value = 1.4;
  const gain = ctx.createGain();
  gain.gain.setValueAtTime(volume, at);
  gain.gain.exponentialRampToValueAtTime(0.0001, at + 0.07);
  source.connect(filter).connect(gain).connect(output(ctx));
  source.start(at);
  source.stop(at + 0.09);
  tone(ctx, at, pitch, 0.09, volume * 0.8, 'sine', pitch * 0.6);
}

/** Puts a sound of the game on `ctx`, to be heard at `now`. */
function schedule(ctx: BaseAudioContext, kind: SoundKind, now: number): void {
  switch (kind) {
    case 'move':
      knock(ctx, now, 220, 0.5);
      break;
    case 'capture':
      knock(ctx, now, 170, 0.7);
      knock(ctx, now + 0.045, 260, 0.45);
      break;
    case 'castle':
      knock(ctx, now, 220, 0.45);
      knock(ctx, now + 0.11, 200, 0.45);
      break;
    case 'check':
      knock(ctx, now, 220, 0.4);
      tone(ctx, now + 0.02, 880, 0.16, 0.12, 'triangle');
      tone(ctx, now + 0.13, 660, 0.2, 0.1, 'triangle');
      break;
    case 'end':
      tone(ctx, now, 523.25, 0.5, 0.1);
      tone(ctx, now + 0.09, 659.25, 0.5, 0.09);
      tone(ctx, now + 0.18, 783.99, 0.7, 0.09);
      break;
    case 'start':
      tone(ctx, now, 587.33, 0.18, 0.09, 'triangle');
      tone(ctx, now + 0.12, 880, 0.28, 0.09, 'triangle');
      break;
    case 'notify':
      tone(ctx, now, 987.77, 0.35, 0.09);
      tone(ctx, now + 0.15, 1318.5, 0.4, 0.06);
      break;
    case 'lowtime':
      tone(ctx, now, 1200, 0.05, 0.06, 'square');
      break;
    case 'summon':
      tone(ctx, now, 392, 0.3, 0.09, 'triangle', 784);
      knock(ctx, now + 0.24, 220, 0.45);
      break;
    case 'strike':
      tone(ctx, now, 1800, 0.14, 0.1, 'sawtooth', 160);
      knock(ctx, now + 0.1, 120, 0.8);
      break;
    case 'tile':
      knock(ctx, now, 110, 0.7);
      knock(ctx, now + 0.08, 90, 0.5);
      break;
    case 'transform':
      tone(ctx, now, 523.25, 0.16, 0.08, 'triangle');
      tone(ctx, now + 0.08, 783.99, 0.16, 0.08, 'triangle');
      tone(ctx, now + 0.16, 1046.5, 0.3, 0.08, 'triangle');
      break;
    case 'charm':
      tone(ctx, now, 880, 0.45, 0.08, 'sine', 660);
      tone(ctx, now + 0.06, 1108.73, 0.45, 0.05, 'sine', 830.61);
      break;
    case 'haste':
      tone(ctx, now, 330, 0.28, 0.08, 'sawtooth', 1320);
      tone(ctx, now + 0.12, 660, 0.3, 0.06, 'triangle', 1760);
      break;
    case 'blast':
      knock(ctx, now, 70, 1);
      tone(ctx, now, 180, 0.5, 0.12, 'sawtooth', 40);
      knock(ctx, now + 0.12, 50, 0.7);
      break;
    case 'relic':
      tone(ctx, now, 783.99, 0.22, 0.08);
      tone(ctx, now + 0.1, 1174.66, 0.22, 0.07);
      tone(ctx, now + 0.2, 1567.98, 0.5, 0.06);
      break;
    case 'purchase':
      tone(ctx, now, 2093, 0.07, 0.07, 'square');
      tone(ctx, now + 0.07, 2637, 0.18, 0.06, 'square');
      break;
    case 'victory':
      tone(ctx, now, 523.25, 0.22, 0.1, 'triangle');
      tone(ctx, now + 0.14, 659.25, 0.22, 0.1, 'triangle');
      tone(ctx, now + 0.28, 783.99, 0.22, 0.1, 'triangle');
      tone(ctx, now + 0.42, 1046.5, 0.8, 0.1, 'triangle');
      break;
    case 'defeat':
      tone(ctx, now, 392, 0.4, 0.1, 'triangle');
      tone(ctx, now + 0.25, 311.13, 0.4, 0.1, 'triangle');
      tone(ctx, now + 0.5, 233.08, 0.9, 0.1, 'triangle', 196);
      break;
  }
}

/** Plays a sound of the game. A machine without sound plays nothing, without an error. */
export function playSound(kind: SoundKind): void {
  if (level === 0) return;
  try {
    const ctx = audio();
    if (ctx) schedule(ctx, kind, ctx.currentTime + 0.01);
  } catch {
    // No audio device, or the context could not start: the game goes on in silence.
  }
}

/** The sounds of `events`, each `at` so many seconds, as one recording in one channel: for a film, so at
 * full volume whatever the settings say. */
export async function recordSounds(
  events: readonly { kind: SoundKind; at: number }[],
  seconds: number,
  rate: number,
): Promise<AudioBuffer> {
  const ctx = new OfflineAudioContext(1, Math.ceil(seconds * rate), rate);
  for (const { kind, at } of events) schedule(ctx, kind, at);
  return ctx.startRendering();
}
