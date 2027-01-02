import { describe, expect, it } from 'vitest';
import { wheelSteps } from './wheel';

describe('the mouse wheel over the board', () => {
  it('goes one move for each notch of a mouse wheel', () => {
    expect(wheelSteps(0, 100)).toEqual({ steps: 1, carried: 0 });
    expect(wheelSteps(0, -120)).toEqual({ steps: -1, carried: -20 });
    expect(wheelSteps(0, 300)).toEqual({ steps: 3, carried: 0 });
  });

  it('adds up the small steps of a touch pad', () => {
    let carried = 0;
    let moves = 0;
    for (let sent = 0; sent < 10; sent += 1) {
      const turned = wheelSteps(carried, 25);
      carried = turned.carried;
      moves += turned.steps;
    }
    expect(moves).toBe(2);
    expect(carried).toBe(50);
  });

  it('drops what was carried when the wheel turns the other way', () => {
    expect(wheelSteps(80, -30)).toEqual({ steps: 0, carried: -30 });
    expect(wheelSteps(-80, 100)).toEqual({ steps: 1, carried: 0 });
  });
});
