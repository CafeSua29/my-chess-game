import { describe, expect, it } from 'vitest';
import { ROOM_CODE_ALPHABET, formatRoomCode, normalizeRoomCode, roomCodeFromBytes } from './room-code';

describe('room codes', () => {
  it('has 32 characters that cannot be mistaken for each other', () => {
    expect(ROOM_CODE_ALPHABET).toHaveLength(32);
    for (const confusing of ['0', '1', 'O', 'I']) expect(ROOM_CODE_ALPHABET).not.toContain(confusing);
  });

  it('turns six random bytes into six characters of the alphabet', () => {
    expect(roomCodeFromBytes([0, 1, 31, 32, 255, 64])).toBe('23Z2Z2');
    expect(() => roomCodeFromBytes([1, 2, 3])).toThrow();
  });

  it('reads what a player types', () => {
    expect(normalizeRoomCode('k7p-2qx')).toBe('K7P2QX');
    expect(normalizeRoomCode('  K7P 2QX ')).toBe('K7P2QX');
    expect(normalizeRoomCode('K7P2Q')).toBeNull();
    expect(normalizeRoomCode('K7P2QXY')).toBeNull();
    expect(normalizeRoomCode('K7P2Q0')).toBeNull();
  });

  it('shows the code in two groups of three', () => {
    expect(formatRoomCode('K7P2QX')).toBe('K7P-2QX');
  });
});
