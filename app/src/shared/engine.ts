// The engines beside Fairy-Stockfish: Pikafish for xiangqi (roadmap 47) and Stockfish for chess.
// Since 27/12/2026 the package brings both, each with its licences (the network of Pikafish is not
// for commercial use). A copy of the app without them, a build from the repository say, lets the
// player get them from their makers after reading under which terms.
import pikafish from './pikafish.json';
import stockfish from './stockfish.json';

export const PIKAFISH = pikafish;
export const STOCKFISH = stockfish;

export type EngineId = 'pikafish' | 'stockfish';
export const ENGINE_IDS: readonly EngineId[] = ['pikafish', 'stockfish'];

/** One archive to download: where it is, how long, and what it must hash to. */
export interface EngineArchive {
  url: string;
  size: number;
  sha256: string;
}

/** The archive of Stockfish for a computer; none where the app knows no official build of it. */
export function stockfishBuild(platform: string, arch: string): EngineArchive | undefined {
  return (STOCKFISH.builds as Record<string, EngineArchive | undefined>)[`${platform}-${arch}`];
}

/** What there is of an engine on this computer. */
export interface EngineStatus {
  state: 'absent' | 'downloading' | 'unpacking' | 'ready';
  /** Bytes here so far, while downloading. */
  received?: number;
  /** Bytes of the whole download. */
  size?: number;
  /** Why the last try failed: `EngineProblem`, or what the system said. */
  problem?: string;
  /** It was not installed by the app but is there (`FOG_CHESS_PIKAFISH`, a development copy). */
  foreign?: boolean;
  /** It came with the app: there is nothing to get and nothing to remove. */
  bundled?: boolean;
  /** There is no build of it for this computer: nothing to offer. */
  unsupported?: boolean;
}

/** What the card of an engine that is there says of it. `plays` is whether the host offers its bot,
 * when that is known: the program in the package may not start on this computer (the builds for
 * Linux need a recent glibc), and then the host leaves the bot out, which the card has to say. */
export type EngineStanding = 'bundled' | 'idle' | 'foreign' | 'own';

export function engineStanding(status: EngineStatus, plays?: boolean): EngineStanding {
  if (status.bundled) return plays === false ? 'idle' : 'bundled';
  return status.foreign ? 'foreign' : 'own';
}

/** Failures the app has words for. */
export type EngineProblem = 'offline' | 'wrong-file' | 'cancelled' | 'unpack';

/** What the window asks about an engine; without `engine` it is Pikafish. */
export type EngineCommand = { type: 'status' | 'install' | 'cancel' | 'remove'; engine?: EngineId };

export function isEngineCommand(value: unknown): value is EngineCommand {
  if (typeof value !== 'object' || value === null) return false;
  const { type, engine } = value as { type?: unknown; engine?: unknown };
  const known = type === 'status' || type === 'install' || type === 'cancel' || type === 'remove';
  return known && (engine === undefined || ENGINE_IDS.includes(engine as EngineId));
}
