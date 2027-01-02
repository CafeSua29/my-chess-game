import { describe, expect, it } from 'vitest';
import type { ClockView } from '../../../../shared/protocol/index';
import {
  BYOYOMI_CONTROLS,
  DELAY_CONTROLS,
  TIME_CONTROLS,
  TIME_ODDS,
  changeClock,
  clockFace,
  clockGroup,
  clockId,
  clockLeft,
  clockTotal,
  clockWaits,
  formatClock,
  parseClock,
  parseOdds,
  timeControl,
  withOdds,
} from './clocks';

describe('clocks', () => {
  const clock: ClockView = {
    control: { initial_ms: 300_000, increment_ms: 2000 },
    left_ms: [120_000, 90_000],
    running: 'White',
  };

  it('counts down the running side only', () => {
    expect(clockLeft(clock, 'White', 1500)).toBe(118_500);
    expect(clockLeft(clock, 'Black', 1500)).toBe(90_000);
    expect(clockLeft(clock, 'White', 500_000)).toBe(0);
    expect(clockLeft({ ...clock, running: undefined }, 'White', 1500)).toBe(120_000);
    expect(clockLeft({ ...clock, left_ms: [1, 2, 3000, 4000], running: 'Red' }, 'Red', 1000)).toBe(2000);
  });

  it('stands still while the player to move is away, then runs (roadmap 35)', () => {
    const away: ClockView = { ...clock, waits_ms: 30_000 };
    expect(clockLeft(away, 'White', 29_000)).toBe(120_000);
    expect(clockWaits(away, 'White', 29_000)).toBe(true);
    expect(clockLeft(away, 'White', 31_000)).toBe(119_000);
    expect(clockWaits(away, 'White', 31_000)).toBe(false);
    expect(clockWaits(away, 'Black', 0)).toBe(false);
    expect(clockWaits(clock, 'White', 0)).toBe(false);
  });

  it('stands still while the game is paused (roadmap 45)', () => {
    expect(clockLeft({ ...clock, paused: true }, 'White', 60_000)).toBe(120_000);
  });

  it('runs only after the delay of a turn (roadmap 45)', () => {
    const delayed: ClockView = {
      ...clock,
      control: { initial_ms: 300_000, increment_ms: 0, delay_ms: 5000 },
      delay_ms: 3000,
    };
    expect(clockFace(delayed, 'White', 1000)).toEqual({ left: 120_000, periods: 0, overtime: false, delay: 2000 });
    expect(clockFace(delayed, 'White', 4000)).toEqual({ left: 119_000, periods: 0, overtime: false, delay: 0 });
    expect(clockFace(delayed, 'Black', 4000).delay).toBe(0);
  });

  it('goes through the periods of byoyomi as the host does (roadmap 45)', () => {
    const control = { initial_ms: 60_000, increment_ms: 0, byoyomi_ms: 30_000, periods: 3 };
    const main: ClockView = { control, left_ms: [10_000, 60_000], periods: [3, 3], running: 'White' };
    expect(clockFace(main, 'White', 5000)).toEqual({ left: 5000, periods: 3, overtime: false, delay: 0 });
    // The main time is used up: the first period, with two after it.
    expect(clockFace(main, 'White', 10_000)).toEqual({ left: 30_000, periods: 2, overtime: true, delay: 0 });
    expect(clockFace(main, 'White', 25_000)).toEqual({ left: 15_000, periods: 2, overtime: true, delay: 0 });
    expect(clockFace(main, 'White', 45_000)).toEqual({ left: 25_000, periods: 1, overtime: true, delay: 0 });
    expect(clockFace(main, 'White', 99_000)).toEqual({ left: 1000, periods: 0, overtime: true, delay: 0 });
    expect(clockFace(main, 'White', 100_000)).toEqual({ left: 0, periods: 0, overtime: true, delay: 0 });
    // The host said it was in its last period already.
    const last: ClockView = { ...main, left_ms: [4000, 60_000], periods: [0, 3] };
    expect(clockFace(last, 'White', 1000)).toEqual({ left: 3000, periods: 0, overtime: true, delay: 0 });
    expect(clockTotal(main, 'White', 0)).toBe(100_000);
    expect(clockTotal(main, 'White', 45_000)).toBe(55_000);
    expect(clockTotal(main, 'White', 100_000)).toBe(0);
  });

  it('shows minutes, hours, and tenths in the last 20 seconds', () => {
    expect(formatClock(300_000)).toBe('5:00');
    expect(formatClock(61_001)).toBe('1:02');
    expect(formatClock(3_723_000)).toBe('1:02:03');
    expect(formatClock(20_000)).toBe('0:20');
    expect(formatClock(9_349)).toBe('0:09.3');
    expect(formatClock(-5)).toBe('0:00.0');
  });

  it('turns a time control choice into milliseconds', () => {
    expect(timeControl('3+2')).toEqual({ initial_ms: 180_000, increment_ms: 2000 });
    expect(timeControl('none')).toBeUndefined();
    // Typed in rather than picked, as long as the host takes it.
    expect(timeControl('7+7')).toEqual({ initial_ms: 420_000, increment_ms: 7000 });
    for (const id of ['0+5', '181+0', '5+61', '5', '-3+0', '5+x', '']) expect(timeControl(id)).toBeUndefined();
    expect(timeControl('5+d3')).toEqual({ initial_ms: 300_000, increment_ms: 0, delay_ms: 3000 });
    expect(timeControl('10+b30x5')).toEqual({ initial_ms: 600_000, increment_ms: 0, byoyomi_ms: 30_000, periods: 5 });
    expect(timeControl('0+b30x3')?.initial_ms).toBe(0);
    for (const id of ['0+d5', '5+d0', '5+d61', '5+b4x3', '5+b30x0', '5+b30x11', '5+b601x1', '5+b30'])
      expect(timeControl(id)).toBeUndefined();
  });

  it('sorts the time controls as the chess sites do', () => {
    const groupOf = (id: string): string => clockGroup(parseClock(id)!);
    expect(TIME_CONTROLS.filter((id) => groupOf(id) === 'bullet')).toEqual(['1+0', '1+1', '2+1']);
    expect(groupOf('5+3')).toBe('blitz');
    expect(groupOf('15+10')).toBe('rapid');
    expect(groupOf('60+30')).toBe('classical');
  });

  it('writes every time control as it reads it', () => {
    for (const id of [...TIME_CONTROLS, ...DELAY_CONTROLS, ...BYOYOMI_CONTROLS]) {
      expect(timeControl(id), id).toBeDefined();
      expect(clockId(parseClock(id)!)).toBe(id);
    }
  });

  it('keeps a time that is typed in within what the host takes', () => {
    const start = parseClock('5+3')!;
    expect(clockId(changeClock(start, { minutes: 500 }))).toBe('180+3');
    expect(clockId(changeClock(start, { seconds: Number.NaN }))).toBe('5+0');
    expect(clockId(changeClock(start, { kind: 'delay' }))).toBe('5+d5');
    expect(clockId(changeClock(start, { kind: 'byoyomi' }))).toBe('5+b30x3');
    const bare = changeClock(changeClock(start, { kind: 'byoyomi' }), { minutes: 0 });
    expect(clockId(bare)).toBe('0+b30x3');
    // Back to a kind that needs a main time.
    expect(clockId(changeClock(bare, { kind: 'increment' }))).toBe('1+5');
  });

  it('gives one side less time', () => {
    const control = timeControl('10+0')!;
    expect(withOdds(control, 'even', 'White', 'Black')).toBe(control);
    expect(withOdds(control, 'me-2', 'White', 'Black').odds).toEqual({ color: 'White', initial_ms: 300_000 });
    expect(withOdds(control, 'them-4', 'White', 'Black').odds).toEqual({ color: 'Black', initial_ms: 150_000 });
    expect(withOdds(control, 'them-9', 'White', 'Black').odds).toBeUndefined();
    expect(withOdds(timeControl('0+b30x3')!, 'me-2', 'White', 'Black').odds).toBeUndefined();
    expect(withOdds({ initial_ms: 20_000, increment_ms: 0 }, 'me-4', 'White', 'Black').odds?.initial_ms).toBe(10_000);
    expect(TIME_ODDS.slice(1).every((odds) => parseOdds(odds) !== null)).toBe(true);
  });
});
