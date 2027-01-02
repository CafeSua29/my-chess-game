import { describe, expect, it } from 'vitest';
import type { MoveRecord } from '../../../../shared/protocol/index';
import { botEvent, pickLine } from './botTalk';

const white = (notation?: string): MoveRecord => ({ color: 'White', notation });
const black = (notation?: string): MoveRecord => ({ color: 'Black', notation });

describe('botEvent', () => {
  it('greets before the first move and has nothing to say about a quiet one', () => {
    expect(botEvent([], undefined, 'Black')).toBe('greet');
    expect(botEvent([white('e4')], undefined, 'Black')).toBeNull();
  });

  it("tells its own check and capture from the player's", () => {
    expect(botEvent([white('e4'), black('Qh4+')], undefined, 'Black')).toBe('check');
    expect(botEvent([white('Bb5+')], undefined, 'Black')).toBe('checked');
    expect(botEvent([white('e4'), black('Nxe4')], undefined, 'Black')).toBe('take');
    expect(botEvent([white('exd5')], undefined, 'Black')).toBe('taken');
  });

  it('remarks on the first capture of an exchange only', () => {
    expect(botEvent([white('exd5'), black('Qxd5')], undefined, 'Black')).toBeNull();
  });

  it('says nothing of a move the fog hides', () => {
    expect(botEvent([white('e4'), black()], undefined, 'Black')).toBeNull();
  });

  it('ends the game with a word for how it went', () => {
    expect(botEvent([white('Qh5#')], { type: 'Win', winner: 'White', reason: 'checkmate' }, 'Black')).toBe('lost');
    expect(botEvent([], { type: 'Win', winner: 'Black', reason: 'resignation' }, 'Black')).toBe('won');
    expect(botEvent([], { type: 'Draw', reason: 'repetition' }, 'Black')).toBe('drawn');
  });
});

describe('pickLine', () => {
  it('goes round the lines', () => {
    expect([0, 1, 2, 3].map((turn) => pickLine(['a', 'b', 'c'], turn))).toEqual(['a', 'b', 'c', 'a']);
  });
});
