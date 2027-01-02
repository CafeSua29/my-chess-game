import { spawn } from 'node:child_process';
import readline from 'node:readline';
import type { OpenHost } from './host';

export interface HostPaths {
  /** The chess-host executable to spawn. */
  binary: string;
  /** Directory passed to the host as --data. */
  dataDir: string;
  /** The Fairy-Stockfish binary passed as --fsf, when it is installed. */
  fsf?: string;
  /** Where Pikafish may be, each passed as --pikafish: the host looks there whenever it is wanted. */
  pikafish: readonly string[];
  /** Where Stockfish may be, each passed as --stockfish. */
  stockfish: readonly string[];
  /** Folder of the saved games, passed as --saves. */
  saves?: string;
}

/** Runs chess-host as a process of its own. `resolvePaths` runs before every spawn, so dev mode can hand
 * out a fresh copy of the binary. */
export function hostProcess(resolvePaths: () => HostPaths): OpenHost {
  return (ends) => {
    const { binary, dataDir, fsf, pikafish, stockfish, saves } = resolvePaths();
    const args = [
      '--data',
      dataDir,
      ...(fsf ? ['--fsf', fsf] : []),
      ...pikafish.flatMap((place) => ['--pikafish', place]),
      ...stockfish.flatMap((place) => ['--stockfish', place]),
      ...(saves ? ['--saves', saves] : []),
    ];
    // The binary is a real executable: spawned without a shell, so paths with spaces stay intact.
    const child = spawn(binary, args, { stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true });
    readline.createInterface({ input: child.stdout }).on('line', ends.onLine);
    child.stderr.setEncoding('utf8');
    child.stderr.on('data', (chunk: string) => console.error(`[chess-host] ${chunk.trimEnd()}`));
    // Writes to a dead process surface here; the exit/error handlers below do the reporting.
    child.stdin.on('error', () => {});
    child.on('error', (error) => ends.onGone(`the chess host could not be started (${binary}): ${error.message}`));
    child.on('exit', (code, signal) =>
      ends.onGone(`the chess host stopped (code ${code ?? 'none'}, signal ${signal ?? 'none'})`),
    );
    return {
      write: (line) => void child.stdin.write(`${line}\n`),
      // Closing stdin lets it exit on its own; the kill is a fallback.
      close: () => {
        child.stdin.end();
        child.kill();
      },
    };
  };
}
