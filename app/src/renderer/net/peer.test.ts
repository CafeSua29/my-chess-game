import { describe, expect, it } from 'vitest';
import { FrameJoiner, toFrames } from './peer';

describe('frames', () => {
  it('sends a short line whole', () => {
    expect(toFrames('{"id":1}')).toEqual(['M{"id":1}']);
  });

  it('cuts a long line and puts it back together', () => {
    const line = 'x'.repeat(25) + 'y'.repeat(10);
    const frames = toFrames(line, 10);
    expect(frames).toHaveLength(4);
    expect(frames.slice(0, 3).every((frame) => frame.startsWith('C'))).toBe(true);
    expect(frames[3].startsWith('E')).toBe(true);
    const joiner = new FrameJoiner();
    const out = frames.map((frame) => joiner.push(frame));
    expect(out).toEqual([null, null, null, line]);
  });

  it('ignores pings and drops a line that grows without end', () => {
    const joiner = new FrameJoiner(20);
    expect(joiner.push('P')).toBeNull();
    expect(joiner.push('C0123456789')).toBeNull();
    expect(() => joiner.push('C0123456789ab')).toThrow('line too long');
    // After the error it starts over.
    expect(joiner.push('Mok')).toBe('ok');
  });
});
