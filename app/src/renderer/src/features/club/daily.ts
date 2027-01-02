// The calendar of the puzzle of the day (roadmap 65).

/** The days of the month of `day` ("2026-12-22") as a calendar lays them out, weeks from Monday: null
 * for the cells before the first day. */
export function monthCells(day: string): (string | null)[] {
  const [year, month] = day.split('-').map(Number);
  // Sunday is 0 there; the calendar starts on Monday.
  const before = (new Date(year, month - 1, 1).getDay() + 6) % 7;
  const length = new Date(year, month, 0).getDate();
  return [
    ...Array<null>(before).fill(null),
    ...Array.from({ length }, (_, index) => `${day.slice(0, 8)}${String(index + 1).padStart(2, '0')}`),
  ];
}
