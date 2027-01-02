import { describe, expect, it } from 'vitest';
import type { Move, PlayerView, VariantInfo } from '../../../../shared/protocol/index';
import { itemSound, itemUsed } from './itemUse';
import { USE } from './logic';

const info = {
  items: [
    { id: 'lightning', effect: { kind: 'strike', max_value: 500 } },
    { id: 'call_knight', effect: { kind: 'summon', piece: 'knight' } },
  ],
} as unknown as VariantInfo;

const use = (item: string, file: number, rank: number): Move =>
  ({ from: { file, rank }, to: { file, rank }, action: USE, promotion: item }) as Move;
const step: Move = { from: { file: 4, rank: 1 }, to: { file: 4, rank: 3 } } as Move;

const view = (ply: number, mine?: Move, theirs?: Move): PlayerView =>
  ({ perspective: 'White', ply, my_last_move: mine, opponent_last_move: theirs }) as PlayerView;

describe('an item used on the board (roadmap 57)', () => {
  it('flashes the square the player used it on', () => {
    expect(itemUsed(info, view(0), view(1, use('lightning', 3, 6)))).toEqual({
      square: { file: 3, rank: 6 },
      effect: 'strike',
      ply: 1,
    });
    expect(itemUsed(info, view(0), view(1, step))).toBeNull();
  });

  it("shows the use of the opponent the view tells of, before the player's own older one", () => {
    const mine = use('lightning', 3, 6);
    const before = view(1, mine);
    expect(itemUsed(info, before, view(2, mine, step))).toBeNull();
    expect(itemUsed(info, before, view(2, mine, use('call_knight', 5, 7)))).toMatchObject({
      square: { file: 5, rank: 7 },
      effect: 'summon',
    });
    // In the fog the move of the opponent is not in the view: nothing flashes.
    expect(itemUsed(info, before, view(2, mine))).toBeNull();
  });

  it('flashes nothing when the game went back, another person sat down, or the item is unknown', () => {
    const mine = use('lightning', 3, 6);
    expect(itemUsed(info, view(3), view(1, mine))).toBeNull();
    expect(itemUsed(info, view(0), { ...view(1, mine), perspective: 'Black' })).toBeNull();
    expect(itemUsed(info, view(0), view(1, use('unknown', 3, 6)))).toBeNull();
    expect(itemUsed({} as VariantInfo, view(0), view(1, mine))).toBeNull();
  });

  it('has a sound for every kind of item', () => {
    const kinds = ['summon', 'strike', 'tile', 'transform', 'charm', 'haste', 'blast'] as const;
    expect(new Set(kinds.map(itemSound)).size).toBe(kinds.length);
    // A hex changes a piece as a transformation does; a swap moves two pieces, as castling does.
    expect(itemSound('hex')).toBe(itemSound('transform'));
    expect(itemSound('swap')).toBe('castle');
  });
});
