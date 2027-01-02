// What the player chose for every board of the app (roadmap 65). `App` sets it before it draws, as it
// does `setPieceSet`: the boards of the puzzles, the lessons and the study room follow it too.

/** How fast the pieces slide. */
export const FLIGHT_SPEEDS = ['fast', 'normal', 'slow'] as const;
export type FlightSpeed = (typeof FLIGHT_SPEEDS)[number];

/** How long a piece takes to slide to its new square, in milliseconds. */
export const FLIGHT_MS: Record<FlightSpeed, number> = { fast: 120, normal: 180, slow: 400 };

export interface BoardOptions {
  flightSpeed: FlightSpeed;
  /** The squares of the last move and of a royal piece in check are coloured. */
  lastMove: boolean;
}

let current: BoardOptions = { flightSpeed: 'normal', lastMove: true };

export function setBoardOptions(options: BoardOptions): void {
  current = options;
}

export function boardOptions(): BoardOptions {
  return current;
}
