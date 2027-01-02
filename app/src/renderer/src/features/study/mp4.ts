// A small MP4 file with a track of video and maybe one of sound (roadmaps 47 and 49): the frames come
// encoded, this only puts them into the boxes of ISO/IEC 14496-12. Written by hand rather than with a
// package: there are two short tracks at most.

export interface VideoSample {
  data: Uint8Array;
  /** How long it is shown, in milliseconds. */
  duration: number;
  /** It can be shown without the ones before it. */
  key: boolean;
}

export interface VideoTrack {
  codec: 'avc' | 'vp9';
  width: number;
  height: number;
  /** For `avc` the decoder configuration of the encoder (`avcC`). */
  description?: Uint8Array;
  samples: readonly VideoSample[];
}

/** The sound, encoded in pieces of the same length but for the last one. */
export interface SoundTrack {
  codec: 'aac' | 'opus';
  /** Samples in a second, of one channel. */
  rate: number;
  channels: number;
  /** What the encoder says of itself: an `AudioSpecificConfig` for `aac`, an `OpusHead` for `opus`. */
  description: Uint8Array;
  /** `duration` in samples of one channel. */
  chunks: readonly { data: Uint8Array; duration: number }[];
}

/** Units of time in a second. */
const TIMESCALE = 1000;

const u8 = (...values: number[]): Uint8Array => Uint8Array.from(values);
const u16 = (...values: number[]): Uint8Array =>
  Uint8Array.from(values.flatMap((value) => [(value >>> 8) & 255, value & 255]));
const u32 = (...values: number[]): Uint8Array =>
  Uint8Array.from(
    values.flatMap((value) => [(value >>> 24) & 255, (value >>> 16) & 255, (value >>> 8) & 255, value & 255]),
  );
const letters = (text: string): Uint8Array => Uint8Array.from(text, (letter) => letter.charCodeAt(0));

function join(parts: readonly Uint8Array[]): Uint8Array<ArrayBuffer> {
  const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
}

function box(type: string, ...parts: Uint8Array[]): Uint8Array {
  const body = join(parts);
  return join([u32(body.length + 8), letters(type), body]);
}

/** A box that starts with a version and flags. */
const full = (type: string, flags: number, ...parts: Uint8Array[]): Uint8Array => box(type, u32(flags), ...parts);

/** No rotation and no scaling. */
const MATRIX = u32(0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x40000000);

/** Runs of samples of the same length. */
function timeToSample(samples: readonly { duration: number }[]): Uint8Array {
  const runs: [number, number][] = [];
  for (const { duration } of samples) {
    const last = runs[runs.length - 1];
    if (last && last[1] === duration) last[0] += 1;
    else runs.push([1, duration]);
  }
  return full('stts', 0, u32(runs.length), u32(...runs.flat()));
}

function sampleEntry(track: VideoTrack): Uint8Array {
  const config =
    track.codec === 'avc'
      ? box('avcC', track.description ?? new Uint8Array())
      : // Profile 0, level 4.0, 8 bits, 4:2:0, the colours of HD video.
        full('vpcC', 0x01000000, u8(0, 40, 0x82, 1, 1, 1), u16(0));
  return box(
    track.codec === 'avc' ? 'avc1' : 'vp09',
    u8(0, 0, 0, 0, 0, 0),
    u16(1),
    u32(0, 0, 0, 0),
    u16(track.width, track.height),
    // 72 dots an inch, one frame a sample, no name, 24 bits.
    u32(0x480000, 0x480000, 0),
    u16(1),
    new Uint8Array(32),
    u16(0x18, 0xffff),
    config,
  );
}

/** A descriptor of ISO/IEC 14496-1: a tag, a length in four bytes, and what is in it. */
function descriptor(tag: number, ...parts: Uint8Array[]): Uint8Array {
  const body = join(parts);
  const length = body.length;
  return join([
    u8(
      tag,
      0x80 | ((length >>> 21) & 127),
      0x80 | ((length >>> 14) & 127),
      0x80 | ((length >>> 7) & 127),
      length & 127,
    ),
    body,
  ]);
}

function soundEntry(sound: SoundTrack): Uint8Array {
  const { codec, description: said, channels, rate } = sound;
  const config =
    codec === 'aac'
      ? full(
          'esds',
          0,
          descriptor(
            3,
            u16(1),
            u8(0),
            // MPEG-4 audio, an audio stream; no buffer size or bit rate promised.
            descriptor(4, u8(0x40, 0x15, 0, 0, 0), u32(0, 0), descriptor(5, said)),
            descriptor(6, u8(2)),
          ),
        )
      : // `OpusHead` of the encoder has the same fields with the low byte first.
        box('dOps', u8(0, channels), u16(said[10] | (said[11] << 8)), u32(rate), u16(0), u8(0));
  return box(
    codec === 'aac' ? 'mp4a' : 'Opus',
    u8(0, 0, 0, 0, 0, 0),
    u16(1),
    u32(0, 0),
    u16(channels, 16, 0, 0),
    u32(rate * 0x10000),
    config,
  );
}

