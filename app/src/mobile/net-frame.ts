// The page that holds the connections (net.html), in a hidden frame: opened when the first is wanted.
import { opensNet } from '../main/backend';
import type { NetCommand, NetMessage } from '../shared/online';

/** What gives the network page its commands; what it says goes to `onMessage`. */
export function netFrame(onMessage: (message: NetMessage) => void): (command: NetCommand) => void {
  let opened = false;
  /** The network page once it listens, and what it is told until then. */
  let listener: ((command: NetCommand) => void) | null = null;
  const waiting: NetCommand[] = [];
  window.netOfPhone = {
    onCommand: (heard) => {
      listener = heard;
      for (const command of waiting.splice(0)) heard(command);
    },
    // Not within the call of the page, as with Electron.
    send: (message) => queueMicrotask(() => onMessage(message)),
  };
  return (command) => {
    if (!opened) {
      if (!opensNet(command)) return;
      opened = true;
      const frame = document.createElement('iframe');
      frame.src = 'net.html';
      frame.hidden = true;
      document.body.append(frame);
    }
    if (listener) listener(command);
    else waiting.push(command);
  };
}
