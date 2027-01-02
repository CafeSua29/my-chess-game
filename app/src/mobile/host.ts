// chess-host on a phone: Android runs it as a process of its own like a computer does, iOS on a thread
// of the app (crates/embed). To the page both are the same three calls of the plugin.
import type { OpenHost } from '../main/host';
import { native } from './native';

type Ends = Parameters<OpenHost>[0];

/** The way to start a host, once its lines are listened to. */
export async function phoneHost(): Promise<OpenHost> {
  let run = 0;
  let ends: Ends | null = null;
  await native.addListener('line', (said) => {
    if (said.run === run) ends?.onLine(said.line);
  });
  await native.addListener('gone', (said) => {
    if (said.run === run) ends?.onGone(said.reason);
  });
  return (next) => {
    run += 1;
    ends = next;
    const failed = (error: unknown): void =>
      next.onGone(`the chess host does not answer: ${error instanceof Error ? error.message : String(error)}`);
    // The calls of a plugin are carried out in the order they are made.
    native.openHost({ run }).catch(failed);
    return {
      write: (line) => void native.sendToHost({ line }).catch(failed),
      close: () => void native.closeHost().catch(failed),
    };
  };
}
