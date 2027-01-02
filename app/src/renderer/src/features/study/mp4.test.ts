import { describe, expect, it } from 'vitest';
import { type SoundTrack, type VideoTrack, mp4 } from './mp4';

interface Box {
  type: string;
  at: number;
  body: Uint8Array;
}

const number = (bytes: Uint8Array, at: number): number => new DataView(bytes.buffer, bytes.byteOffset).getUint32(at);

/** The boxes one after another in `bytes`; they fill it exactly. */
function boxes(bytes: Uint8Array): Box[] {
  const out: Box[] = [];
  let at = 0;
  while (at < bytes.length) {
    const size = number(bytes, at);
    expect(size).toBeGreaterThanOrEqual(8);
    out.push({
      type: String.fromCharCode(...bytes.subarray(at + 4, at + 8)),
      at,
      body: bytes.subarray(at + 8, at + size),
    });
    at += size;
  }
  expect(at).toBe(bytes.length);
  return out;
}

function inside(bytes: Uint8Array, ...path: string[]): Uint8Array {
  return path.reduce((body, type) => {
    const found = boxes(body).find((entry) => entry.type === type);
    expect(found, type).toBeDefined();
    return (found as Box).body;
  }, bytes);
}

const track: VideoTrack = {
  codec: 'avc',
  width: 640,
  height: 722,
  description: Uint8Array.of(1, 100, 0, 40, 255),
  samples: [
    { data: Uint8Array.of(1, 2, 3), duration: 1000, key: true },
    { data: Uint8Array.of(4, 5), duration: 1000, key: false },
    { data: Uint8Array.of(6, 7, 8, 9), duration: 3000, key: true },
  ],
};

describe('the MP4 file', () => {
  it('has its header first and the frames where the header says', () => {
    const file = mp4(track);
    expect(boxes(file).map((entry) => entry.type)).toEqual(['ftyp', 'moov', 'mdat']);
    const table = inside(file, 'moov', 'trak', 'mdia', 'minf', 'stbl');
    const offset = number(inside(table, 'stco'), 8);
    expect([...file.subarray(offset)]).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9]);
    const sizes = inside(table, 'stsz');
    expect([number(sizes, 8), number(sizes, 12), number(sizes, 16), number(sizes, 20)]).toEqual([3, 3, 2, 4]);
  });

  it('says how long each frame is shown and which stand alone', () => {
    const file = mp4(track);
    const table = inside(file, 'moov', 'trak', 'mdia', 'minf', 'stbl');
    const times = inside(table, 'stts');
    // Two runs: two frames of a second, one of three.
    expect([4, 8, 12, 16, 20].map((at) => number(times, at))).toEqual([2, 2, 1000, 1, 3000]);
    const keys = inside(table, 'stss');
    expect([4, 8, 12].map((at) => number(keys, at))).toEqual([2, 1, 3]);
    expect(number(inside(file, 'moov', 'mvhd'), 16)).toBe(5000);
  });

  it('describes the picture and its decoder', () => {
    const entry = (file: Uint8Array): Box =>
      boxes(inside(file, 'moov', 'trak', 'mdia', 'minf', 'stbl', 'stsd').subarray(8))[0];
    const avc = entry(mp4(track));
    expect(avc.type).toBe('avc1');
    expect(number(avc.body, 24)).toBe(640 * 0x10000 + 722);
    expect([...boxes(avc.body.subarray(78))[0].body]).toEqual([1, 100, 0, 40, 255]);
    const vp9 = entry(mp4({ ...track, codec: 'vp9', description: undefined }));
    expect(vp9.type).toBe('vp09');
    expect(boxes(vp9.body.subarray(78))[0]).toMatchObject({ type: 'vpcC' });
  });

  it('carries the sound behind the frames', () => {
    const sound: SoundTrack = {
      codec: 'aac',
      rate: 48_000,
      channels: 1,
      description: Uint8Array.of(17, 136),
      chunks: [
        { data: Uint8Array.of(20, 21), duration: 1024 },
        { data: Uint8Array.of(22, 23, 24), duration: 1024 },
      ],
    };
    const tracks = (file: Uint8Array): Uint8Array[] =>
      boxes(inside(file, 'moov'))
        .filter((entry) => entry.type === 'trak')
        .map((entry) => entry.body);
    const file = mp4(track, sound);
    const [picture, heard] = tracks(file);
    const offset = (of: Uint8Array): number => number(inside(of, 'mdia', 'minf', 'stbl', 'stco'), 8);
    expect([...file.subarray(offset(picture), offset(picture) + 9)]).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9]);
    expect([...file.subarray(offset(heard))]).toEqual([20, 21, 22, 23, 24]);
    // Its own unit of time, and the unit of the film in the header of the track.
    expect(number(inside(heard, 'mdia', 'mdhd'), 12)).toBe(48_000);
    expect(number(inside(heard, 'mdia', 'mdhd'), 16)).toBe(2048);
    expect(number(inside(heard, 'tkhd'), 20)).toBe(43);
    expect(boxes(inside(heard, 'mdia', 'minf')).map((entry) => entry.type)).toEqual(['smhd', 'dinf', 'stbl']);
    const entry = (of: Uint8Array): Box => boxes(inside(of, 'mdia', 'minf', 'stbl', 'stsd').subarray(8))[0];
    const aac = entry(heard);
    expect(aac.type).toBe('mp4a');
    // What the encoder says of itself is the innermost descriptor.
    const esds = [...boxes(aac.body.subarray(28))[0].body];
    expect(esds.join(' ')).toContain('5 128 128 128 2 17 136');
    const head = Uint8Array.from(
      [...'OpusHead'].map((ch) => ch.charCodeAt(0)).concat([1, 1, 56, 1, 128, 187, 0, 0, 0, 0, 0]),
    );
    const opus = entry(tracks(mp4(track, { ...sound, codec: 'opus', description: head }))[1]);
    expect(opus.type).toBe('Opus');
    // The samples to leave out at the start: 56 + 256.
    expect([...boxes(opus.body.subarray(28))[0].body]).toEqual([0, 1, 1, 56, 0, 0, 187, 128, 0, 0, 0]);
    // Without a sound there is one track.
    expect(tracks(mp4(track, { ...sound, chunks: [] }))).toHaveLength(1);
  });

  it('is no file without a frame', () => {
    expect(() => mp4({ ...track, samples: [] })).toThrow();
  });
});
