// TURN servers (roadmap 24). The app ships none: a player who has one enters it in the settings,
// and the game then goes through it when the two computers cannot connect directly.

/** What the player entered. */
export interface TurnServer {
  /** One address or several, apart by commas or spaces: `turn.example.com:3478`, `turns:…`. */
  url: string;
  username: string;
  credential: string;
}

const MAX_URLS = 4;
const MAX_TEXT = 512;
const ADDRESS = /^(turns?):(\[[0-9a-f:.]+\]|[a-z0-9.-]+)(?::(\d{1,5}))?(?:\?transport=(udp|tcp))?$/i;

/**
 * The addresses in `text` as WebRTC wants them; null when one of them is not an address. `turn:`
 * may be left out. An address without a transport is tried over UDP and over TCP: a network that
 * blocks UDP is the usual reason to need a TURN server.
 */
export function turnUrls(text: string): string[] | null {
  const entries = text.split(/[\s,]+/).filter((entry) => entry !== '');
  if (entries.length === 0 || entries.length > MAX_URLS) return null;
  const urls: string[] = [];
  for (const entry of entries) {
    const match = ADDRESS.exec(/^turns?:/i.test(entry) ? entry : `turn:${entry}`);
    if (!match) return null;
    const [, scheme, host, port, transport] = match;
    if (port !== undefined && (Number(port) < 1 || Number(port) > 65535)) return null;
    const address = `${scheme.toLowerCase()}:${host}${port === undefined ? '' : `:${port}`}`;
    if (transport) urls.push(`${address}?transport=${transport.toLowerCase()}`);
    else if (scheme.toLowerCase() === 'turns') urls.push(`${address}?transport=tcp`);
    else urls.push(`${address}?transport=udp`, `${address}?transport=tcp`);
  }
  return urls;
}

/** What is wrong with the entered server: `none` when nothing is entered. */
export type TurnState = 'none' | 'ready' | 'bad-address' | 'no-account';

export function turnState(server: TurnServer): TurnState {
  if (server.url.trim() === '') return 'none';
  if (turnUrls(server.url) === null) return 'bad-address';
  return server.username.trim() === '' || server.credential === '' ? 'no-account' : 'ready';
}

/** A server from the game window that can be used as it is. */
export function isTurnServer(value: unknown): value is TurnServer {
  if (typeof value !== 'object' || value === null) return false;
  const { url, username, credential } = value as Record<string, unknown>;
  const texts = [url, username, credential];
  if (!texts.every((text) => typeof text === 'string' && text.length <= MAX_TEXT)) return false;
  return turnState(value as TurnServer) === 'ready';
}