/** Where the samples of a track are and how long each one lasts: all of them in one chunk at `offset`. */
function sampleTable(
  entry: Uint8Array,
  samples: readonly { data: Uint8Array; duration: number }[],
  offset: number,
  keys?: Uint8Array,
): Uint8Array {
  return box(
    'stbl',
    full('stsd', 0, u32(1), entry),
    timeToSample(samples),
    ...(keys ? [keys] : []),
    full('stsc', 0, u32(1), u32(1, samples.length, 1)),
    full('stsz', 0, u32(0, samples.length), u32(...samples.map((sample) => sample.data.length))),
    full('stco', 0, u32(1), u32(offset)),
  );
}

/** A track with its own unit of time; `duration` is in that unit, `shown` in the unit of the film. */
function trakBox(
  id: number,
  track: {
    duration: number;
    shown: number;
    scale: number;
    handler: string;
    head: Uint8Array;
    table: Uint8Array;
    volume: number;
    size: [number, number];
  },
): Uint8Array {
  const media = box(
    'mdia',
    full('mdhd', 0, u32(0, 0, track.scale, track.duration), u16(0x55c4, 0)),
    full('hdlr', 0, u32(0), letters(track.handler), u32(0, 0, 0), letters('Fog Chess\0')),
    box('minf', track.head, box('dinf', full('dref', 0, u32(1), full('url ', 1))), track.table),
  );
  const [width, height] = track.size;
  return box(
    'trak',
    full(
      'tkhd',
      3,
      u32(0, 0, id, 0, track.shown),
      u32(0, 0),
      u16(0, 0, track.volume, 0),
      MATRIX,
      u32(width * 0x10000, height * 0x10000),
    ),
    media,
  );
}

const total = (samples: readonly { duration: number }[]): number =>
  samples.reduce((sum, sample) => sum + sample.duration, 0);
const size = (samples: readonly { data: Uint8Array }[]): number =>
  samples.reduce((sum, sample) => sum + sample.data.length, 0);

function header(track: VideoTrack, sound: SoundTrack | null, offset: number): Uint8Array {
  const { samples, width, height } = track;
  const duration = total(samples);
  const keys = samples.flatMap((sample, index) => (sample.key ? [index + 1] : []));
  const picture = trakBox(1, {
    duration,
    shown: duration,
    scale: TIMESCALE,
    handler: 'vide',
    head: full('vmhd', 1, u16(0, 0, 0, 0)),
    table: sampleTable(sampleEntry(track), samples, offset, full('stss', 0, u32(keys.length), u32(...keys))),
    volume: 0,
    size: [width, height],
  });
  const heard = (track: SoundTrack): Uint8Array =>
    trakBox(2, {
      duration: total(track.chunks),
      shown: Math.round((total(track.chunks) / track.rate) * TIMESCALE),
      scale: track.rate,
      handler: 'soun',
      head: full('smhd', 0, u16(0, 0)),
      // The sound comes after the frames.
      table: sampleTable(soundEntry(track), track.chunks, offset + size(samples)),
      volume: 0x100,
      size: [0, 0],
    });
  return box(
    'moov',
    full(
      'mvhd',
      0,
      u32(0, 0, TIMESCALE, duration),
      u32(0x10000),
      u16(0x100, 0),
      u32(0, 0),
      MATRIX,
      u32(0, 0, 0, 0, 0, 0),
      u32(sound ? 3 : 2),
    ),
    picture,
    ...(sound ? [heard(sound)] : []),
  );
}

/** The file. The header comes first, so that it plays while it is still being read. */
export function mp4(track: VideoTrack, sound: SoundTrack | null = null): Uint8Array<ArrayBuffer> {
  if (track.samples.length === 0) throw new Error('a video needs a frame');
  const heard = sound && sound.chunks.length > 0 ? sound : null;
  const start = box(
    'ftyp',
    letters('isom'),
    u32(0x200),
    letters('isomiso2mp41'),
    letters(track.codec === 'avc' ? 'avc1' : 'vp09'),
  );
  // Where the frames begin depends on how long the header is, not on what it says.
  const offset = start.length + header(track, heard, 0).length + 8;
  const body = [...track.samples, ...(heard?.chunks ?? [])];
  return join([
    start,
    header(track, heard, offset),
    u32(size(body) + 8),
    letters('mdat'),
    ...body.map((sample) => sample.data),
  ]);
}
