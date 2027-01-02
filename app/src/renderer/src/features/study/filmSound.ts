// The sound of a film of a game (roadmap 49): the sounds of its moves, each when its position is shown,
// encoded for the MP4 file.
import type { SoundKind } from '../../shared/lib/logic';
import type { SoundTrack } from './mp4';
import { recordSounds } from '../../shared/lib/sound';

const RATE = 48_000;
/** What the sound may be encoded as: AAC plays everywhere, but not every computer can make it. */
const CODECS = [
  ['aac', 'mp4a.40.2'],
  ['opus', 'opus'],
] as const;

/** The sounds of `events`, each `at` so many seconds, in a film of `seconds`; null where this computer
 * cannot make them, and then the film is silent. */
export async function filmSound(
  events: readonly { kind: SoundKind; at: number }[],
  seconds: number,
): Promise<SoundTrack | null> {
  if (typeof AudioEncoder === 'undefined' || events.length === 0) return null;
  try {
    for (const [codec, name] of CODECS) {
      const config: AudioEncoderConfig = { codec: name, sampleRate: RATE, numberOfChannels: 1, bitrate: 64_000 };
      const { supported } = await AudioEncoder.isConfigSupported(config).catch(() => ({ supported: false }));
      const track = supported ? await encode(codec, config, await recordSounds(events, seconds, RATE)) : null;
      if (track) return within(track, seconds);
    }
  } catch (problem) {
    console.error(problem);
  }
  return null;
}

async function encode(
  codec: SoundTrack['codec'],
  config: AudioEncoderConfig,
  sound: AudioBuffer,
): Promise<SoundTrack | null> {
  const chunks: { data: Uint8Array; duration: number }[] = [];
  let description: Uint8Array | null = null;
  let failure: Error | null = null;
  const encoder = new AudioEncoder({
    output: (chunk, metadata) => {
      const data = new Uint8Array(chunk.byteLength);
      chunk.copyTo(data);
      const said = metadata?.decoderConfig?.description;
      if (said)
        description = new Uint8Array(
          ArrayBuffer.isView(said)
            ? said.buffer.slice(said.byteOffset, said.byteOffset + said.byteLength)
            : said.slice(0),
        );
      chunks.push({ data, duration: Math.round(((chunk.duration ?? 0) * RATE) / 1_000_000) });
    },
    error: (error) => {
      failure = error;
    },
  });
  encoder.configure(config);
  const samples = sound.getChannelData(0);
  for (let at = 0; at < samples.length; at += RATE) {
    const part = samples.slice(at, at + RATE);
    const data = new AudioData({
      format: 'f32-planar',
      sampleRate: RATE,
      numberOfFrames: part.length,
      numberOfChannels: 1,
      timestamp: Math.round((at / RATE) * 1_000_000),
      data: part,
    });
    encoder.encode(data);
    data.close();
  }
  await encoder.flush();
  encoder.close();
  if (failure) throw failure;
  return description && chunks.length > 0 ? { codec, rate: RATE, channels: 1, description, chunks } : null;
}

/** The track without what an encoder adds behind the end of the film. */
function within(track: SoundTrack, seconds: number): SoundTrack {
  let left = seconds * track.rate;
  return { ...track, chunks: track.chunks.filter(({ duration }) => (left -= duration) >= 0) };
}
