import { describe, expect, it } from 'vitest';
import { monthCells } from './daily';

describe('the calendar of the puzzle of the day', () => {
  it('lays a month out from Monday', () => {
    // The first of January 2027 is a Friday.
    const january = monthCells('2027-01-02');
    expect(january.slice(0, 6)).toEqual([null, null, null, null, '2027-01-01', '2027-01-02']);
    expect(january).toHaveLength(4 + 31);
    // February 2027 starts on a Monday and has 28 days.
    expect(monthCells('2027-02-14')[0]).toBe('2027-02-01');
    expect(monthCells('2027-02-14')).toHaveLength(28);
    expect(monthCells('2028-02-01').at(-1)).toBe('2028-02-29');
  });
});
